//! Calendar reminders as they go off, and dismissed or snoozed from their
//! notification (RFC 9074).
//!
//! A reminder dismissed or snoozed is written back where the calendar's
//! format has room for it, so the account's other devices stop reminding
//! too: CalDAV's and a Pinal account's iCalendar (ACKNOWLEDGED, and a
//! snooze reminder beside the original, RFC 9074 §6–§7), JMAP's alerts
//! (`acknowledged` and a snoozed alert, RFC 8984 §4.5.2), and Microsoft
//! 365's and Exchange's reminders (`dismissReminder`, `snoozeReminder`,
//! PerformReminderAction). Where the format has no room for it (Google,
//! Proton, Tuta) or isn't read back (Microsoft 365, Exchange), it's shared
//! with Picacho on the account's other devices through the account
//! (`shared`). A feed's is kept on this device: a reminder is shown once
//! anyway (`REMINDED`), and a snooze waits here (`SNOOZES`) until it's
//! due.
use super::*;
use crate::sync::ical::alarms::Dismissal;
use std::collections::{BTreeSet, HashSet};

/// Reminders dismissed and snoozed, shared through the account where its
/// calendar can't keep that.
#[path = "calendar_reminders_shared.rs"]
mod shared;

/// Reminders snoozed on this device for calendars that can't keep a
/// snooze themselves: `[(reminder, until)]`.
const SNOOZES: &str = "calendar_reminder_snoozes";
/// The most snoozes kept on this device.
const MOST_SNOOZES: usize = 200;
/// A reminder this late (the computer was off) isn't shown.
const LATE: i64 = 86_400;
/// How far ahead occurrences are looked at: a reminder may be that long
/// before its event.
const AHEAD: i64 = 7 * 86_400;
/// The longest UID a reminder names: calendars' are far shorter.
const MOST_UID: usize = 1024;

/// One reminder that went off: what it's of and which, for dismissing or
/// snoozing it. Travels with its notification (`notify::Target`), so
/// it's checked (`valid`) before it's acted on.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReminderRef {
    /// The event's or task's UID.
    pub uid: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub task: bool,
    /// For one repeat of a repeating event: its original start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<i64>,
    /// The occurrence's start and end (a task's: when it's due, both).
    pub start: i64,
    pub end: i64,
    /// When it went off.
    pub fires: i64,
    /// The reminder's own UID (RFC 9074 §4; a JMAP alert's key), where it
    /// has one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alarm: String,
}

impl ReminderRef {
    /// Whether it names a reminder as Picacho makes them: anything else
    /// (a target written by someone else) names nothing.
    pub fn valid(&self) -> bool {
        let ok = |s: &str, most: usize| s.len() <= most && !s.chars().any(char::is_control);
        !self.uid.is_empty()
            && ok(&self.uid, MOST_UID)
            && ok(&self.alarm, ical::alarms::MOST_UID)
            && self.end >= self.start
    }
}

/// A reminder due now (`Backend::due_reminders`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DueReminder {
    /// The event's occurrence (or the task) it's of.
    pub event: Event,
    /// The calendar (href) it's in.
    pub calendar: String,
    pub reminder: ReminderRef,
    /// It's a snooze going off (kept here or shared), not one of the
    /// item's own reminders.
    pub snoozed: bool,
}

/// A reminder shown lately, to take back once it's dismissed elsewhere
/// (`Backend::withdrawn_reminders`).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Showing {
    reminder: ReminderRef,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    snoozed: bool,
}

/// The reminders shown lately: `[Showing]`.
const SHOWING: &str = "calendar_reminders_showing";
/// The most remembered.
const MOST_SHOWING: usize = 200;

