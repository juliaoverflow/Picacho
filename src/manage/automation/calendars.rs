//! Calendars for other programs (`picacho calendar list`, `calendar
//! events`, `calendar freebusy`, `calendar event create`, `calendar event
//! update`): the calendars kept here, read from the store as the Calendar
//! view reads them (nothing is fetched to list them), and events written
//! through the answering process's `Backend`, which takes them to their
//! server as the event editor does.
//!
//! What programs reach keeps to the request's `Gate`: a calendar source
//! signed in as an account programs don't see is left out with its
//! calendars and events, and what a zero-access calendar's events say
//! (Proton, Pinal Mail) is never given (`BodyStatus::KeptInMemory`: their
//! times alone, which free and busy times are made of anyway). Listing
//! calendars needs `read_metadata`; free and busy times `read_metadata`
//! too, and aren't answered while Picacho is locked; events `read_body`,
//! not while locked, with sign-in codes and secrets hidden in their titles
//! and descriptions (`Guard`) and marked `untrusted_content` (invitations
//! are written by whoever sent them).
//!
//! Writing needs `pim_write` and isn't done while Picacho is locked. A
//! program writes only events of its own kind: never with guests, and it
//! changes only events without guests, so no invitation, update or
//! cancellation is ever sent (and each is saved quietly, `calendar::
//! quietly`, so a server that schedules sends nothing either); meetings
//! are changed in the window, where their guests are told. A read-only
//! calendar (a feed, one shared without write access, one for tasks
//! alone) is refused (`Failure::ReadOnly`). A dry run checks all of it and
//! gives the event as it would be saved (`Reply::DryRun::event`).
//!
//! An idempotency key keeps a new event from being made twice beyond what
//! `Replays` remembers (which is the process's, and the command line
//! answering itself is a process of its own each time): the event's UID is
//! made from the key (`keyed_uid`), and a fingerprint of the request is
//! kept in it (`REQUEST_PROPERTY`), so asking again finds the event made
//! the first time, and another request with the same key is refused
//! (`Failure::KeyReused`).
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::extracts::page_of;
use super::*;
use crate::manage::backend::Backend;
use crate::manage::backend::scheduling::{self, MOST_DAYS, MOST_LENGTH, STEP};
use crate::sync::caldav::{self, Stored};
use crate::sync::ical::{self, Event};
use chrono::{NaiveDate, TimeZone};
use std::collections::{HashMap, HashSet};

/// The property an event made with an idempotency key keeps the request's
/// fingerprint in (`request_fingerprint`).
const REQUEST_PROPERTY: &str = "X-PICACHO-REQUEST";

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// The backend `host` answers calendars with.
pub(super) fn backend_of(host: &dyn Host) -> Result<&Backend, Reply> {
    host.backend()
        .ok_or_else(|| Reply::failed(Failure::Unavailable, ""))
}

/// Whether calendars or contacts may be read now at `scope`: within
/// `gate`'s tier, and not while Picacho is locked.
pub(super) fn pim_read_allowed(store: &Store, gate: &Gate, scope: Scope) -> Result<(), Reply> {
    gate.admit(scope)?;
    if crate::manage::applock::locked_now(store) {
        return Err(Reply::failed(Failure::Locked, ""));
    }
    Ok(())
}

/// A time as a request writes it (`parse_when`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// A moment (Unix seconds).
    At(i64),
    /// A day, no time of it.
    Day(NaiveDate),
}

/// The time `text` writes: Unix seconds; a date (`2026-12-24`); RFC 3339
/// (`2026-12-24T09:00:00Z`, `+01:00`); or a date and time to the minute or
/// second (`2026-12-24T09:00`, a space for the `T` too) in `zone`, or this
/// computer's for `None` (the earlier of a time that comes twice; none for
/// one that never comes). At most `MAX_WHEN` bytes, and a moment chrono can
/// write.
pub fn parse_when(text: &str, zone: Option<chrono_tz::Tz>) -> Option<When> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_WHEN {
        return None;
    }
    let moment = |at: i64| chrono::DateTime::from_timestamp(at, 0).map(|_| When::At(at));
    if text.bytes().all(|b| b.is_ascii_digit()) {
        return moment(text.parse().ok()?);
    }
    if text.len() == 10
        && let Ok(day) = NaiveDate::parse_from_str(text, "%Y-%m-%d")
    {
        return Some(When::Day(day));
    }
    if let Ok(at) = chrono::DateTime::parse_from_rfc3339(text) {
        return moment(at.timestamp());
    }
    let local = [
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
    ]
    .iter()
    .find_map(|f| chrono::NaiveDateTime::parse_from_str(text, f).ok())?;
    let at = match zone {
        Some(z) => z.from_local_datetime(&local).earliest()?.timestamp(),
        None => chrono::Local
            .from_local_datetime(&local)
            .earliest()?
            .timestamp(),
    };
    moment(at)
}

/// The start of `day` here.
fn day_start(day: NaiveDate) -> i64 {
    scheduling::at_minutes(day, 0, None)
}

