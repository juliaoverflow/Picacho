//! Scheduling messages (iTIP over mail, RFC 6047) applied on their own for
//! a Tuta calendar source, as a CalDAV server with RFC 6638 scheduling
//! would apply them: Tuta's servers don't, and its apps leave them to the
//! person.
//!
//! With each check of the Tuta account's inbox, its new mail carrying a
//! calendar (`.ics`, which Tuta keeps as an attachment) is read, and
//! about an event already in one of its Tuta calendars:
//!
//! - a guest's answer (REPLY) to an event of yours is noted on it
//!   (`apply_reply`);
//! - the organizer's cancellation (CANCEL) takes it out (`remove_cancelled`);
//! - the organizer's newer version (REQUEST) replaces it, your answer kept
//!   (`take_update`).
//!
//! Each keeps the checks the reader's buttons have: only from the guest or
//! the organizer the calendar has, vouched for by their domain (DMARC) or
//! by Tuta's verified sender key. New invitations aren't put in the
//! calendar: they wait for an answer in the reader. What was done is said
//! in the calendar's notices; mail that couldn't be applied stays for the
//! reader's buttons. Each mail is looked at once (`SEEN`).
use super::*;

/// Mail looked at already, per account (row ids, newest last).
fn seen_key(account: &str) -> String {
    format!("tuta_itip_seen:{account}")
}
/// The most row ids remembered as looked at.
const MOST_SEEN: usize = 500;
/// The most mails read for a calendar each check.
const MOST_PER_CHECK: usize = 5;
/// How old mail may be and still be applied.
const NEWEST_DAYS: i64 = 30;

/// What a scheduling message does to the calendar here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Applied {
    Reply,
    Cancel,
    Update,
}

/// What `method`'s `incoming` does to `kept`, the event in the calendar
/// with its UID (`None`: not in it), for someone with addresses `mine`;
/// `None` for nothing done on its own. Answers count on events they
/// organize, cancellations and new versions on events someone else does.
pub(super) fn what_to_apply(
    method: &str,
    incoming: &Event,
    kept: Option<&Stored>,
    mine: &[String],
) -> Option<Applied> {
    let kept = kept.filter(|k| k.calendar.starts_with("tuta:"))?;
    let organized = kept
        .event
        .organizer
        .as_ref()
        .is_none_or(|o| mine.iter().any(|m| same_address(m, &o.email)));
    match method.to_ascii_uppercase().as_str() {
        "REPLY" if organized => Some(Applied::Reply),
        "CANCEL" if !organized => Some(Applied::Cancel),
        "REQUEST" => {
            let before = match incoming.recurrence_id {
                Some(at) => kept
                    .overrides
                    .iter()
                    .find(|o| o.recurrence_id == Some(at))
                    .unwrap_or(&kept.event),
                None => &kept.event,
            };
            let changed = incoming.sequence > before.sequence
                || incoming.start != before.start
                || incoming.end != before.end
                || incoming.location != before.location
                || incoming.summary != before.summary
                || incoming.recurrence != before.recurrence;
            (!organized && changed).then_some(Applied::Update)
        }
        _ => None,
    }
}

/// Whether `a` and `b` are the same address, `mailto:` or not.
fn same_address(a: &str, b: &str) -> bool {
    let bare = |s: &str| {
        let s = s.trim();
        s.get(..7)
            .filter(|p| p.eq_ignore_ascii_case("mailto:"))
            .map_or(s, |_| &s[7..])
            .to_lowercase()
    };
    bare(a) == bare(b)
}

/// The inbox rows worth reading for a calendar: with attachments, from
/// the last `NEWEST_DAYS` days, not looked at yet; newest first, at most
/// `MOST_PER_CHECK`.
pub(super) fn candidates<'a>(rows: &'a [Mail], seen: &[String], now: i64) -> Vec<&'a Mail> {
    let mut out: Vec<&Mail> = rows
        .iter()
        .filter(|m| m.has_attachments() && m.folder == Folder::Inbox)
        .filter(|m| m.date >= now - NEWEST_DAYS * 86_400)
        .filter(|m| !seen.contains(&m.id))
        .collect();
    out.sort_by_key(|m| std::cmp::Reverse(m.date));
    out.truncate(MOST_PER_CHECK);
    out
}