impl Backend {
    /// The reminders due by `now` that haven't been shown. Each is shown
    /// once; those more than a day late (the computer was off) are
    /// skipped, as are those dismissed since they went off (on another
    /// device, RFC 9074 §6).
    pub fn due_reminders(&self, now: i64) -> Vec<DueReminder> {
        // Ordered: a HashSet listed its keys in a new order each time, so
        // the unchanged list was written again on every check.
        let mut shown: BTreeSet<String> = self
            .store
            .preference(REMINDED)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let mut due = Vec::new();
        // Source by source: each may share what was dismissed through its
        // own account.
        let sources = if within_one() {
            vec![None]
        } else {
            self.calendar_source_ids().into_iter().map(Some).collect()
        };
        for id in sources {
            match id {
                Some(id) => self
                    .in_calendar_source(&id, || self.due_reminders_here(now, &mut shown, &mut due)),
                None => self.due_reminders_here(now, &mut shown, &mut due),
            }
        }
        let late = |at: i64| at <= now && at > now - LATE;
        // Snoozes kept on this device.
        let snoozes = self.local_snoozes();
        for (r, until) in snoozes.iter().filter(|(_, until)| late(*until)) {
            let key = format!("{}|snooze@{}@{until}", r.uid, r.start);
            if shown.contains(&key) {
                continue;
            }
            let Some((event, calendar)) = self.reminded_item(r) else {
                continue;
            };
            shown.insert(key);
            due.push(DueReminder {
                event,
                calendar,
                reminder: ReminderRef {
                    fires: *until,
                    ..r.clone()
                },
                snoozed: true,
            });
        }
        if snoozes.iter().any(|(_, until)| *until <= now - LATE) {
            let kept: Vec<(ReminderRef, i64)> = snoozes
                .into_iter()
                .filter(|(_, until)| *until > now - LATE)
                .collect();
            let _ = self.set_local_snoozes(&kept);
        }
        // Keep only keys for the last week.
        let before = shown.len();
        shown.retain(|k| {
            k.rsplit('@')
                .nth(1)
                .and_then(|t| t.parse::<i64>().ok())
                .is_some_and(|start| start > now - 7 * 86_400)
        });
        if (!due.is_empty() || shown.len() != before)
            && let Ok(json) = serde_json::to_string(&shown)
        {
            let _ = self.store.set_preference(REMINDED, &json);
        }
        // Followed while shown, to be taken back once dismissed elsewhere.
        if !due.is_empty() {
            let mut showing = self.showing();
            showing.extend(due.iter().map(|d| Showing {
                reminder: d.reminder.clone(),
                snoozed: d.snoozed,
            }));
            self.set_showing(showing);
        }
        due
    }

    /// The events and tasks (UIDs) whose reminders shown lately are no
    /// longer to be shown: dismissed or snoozed on another device (RFC
    /// 9074 §6: "clients SHOULD dismiss or cancel any alert"), or gone.
    /// Each is said once; a UID with another reminder still due isn't.
    pub fn withdrawn_reminders(&self, now: i64) -> Vec<String> {
        let showing: Vec<Showing> = self
            .showing()
            .into_iter()
            .filter(|s| s.reminder.fires > now - LATE)
            .collect();
        if showing.is_empty() {
            self.set_showing(showing);
            return Vec::new();
        }
        let (kept, gone): (Vec<Showing>, Vec<Showing>) = showing
            .into_iter()
            .partition(|s| self.still_due(&s.reminder, s.snoozed));
        let mut out: Vec<String> = Vec::new();
        for g in gone {
            let uid = g.reminder.uid;
            if !kept.iter().any(|k| k.reminder.uid == uid) && !out.contains(&uid) {
                out.push(uid);
            }
        }
        self.set_showing(kept);
        out
    }

    /// Whether reminder `r`, shown, is still due: its item is there, and
    /// it wasn't dismissed since (on the server, or in the shared list).
    fn still_due(&self, r: &ReminderRef, snoozed: bool) -> bool {
        if let Some(id) = self.route_event(&r.uid) {
            return self.in_calendar_source(&id, || self.still_due(r, snoozed));
        }
        let shared = self
            .calendar_server()
            .and_then(|s| self.reminders_account(&s))
            .map(|a| shared::Shared::of(self, &a.id));
        if shared
            .as_ref()
            .is_some_and(|s| s.done(&r.uid, r.start, r.fires))
        {
            return false;
        }
        if r.task {
            return self
                .calendar_tasks()
                .iter()
                .find(|t| t.event.uid == r.uid)
                .is_some_and(|t| snoozed || t.event.firings("").iter().any(|f| f.at == r.fires));
        }
        let events = self.cached_events();
        let Some(s) = events.iter().find(|s| s.event.uid == r.uid) else {
            return false;
        };
        if snoozed {
            return true;
        }
        let Some(mut e) = ical::occurrences(&s.event, &s.overrides, r.start, r.start + 1)
            .into_iter()
            .find(|o| o.start == r.start)
        else {
            return false;
        };
        with_defaults(&self.calendars(), &s.calendar, &mut e);
        let kept = s
            .overrides
            .iter()
            .find(|o| o.recurrence_id.is_some() && o.recurrence_id == e.recurrence_id)
            .map_or(s.event.kept.as_str(), |o| o.kept.as_str());
        e.firings(kept).iter().any(|f| f.at == r.fires)
    }