/// The times between which `from` and `to` (as requests write them) look:
/// `from` (a day's start for a date), else `default_from`; `to` (the end
/// of the day for a date), else `default_days` after `from`. Refused
/// (`bad_request` `to`) unless `to` is after `from` and within
/// `most_days` of it.
fn range(
    from: Option<&str>,
    to: Option<&str>,
    default_from: i64,
    default_days: i64,
    most_days: i64,
) -> Result<(i64, i64), Reply> {
    let bad = |what: &str| Reply::failed(Failure::BadRequest, what.to_owned());
    let from = match from {
        None => default_from,
        Some(text) => match parse_when(text, None).ok_or_else(|| bad("from"))? {
            When::At(at) => at,
            When::Day(day) => day_start(day),
        },
    };
    let to = match to {
        None => from.saturating_add(default_days * 86_400),
        Some(text) => match parse_when(text, None).ok_or_else(|| bad("to"))? {
            When::At(at) => at,
            When::Day(day) => day_start(day.succ_opt().ok_or_else(|| bad("to"))?),
        },
    };
    if to <= from || to - from > most_days * 86_400 {
        return Err(bad("to"));
    }
    Ok((from, to))
}

/// A calendar programs see, with where it is.
pub(super) struct Listed {
    /// The account or server it's on (`calendar_source_label`).
    pub label: String,
    pub server: caldav::Server,
    pub calendar: caldav::Calendar,
    /// Kept end-to-end encrypted: what its events say isn't given.
    pub zero_access: bool,
}

impl Listed {
    fn takes(&self, kind: &str) -> bool {
        self.calendar.components.is_empty() || self.calendar.components.iter().any(|k| k == kind)
    }

    /// Programs may write events in it: the server says it may be
    /// written, it takes events, and it isn't a feed or a list of tasks.
    fn writable(&self) -> bool {
        self.calendar.writable
            && self.takes("VEVENT")
            && !self.server.feed
            && !self.server.tasks_only
    }

    fn info(&self, default: Option<&str>) -> CalendarInfo {
        CalendarInfo {
            id: clean(&self.calendar.href),
            name: shown_line(&self.calendar.name, MAX_EVENT_FIELD_CHARS),
            color: clean(&self.calendar.color),
            account: shown_line(&self.label, MAX_EVENT_FIELD_CHARS),
            writable: self.writable(),
            events: self.takes("VEVENT"),
            tasks: self.takes("VTODO"),
            default: default == Some(self.calendar.href.as_str()),
            subscribed: self.server.feed,
            zero_access: self.zero_access,
        }
    }
}

/// Whether programs see a source whose server is `server`: one signed in
/// as an account is seen when the account is.
pub(super) fn source_seen(gate: &Gate, server: &caldav::Server) -> bool {
    server.account().is_none_or(|a| gate.sees_account(a))
}

/// The calendars programs see, each source's in turn.
pub(super) fn listed(backend: &Backend, gate: &Gate) -> Vec<Listed> {
    let mut out = Vec::new();
    for id in backend.calendar_source_ids() {
        let Some((server, calendars)) = backend.in_calendar_source(&id, || {
            backend
                .calendar_server()
                .map(|server| (server, backend.calendars()))
        }) else {
            continue;
        };
        if !source_seen(gate, &server) {
            continue;
        }
        let label = backend.calendar_source_label(&id);
        let zero_access = !server.proton_account.is_empty() || !server.pinal_account.is_empty();
        out.extend(calendars.into_iter().map(|calendar| Listed {
            label: label.clone(),
            server: server.clone(),
            calendar,
            zero_access,
        }));
    }
    out
}

/// The calendar `key` names among `listed`: by id, else by name (case
/// aside) where one calendar has it.
fn named<'a>(listed: &'a [Listed], key: &str) -> Result<&'a Listed, Reply> {
    let key = key.trim();
    if let Some(l) = listed.iter().find(|l| l.calendar.href == key) {
        return Ok(l);
    }
    let lower = key.to_lowercase();
    let mut by_name = listed
        .iter()
        .filter(|l| l.calendar.name.trim().to_lowercase() == lower);
    match (by_name.next(), by_name.next()) {
        (Some(l), None) => Ok(l),
        (Some(_), Some(_)) => Err(Reply::failed(Failure::BadRequest, "calendar")),
        (None, _) => Err(Reply::failed(Failure::NoSuchCalendar, clean(key))),
    }
}

/// `text` as one line for programs: control and invisible characters
/// out, spaces put together, cut to `most` characters.
pub(super) fn shown_line(text: &str, most: usize) -> String {
    reading::header(text).0.chars().take(most).collect()
}

/// `text` as programs read a description: line breaks kept, control and
/// invisible characters out, cut to `most` characters.
pub(super) fn shown_text(text: &str, most: usize) -> String {
    crate::manage::summarize::text::clean(&clean_text(text))
        .chars()
        .take(most)
        .collect()
}

/// `at` as programs read it here: `YYYY-MM-DDTHH:MM`, or (`day`) the date
/// at UTC, as an all-day event's days are kept.
pub(super) fn local_text(at: i64, day: bool) -> String {
    let Some(utc) = chrono::DateTime::from_timestamp(at, 0) else {
        return String::new();
    };
    if day {
        utc.format("%Y-%m-%d").to_string()
    } else {
        utc.with_timezone(&chrono::Local)
            .format("%Y-%m-%dT%H:%M")
            .to_string()
    }
}

