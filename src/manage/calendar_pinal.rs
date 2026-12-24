//! A zero-access Pinal account's calendars: read, opened and sealed here
//! (`zero_access.rs`), and when they make the account busy.
//!
//! Pinal Mail can't read the calendars, so whoever looks up when the
//! account is busy finds it free unless this device publishes the times
//! (`BUSY`, off until turned on: the server can read what's published).
//! They're published again after a sync that changed them, and withdrawn
//! when this is turned off or the calendars are disconnected. Nobody's
//! free/busy can be looked up for a zero-access account, so its own is
//! worked out here, and others' only from calendars they share with it.
use super::*;
use crate::manage::backend::zero_access::{self, ZaSession};
use crate::sync::za::share::MOST_PERIODS;

/// "1" where the source's busy times are published.
pub(super) const BUSY: &str = "calendar_pinal_busy";
/// What was last published (a digest), to publish only changes.
pub(super) const BUSY_SENT: &str = "calendar_pinal_busy_sent";
/// How far ahead busy times are published.
const BUSY_DAYS: i64 = 180;

impl Backend {
    /// Uses the calendars of a zero-access Pinal account: kept sealed at
    /// Pinal Mail, opened and sealed here with the account's keys.
    pub fn connect_pinal_calendar(&self, a: &Account) -> Result<usize> {
        if let Some(id) = self.route_first() {
            return self.in_calendar_source(&id, || self.connect_pinal_calendar(a));
        }
        ensure!(a.zero_access(), t!("zero-access-only-zero-access-accounts"));
        self.start_source(&caldav::Server {
            url: crate::sync::za::api::base(),
            user: a.email.clone(),
            pinal_account: a.id.clone(),
            ..Default::default()
        })?;
        self.sync_calendar()
    }
    /// The events (the series and its changed occurrences) of a sealed
    /// calendar object, opened; tasks aren't kept here.
    fn pinal_stored(
        calendar: &str,
        collection: &str,
        name: &str,
        etag: &str,
        text: &str,
    ) -> Option<Stored> {
        let mut events = crate::sync::ical::parse(text).events;
        events.retain(|e| !e.task);
        if events.is_empty() {
            return None;
        }
        let series = events
            .iter()
            .position(|e| e.recurrence_id.is_none())
            .unwrap_or(0);
        let event = events.remove(series);
        Some(Stored {
            event,
            overrides: events,
            calendar: calendar.to_owned(),
            href: format!("za:{collection}/{name}"),
            etag: etag.to_owned(),
            schedule_tag: String::new(),
        })
    }
    /// The task (VTODO) of a sealed calendar object, opened.
    fn pinal_task(
        calendar: &str,
        collection: &str,
        name: &str,
        etag: &str,
        text: &str,
    ) -> Option<Stored> {
        // A repeating one is its occurrence to do, as over CalDAV.
        let (event, overrides) = caldav::task_of(text)?;
        Some(Stored {
            event,
            overrides,
            calendar: calendar.to_owned(),
            href: format!("za:{collection}/{name}"),
            etag: etag.to_owned(),
            schedule_tag: String::new(),
        })
    }
    /// Whether this source's account keeps notes too: a Pinal or Proton
    /// source with notes turned on (`journal.rs`).
    pub(in super::super) fn account_notes_on(&self) -> bool {
        self.cal_pref(NOTES).as_deref() == Some("1")
    }
    pub(in super::super) fn set_account_notes_on(&self, on: bool) -> Result<()> {
        self.set_cal_pref(NOTES, if on { "1" } else { "" })
    }
    /// A zero-access account's tasks done since `since`, as last read.
    pub(in super::super) fn pinal_done_tasks(&self, since: i64) -> Vec<Stored> {
        self.pinal_tasks()
            .into_iter()
            .filter(|t| t.event.completed && t.event.completed_at >= since)
            .collect()
    }
    /// A zero-access account's tasks as last read, open and done.
    fn pinal_tasks(&self) -> Vec<Stored> {
        self.cal_pref(PINAL_TASKS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    /// Reads the sealed calendars: for each, only what changed since its
    /// last sync token, opened here; their events, and their tasks.
    pub(super) fn sync_pinal_calendar(&self, a: &Account) -> Result<usize> {
        let now = chrono::Utc::now().timestamp();
        let previous = self.calendars();
        let mut events = self.calendar_events();
        let mut tasks = self.pinal_tasks();
        let (s, _, collections) = self.za_collections(a, "calendar")?;
        let mut calendars = Vec::new();
        for c in &collections {
            let href = format!("za:{}", c.id);
            let known = previous.iter().find(|p| p.href == href);
            let since: i64 = known
                .and_then(|k| k.state.sync_token.parse().ok())
                .unwrap_or(0);
            let mut token = since;
            let components: Vec<String> = c
                .components
                .split(',')
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect();
            // A calendar for notes alone (`journal.rs` reads it) holds no
            // events or tasks: listed, not read.
            let notes_only =
                !components.is_empty() && !components.iter().any(|k| k == "VEVENT" || k == "VTODO");
            if !notes_only && (since == 0 || since != c.sync_token) {
                let delta = self.za_dav_changes(&s, c, since)?;
                token = delta.token;
                let replaced: HashSet<String> = delta
                    .changed
                    .iter()
                    .map(|(name, _, _)| format!("za:{}/{name}", c.id))
                    .chain(
                        delta
                            .deleted
                            .iter()
                            .map(|name| format!("za:{}/{name}", c.id)),
                    )
                    .collect();
                let kept = |e: &Stored| {
                    e.calendar != href || (!delta.whole && !replaced.contains(&e.href))
                };
                events.retain(kept);
                tasks.retain(kept);
                events.extend(delta.changed.iter().filter_map(|(name, etag, text)| {
                    Self::pinal_stored(&href, &c.id, name, etag, text)
                }));
                tasks.extend(delta.changed.iter().filter_map(|(name, etag, text)| {
                    Self::pinal_task(&href, &c.id, name, etag, text)
                }));
            }
            calendars.push(caldav::Calendar {
                href,
                name: c.name.clone(),
                writable: c.writable(),
                no_sharing: c.owner.is_some(),
                joined: c.owner.is_some(),
                shared_by: c.owner_address.clone(),
                color: c.color.clone(),
                state: crate::sync::dav::State {
                    sync_token: token.to_string(),
                    ctag: String::new(),
                },
                components,
                ..Default::default()
            });
        }
        // Calendars gone at the server take their events and tasks along.
        let hrefs: HashSet<&str> = calendars.iter().map(|c| c.href.as_str()).collect();
        events.retain(|e| hrefs.contains(e.calendar.as_str()));
        tasks.retain(|t| hrefs.contains(t.calendar.as_str()));
        // Series (draft-ietf-calext-icalendar-series) kept going, as over
        // CalDAV.
        if let Some(server) = self.calendar_server() {
            self.extend_series(&server, &calendars, &mut events);
            self.extend_series(&server, &calendars, &mut tasks);
        }
        let mut open: Vec<Stored> = tasks
            .iter()
            .filter(|t| !t.event.completed)
            .cloned()
            .collect();
        caldav::sort_tasks(&mut open);
        self.set_cal_pref(PINAL_TASKS, &serde_json::to_string(&tasks)?)?;
        self.set_cal_pref(TASKS, &serde_json::to_string(&open)?)?;
        let takes_events = |c: &caldav::Calendar| {
            c.writable && (c.components.is_empty() || c.components.iter().any(|k| k == "VEVENT"))
        };
        if let Some(first) = calendars.iter().find(|c| takes_events(c))
            && self.cal_pref(DEFAULT).is_none_or(|d| {
                d.is_empty() || !calendars.iter().any(|c| c.href == d && takes_events(c))
            })
        {
            self.set_cal_pref(DEFAULT, &first.href)?;
        }
        let count = events.len();
        self.save_events(events)?;
        self.set_cal_pref(CALENDARS, &serde_json::to_string(&calendars)?)?;
        self.set_cal_pref(SYNCED, &now.to_string())?;
        self.za_settle_shares(a, &s);
        if let Err(e) = self.publish_pinal_busy(&s) {
            eprintln!("Picacho: when you're busy wasn't published: {e:#}");
        }
        Ok(count)
    }
    /// Saves an event to a sealed calendar: sealed here, in place of what
    /// it was (moved from another calendar: removed there once saved).
    pub(super) fn pinal_save_event(
        &self,
        a: &Account,
        calendar: &str,
        stored: &Stored,
    ) -> Result<Stored> {
        ensure!(
            !stored.event.uid.is_empty(),
            t!("sync-caldav-the-event-has-no-identifier")
        );
        let collection = zero_access::dav_collection(calendar)?.to_owned();
        let existing = zero_access::dav_object(&stored.href, ".ics");
        let same = existing.as_ref().filter(|(c, _)| *c == collection);
        let name = same
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| zero_access::new_object_name(".ics"));
        let text = if stored.event.task {
            crate::sync::ical::tasks_to_store(&stored.event, &stored.overrides)
        } else if stored.overrides.is_empty() {
            crate::sync::ical::to_store(&stored.event)
        } else {
            crate::sync::ical::to_store_all(&stored.event, &stored.overrides)
        };
        // Picacho emails invitations itself (iMIP): the server can't read
        // sealed events to schedule them.
        let text = crate::sync::ical::without_schedule_status(
            &crate::sync::ical::scheduled_by_client(&text),
        );
        let (s, _, _) = self.za_collections(a, "calendar")?;
        let etag = self.za_dav_put(
            &s,
            &collection,
            "calendar",
            &name,
            &text,
            same.map(|_| stored.etag.as_str()).filter(|e| !e.is_empty()),
        )?;
        if let Some((old, old_name)) = existing.filter(|(c, _)| *c != collection) {
            s.api.delete_object(&old, &old_name, Some(&stored.etag))?;
        }
        let mut saved = stored.clone();
        saved.calendar = calendar.to_owned();
        saved.href = format!("za:{collection}/{name}");
        saved.etag = etag;
        // A task as written: a repeating one's occurrence to do may be
        // another now.
        if stored.event.task
            && let Some((event, overrides)) = caldav::task_of(&text)
        {
            saved.event = event;
            saved.overrides = overrides;
        }
        Ok(saved)
    }
    pub(super) fn pinal_delete_event(&self, a: &Account, stored: &Stored) -> Result<()> {
        let Some((collection, name)) = zero_access::dav_object(&stored.href, ".ics") else {
            return Ok(());
        };
        let (s, _, _) = self.za_collections(a, "calendar")?;
        s.api.delete_object(
            &collection,
            &name,
            Some(&stored.etag)
                .filter(|e| !e.is_empty())
                .map(String::as_str),
        )
    }

    /// Whether account `id` keeps a calendar source and a contacts source
    /// of its sealed collections.
    pub fn pinal_pim_sources(&self, id: &str) -> (bool, bool) {
        let calendars = self.calendar_source_ids().iter().any(|s| {
            self.in_calendar_source(s, || {
                self.calendar_server()
                    .is_some_and(|c| c.pinal_account == id)
            })
        });
        let contacts = self.contacts_source_ids().iter().any(|s| {
            self.in_contacts_source(s, || {
                self.contacts_server()
                    .is_some_and(|c| c.pinal_account == id)
            })
        });
        (calendars, contacts)
    }
    /// The sync tokens account `id`'s sealed collections were last read
    /// to, by collection.
    pub(in super::super) fn pinal_read_tokens(
        &self,
        id: &str,
    ) -> std::collections::BTreeMap<String, (Pim, i64)> {
        let mut out = std::collections::BTreeMap::new();
        let mut add = |kind: Pim, href: &str, token: &str| {
            if let (Some(c), Ok(token)) = (href.strip_prefix("za:"), token.parse()) {
                out.insert(c.to_owned(), (kind, token));
            }
        };
        for source in self.calendar_source_ids() {
            self.in_calendar_source(&source, || {
                if self
                    .calendar_server()
                    .is_some_and(|s| s.pinal_account == id)
                {
                    for c in self.calendars() {
                        add(Pim::Calendar, &c.href, &c.state.sync_token);
                    }
                }
            });
        }
        for source in self.contacts_source_ids() {
            self.in_contacts_source(&source, || {
                if let Some(s) = self.contacts_server().filter(|s| s.pinal_account == id) {
                    for (href, state) in &s.states {
                        add(Pim::Contacts, href, &state.sync_token);
                    }
                }
            });
        }
        out
    }

    /// Whether calendar source `id`'s busy times are published.
    pub fn pinal_busy_on(&self, id: &str) -> bool {
        self.in_calendar_source(id, || self.cal_pref(BUSY).as_deref() == Some("1"))
    }
    /// Publishes when the calendars of source `id` make its account busy,
    /// from now on, or withdraws it.
    pub fn set_pinal_busy(&self, id: &str, on: bool) -> Result<()> {
        self.in_calendar_source(id, || {
            let a = self
                .calendar_server()
                .and_then(|s| self.calendar_pinal(&s).transpose())
                .with_context(|| t!("zero-access-only-zero-access-accounts"))??;
            let s = self.za_session(&a)?;
            if !on {
                s.api.withdraw_busy()?;
                self.set_cal_pref(BUSY_SENT, "")?;
                return self.set_cal_pref(BUSY, "");
            }
            self.set_cal_pref(BUSY, "1")?;
            let published = self.publish_pinal_busy(&s);
            if published.is_err() {
                self.set_cal_pref(BUSY, "")?;
            }
            published
        })
    }
    /// Publishes this source's busy times where that's on and they (or the
    /// day) changed.
    fn publish_pinal_busy(&self, s: &ZaSession) -> Result<()> {
        if self.cal_pref(BUSY).as_deref() != Some("1") {
            return Ok(());
        }
        let from = chrono::Utc::now().timestamp().div_euclid(86_400) * 86_400;
        let mut to = from + BUSY_DAYS * 86_400;
        let own = self.own_pinal_calendars();
        let mut busy = self.busy_between_in(from, to, |href| own.contains(href));
        // Past the server's limit, a shorter stretch rather than one
        // that shows busy time as free.
        if let Some(first_left_out) = busy.get(MOST_PERIODS).map(|p| p.0) {
            to = first_left_out;
            busy.truncate(MOST_PERIODS);
        }
        let said = crate::sync::za::crypto::hash_uid(from, &serde_json::to_string(&busy)?);
        if self.cal_pref(BUSY_SENT).as_deref() == Some(said.as_str()) {
            return Ok(());
        }
        s.api.publish_busy(from, to, &busy)?;
        self.set_cal_pref(BUSY_SENT, &said)
    }
    /// The source is being disconnected: what it published goes, best
    /// effort, as nothing would keep it right any more.
    pub(super) fn withdraw_pinal_busy(&self) {
        if self.cal_pref(BUSY).as_deref() != Some("1") {
            return;
        }
        let withdrawn = self
            .calendar_server()
            .and_then(|s| self.calendar_pinal(&s).ok().flatten())
            .map(|a| self.za_session(&a).and_then(|s| s.api.withdraw_busy()));
        if let Some(Err(e)) = withdrawn {
            eprintln!("Picacho: published busy times weren't withdrawn: {e:#}");
        }
    }
    /// The account's own calendars that count towards when it's busy: not
    /// those others share with it.
    fn own_pinal_calendars(&self) -> HashSet<String> {
        self.calendars()
            .into_iter()
            .filter(|c| !c.joined && !c.transparent)
            .map(|c| c.href)
            .collect()
    }
    /// `free_busy` for a zero-access account's calendars: its own time, and
    /// that of people whose calendars are shared with it.
    pub(super) fn pinal_free_busy(
        &self,
        a: &Account,
        organizer: &str,
        attendees: &[String],
        from: i64,
        to: i64,
    ) -> Result<Vec<ical::FreeBusy>> {
        let own = self.own_pinal_calendars();
        self.free_busy_here(a, organizer, attendees, (from, to), &own, || {
            self.calendars()
                .into_iter()
                .filter(|c| !c.shared_by.is_empty())
                .map(|c| (c.href, vec![c.shared_by]))
                .collect()
        })
    }
}