    fn showing(&self) -> Vec<Showing> {
        self.store
            .preference(SHOWING)
            .and_then(|j| serde_json::from_str::<Vec<Showing>>(&j).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.reminder.valid())
            .collect()
    }

    fn set_showing(&self, mut showing: Vec<Showing>) {
        let excess = showing.len().saturating_sub(MOST_SHOWING);
        showing.drain(..excess);
        let now = self.store.preference(SHOWING);
        let result = if showing.is_empty() {
            if now.is_none() {
                return;
            }
            self.store.remove_preference(SHOWING)
        } else {
            match serde_json::to_string(&showing) {
                Ok(json) if now.as_deref() != Some(json.as_str()) => {
                    self.store.set_preference(SHOWING, &json)
                }
                _ => return,
            }
        };
        if let Err(e) = result {
            eprintln!("Picacho: the reminders shown couldn't be kept: {e:#}");
        }
    }

    /// `due_reminders` of the calendar source worked within, those already
    /// `shown` left out.
    fn due_reminders_here(
        &self,
        now: i64,
        shown: &mut BTreeSet<String>,
        due: &mut Vec<DueReminder>,
    ) {
        let calendars = self.calendars();
        let events = self.cached_events();
        // Dismissed and snoozed on the account's other devices, where the
        // calendar can't keep that itself.
        let shared = self
            .calendar_server()
            .and_then(|s| self.reminders_account(&s))
            .map(|a| shared::Shared::of(self, &a.id));
        let done = |uid: &str, start: i64, at: i64| {
            shared.as_ref().is_some_and(|s| s.done(uid, start, at))
        };
        // An event in several calendars (bound) reminds once.
        let mut seen = HashSet::new();
        // A reminder at a time of its own (a snooze) is the same for every
        // repeat: shown once, with the first repeat not over by then.
        let mut once: HashSet<(String, String, i64)> = HashSet::new();
        let late = |at: i64| at <= now && at > now - LATE;
        for s in events.iter() {
            if !s.event.uid.is_empty()
                && !seen.insert((
                    s.event.uid.as_str(),
                    s.event.start,
                    s.event.end,
                    s.event.recurrence.as_str(),
                ))
            {
                continue;
            }
            let repeats = !s.event.recurrence.is_empty() || !s.event.rdates.is_empty();
            // Occurrences are copied without what's kept: their series'
            // reminders, or their own where changed on their own, read
            // once for all of them.
            let series_alarms = ical::alarms::kept_valarms(&s.event.kept);
            for mut e in ical::occurrences(&s.event, &s.overrides, now - LATE, now + AHEAD) {
                with_defaults(&calendars, &s.calendar, &mut e);
                let own = s
                    .overrides
                    .iter()
                    .find(|o| o.recurrence_id.is_some() && o.recurrence_id == e.recurrence_id)
                    .map(|o| ical::alarms::kept_valarms(&o.kept));
                for f in e.firings_with(own.as_deref().unwrap_or(&series_alarms)) {
                    if !late(f.at) || done(&e.uid, e.start, f.at) {
                        continue;
                    }
                    if f.absolute
                        && ((repeats && e.end < f.at)
                            || !once.insert((e.uid.clone(), f.alarm.clone(), f.at)))
                    {
                        continue;
                    }
                    let key = match f.before {
                        Some(before) => format!("{}@{}@{before}", e.uid, e.start),
                        None => format!("{}|{}@{}@{}", e.uid, f.alarm, e.start, f.at),
                    };
                    if !shown.insert(key) {
                        continue;
                    }
                    due.push(DueReminder {
                        reminder: ReminderRef {
                            uid: e.uid.clone(),
                            task: false,
                            occurrence: e.recurrence_id,
                            start: e.start,
                            end: e.end,
                            fires: f.at,
                            alarm: f.alarm,
                        },
                        calendar: s.calendar.clone(),
                        event: e.clone(),
                        snoozed: false,
                    });
                }
            }
        }
        // Tasks, whose reminders are before they're due (CalDAV's VALARMs
        // by `ical::task_alarms`, JMAP's alerts by `jscal::task_alarms`).
        let tasks = self.calendar_tasks();
        for t in tasks.iter().filter(|t| t.event.start != 0) {
            for f in t.event.firings("") {
                let Some(before) = f.before.filter(|_| late(f.at)) else {
                    continue;
                };
                if done(&t.event.uid, t.event.start, f.at)
                    || !shown.insert(format!("{}@{}@{before}", t.event.uid, t.event.start))
                {
                    continue;
                }
                due.push(DueReminder {
                    reminder: ReminderRef {
                        uid: t.event.uid.clone(),
                        task: true,
                        occurrence: t.event.recurrence_id,
                        start: t.event.start,
                        end: t.event.start,
                        fires: f.at,
                        alarm: String::new(),
                    },
                    calendar: t.calendar.clone(),
                    event: t.event.clone(),
                    snoozed: false,
                });
            }
        }
        // Snoozes shared through the account.
        for (uid, start, until) in shared.iter().flat_map(|s| s.snoozes()) {
            if !late(until) || done(uid, start, until) {
                continue;
            }
            let key = format!("{uid}|snooze@{start}@{until}");
            if shown.contains(&key) {
                continue;
            }
            let task = tasks
                .iter()
                .find(|t| t.event.uid == uid && t.event.start == start);
            let found = match task {
                Some(t) => Some((t.event.clone(), t.calendar.clone(), true)),
                None => self
                    .reminded_item(&ReminderRef {
                        uid: uid.to_owned(),
                        start,
                        end: start,
                        ..Default::default()
                    })
                    .map(|(e, c)| (e, c, false)),
            };
            let Some((event, calendar, task)) = found else {
                continue;
            };
            shown.insert(key);
            due.push(DueReminder {
                reminder: ReminderRef {
                    uid: uid.to_owned(),
                    task,
                    occurrence: event.recurrence_id,
                    start,
                    end: if task { start } else { event.end },
                    fires: until,
                    alarm: String::new(),
                },
                calendar,
                event,
                snoozed: true,
            });
        }
    }