/// An attendee's answer as programs read it (`needs_action`).
fn status_name(status: Option<ical::PartStat>) -> String {
    status
        .map(|s| s.as_str().to_ascii_lowercase().replace('-', "_"))
        .unwrap_or_default()
}

/// An address without `mailto:`.
fn without_mailto(address: &str) -> &str {
    let a = address.trim();
    a.get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(a, |_| &a[7..])
}

/// Whether event `e` (with its series' `kept` properties) shows as busy:
/// `TRANSP` says, else a timed event is busy and an all-day one free.
fn shows_busy(e: &Event, kept: &str, mine: &[String]) -> bool {
    let probe = Event {
        kept: kept.to_owned(),
        attendees: e.attendees.clone(),
        cancelled: e.cancelled,
        all_day: e.all_day,
        task: e.task,
        start: e.start,
        end: e.end.max(e.start + 1),
        ..Default::default()
    };
    scheduling::makes_busy(&probe, mine)
}

/// What turns events into what programs read: the `Guard` and your
/// addresses (for whether you declined).
pub(super) struct Shower {
    guard: Guard,
    mine: Vec<String>,
}

impl Shower {
    pub(super) fn new(store: &Store, gate: &Gate, backend: &Backend) -> Self {
        Self {
            guard: Guard::new(store, gate),
            mine: backend.my_addresses(),
        }
    }

    /// `e` (one time `series` happens, or the series itself) in calendar
    /// `l`, as programs read it.
    fn show(&self, e: &Event, series: &Event, l: &Listed) -> EventInfo {
        let recurring = !series.recurrence.trim().is_empty() || !series.rdates.is_empty();
        let mut info = EventInfo {
            uid: clean(&series.uid),
            calendar: clean(&l.calendar.href),
            calendar_name: shown_line(&l.calendar.name, MAX_EVENT_FIELD_CHARS),
            account: shown_line(&l.label, MAX_EVENT_FIELD_CHARS),
            start: e.start,
            end: e.end,
            all_day: e.all_day,
            start_local: local_text(e.start, e.all_day),
            end_local: if e.all_day {
                local_text((e.end - 86_400).max(e.start), true)
            } else {
                local_text(e.end, false)
            },
            time_zone: if e.all_day {
                String::new()
            } else {
                clean(&series.tzid)
            },
            status: if e.cancelled {
                "cancelled".to_owned()
            } else {
                match e.status.to_ascii_uppercase().as_str() {
                    "CONFIRMED" => "confirmed",
                    "TENTATIVE" => "tentative",
                    "CANCELLED" => "cancelled",
                    _ => "",
                }
                .to_owned()
            },
            busy: shows_busy(e, &series.kept, &self.mine),
            recurring,
            occurrence: recurring.then(|| e.recurrence_id.unwrap_or(e.start)),
            writable: l.writable() && !l.zero_access && series.attendees.is_empty(),
            ..EventInfo::default()
        };
        if l.zero_access {
            info.content_status = BodyStatus::KeptInMemory;
            return info;
        }
        let (title, description) = self.guard.hide(&e.summary, &e.description);
        let (_, location) = self.guard.hide("", &e.location);
        info.title = shown_line(&title, MAX_EVENT_FIELD_CHARS);
        info.description = shown_text(&description, MAX_EVENT_TEXT_CHARS);
        info.location = shown_line(&location, MAX_EVENT_FIELD_CHARS);
        info.organizer = e
            .organizer
            .as_ref()
            .map(|o| shown_line(without_mailto(&o.email), MAX_ACCOUNT))
            .filter(|o| !o.is_empty());
        info.attendees = e
            .attendees
            .iter()
            .take(MAX_EVENT_ATTENDEES)
            .map(|a| AttendeeInfo {
                email: shown_line(without_mailto(&a.email), MAX_ACCOUNT),
                name: shown_line(&a.name, MAX_EVENT_FIELD_CHARS),
                status: status_name(a.status),
            })
            .collect();
        info.url = shown_line(&e.url, MAX_EVENT_FIELD_CHARS);
        info.meeting = e
            .meeting()
            .map(|m| shown_line(&m.url, MAX_EVENT_FIELD_CHARS))
            .filter(|m| !m.is_empty());
        info.categories = e
            .categories
            .iter()
            .take(MAX_EXTRACT_LIST)
            .map(|c| shown_line(c, MAX_EVENT_FIELD_CHARS))
            .filter(|c| !c.is_empty())
            .collect();
        info
    }
}

/// The calendars programs see, a page at a time.
pub fn calendar_list(host: &dyn Host, gate: &Gate, asked: &ListRequest) -> Result<Reply, Reply> {
    gate.admit(CALENDAR_LIST.scope)?;
    let backend = backend_of(host)?;
    let command = CALENDAR_LIST.command;
    let start = asked.start(command)?;
    let listed = listed(backend, gate);
    let default = backend.default_calendar().map(|c| c.href);
    let (calendars, next_cursor, has_more) = page_of(
        &listed,
        &start,
        asked.limit,
        command,
        &paging::fingerprint(&[command]),
        |l| l.info(default.as_deref()),
    );
    Ok(Reply::Calendars {
        calendars,
        total: listed.len(),
        next_cursor,
        has_more,
    })
}