impl Backend {
    /// Applies the scheduling messages among `rows` (Tuta account `a`'s
    /// inbox, as just listed) to the calendar source kept on `a`, if any.
    pub(crate) fn apply_tuta_itip(&self, a: &Account, rows: &[Mail]) {
        let Some(source) = self.calendar_source_ids().into_iter().find(|id| {
            self.in_calendar_source(id, || {
                self.calendar_server()
                    .is_some_and(|s| !s.feed && s.tuta_account == a.id)
            })
        }) else {
            return;
        };
        let mut seen: Vec<String> = self
            .store
            .preference(&seen_key(&a.id))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let now = chrono::Utc::now().timestamp();
        let picked = candidates(rows, &seen, now);
        if picked.is_empty() {
            return;
        }
        let mut notes = Vec::new();
        for m in picked {
            match self.in_calendar_source(&source, || self.apply_one_itip(a, m)) {
                Ok(note) => notes.extend(note),
                // Not read (out of reach): tried with the next check.
                Err(e) if crate::sync::retry::transient(&e) => continue,
                Err(_) => {}
            }
            seen.push(m.id.clone());
        }
        if seen.len() > MOST_SEEN {
            seen.drain(..seen.len() - MOST_SEEN);
        }
        if let Ok(json) = serde_json::to_string(&seen) {
            let _ = self.store.set_preference(&seen_key(&a.id), &json);
        }
        if !notes.is_empty() {
            self.in_calendar_source(&source, || {
                let mut kept = self.calendar_notices();
                kept.extend(notes);
                keep_recent(&mut kept);
                if let Ok(json) = serde_json::to_string(&kept) {
                    let _ = self.set_cal_pref(NOTICES, &json);
                }
            });
        }
    }
    /// Applies mail `m`'s scheduling message, where it carries one about
    /// an event here; what was done, said for the calendar's notices.
    fn apply_one_itip(&self, a: &Account, m: &Mail) -> Result<Option<String>> {
        // Downloaded already, or its parts listed: a calendar among them.
        if self.store.raw(&m.id)?.is_none() {
            let parts = self.read_tuta_parts(a, m)?;
            let calendar = parts
                .attachments()
                .iter()
                .any(|f| crate::sync::ical::is_calendar_part(&f.mime, &f.name));
            if !calendar {
                return Ok(None);
            }
        }
        let Some(cal) = self.invitation(a, m)? else {
            return Ok(None);
        };
        let Some(incoming) = cal.events.first() else {
            return Ok(None);
        };
        let kept = self.stored_event(&incoming.uid);
        let mut mine = vec![a.email.clone()];
        mine.extend(a.identities.iter().map(|i| i.email.clone()));
        let Some(what) = what_to_apply(&cal.method, incoming, kept.as_ref(), &mine) else {
            return Ok(None);
        };
        let event = if incoming.summary.trim().is_empty() {
            kept.map(|k| k.event.summary).unwrap_or_default()
        } else {
            incoming.summary.clone()
        };
        Ok(Some(match what {
            Applied::Reply => {
                self.apply_reply(a, m)?;
                let guest = incoming.attendees.first();
                let who = guest
                    .map(|g| {
                        if g.name.is_empty() {
                            g.email.clone()
                        } else {
                            g.name.clone()
                        }
                    })
                    .unwrap_or_default();
                let answer = match guest.and_then(|g| g.status) {
                    Some(PartStat::Accepted) => "accepted",
                    Some(PartStat::Declined) => "declined",
                    Some(PartStat::Tentative) => "tentative",
                    _ => "other",
                };
                t!(
                    "manage-calendar-guest-answered",
                    answer = answer,
                    who = who,
                    event = event
                )
            }
            Applied::Cancel => {
                self.remove_cancelled(a, m)?;
                t!("manage-calendar-was-cancelled", event = event)
            }
            Applied::Update => {
                self.take_update(a, m)?;
                t!("manage-calendar-tuta-was-updated", event = event)
            }
        }))
    }
}

#[cfg(test)]
#[path = "tuta_itip_tests.rs"]
mod tests;