    /// Dismisses a reminder that went off: on the server where its
    /// calendar keeps that (see the module comment), so the account's
    /// other devices stop reminding of it too.
    pub fn dismiss_reminder(&self, r: &ReminderRef) -> Result<()> {
        self.acknowledge_reminder(r, None)
    }

    /// Snoozes a reminder that went off until `until`: it goes off again
    /// then, here and (where its calendar keeps snoozes) on the account's
    /// other devices.
    pub fn snooze_reminder(&self, r: &ReminderRef, until: i64) -> Result<()> {
        self.acknowledge_reminder(r, Some(until))
    }

    fn acknowledge_reminder(&self, r: &ReminderRef, snooze: Option<i64>) -> Result<()> {
        ensure!(r.valid(), t!("manage-calendar-this-event-is-no-longer-in"));
        if let Some(id) = self.route_event(&r.uid) {
            return self.in_calendar_source(&id, || self.acknowledge_reminder(r, snooze));
        }
        let now = chrono::Utc::now().timestamp();
        // Acted on here: its notification is done with.
        let mut showing = self.showing();
        showing.retain(|s| !(s.reminder.uid == r.uid && s.reminder.start == r.start));
        self.set_showing(showing);
        // Acted on: whatever was snoozed of it here is done with.
        let mut snoozes = self.local_snoozes();
        let before = snoozes.len();
        snoozes.retain(|(s, _)| !(s.uid == r.uid && s.start == r.start));
        if snoozes.len() != before {
            self.set_local_snoozes(&snoozes)?;
        }
        let carried = match self.calendar_server() {
            Some(server) if !server.feed => {
                let snooze = snooze.map(|until| (until, uuid::Uuid::new_v4().to_string()));
                if r.task {
                    self.acknowledge_task_reminder(&server, r, now, snooze)?
                } else {
                    self.acknowledge_event_reminder(&server, r, now, snooze)?
                }
            }
            _ => false,
        };
        if carried {
            return Ok(());
        }
        // Where the calendar can't keep it: shared through its account
        // with Picacho on the account's other devices.
        if let Some(a) = self
            .calendar_server()
            .and_then(|s| self.reminders_account(&s))
        {
            let _route = crate::sync::proxy::scope(&a.id);
            return self.share_acknowledged(&a, r, now, snooze);
        }
        if let Some(until) = snooze {
            snoozes.retain(|(s, _)| !(s.uid == r.uid && s.start == r.start));
            snoozes.push((r.clone(), until));
            // The oldest give way.
            let excess = snoozes.len().saturating_sub(MOST_SNOOZES);
            snoozes.drain(..excess);
            self.set_local_snoozes(&snoozes)?;
        }
        Ok(())
    }