/// One time an event happens, found between two times.
struct Occurrence {
    start: i64,
    end: i64,
    /// Its series, among the events kept.
    series: usize,
}

/// The times the events `asked` names happen between `from` and `to`, of
/// the calendars programs see (one where it names one): each repeat once,
/// an event bound in several calendars once, soonest first. Refused
/// (`too_large`) past `MAX_EVENT_OCCURRENCES`.
fn occurrences(
    events: &[Stored],
    visible: &HashMap<&str, &Listed>,
    only: Option<&str>,
    from: i64,
    to: i64,
) -> Result<Vec<Occurrence>, Reply> {
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for (i, s) in events.iter().enumerate() {
        if s.event.task
            || !visible.contains_key(s.calendar.as_str())
            || only.is_some_and(|c| c != s.calendar)
        {
            continue;
        }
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
        for o in ical::occurrences(&s.event, &s.overrides, from, to) {
            if found.len() >= MAX_EVENT_OCCURRENCES {
                return Err(Reply::failed(Failure::TooLarge, "to"));
            }
            found.push(Occurrence {
                start: o.start,
                end: o.end,
                series: i,
            });
        }
    }
    found.sort_by(|a, b| {
        (a.start, a.end)
            .cmp(&(b.start, b.end))
            .then_with(|| events[a.series].event.uid.cmp(&events[b.series].event.uid))
    });
    Ok(found)
}

/// The time series `s` happens from `start` to `end`, as it is then (a
/// repeat changed on its own as changed); the series where none is.
fn occurrence_of(s: &Stored, start: i64, end: i64) -> Event {
    ical::occurrences(&s.event, &s.overrides, start, end.max(start + 1))
        .into_iter()
        .find(|o| o.start == start && o.end == end)
        .unwrap_or_else(|| s.event.clone())
}

/// The events between the times `asked` names, of the calendars programs
/// see, a page at a time.
pub fn calendar_events(
    host: &dyn Host,
    gate: &Gate,
    asked: &EventsRequest,
) -> Result<Reply, Reply> {
    let store = host.store();
    pim_read_allowed(store, gate, CALENDAR_EVENTS.scope)?;
    let backend = backend_of(host)?;
    let start = asked.start()?;
    let now = chrono::Utc::now().timestamp();
    let today = day_start(scheduling::date_of(now, None));
    let (from, to) = range(
        asked.from.as_deref(),
        asked.to.as_deref(),
        today,
        DEFAULT_EVENT_DAYS,
        MAX_EVENT_DAYS,
    )?;
    let listed = listed(backend, gate);
    let only = match asked.calendar.as_deref() {
        Some(key) => Some(named(&listed, key)?.calendar.href.clone()),
        None => None,
    };
    let visible: HashMap<&str, &Listed> = listed
        .iter()
        .map(|l| (l.calendar.href.as_str(), l))
        .collect();
    let events = backend.cached_events();
    let found = occurrences(&events, &visible, only.as_deref(), from, to)?;
    let shower = Shower::new(store, gate, backend);
    let (page, next_cursor, has_more) = page_of(
        &found,
        &start,
        asked.limit,
        CALENDAR_EVENTS.command,
        &asked.fingerprint(),
        |o| {
            let s = &events[o.series];
            let e = occurrence_of(s, o.start, o.end);
            shower.show(&e, &s.event, visible[s.calendar.as_str()])
        },
    );
    Ok(Reply::Events {
        events: page,
        from,
        to,
        total: found.len(),
        next_cursor,
        has_more,
        untrusted_content: true,
    })
}

/// `periods` as programs read them.
fn periods(periods: &[(i64, i64)]) -> Vec<PeriodInfo> {
    periods
        .iter()
        .map(|&(start, end)| PeriodInfo { start, end })
        .collect()
}

/// Minutes after midnight as `HH:MM`.
fn clock_text(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// The account that asks the calendar server about other people: the one
/// `key` names among those programs see, else the account the calendar
/// new events go to is signed in as (where programs see it), else the
/// first they see, else the calendar server's user where it's an address.
/// Its address.
fn asking_account(
    store: &Store,
    gate: &Gate,
    backend: &Backend,
    key: Option<&str>,
) -> Result<String, Reply> {
    let accounts = store.accounts().map_err(internal)?;
    if let Some(key) = key {
        return gate
            .find(&accounts, key)
            .map(|a| a.email.clone())
            .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, clean(key)));
    }
    let source = backend.default_calendar_source();
    let server = backend.in_calendar_source(&source, || backend.calendar_server());
    let own = server
        .as_ref()
        .and_then(|s| s.account().map(str::to_owned))
        .and_then(|id| gate.accounts(&accounts).into_iter().find(|a| a.id == id));
    own.or_else(|| gate.accounts(&accounts).into_iter().next())
        .map(|a| a.email.clone())
        .or_else(|| {
            server
                .map(|s| s.user.trim().to_owned())
                .filter(|u| u.contains('@') && checks::one_line(u, MAX_ACCOUNT))
        })
        .ok_or_else(|| Reply::failed(Failure::NoSuchAccount, ""))
}

