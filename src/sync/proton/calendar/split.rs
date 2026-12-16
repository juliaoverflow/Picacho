//! Answering one repeat of a series you're invited to, where the
//! organizer hasn't made it an event of its own: your copy of that repeat
//! is made one in your calendar (a single edit of your own, as Proton's
//! apps make when an invitation changes one repeat), with your answer in
//! it. The series keeps its answer; the organizer hears of this one by
//! mail, as from any guest outside Proton.
use super::*;

/// One repeat of `series` (starting at `at`) as an event of its own,
/// with `me`'s answer: the series' details, that repeat's times, no rule
/// and no reminders of its own (Proton's alarm policy sets them). `None`
/// where `at` isn't one of its repeats, or `me` isn't a guest.
pub fn single_edit(series: &Event, at: i64, me: &str, status: PartStat) -> Option<Event> {
    let found = ical::occurrences(series, &[], at, at + 1)
        .into_iter()
        .find(|o| o.recurrence_id == Some(at))?;
    let mut one = series.clone();
    one.start = found.start;
    one.end = found.end;
    one.recurrence = String::new();
    one.exdates.clear();
    one.rdates.clear();
    one.rdate_periods.clear();
    one.recurrence_id = Some(at);
    one.this_and_future = false;
    one.source.clear();
    one.alarms.clear();
    let mut answered = false;
    for a in one
        .attendees
        .iter_mut()
        .filter(|a| a.email.trim().eq_ignore_ascii_case(me))
    {
        a.status = Some(status);
        answered = true;
    }
    answered.then_some(one)
}

/// The repeat an event of Proton's stands for (its `RECURRENCE-ID`), as
/// Proton lists it, else as its clear signed part says; `None` for a
/// series or an event that doesn't repeat.
pub(super) fn repeat_of(e: &CalendarEvent) -> Option<i64> {
    e.recurrence_id.or_else(|| {
        e.shared_events
            .iter()
            .filter(|p| !p.is_encrypted())
            .find_map(|p| ical::parse(&p.data).events.into_iter().next())
            .and_then(|event| event.recurrence_id)
    })
}

impl Session {
    /// Answers repeat `at` of invitation `uid` in whichever of `cals` has
    /// the series, as a guest (one of `mine`): that repeat made an event
    /// of your own there with your answer. Returns whether one of `cals`
    /// has the series as a guest's copy.
    pub(super) fn answer_one_repeat(
        &self,
        cals: &[ProtonCalendar],
        uid: &str,
        at: i64,
        mine: &[String],
        status: PartStat,
    ) -> Result<bool> {
        let v = self.pim_get(
            "/calendar/v1/events",
            &[
                ("UID", uid.to_owned()),
                ("Page", "0".to_owned()),
                ("PageSize", limits::CALENDAR_EVENTS_PAGE_SIZE.to_string()),
                ("CalendarType", PERSONAL.to_string()),
            ],
        )?;
        let events: Vec<CalendarEvent> =
            serde_json::from_value(v["Events"].clone()).unwrap_or_default();
        let Some((cal, series)) = events
            .iter()
            .filter(|e| repeat_of(e).is_none() && safe_id(&e.id).is_ok())
            .find_map(|e| cals.iter().find(|c| c.id == e.calendar_id).map(|c| (c, e)))
        else {
            return Ok(false);
        };
        // The organizer's own copy is changed by editing it, not answered.
        if series
            .extra
            .get("IsOrganizer")
            .and_then(Value::as_i64)
            .unwrap_or(1)
            != 0
        {
            return Ok(false);
        }
        let keys = self.calendar_keys(cal)?;
        let prodid = prodid();
        let ring = self.event_ring(series, &keys);
        let whole = event_of(series, &ring, &keys.calendar, &prodid)
            .context(t!("sync-proton-pim-this-calendars-keys-couldnt-be"))?;
        // Each guest's token, as the series has it.
        let decryptor =
            pkeys::EventDecryptor::new(series, &ring, Some(&keys.calendar)).explained()?;
        let mut tokens: HashMap<String, String> = HashMap::new();
        for (_, params, value) in series
            .attendees_events
            .iter()
            .filter_map(|p| decryptor.decrypt_part(p).ok())
            .flat_map(|t| unfold(&t))
            .filter(|l| property(l) == "ATTENDEE")
            .filter_map(|l| split_line(&l))
        {
            let token = params
                .iter()
                .find(|(k, _)| k == "X-PM-TOKEN")
                .map(|(_, v)| unquoted(v).to_owned());
            if let (Some(email), Some(token)) = (address_of(&value), token) {
                tokens.insert(email, token);
            }
        }
        let mine: Vec<String> = mine.iter().map(|m| m.trim().to_lowercase()).collect();
        let me = whole
            .attendees
            .iter()
            .map(|a| a.email.trim().to_lowercase())
            .find(|a| mine.contains(a))
            .context(t!("sync-proton-calendar-not-a-guest"))?;
        let one = single_edit(&whole, at, &me, status)
            .context(t!("sync-proton-calendar-not-a-repeat"))?;
        let missing: Vec<String> = one
            .attendees
            .iter()
            .filter_map(|a| address_of(&a.email))
            .filter(|a| !tokens.contains_key(a))
            .collect();
        let canonical = self.canonical_addresses(&missing)?;
        let token_of = |email: &str| -> String {
            let lower = email.to_lowercase();
            tokens
                .get(&lower)
                .cloned()
                .unwrap_or_else(|| attendee_token(uid, canonical.get(&lower).map_or(&lower, |c| c)))
        };
        let parts = split_event(&ical::write_event(&one), &prodid, &token_of);
        let signer = keys.address.first().explained()?;
        let session = SessionKey::generate();
        let mut body = json!({
            "Permissions": 1,
            "IsOrganizer": 0,
            // Declined: no reminders; else the calendar's.
            "Notifications": if status == PartStat::Declined { json!([]) } else { Value::Null },
            "Color": series.color,
            "SharedKeyPacket": b64(session.encrypt_to(&keys.calendar.public_key()).explained()?),
            "SharedEventContent": [
                signed_part(&parts.shared_signed, signer)?,
                encrypted_part(&parts.shared_encrypted, signer, &session)?,
            ],
            "CalendarEventContent": [signed_part(&parts.calendar_signed, signer)?],
            "Attendees": parts
                .clear
                .iter()
                .map(|(token, status)| json!({"Token": token, "Status": status, "Comment": Value::Null}))
                .collect::<Vec<_>>(),
        });
        if let Some(a) = &parts.attendees {
            body["AttendeesEventContent"] = json!([encrypted_part(a, signer, &session)?]);
        }
        let answers = self.sync_events(cal, vec![json!({"Overwrite": 0, "Event": body})])?;
        let answer = answers
            .first()
            .map(|a| &a["Response"])
            .unwrap_or(&Value::Null);
        ensure!(
            answer["Code"].as_i64() == Some(1000),
            t!(
                "sync-proton-pim-proton-didnt-take-the-event",
                message = text(&answer["Error"])
            )
        );
        Ok(true)
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