    /// An event's reminder dismissed or snoozed on its server. Whether the
    /// server keeps the snooze (it then goes off from what's read).
    fn acknowledge_event_reminder(
        &self,
        server: &caldav::Server,
        r: &ReminderRef,
        now: i64,
        snooze: Option<(i64, String)>,
    ) -> Result<bool> {
        let mut events = self.calendar_events();
        let Some(i) = events.iter().position(|s| s.event.uid == r.uid) else {
            return Ok(false);
        };
        let d = Dismissal {
            fires: r.fires,
            alarm: r.alarm.clone(),
            now,
            snooze: snooze.clone(),
        };
        if let Some(a) = self.calendar_jmap(server)? {
            let id = events[i]
                .href
                .strip_prefix("jmap:")
                .unwrap_or_default()
                .to_owned();
            if id.is_empty() {
                return Ok(false);
            }
            let found = self.with_jmap_calendars(&a, |s| {
                crate::sync::jscal::acknowledge_alert(
                    s,
                    false,
                    &id,
                    &[],
                    r.start,
                    r.fires,
                    &r.alarm,
                    now,
                    snooze,
                )
            })?;
            // The copy here as the server now has it, until it's read again.
            if found {
                let calendars = self.calendars();
                let stored = &mut events[i];
                let calendar = stored.calendar.clone();
                let e = event_for(stored, r.occurrence);
                with_defaults(&calendars, &calendar, e);
                e.acknowledge_alarm(r.start, r.end, &d);
                self.save_events(events)?;
            }
            return Ok(found);
        }
        if let Some(a) = self.calendar_graph(server)? {
            let stored = &events[i];
            let Some(master) = stored.href.strip_prefix("graph:").filter(|i| !i.is_empty()) else {
                return Ok(false);
            };
            let known = r.occurrence.and_then(|o| {
                stored
                    .overrides
                    .iter()
                    .find(|x| x.recurrence_id == Some(o))
                    .and_then(|x| crate::sync::graph::dav::occurrence_id(x).map(str::to_owned))
            });
            self.with_graph_calendars(&a, |s| {
                let id = match (r.occurrence, known) {
                    (_, Some(k)) => k,
                    (Some(o), None) => s
                        .occurrence_at(master, o)?
                        .unwrap_or_else(|| master.to_owned()),
                    (None, None) => master.to_owned(),
                };
                match &snooze {
                    Some((until, _)) => s.snooze_reminder(&id, *until),
                    None => s.dismiss_reminder(&id),
                }
            })?;
            // Microsoft 365 reminds from its own reminder: Picacho's is
            // shared through the account (`shared`).
            return Ok(false);
        }
        if let Some(a) = self.calendar_ews(server)? {
            let Some(id) = events[i]
                .href
                .strip_prefix("ews:")
                .filter(|i| !i.is_empty())
            else {
                return Ok(false);
            };
            // A series' item: Exchange acts on the reminder it has now,
            // the one that went off. A server older than 2013 can't, and
            // the shared list stands in.
            let until = snooze.as_ref().map(|(until, _)| *until);
            if let Err(e) = self.with_ews_locked(&a, |s| s.reminder_action(id, until)) {
                eprintln!("Picacho: Exchange didn't take the reminder's dismissal: {e:#}");
            }
            return Ok(false);
        }
        // iCalendar kept whole: CalDAV's, and a Pinal account's sealed one.
        if !server.dav() && self.calendar_pinal(server)?.is_none() {
            return Ok(false);
        }
        let calendars = self.calendars();
        let stored = &mut events[i];
        let calendar = stored.calendar.clone();
        let e = event_for(stored, r.occurrence);
        // Written with the calendar's defaults as they are now (draft-
        // daboo-valarm-extensions §11.2).
        with_defaults(&calendars, &calendar, e);
        if !e.acknowledge_alarm(r.start, r.end, &d) {
            return Ok(false);
        }
        stored.event.source.clear();
        let saved = self.calendar_save(server, &calendar, stored)?;
        *stored = saved;
        self.save_events(events)?;
        Ok(true)
    }