/// Whether the source the calendar server is asked through (where new
/// events go) is one programs see.
fn asking_source_seen(backend: &Backend, gate: &Gate) -> bool {
    let source = backend.default_calendar_source();
    backend
        .in_calendar_source(&source, || backend.calendar_server())
        .is_some_and(|s| source_seen(gate, &s))
}

/// What a dry run of `calendar freebusy` checks, and doing it needs: the
/// range, and the account asking about other people.
fn plan_freebusy(
    host: &dyn Host,
    gate: &Gate,
    asked: &FreeBusyRequest,
) -> Result<(i64, i64, Option<String>), Reply> {
    let store = host.store();
    pim_read_allowed(store, gate, CALENDAR_FREEBUSY.scope)?;
    let backend = backend_of(host)?;
    let now = chrono::Utc::now().timestamp();
    let (from, to) = range(
        asked.from.as_deref(),
        asked.to.as_deref(),
        now,
        DEFAULT_EVENT_DAYS,
        MOST_DAYS,
    )?;
    let asking = if asked.attendees.is_empty() {
        None
    } else {
        if !asking_source_seen(backend, gate) {
            return Err(Reply::failed(Failure::NoSuchCalendar, ""));
        }
        Some(asking_account(
            store,
            gate,
            backend,
            asked.account.as_deref(),
        )?)
    };
    Ok((from, to, asking))
}

/// When you're busy and free between the times `asked` names, as the
/// calendars programs see make you, in your working hours; and when the
/// people it names are busy, as the calendar server says.
pub fn calendar_freebusy(
    host: &dyn Host,
    gate: &Gate,
    asked: &FreeBusyRequest,
) -> Result<Reply, Reply> {
    let (from, to, asking) = plan_freebusy(host, gate, asked)?;
    let backend = backend_of(host)?;
    let minutes = asked.length_minutes.unwrap_or(DEFAULT_FREE_MINUTES);
    let length = (i64::from(minutes) * 60).clamp(STEP, MOST_LENGTH);
    let shown: HashSet<String> = listed(backend, gate)
        .into_iter()
        .map(|l| l.calendar.href)
        .collect();
    let (busy, free) = backend.availability_in(from, to, length, |href| shown.contains(href));
    let hours = backend.work_hours();
    let working_hours = WorkingHoursInfo {
        days: crate::manage::backend::calendar::WEEKDAYS
            .iter()
            .zip(hours.days)
            .filter(|(_, on)| *on)
            .map(|(d, _)| (*d).to_owned())
            .collect(),
        from: clock_text(hours.from),
        until: clock_text(hours.until),
        time_zone: crate::manage::backend::calendar::local_zone().unwrap_or_default(),
    };
    let (mut attendees, mut attendees_error) = (Vec::new(), None);
    if let Some(organizer) = asking {
        match backend.free_busy(&organizer, &asked.attendees, from, to) {
            Ok(answers) => {
                attendees = answers
                    .into_iter()
                    .take(MAX_FREEBUSY_ATTENDEES)
                    .map(|f| AttendeeBusy {
                        attendee: shown_line(without_mailto(&f.attendee), MAX_ACCOUNT),
                        busy: periods(&scheduling::merged(f.busy)),
                        away: periods(&scheduling::merged(f.away)),
                    })
                    .collect();
            }
            Err(e) => attendees_error = Some(shown_line(&format!("{e:#}"), MAX_EXTRACT_FIELD)),
        }
    }
    Ok(Reply::FreeBusy(Box::new(FreeBusyInfo {
        from,
        to,
        length_minutes: (length / 60) as u32,
        busy: periods(&busy),
        free: periods(&free),
        working_hours,
        attendees,
        attendees_error,
    })))
}

/// Whether events may be written now: within `gate`'s tier (`pim_write`),
/// and not while Picacho is locked.
fn writing_allowed(store: &Store, gate: &Gate) -> Result<(), Reply> {
    pim_read_allowed(store, gate, CALENDAR_EVENT_CREATE.scope)
}

/// `l`, if programs may write events in it; otherwise the refusal naming
/// it.
fn writable(l: &Listed) -> Result<&Listed, Reply> {
    if l.writable() {
        Ok(l)
    } else {
        Err(Reply::failed(
            Failure::ReadOnly,
            shown_line(&l.calendar.name, MAX_EVENT_FIELD_CHARS),
        ))
    }
}