    /// A task's reminder dismissed or snoozed on its server: in its VTODO
    /// (CalDAV, Pinal), or its JMAP alerts. Whether the server keeps the
    /// snooze.
    fn acknowledge_task_reminder(
        &self,
        server: &caldav::Server,
        r: &ReminderRef,
        now: i64,
        snooze: Option<(i64, String)>,
    ) -> Result<bool> {
        let mut tasks = self.calendar_tasks();
        let Some(task) = tasks.iter_mut().find(|t| t.event.uid == r.uid) else {
            return Ok(false);
        };
        let due = task.event.start;
        if let Some(a) = self.calendar_jmap(server)? {
            let id = task
                .href
                .strip_prefix("jmap:")
                .unwrap_or_default()
                .to_owned();
            if id.is_empty() {
                return Ok(false);
            }
            let found = self.with_jmap_calendars(&a, |s| {
                let lists = crate::sync::jscal::task_lists(s).unwrap_or_default();
                crate::sync::jscal::acknowledge_alert(
                    s,
                    true,
                    &id,
                    &lists,
                    due,
                    r.fires,
                    "",
                    now,
                    snooze.clone(),
                )
            })?;
            if found {
                // As the server has it now, until read again.
                task.event.alarms.retain(|b| due - b != r.fires);
                if let Some((until, _)) = &snooze {
                    task.event.alarms.push(due - until);
                }
                caldav::sort_tasks(&mut tasks);
                self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
            }
            return Ok(found);
        }
        if (!server.dav() && self.calendar_pinal(server)?.is_none()) || task.event.source.is_empty()
        {
            return Ok(false);
        }
        let d = Dismissal {
            fires: r.fires,
            alarm: r.alarm.clone(),
            now,
            snooze,
        };
        let Some(edited) = ical::alarms::acknowledge_task(&task.event.source, due, &d) else {
            return Ok(false);
        };
        task.event.source = edited;
        let calendar = task.calendar.clone();
        *task = self.calendar_save(server, &calendar, task)?;
        if !task.event.source.is_empty() {
            task.event.alarms = ical::task_alarms(&task.event.source, due);
        }
        caldav::sort_tasks(&mut tasks);
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        Ok(true)
    }

    /// The event's occurrence (or task) reminder `r` is of, and its
    /// calendar, where it's still there.
    fn reminded_item(&self, r: &ReminderRef) -> Option<(Event, String)> {
        if r.task {
            return self
                .calendar_tasks()
                .into_iter()
                .find(|t| t.event.uid == r.uid)
                .map(|t| (t.event, t.calendar));
        }
        let events = self.cached_events();
        let s = events.iter().find(|s| s.event.uid == r.uid)?;
        let e = ical::occurrences(&s.event, &s.overrides, r.start, r.start + 1)
            .into_iter()
            .find(|o| o.start == r.start)
            .unwrap_or_else(|| s.event.clone());
        Some((e, s.calendar.clone()))
    }