/// The event's times as written: its start (`start`, in `zone`), and its
/// end (`end`, else `duration` minutes after, else `keep` seconds after,
/// else the usual length), all day where the start is a date. Refused
/// unless the end isn't before the start, both are of a kind, it lasts at
/// most `MAX_EVENT_MINUTES` and starts within `MAX_EVENT_AHEAD` of `now`.
fn times(
    start: &str,
    end: Option<&str>,
    duration: Option<u32>,
    keep: Option<i64>,
    zone: Option<chrono_tz::Tz>,
    now: i64,
) -> Result<(i64, i64, bool), Reply> {
    let bad = |what: &str| Reply::failed(Failure::BadRequest, what.to_owned());
    let midnight = |day: NaiveDate| day.and_hms_opt(0, 0, 0).map(|t| t.and_utc().timestamp());
    let (start, end, all_day) = match parse_when(start, zone).ok_or_else(|| bad("start"))? {
        When::Day(day) => {
            let start = midnight(day).ok_or_else(|| bad("start"))?;
            let end = match (end.map(|e| parse_when(e, zone)), duration) {
                (Some(Some(When::Day(last))), _) if last >= day => last
                    .succ_opt()
                    .and_then(midnight)
                    .ok_or_else(|| bad("end"))?,
                (Some(_), _) => return Err(bad("end")),
                (None, Some(minutes)) if minutes % (24 * 60) == 0 => {
                    start + i64::from(minutes) * 60
                }
                (None, Some(_)) => return Err(bad("duration_minutes")),
                // A whole number of days, at least one.
                (None, None) => start + keep.map_or(86_400, |k| (k / 86_400).max(1) * 86_400),
            };
            (start, end, true)
        }
        When::At(start) => {
            let end = match (end.map(|e| parse_when(e, zone)), duration) {
                (Some(Some(When::At(end))), _) if end >= start => end,
                (Some(_), _) => return Err(bad("end")),
                (None, Some(minutes)) => start + i64::from(minutes) * 60,
                (None, None) => start + keep.unwrap_or(i64::from(DEFAULT_EVENT_MINUTES) * 60),
            };
            (start, end, false)
        }
    };
    if end - start > i64::from(MAX_EVENT_MINUTES) * 60 {
        return Err(bad("end"));
    }
    if (start - now).abs() > MAX_EVENT_AHEAD {
        return Err(bad("start"));
    }
    Ok((start, end, all_day))
}

/// `kept` (an event's properties Picacho doesn't edit) without its
/// `TRANSP`, and with `busy`'s (`OPAQUE` or `TRANSPARENT`) where given.
fn with_transparency(kept: &str, busy: Option<bool>) -> String {
    let Some(busy) = busy else {
        return kept.to_owned();
    };
    let mut depth = 0;
    let mut lines: Vec<&str> = Vec::new();
    for line in kept.split("\r\n").filter(|l| !l.is_empty()) {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth -= 1;
        } else if depth == 0 && (upper.starts_with("TRANSP:") || upper.starts_with("TRANSP;")) {
            continue;
        }
        lines.push(line);
    }
    let transp = if busy {
        "TRANSP:OPAQUE"
    } else {
        "TRANSP:TRANSPARENT"
    };
    let mut out = String::with_capacity(kept.len() + 24);
    out.push_str(transp);
    out.push_str("\r\n");
    for line in lines {
        out.push_str(line);
        out.push_str("\r\n");
    }
    out
}

/// The fingerprint of a new event's request kept in it with an idempotency
/// key (`REQUEST_PROPERTY`): the first 8 bytes of its SHA-256, in hex.
fn request_fingerprint(asked: &EventCreate) -> String {
    use sha2::Digest as _;
    let json = serde_json::to_vec(asked).unwrap_or_default();
    let digest = sha2::Sha256::digest(&json);
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// The UID of the event a new event's idempotency key `key` makes: the
/// same for the same key, in any process.
pub fn keyed_uid(key: &str) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    hasher.update(b"picacho calendar_event_create\n");
    hasher.update(key.as_bytes());
    let hex: String = hasher.finalize()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("picacho-{hex}@picacho")
}

/// The request fingerprint event `e` keeps (`REQUEST_PROPERTY`), if it
/// kept one.
fn kept_fingerprint(e: &Event) -> Option<String> {
    let prefix = format!("{REQUEST_PROPERTY}:");
    e.kept
        .split("\r\n")
        .find_map(|l| {
            l.get(..prefix.len())
                .filter(|p| p.eq_ignore_ascii_case(&prefix))
                .map(|_| l[prefix.len()..].trim().to_owned())
        })
        .filter(|f| !f.is_empty())
}

/// What `calendar_event_create` would write: where, and the event.
struct PlannedCreate {
    target: usize,
    listed: Vec<Listed>,
    event: Event,
}

/// Where `asked` goes and the event it makes, checked as saving it
/// checks: a calendar programs see and may write (the one named, else the
/// one new events go to, else the first they may write), and times that
/// make an event.
fn plan_create(host: &dyn Host, gate: &Gate, asked: &EventCreate) -> Result<PlannedCreate, Reply> {
    writing_allowed(host.store(), gate)?;
    let backend = backend_of(host)?;
    let listed = listed(backend, gate);
    let target = match asked.calendar.as_deref() {
        Some(key) => writable(named(&listed, key)?)?,
        None => {
            let default = backend.default_calendar().map(|c| c.href);
            listed
                .iter()
                .find(|l| Some(&l.calendar.href) == default.as_ref() && l.writable())
                .or_else(|| listed.iter().find(|l| l.writable()))
                .ok_or_else(|| Reply::failed(Failure::NoSuchCalendar, ""))?
        }
    };
    let target = listed
        .iter()
        .position(|l| std::ptr::eq(l, target))
        .unwrap_or_default();
    let zone = asked.time_zone.as_deref().and_then(scheduling::find_zone);
    let now = chrono::Utc::now().timestamp();
    let (start, end, all_day) = times(
        &asked.start,
        asked.end.as_deref(),
        asked.duration_minutes,
        None,
        zone,
        now,
    )?;
    let event = Event {
        summary: asked.title.trim().to_owned(),
        location: asked.location.clone().unwrap_or_default(),
        description: asked
            .description
            .as_deref()
            .map(clean_text)
            .unwrap_or_default(),
        start,
        end,
        all_day,
        tzid: zone
            .filter(|_| !all_day)
            .map(|z| z.name().to_owned())
            .unwrap_or_default(),
        kept: with_transparency("", asked.busy),
        ..Default::default()
    };
    Ok(PlannedCreate {
        target,
        listed,
        event,
    })
}

/// A new event, as `asked` says, in a calendar programs may write; with
/// an idempotency key (`key`), named after it, or the one made with it
/// already given again.
pub fn calendar_event_create(
    host: &dyn Host,
    gate: &Gate,
    asked: &EventCreate,
    key: Option<&str>,
) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let PlannedCreate {
        target,
        listed,
        mut event,
    } = plan_create(host, gate, asked)?;
    let shower = Shower::new(store, gate, backend);
    let target = &listed[target];
    // Proton names its events itself.
    if let Some(key) = key.filter(|_| target.server.proton_account.is_empty()) {
        let uid = keyed_uid(key);
        let fingerprint = request_fingerprint(asked);
        let events = backend.cached_events();
        if let Some(made) = events.iter().find(|s| s.event.uid == uid) {
            let calendar = listed.iter().find(|l| l.calendar.href == made.calendar);
            return match (calendar, kept_fingerprint(&made.event)) {
                (Some(_), Some(kept)) if kept != fingerprint => {
                    Err(Reply::failed(Failure::KeyReused, ""))
                }
                (Some(l), _) => Ok(Reply::CalendarEventCreated {
                    event: Box::new(shower.show(&made.event, &made.event, l)),
                }),
                // Moved where programs can't see it since.
                (None, _) => Err(Reply::failed(Failure::KeyReused, "")),
            };
        }
        event.uid = uid;
        event
            .kept
            .push_str(&format!("{REQUEST_PROPERTY}:{fingerprint}\r\n"));
    }
    let href = target.calendar.href.clone();
    let saved =
        crate::manage::backend::calendar::quietly(|| backend.save_event(event, Some(&href)))
            .map_err(internal)?;
    host.calendar_changed();
    let l = listed
        .iter()
        .find(|l| l.calendar.href == saved.calendar)
        .unwrap_or(target);
    Ok(Reply::CalendarEventCreated {
        event: Box::new(shower.show(&saved.event, &saved.event, l)),
    })
}

/// What `calendar_event_update` would write: the event as changed, where
/// it is, and where it goes.
struct PlannedUpdate {
    listed: Vec<Listed>,
    /// Where it goes (`listed`'s).
    target: usize,
    /// Another calendar's id, when it moves.
    moving: Option<String>,
    event: Event,
}

/// The event `asked.uid` names as `asked` changes it, checked as saving it
/// checks: one programs may read, in a calendar they may write, with no
/// guests and not in a zero-access calendar (its text would be given back),
/// moving to a calendar they may write.
fn plan_update(host: &dyn Host, gate: &Gate, asked: &EventUpdate) -> Result<PlannedUpdate, Reply> {
    writing_allowed(host.store(), gate)?;
    let backend = backend_of(host)?;
    let listed = listed(backend, gate);
    let events = backend.cached_events();
    let missing = || Reply::failed(Failure::NoSuchEvent, clean(&asked.uid));
    let stored = events
        .iter()
        .find(|s| {
            s.event.uid == asked.uid
                && !s.event.task
                && listed.iter().any(|l| l.calendar.href == s.calendar)
        })
        .ok_or_else(missing)?;
    let here = listed
        .iter()
        .position(|l| l.calendar.href == stored.calendar)
        .ok_or_else(missing)?;
    if listed[here].zero_access {
        return Err(Reply::failed(Failure::KeptInMemory, ""));
    }
    writable(&listed[here])?;
    if !stored.event.attendees.is_empty() {
        return Err(Reply::failed(
            Failure::ReadOnly,
            shown_line(&stored.event.summary, MAX_EVENT_FIELD_CHARS),
        ));
    }
    let target = match asked.calendar.as_deref() {
        Some(key) => {
            let to = writable(named(&listed, key)?)?;
            if to.zero_access != listed[here].zero_access {
                // Proton's and Pinal's calendars take events of their own.
                return Err(Reply::failed(
                    Failure::ReadOnly,
                    shown_line(&to.calendar.name, MAX_EVENT_FIELD_CHARS),
                ));
            }
            listed
                .iter()
                .position(|l| std::ptr::eq(l, to))
                .unwrap_or(here)
        }
        None => here,
    };
    let mut event = stored.event.clone();
    if let Some(title) = &asked.title {
        event.summary = title.trim().to_owned();
    }
    if let Some(location) = &asked.location {
        event.location = location.clone();
    }
    if let Some(description) = &asked.description {
        // Line breaks and tabs alone of the control characters: an
        // iCalendar line takes no others.
        event.description = clean_text(description);
    }
    let zone = asked
        .time_zone
        .as_deref()
        .and_then(scheduling::find_zone)
        .or_else(|| event.tzid.parse::<chrono_tz::Tz>().ok());
    if asked.start.is_some() || asked.end.is_some() || asked.duration_minutes.is_some() {
        let now = chrono::Utc::now().timestamp();
        let length = event.end - event.start;
        let start_text = match &asked.start {
            Some(text) => text.clone(),
            // Its start as it is: a day, or a moment.
            None if event.all_day => local_text(event.start, true),
            None => event.start.to_string(),
        };
        // A start of the other kind takes the usual length; of the same,
        // the length it had.
        let same_kind = asked
            .start
            .as_deref()
            .is_none_or(|s| matches!(parse_when(s, zone), Some(When::Day(_))) == event.all_day);
        let (start, end, all_day) = times(
            &start_text,
            asked.end.as_deref(),
            asked.duration_minutes,
            same_kind.then_some(length),
            zone,
            now,
        )?;
        event.start = start;
        event.end = end;
        event.all_day = all_day;
    }
    if event.all_day {
        event.tzid.clear();
        event.utc = false;
    } else if let Some(z) = asked.time_zone.as_deref().and_then(scheduling::find_zone) {
        event.tzid = z.name().to_owned();
        event.utc = false;
        event.floating = false;
    }
    event.kept = with_transparency(&event.kept, asked.busy);
    let moving = (target != here).then(|| listed[target].calendar.href.clone());
    Ok(PlannedUpdate {
        listed,
        target,
        moving,
        event,
    })
}