    fn local_snoozes(&self) -> Vec<(ReminderRef, i64)> {
        self.store
            .preference(SNOOZES)
            .and_then(|j| serde_json::from_str::<Vec<(ReminderRef, i64)>>(&j).ok())
            .unwrap_or_default()
            .into_iter()
            .filter(|(r, _)| r.valid())
            .take(MOST_SNOOZES)
            .collect()
    }

    fn set_local_snoozes(&self, snoozes: &[(ReminderRef, i64)]) -> Result<()> {
        if snoozes.is_empty() {
            self.store.remove_preference(SNOOZES)?;
            return Ok(());
        }
        self.store
            .set_preference(SNOOZES, &serde_json::to_string(snoozes)?)
    }

    /// Whether calendar `href`'s server keeps its events' iCalendar whole
    /// (CalDAV's, a Pinal account's): what Picacho doesn't model, RFC
    /// 9073's and RFC 9253's details among it, can be edited there.
    pub fn keeps_icalendar(&self, href: &str) -> bool {
        if let Some(id) = self.route_calendar(href) {
            return self.in_calendar_source(&id, || self.keeps_icalendar(href));
        }
        self.calendar_server()
            .is_some_and(|s| s.dav() || !s.pinal_account.is_empty())
    }

    /// The formatted description an event gives by address
    /// (STYLED-DESCRIPTION;VALUE=URI), as text: read only when asked (RFC
    /// 9073 §9.1, §10.1), from the internet alone.
    pub fn fetch_styled_description(&self, uri: &str) -> Result<String> {
        let url = ical::extended::fetchable_styled(uri)
            .with_context(|| t!("sync-ical-not-a-description"))?;
        ical::extended::fetch_styled(&url, self.tls_connector_pub()?)
    }

    /// A new task's reminders: its list's default reminders for tasks,
    /// where its CalDAV server keeps them (`default-alarm-vtodo-*`) and
    /// it's due at all, marked as the defaults (DEFAULT-ALARM). One given
    /// reminders of its own keeps them.
    pub(crate) fn with_task_defaults(&self, list: &str, task: &mut Event) {
        if task.start == 0 || !task.alarms.is_empty() {
            return;
        }
        let Some(c) = self
            .calendars()
            .into_iter()
            .find(|c| c.href == list && c.keeps_default_alarms)
        else {
            return;
        };
        let defaults = if task.all_day {
            c.default_task_all_day_alarms
        } else {
            c.default_task_alarms
        };
        if defaults.is_empty() {
            return;
        }
        task.alarms = defaults;
        task.mark_default_alarms();
    }

    /// `stored` with its default reminders as its calendar's are now
    /// (draft-daboo-valarm-extensions §11.2), the series' and each
    /// changed occurrence's: for editing it, so what's written is them.
    pub fn with_current_default_alarms(&self, stored: &mut Stored) {
        let calendars = self.calendars();
        with_defaults(&calendars, &stored.calendar, &mut stored.event);
        for o in stored.overrides.iter_mut() {
            with_defaults(&calendars, &stored.calendar, o);
        }
    }
}

/// `e` with its default reminders as calendar `href`'s are now, where its
/// server keeps them.
fn with_defaults(calendars: &[caldav::Calendar], href: &str, e: &mut Event) {
    if e.task || !e.alarm_states.iter().any(|s| s.default) {
        return;
    }
    if let Some(c) = calendars
        .iter()
        .find(|c| c.href == href && c.keeps_default_alarms)
    {
        let defaults = if e.all_day {
            &c.default_all_day_alarms
        } else {
            &c.default_alarms
        };
        e.apply_default_alarms(defaults);
    }
}

/// The event a repeat's reminder belongs to: the repeat's own where it was
/// changed on its own, else the series.
fn event_for(stored: &mut Stored, occurrence: Option<i64>) -> &mut Event {
    match occurrence.and_then(|o| {
        stored
            .overrides
            .iter()
            .position(|x| x.recurrence_id == Some(o))
    }) {
        Some(i) => &mut stored.overrides[i],
        None => &mut stored.event,
    }
}

#[cfg(test)]
#[path = "calendar_reminders_tests.rs"]
mod tests;