/// The event `asked.uid` names changed as `asked` says, in a calendar
/// programs may write; never one with guests.
pub fn calendar_event_update(
    host: &dyn Host,
    gate: &Gate,
    asked: &EventUpdate,
) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let PlannedUpdate {
        listed,
        target,
        moving,
        event,
    } = plan_update(host, gate, asked)?;
    let shower = Shower::new(store, gate, backend);
    // Nothing to change: the event as it is.
    if asked.is_empty() {
        return Ok(Reply::CalendarEventUpdated {
            event: Box::new(shower.show(&event, &event, &listed[target])),
        });
    }
    let saved =
        crate::manage::backend::calendar::quietly(|| backend.save_event(event, moving.as_deref()))
            .map_err(internal)?;
    host.calendar_changed();
    let l = listed
        .iter()
        .find(|l| l.calendar.href == saved.calendar)
        .unwrap_or(&listed[target]);
    Ok(Reply::CalendarEventUpdated {
        event: Box::new(shower.show(&saved.event, &saved.event, l)),
    })
}

/// What a dry run of a calendar's or contacts' request answers: the checks
/// doing it would make, and an event written as it would be saved. `None`
/// for other requests.
pub(super) fn plan_pim(
    host: &dyn Host,
    gate: &Gate,
    request: &Request,
) -> Option<Result<Reply, Reply>> {
    let store = host.store();
    let dry = |r: &Request| Reply::dry_run(r.clone());
    let planned = match request {
        Request::CalendarList(l) => gate
            .admit(CALENDAR_LIST.scope)
            .and_then(|()| backend_of(host).map(drop))
            .and_then(|()| l.start(CALENDAR_LIST.command).map(drop))
            .map(|()| dry(request)),
        Request::CalendarEvents(e) => (|| {
            pim_read_allowed(store, gate, CALENDAR_EVENTS.scope)?;
            let backend = backend_of(host)?;
            e.start()?;
            let now = chrono::Utc::now().timestamp();
            let today = day_start(scheduling::date_of(now, None));
            range(
                e.from.as_deref(),
                e.to.as_deref(),
                today,
                DEFAULT_EVENT_DAYS,
                MAX_EVENT_DAYS,
            )?;
            if let Some(key) = e.calendar.as_deref() {
                named(&listed(backend, gate), key)?;
            }
            Ok(dry(request))
        })(),
        Request::CalendarFreebusy(f) => plan_freebusy(host, gate, f).map(|_| dry(request)),
        Request::CalendarEventCreate(c) => plan_create(host, gate, c).and_then(|p| {
            let shower = Shower::new(store, gate, backend_of(host)?);
            let l = &p.listed[p.target];
            Ok(Reply::DryRun {
                request: Box::new(request.clone()),
                plan: None,
                event: Some(Box::new(shower.show(&p.event, &p.event, l))),
                task: None,
                tasks: None,
            })
        }),
        Request::CalendarEventUpdate(u) => plan_update(host, gate, u).and_then(|p| {
            let shower = Shower::new(store, gate, backend_of(host)?);
            let l = &p.listed[p.target];
            Ok(Reply::DryRun {
                request: Box::new(request.clone()),
                plan: None,
                event: Some(Box::new(shower.show(&p.event, &p.event, l))),
                task: None,
                tasks: None,
            })
        }),
        Request::ContactsSearch(s) => (|| {
            pim_read_allowed(store, gate, CONTACTS_SEARCH.scope)?;
            backend_of(host)?;
            s.start()?;
            Ok(dry(request))
        })(),
        Request::ContactsGet(c) => address_book::plan_get(host, gate, c).map(|()| dry(request)),
        _ => return None,
    };
    Some(planned)
}

#[cfg(test)]
#[path = "calendars_tests.rs"]
mod tests;
