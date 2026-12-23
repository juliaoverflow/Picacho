//! Time-blocking and availability: focus time blocked out on the calendar
//! for an email or a task (dragged onto the Day and Week grids, or a day
//! of the Month and Multi-week grids, or chosen from the message's menu),
//! linked back to what it is for; the time zones the calendar is read in
//! (this computer's, and a second one the time grid shows beside it); and
//! the free times the composer's Insert Available Times writes into a
//! reply.
//!
//! Free time is worked out from the calendars kept here (every source's,
//! not only the workspace's: you're busy whichever calendar says so),
//! within the working hours (Settings → Calendar, else Monday to Friday,
//! 9:00 to 17:00, in this computer's zone). An event makes you busy unless
//! it's cancelled, marked free (TRANSP:TRANSPARENT), declined by you, or
//! all day without being marked busy (holidays and birthdays are kept as
//! all-day events that don't take the day).
//!
//! A focus block is an ordinary event in the calendar new events go to:
//! `Focus: <subject>`, with a `mid:` link (RFC 2392) to the email as its
//! URL, or for a task its UID in a `RELATED-TO;RELTYPE=SIBLING` line, and
//! `X-PICACHO-FOCUS` saying which; and, since Google and Microsoft keep
//! neither URL nor other apps' properties, the same link as the last line
//! of its notes (the `mid:` address, or `picacho-task:` and the task's UID,
//! percent-encoded), which every service keeps. `focus_link` reads any of
//! these back, so the event editor can open the email or the task again.
//!
//! Free time is worked out from the calendars as read here; a calendar
//! source not read for `STALE` is read again first
//! (`refresh_stale_calendars`), so the times aren't those of an hour ago.
//!
//! Everything here is bounded: at most `MOST_DAYS` days are looked at, at
//! most `MOST_WINDOWS` free times listed, at most `MOST_BLOCKS` blocks made
//! at once, and every text taken from mail or tasks is cut to one line of
//! `MOST_TITLE` characters before it goes into an event.
use super::*;
use crate::sync::caldav::Stored;
use crate::sync::ical::{self, Event, PartStat};
use chrono::{Datelike, NaiveDate, TimeZone};

/// A time zone: a named one, or this computer's (`None`).
pub type Zone = Option<chrono_tz::Tz>;
/// Stretches of time (start, end), in Unix seconds.
pub type Periods = Vec<(i64, i64)>;

/// The preference naming the second time zone the Day and Week grids show
/// (an IANA name; none or empty: no second zone).
pub const SECOND_ZONE: &str = "calendar_second_zone";
/// The property saying an event is focus time blocked out here, and for
/// what (`MAIL` or `TASK`).
pub const FOCUS: &str = "X-PICACHO-FOCUS";
/// How long focus time for an email and for a task is, at first.
pub const MAIL_LENGTH: i64 = 30 * 60;
pub const TASK_LENGTH: i64 = 60 * 60;
/// The longest focus time a task's own estimate blocks out at first.
pub const MOST_TASK_LENGTH: i64 = 8 * 60 * 60;

/// How long task `e`'s focus time is at first: its estimate
/// (ESTIMATED-DURATION, RFC 10051 §10.1), in whole steps of the grid and
/// at most `MOST_TASK_LENGTH`, else `TASK_LENGTH`.
pub fn task_length(e: &Event) -> i64 {
    e.estimated_duration().map_or(TASK_LENGTH, |d| {
        ((d.saturating_add(STEP - 1) / STEP) * STEP).clamp(STEP, MOST_TASK_LENGTH)
    })
}
/// What times snap to: free times start and end on the quarter hour.
pub const STEP: i64 = 15 * 60;
/// The furthest ahead free time is looked for, in days.
pub const MOST_DAYS: i64 = 31;
/// The most free times listed, and the most days a list written for
/// someone else goes over.
pub const MOST_WINDOWS: usize = 60;
pub const MOST_DAYS_LISTED: usize = 10;
/// The most focus blocks made at once (messages dragged together).
pub const MOST_BLOCKS: usize = 10;
/// The longest focus block, and the longest free time asked for.
pub const MOST_LENGTH: i64 = 12 * 3600;
/// The longest title taken from an email or a task, in characters.
const MOST_TITLE: usize = 160;
/// How far from now a focus block may be put (about five years).
const MOST_AHEAD: i64 = 5 * 366 * 86_400;
/// How long since a calendar source was read before free time is looked
/// for in it, after which it's read again first.
pub const STALE: i64 = 10 * 60;
/// What a task's link in a focus block's notes starts with.
pub const TASK_LINK: &str = "picacho-task:";
/// The longest link line read from notes.
const MOST_LINK: usize = 1024;

// Time zones.

/// A time zone as typed: an IANA name ("Europe/Berlin", any case), or a
/// city alone where only one zone has it ("berlin", "New York").
pub fn find_zone(text: &str) -> Option<chrono_tz::Tz> {
    let text = text.trim();
    // No zone's name is longer; anything longer isn't worth comparing.
    if text.is_empty() || text.len() > 64 {
        return None;
    }
    if let Ok(z) = text.parse::<chrono_tz::Tz>() {
        return Some(z);
    }
    if let Some(z) = chrono_tz::TZ_VARIANTS
        .iter()
        .find(|z| z.name().eq_ignore_ascii_case(text))
    {
        return Some(*z);
    }
    let wanted = text.to_ascii_lowercase().replace(' ', "_");
    let matches: Vec<chrono_tz::Tz> = chrono_tz::TZ_VARIANTS
        .iter()
        .copied()
        .filter(|z| {
            let name = z.name().to_ascii_lowercase();
            name == wanted || name.rsplit('/').next() == Some(wanted.as_str())
        })
        .take(2)
        .collect();
    (matches.len() == 1).then(|| matches[0])
}

/// Zones whose name or city has `text` in it, for choosing one as it is
/// typed: at most `limit`, cities starting with it first.
pub fn zones_like(text: &str, limit: usize) -> Vec<chrono_tz::Tz> {
    let wanted = text.trim().to_ascii_lowercase().replace(' ', "_");
    if wanted.is_empty() || wanted.len() > 64 {
        return Vec::new();
    }
    // Only places (Region/City), not the old aliases (EST5EDT, Etc/GMT+3).
    let place = |z: &chrono_tz::Tz| {
        let name = z.name();
        name.contains('/') && !name.starts_with("Etc/") && !name.starts_with("SystemV/")
    };
    let mut starts: Vec<chrono_tz::Tz> = Vec::new();
    let mut within: Vec<chrono_tz::Tz> = Vec::new();
    for z in chrono_tz::TZ_VARIANTS.iter().filter(|z| place(z)) {
        let name = z.name().to_ascii_lowercase();
        let city = name.rsplit('/').next().unwrap_or(&name);
        if city.starts_with(&wanted) {
            starts.push(*z);
        } else if name.contains(&wanted) {
            within.push(*z);
        }
        if starts.len() >= limit {
            break;
        }
    }
    starts.extend(within);
    starts.truncate(limit);
    starts
}

/// This computer's zone by name, where it has one Picacho knows.
pub fn here() -> Zone {
    calendar::local_zone().and_then(|z| z.parse().ok())
}

/// `ts` as a date and time in `zone`.
fn in_zone(ts: i64, zone: Zone) -> chrono::DateTime<chrono::FixedOffset> {
    let utc = chrono::DateTime::from_timestamp(ts, 0).unwrap_or_default();
    match zone {
        Some(z) => utc.with_timezone(&z).fixed_offset(),
        None => utc.with_timezone(&chrono::Local).fixed_offset(),
    }
}

/// `day`, `minutes` after its midnight in `zone`; a time a daylight saving
/// change skips is taken an hour later. 1440 minutes is the next midnight.
pub fn at_minutes(day: NaiveDate, minutes: u32, zone: Zone) -> i64 {
    let t = day.and_time(chrono::NaiveTime::MIN) + chrono::Duration::minutes(minutes as i64);
    let resolve = |t: chrono::NaiveDateTime| match zone {
        Some(z) => z.from_local_datetime(&t).earliest().map(|d| d.timestamp()),
        None => chrono::Local
            .from_local_datetime(&t)
            .earliest()
            .map(|d| d.timestamp()),
    };
    resolve(t)
        .or_else(|| resolve(t + chrono::Duration::hours(1)))
        .unwrap_or_else(|| t.and_utc().timestamp())
}

/// The date `ts` falls on in `zone`.
pub fn date_of(ts: i64, zone: Zone) -> NaiveDate {
    in_zone(ts, zone).date_naive()
}

/// `ts` written with the date pattern `pattern` (a `dates-…` message) in
/// `zone`.
pub fn written(ts: i64, zone: Zone, pattern: &str) -> String {
    use crate::i18n::dates::Local as _;
    in_zone(ts, zone).local(pattern)
}

/// `ts` as a time of day in `zone`, as the calendar writes times.
pub fn clock(ts: i64, zone: Zone) -> String {
    written(ts, zone, t!("dates-calendar-time"))
}

/// How far ahead of UTC `zone` is at `ts`, in seconds.
pub fn offset_at(ts: i64, zone: Zone) -> i32 {
    use chrono::Offset;
    in_zone(ts, zone).offset().fix().local_minus_utc()
}

/// An offset from UTC as people write it: `UTC+9`, `UTC−3:30`, `UTC`.
pub fn utc_offset(seconds: i32) -> String {
    if seconds == 0 {
        return "UTC".into();
    }
    let sign = if seconds < 0 { '−' } else { '+' };
    let minutes = seconds.unsigned_abs() / 60;
    match minutes % 60 {
        0 => format!("UTC{sign}{}", minutes / 60),
        m => format!("UTC{sign}{}:{m:02}", minutes / 60),
    }
}

/// `zone`'s short name at `ts` ("PST", "CET"), or its offset from UTC
/// where it has no letters of its own.
pub fn abbreviation(ts: i64, zone: Zone) -> String {
    let named = zone.and_then(|z| {
        let utc = chrono::DateTime::from_timestamp(ts, 0)?;
        let short = utc.with_timezone(&z).format("%Z").to_string();
        short
            .chars()
            .all(|c| c.is_ascii_alphabetic())
            .then_some(short)
            .filter(|s| !s.is_empty())
    });
    named.unwrap_or_else(|| utc_offset(offset_at(ts, zone)))
}

/// A zone's name for people: its city ("New York" for America/New_York),
/// or this computer's zone's.
pub fn zone_city(zone: Zone) -> String {
    let name = match zone {
        Some(z) => z.name().to_owned(),
        None => calendar::local_zone().unwrap_or_default(),
    };
    name.rsplit('/')
        .next()
        .unwrap_or_default()
        .replace('_', " ")
}

// Working hours.

/// When you work: the weekdays (Monday first) and from and until, in
/// minutes after midnight in this computer's zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkHours {
    pub days: [bool; 7],
    pub from: u32,
    pub until: u32,
}

impl WorkHours {
    /// Monday to Friday, 9:00 to 17:00: for someone who keeps none.
    pub const USUAL: Self = Self {
        days: [true, true, true, true, true, false, false],
        from: 9 * 60,
        until: 17 * 60,
    };

    /// The working hours kept (`Backend::working_hours`: days as `MO`…`SU`),
    /// or the usual ones where they make no sense.
    pub fn from_kept(days: &[String], from: u32, until: u32) -> Self {
        let mut on = [false; 7];
        for d in days {
            if let Some(i) = calendar::WEEKDAYS
                .iter()
                .position(|w| w.eq_ignore_ascii_case(d))
            {
                on[i] = true;
            }
        }
        if !on.iter().any(|d| *d) || from >= until || until > 24 * 60 {
            return Self::USUAL;
        }
        Self {
            days: on,
            from,
            until,
        }
    }

    /// The times you work between `from` and `to` (at most `MOST_DAYS`
    /// days of them), in order, the hours read in `zone`.
    pub fn periods(&self, zone: Zone, from: i64, to: i64) -> Vec<(i64, i64)> {
        let to = to.min(from.saturating_add(MOST_DAYS * 86_400));
        if to <= from || self.from >= self.until {
            return Vec::new();
        }
        let mut out = Vec::new();
        let last = date_of(to, zone);
        let mut day = date_of(from, zone) - chrono::Duration::days(1);
        while day <= last {
            if self.days[day.weekday().num_days_from_monday() as usize] {
                let s = at_minutes(day, self.from, zone).max(from);
                let e = at_minutes(day, self.until.min(24 * 60), zone).min(to);
                if e > s {
                    out.push((s, e));
                }
            }
            day += chrono::Duration::days(1);
        }
        out
    }
}

// Busy and free time.

/// Whether event `e` makes you busy, `mine` being your addresses
/// (lowercase): not cancelled, not a task, not marked free, not declined
/// by you, and not all day unless marked busy (`Event::shows_busy`).
pub fn makes_busy(e: &Event, mine: &[String]) -> bool {
    if e.cancelled || e.task || e.end <= e.start {
        return false;
    }
    if !e.shows_busy() {
        return false;
    }
    let declined = e
        .attendees
        .iter()
        .any(|a| a.status == Some(PartStat::Declined) && mine.iter().any(|m| bare(&a.email) == *m));
    !declined
}

/// An address without `mailto:`, lowercase.
fn bare(address: &str) -> String {
    let a = address.trim();
    let a = a
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(a, |_| &a[7..]);
    a.to_lowercase()
}

/// Periods put together where they overlap or touch, in order.
pub fn merged(periods: impl IntoIterator<Item = (i64, i64)>) -> Vec<(i64, i64)> {
    let mut all: Vec<(i64, i64)> = periods.into_iter().filter(|(s, e)| e > s).collect();
    all.sort_unstable();
    let mut out: Vec<(i64, i64)> = Vec::with_capacity(all.len());
    for (s, e) in all {
        match out.last_mut() {
            Some(last) if s <= last.1 => last.1 = last.1.max(e),
            _ => out.push((s, e)),
        }
    }
    out
}

/// `ts` up to the next `STEP`.
fn step_up(ts: i64) -> i64 {
    ts.saturating_add(STEP - 1).div_euclid(STEP) * STEP
}

/// `ts` down to the last `STEP`.
fn step_down(ts: i64) -> i64 {
    ts.div_euclid(STEP) * STEP
}

/// The free times within `open` (working time) that none of `busy`
/// covers, each from and until a quarter hour and at least `length` long:
/// at most `MOST_WINDOWS`, in order.
pub fn free_windows(open: &[(i64, i64)], busy: &[(i64, i64)], length: i64) -> Vec<(i64, i64)> {
    let length = length.clamp(STEP, MOST_LENGTH);
    let busy = merged(busy.iter().copied());
    let mut out = Vec::new();
    for &(s, e) in open {
        // Only the busy periods near this one.
        let near: Vec<(i64, i64)> = busy
            .iter()
            .copied()
            .filter(|&(bs, be)| bs < e && be > s)
            .collect();
        for (fs, fe) in ical::outside(s, e, &near) {
            let (fs, fe) = (step_up(fs), step_down(fe));
            if fe - fs >= length {
                out.push((fs, fe));
                if out.len() >= MOST_WINDOWS {
                    return out;
                }
            }
        }
    }
    out
}

/// The first time `length` long that fits in `windows`.
pub fn first_fit(windows: &[(i64, i64)], length: i64) -> Option<i64> {
    windows
        .iter()
        .find(|(s, e)| e - s >= length)
        .map(|(s, _)| *s)
}

// The list of free times.

/// Free times written out for a reply, both ways.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AvailableText {
    /// Plain text: a line each day, under a line saying whose times.
    pub plain: String,
    /// The same as Markdown (a bulleted list), for a formatted message.
    pub markdown: String,
    /// How many days are listed.
    pub days: usize,
}

/// `windows` (free times, in order) written for someone else: a line for
/// each day in `zone`, its times in `zone` and, where given, in `also` too
/// (with the day where it's another there). In the language chosen for
/// outgoing mail.
pub fn available_text(
    windows: &[(i64, i64)],
    zone: Zone,
    also: Option<chrono_tz::Tz>,
) -> AvailableText {
    crate::i18n::in_outgoing(|| {
        let mut days: Vec<(NaiveDate, Vec<String>)> = Vec::new();
        for &(s, e) in windows.iter().take(MOST_WINDOWS) {
            let day = date_of(s, zone);
            if days.len() >= MOST_DAYS_LISTED && days.last().is_none_or(|(d, _)| *d != day) {
                break;
            }
            let mut range = format!("{} – {}", clock(s, zone), clock(e, zone));
            if let Some(other) = also.map(Some) {
                // The other zone's day where it isn't this one.
                let other_day = |t: i64| {
                    if date_of(t, other) != date_of(t, zone) {
                        let n = date_of(t, other).weekday().number_from_monday();
                        format!("{} ", t!("dates-weekday-short", day = n))
                    } else {
                        String::new()
                    }
                };
                range.push_str(&format!(
                    " ({}{} – {}{} {})",
                    other_day(s),
                    clock(s, other),
                    if date_of(e, other) != date_of(s, other) {
                        other_day(e)
                    } else {
                        String::new()
                    },
                    clock(e, other),
                    abbreviation(s, other)
                ));
            }
            match days.last_mut() {
                Some((d, ranges)) if *d == day => ranges.push(range),
                _ => days.push((day, vec![range])),
            }
        }
        if days.is_empty() {
            return AvailableText::default();
        }
        let first = windows.first().map_or(0, |w| w.0);
        let whose = match zone {
            Some(_) => format!("{}, {}", zone_city(zone), abbreviation(first, zone)),
            None => abbreviation(first, zone),
        };
        let intro = t!("outgoing-available-times", zone = whose);
        let lines: Vec<String> = days
            .iter()
            .map(|(day, ranges)| {
                use crate::i18n::dates::Local as _;
                format!(
                    "{}: {}",
                    day.local(t!("dates-weekday-month-day")),
                    ranges.join(", ")
                )
            })
            .collect();
        let plain = std::iter::once(intro.clone())
            .chain(lines.iter().map(|l| format!("• {l}")))
            .collect::<Vec<_>>()
            .join("\n");
        let markdown = std::iter::once(markdown_escaped(&intro))
            .chain(std::iter::once(String::new()))
            .chain(lines.iter().map(|l| format!("- {}", markdown_escaped(l))))
            .collect::<Vec<_>>()
            .join("\n");
        AvailableText {
            plain,
            markdown,
            days: days.len(),
        }
    })
}

/// `text` with what Markdown would read as formatting escaped.
fn markdown_escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '~'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// Focus blocks.

/// What focus time is blocked out for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FocusItem {
    Mail {
        subject: String,
        from: String,
        date: i64,
        message_id: String,
    },
    Task {
        uid: String,
        summary: String,
        /// Its focus time's length (`task_length`).
        length: i64,
    },
}

impl FocusItem {
    pub fn from_mail(m: &Mail) -> Self {
        Self::Mail {
            subject: m.subject.clone(),
            from: m.from.to_string(),
            date: m.date,
            message_id: m.message_id.clone(),
        }
    }
    pub fn from_task(e: &Event) -> Self {
        Self::Task {
            uid: e.uid.clone(),
            summary: e.summary.clone(),
            length: task_length(e),
        }
    }
    /// How long its focus time is at first.
    pub fn length(&self) -> i64 {
        match self {
            Self::Mail { .. } => MAIL_LENGTH,
            Self::Task { length, .. } => *length,
        }
    }
    /// What it's called: the email's subject or the task's name, one line.
    pub fn title(&self) -> String {
        let title = match self {
            Self::Mail { subject, .. } => one_line(subject),
            Self::Task { summary, .. } => one_line(summary),
        };
        if title.is_empty() {
            t!("manage-tasks-no-subject").to_owned()
        } else {
            title
        }
    }
}

/// What a focus block links to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FocusLink {
    /// The email, by its `mid:` link.
    Mail(String),
    /// The task, by its UID.
    Task(String),
}

/// `text` as one line without control or bidi-override characters, at
/// most `MOST_TITLE` characters.
fn one_line(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .collect();
    let words = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    match words.char_indices().nth(MOST_TITLE) {
        Some((at, _)) => format!("{}…", words[..at].trim_end()),
        None => words,
    }
}

/// A UID as it may stand in a property's value: printable, without the
/// characters iCalendar or a folded line would read otherwise.
fn safe_uid(uid: &str) -> Option<String> {
    let uid = uid.trim();
    (!uid.is_empty()
        && uid.len() <= 255
        && uid
            .chars()
            .all(|c| !c.is_control() && !matches!(c, ';' | ',' | '\\' | '"')))
    .then(|| uid.to_owned())
}

/// The event blocking out `start`..`end` for `item`: named after it, a
/// link back to it, busy, without guests or reminders. Its text is in the
/// interface's language, without isolation marks (other calendar apps
/// show it).
pub fn focus_event(item: &FocusItem, start: i64, end: i64) -> Event {
    let language = crate::i18n::language();
    crate::i18n::in_language(language, || {
        let title = item.title();
        let mut e = Event {
            summary: t!("calendar-views-focus-on", title = title),
            start,
            end,
            ..Default::default()
        };
        let mut kept = vec!["TRANSP:OPAQUE".to_owned()];
        match item {
            FocusItem::Mail {
                from,
                date,
                message_id,
                ..
            } => {
                e.url = calendar::tasks::mail_link(message_id);
                let when = chrono::DateTime::from_timestamp(*date, 0)
                    .map(|d| {
                        d.with_timezone(&chrono::Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default();
                e.description = t!(
                    "calendar-views-focus-from-email",
                    from = one_line(from),
                    when = when
                );
                if !e.url.is_empty() {
                    e.description = format!("{}\n\n{}", e.description, e.url);
                }
                kept.push(format!("{FOCUS}:MAIL"));
            }
            FocusItem::Task { uid, .. } => {
                e.description = format!(
                    "{}\n\n{}",
                    t!("calendar-views-focus-for-task", task = title),
                    task_link(uid)
                );
                if let Some(uid) = safe_uid(uid) {
                    kept.push(format!("RELATED-TO;RELTYPE=SIBLING:{uid}"));
                }
                kept.push(format!("{FOCUS}:TASK"));
            }
        }
        e.kept = kept.join("\r\n") + "\r\n";
        e
    })
}

/// A task's link, as a focus block's notes end with it.
pub fn task_link(uid: &str) -> String {
    format!(
        "{TASK_LINK}{}",
        percent_encoding::utf8_percent_encode(uid.trim(), percent_encoding::NON_ALPHANUMERIC)
    )
}

/// The link the last lines of `notes` end with: an email's `mid:` address
/// or a task's `picacho-task:` link, alone on its line.
fn link_in_notes(notes: &str) -> Option<FocusLink> {
    notes
        .lines()
        .rev()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .filter(|l| l.len() <= MOST_LINK && !l.contains(char::is_whitespace))
        .find_map(|line| {
            let lower = line.to_ascii_lowercase();
            if lower.starts_with("mid:") && line.len() > 4 {
                return Some(FocusLink::Mail(line.to_owned()));
            }
            let uid = lower
                .starts_with(TASK_LINK)
                .then(|| &line[TASK_LINK.len()..])?;
            let uid = percent_encoding::percent_decode_str(uid)
                .decode_utf8()
                .ok()?
                .trim()
                .to_owned();
            (!uid.is_empty() && uid.len() <= 255 && !uid.chars().any(char::is_control))
                .then_some(FocusLink::Task(uid))
        })
}

/// What focus block `e` links to: its email (a `mid:` URL) or its task
/// (the sibling it names, where it says it's a task's), else the link its
/// notes end with (all a server that keeps only title and notes leaves).
pub fn focus_link(e: &Event) -> Option<FocusLink> {
    let mut kind = None;
    let mut sibling = None;
    let mut depth = 0;
    for line in e.kept.split(['\r', '\n']).filter(|l| !l.is_empty()) {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
            continue;
        }
        if upper.starts_with("END:") {
            depth -= 1;
            continue;
        }
        if depth != 0 {
            continue;
        }
        if let Some(value) = upper.strip_prefix(&format!("{FOCUS}:")) {
            kind = Some(value.trim().to_owned());
        } else if upper.starts_with("RELATED-TO;") && upper.contains("RELTYPE=SIBLING") {
            sibling = line.split_once(':').map(|(_, v)| v.trim().to_owned());
        }
    }
    let mail = e
        .url
        .get(..4)
        .is_some_and(|p| p.eq_ignore_ascii_case("mid:"));
    match kind.as_deref() {
        Some("TASK") if sibling.as_deref().is_some_and(|s| !s.is_empty()) => {
            sibling.map(FocusLink::Task)
        }
        // An email's link is its URL, which servers that drop other apps'
        // properties (X-…) keep: any event linking to an email opens it.
        _ if mail => Some(FocusLink::Mail(e.url.clone())),
        _ => link_in_notes(&e.description),
    }
}

impl Backend {
    /// Reads again each calendar source not read for `older_than` seconds
    /// (or never), so free time is worked out from what the calendars say
    /// now. One out of reach keeps what was read before. Returns how many
    /// were read. Network work: off the window's thread.
    pub fn refresh_stale_calendars(&self, older_than: i64) -> usize {
        let now = chrono::Utc::now().timestamp();
        let mut read = 0;
        for id in self.calendar_source_ids() {
            let fresh = self
                .in_calendar_source(&id, || {
                    self.calendar_server()
                        .map(|_| self.calendar_synced().is_some_and(|t| now - t < older_than))
                })
                // No server in this source: nothing to read.
                .unwrap_or(true);
            if !fresh
                && self
                    .in_calendar_source(&id, || self.sync_calendar())
                    .is_ok()
            {
                read += 1;
            }
        }
        read
    }

    /// The working hours, as free time is worked out within them: those
    /// kept, else the usual ones.
    pub fn work_hours(&self) -> WorkHours {
        match self.working_hours() {
            Some((days, from, until)) => WorkHours::from_kept(&days, from, until),
            None => WorkHours::USUAL,
        }
    }

    /// Your addresses, lowercase: every account's and its identities'.
    pub(crate) fn my_addresses(&self) -> Vec<String> {
        self.store
            .accounts()
            .unwrap_or_default()
            .iter()
            .flat_map(own_addresses)
            .collect()
    }

    /// When the calendars kept here make you busy between `from` and `to`
    /// (every calendar's events), put together.
    pub fn busy_between(&self, from: i64, to: i64) -> Vec<(i64, i64)> {
        self.busy_between_in(from, to, |_| true)
    }

    /// `busy_between`, of the calendars (hrefs) `shown` keeps: what other
    /// programs are told of the calendars they see.
    pub fn busy_between_in(
        &self,
        from: i64,
        to: i64,
        shown: impl Fn(&str) -> bool,
    ) -> Vec<(i64, i64)> {
        let mine = self.my_addresses();
        merged(
            self.agenda_in(from, to, shown)
                .iter()
                .filter(|e| makes_busy(e, &mine))
                // The way there takes time too (Apple's travel time).
                .map(|e| {
                    let leave = e.start - e.travel_time().unwrap_or(0);
                    (leave.max(from), e.end.min(to))
                }),
        )
    }

    /// Your free times between `from` and `to` (at most `MOST_DAYS` days)
    /// in your working hours, each at least `length` long, as the
    /// calendars `shown` keeps make you busy: (busy, free).
    pub fn availability_in(
        &self,
        from: i64,
        to: i64,
        length: i64,
        shown: impl Fn(&str) -> bool,
    ) -> (Periods, Periods) {
        let to = to.min(from.saturating_add(MOST_DAYS * 86_400));
        let busy = self.busy_between_in(from, to, shown);
        let open = self.work_hours().periods(here(), from, to);
        let free = free_windows(&open, &busy, length);
        (busy, free)
    }

    /// Your free times in your working hours from `now` for `days` days,
    /// each at least `length` long.
    pub fn free_times(&self, now: i64, days: i64, length: i64) -> Vec<(i64, i64)> {
        let to = now.saturating_add(days.clamp(1, MOST_DAYS) * 86_400);
        let open = self.work_hours().periods(here(), now, to);
        let Some(&(first, _)) = open.first() else {
            return Vec::new();
        };
        let last = open.last().map_or(to, |p| p.1);
        free_windows(&open, &self.busy_between(first, last), length)
    }

    /// The first time from `from` (to the quarter hour) until `until` that
    /// is free and in your working hours for `length`, if any.
    pub fn next_free_slot(&self, from: i64, until: i64, length: i64) -> Option<i64> {
        let from = step_up(from);
        let open = self.work_hours().periods(here(), from, until);
        let (first, last) = (open.first()?.0, open.last()?.1);
        first_fit(
            &free_windows(&open, &self.busy_between(first, last), length),
            length.clamp(STEP, MOST_LENGTH),
        )
    }

    /// Blocks out `start`..`end` for `item` in the calendar new events go
    /// to, linked back to it.
    pub fn add_focus_block(&self, item: &FocusItem, start: i64, end: i64) -> Result<Stored> {
        let now = chrono::Utc::now().timestamp();
        ensure!(
            end > start && end - start <= MOST_LENGTH,
            t!("manage-calendar-the-event-ends-before-it-starts")
        );
        ensure!(
            (now - MOST_AHEAD..=now + MOST_AHEAD).contains(&start),
            t!("calendar-views-focus-too-far")
        );
        self.save_event(focus_event(item, start, end), None)
    }

    /// Mail worth blocking out time for: each account's flagged mail and
    /// its Inbox's unread, newest first, without bodies; at most `limit`.
    pub fn schedulable_mail(&self, limit: usize) -> Result<Vec<Mail>> {
        let limit = limit.min(200);
        let mut out: Vec<Mail> = Vec::new();
        for a in self.store.accounts()? {
            out.extend(self.store.newest_starred(&a.id, limit)?);
            out.extend(self.store.newest_unread(&a.id, Folder::Inbox, limit)?);
        }
        out.retain(|m| !matches!(m.folder, Folder::Trash | Folder::Junk | Folder::Drafts));
        out.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.id.cmp(&b.id)));
        out.dedup_by(|a, b| a.id == b.id);
        // The same message under several labels (Gmail) once.
        let mut seen = HashSet::new();
        out.retain(|m| m.message_id.trim().is_empty() || seen.insert(m.message_id.clone()));
        out.truncate(limit);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono_tz::Tz;

    const BERLIN: Zone = Some(chrono_tz::Europe::Berlin);
    const TOKYO: Tz = chrono_tz::Asia::Tokyo;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    fn at(d: NaiveDate, h: u32, m: u32) -> i64 {
        at_minutes(d, h * 60 + m, BERLIN)
    }

    fn wrapped(vevent: &str) -> String {
        format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{vevent}END:VCALENDAR\r\n")
    }

    #[test]
    fn zones_are_found_by_name_or_city() {
        assert_eq!(find_zone("Asia/Tokyo"), Some(TOKYO));
        assert_eq!(find_zone("asia/tokyo"), Some(TOKYO));
        assert_eq!(find_zone(" tokyo "), Some(TOKYO));
        assert_eq!(find_zone("New York"), Some(chrono_tz::America::New_York));
        assert_eq!(find_zone(""), None);
        assert_eq!(find_zone("Atlantis"), None);
        assert_eq!(find_zone(&"x".repeat(500)), None);
        let like = zones_like("kol", 5);
        assert_eq!(like.first(), Some(&chrono_tz::Asia::Kolkata));
        assert!(zones_like("", 5).is_empty());
        assert!(zones_like("a", 3).len() <= 3);
    }

    #[test]
    fn offsets_and_short_names() {
        let winter = at(day(2027, 1, 12), 12, 0);
        assert_eq!(abbreviation(winter, BERLIN), "CET");
        assert_eq!(abbreviation(winter, Some(TOKYO)), "JST");
        assert_eq!(utc_offset(0), "UTC");
        assert_eq!(utc_offset(9 * 3600), "UTC+9");
        assert_eq!(utc_offset(-(3 * 3600 + 1800)), "UTC−3:30");
        assert_eq!(offset_at(winter, Some(chrono_tz::Asia::Kolkata)), 19_800);
        assert_eq!(zone_city(Some(chrono_tz::America::New_York)), "New York");
    }

    #[test]
    fn working_hours_cover_the_working_days_only() {
        let hours = WorkHours::USUAL;
        // Friday 2027-01-15 to Monday 2027-01-18 evening.
        let from = at(day(2027, 1, 15), 0, 0);
        let to = at(day(2027, 1, 18), 23, 0);
        assert_eq!(
            hours.periods(BERLIN, from, to),
            vec![
                (at(day(2027, 1, 15), 9, 0), at(day(2027, 1, 15), 17, 0)),
                (at(day(2027, 1, 18), 9, 0), at(day(2027, 1, 18), 17, 0)),
            ]
        );
        // Started mid-morning: the rest of the day.
        let late = at(day(2027, 1, 15), 10, 20);
        assert_eq!(
            hours.periods(BERLIN, late, at(day(2027, 1, 15), 23, 0)),
            vec![(late, at(day(2027, 1, 15), 17, 0))]
        );
        // Never more than MOST_DAYS of them, however far asked.
        assert!(hours.periods(BERLIN, from, from + 3650 * 86_400).len() <= MOST_DAYS as usize + 1);
        // Kept hours that make no sense are the usual ones.
        assert_eq!(WorkHours::from_kept(&[], 0, 0), WorkHours::USUAL);
        let kept = WorkHours::from_kept(&["SA".into(), "su".into()], 600, 24 * 60);
        assert_eq!(kept.days, [false, false, false, false, false, true, true]);
        assert_eq!(kept.until, 24 * 60);
    }

    #[test]
    fn working_hours_keep_the_wall_clock_across_daylight_saving() {
        // Berlin goes to summer time on 2027-03-28 (Sunday); Monday 9:00
        // is 07:00 UTC, the Friday before 08:00 UTC.
        let hours = WorkHours::USUAL;
        let fri = at(day(2027, 3, 26), 9, 0);
        let mon = at(day(2027, 3, 29), 9, 0);
        let p = hours.periods(BERLIN, fri - 3600, mon + 3600);
        assert_eq!(p.first().unwrap().0 % 86_400, 8 * 3600);
        assert_eq!(p.last().unwrap().0 % 86_400, 7 * 3600);
    }

    #[test]
    fn free_windows_leave_out_busy_time_and_snap_to_quarters() {
        let d = day(2027, 1, 12);
        let open = [(at(d, 9, 0), at(d, 17, 0))];
        let busy = [
            (at(d, 10, 0), at(d, 11, 10)),
            (at(d, 10, 30), at(d, 11, 0)),
            (at(d, 12, 0), at(d, 16, 20)),
        ];
        assert_eq!(
            free_windows(&open, &busy, 30 * 60),
            vec![
                (at(d, 9, 0), at(d, 10, 0)),
                (at(d, 11, 15), at(d, 12, 0)),
                (at(d, 16, 30), at(d, 17, 0)),
            ]
        );
        // An hour leaves only the first.
        assert_eq!(
            free_windows(&open, &busy, 3600),
            vec![(at(d, 9, 0), at(d, 10, 0))]
        );
        assert_eq!(
            first_fit(&free_windows(&open, &busy, 45 * 60), 45 * 60),
            Some(at(d, 9, 0))
        );
        assert_eq!(first_fit(&[], 60), None);
    }

    #[test]
    fn what_makes_you_busy() {
        let mine = vec!["ana@example.org".to_owned()];
        let base = Event {
            start: 1000,
            end: 5000,
            ..Default::default()
        };
        assert!(makes_busy(&base, &mine));
        let free = Event {
            kept: "TRANSP:TRANSPARENT\r\n".into(),
            ..base.clone()
        };
        assert!(!makes_busy(&free, &mine));
        let holiday = Event {
            all_day: true,
            ..base.clone()
        };
        assert!(!makes_busy(&holiday, &mine));
        let busy_day = Event {
            all_day: true,
            kept: "TRANSP:OPAQUE\r\n".into(),
            ..base.clone()
        };
        assert!(makes_busy(&busy_day, &mine));
        let declined = Event {
            attendees: vec![ical::Attendee {
                email: "mailto:Ana@Example.org".into(),
                status: Some(PartStat::Declined),
                ..Default::default()
            }],
            ..base.clone()
        };
        assert!(!makes_busy(&declined, &mine));
        assert!(!makes_busy(
            &Event {
                cancelled: true,
                ..base.clone()
            },
            &mine
        ));
        assert!(!makes_busy(&Event { task: true, ..base }, &mine));
    }

    #[test]
    fn free_times_are_written_by_day_in_both_zones() {
        crate::i18n::in_source(|| {
            let d = day(2027, 1, 12);
            let windows = [
                (at(d, 9, 0), at(d, 10, 0)),
                (at(d, 16, 30), at(d, 17, 0)),
                (at(day(2027, 1, 13), 9, 0), at(day(2027, 1, 13), 9, 45)),
            ];
            let text = available_text(&windows, BERLIN, None);
            assert_eq!(text.days, 2);
            let lines: Vec<&str> = text.plain.lines().collect();
            assert_eq!(lines.len(), 3, "{}", text.plain);
            assert!(lines[0].contains("Berlin, CET"), "{}", lines[0]);
            assert!(
                lines[1].contains("09:00 – 10:00, 16:30 – 17:00"),
                "{}",
                lines[1]
            );
            assert!(lines[2].starts_with("• "), "{}", lines[2]);
            assert!(text.markdown.lines().any(|l| l.starts_with("- ")));
            // Tokyo is eight hours ahead: 16:30 there is past midnight,
            // the next day.
            let both = available_text(&windows, BERLIN, Some(TOKYO));
            assert!(both.plain.contains("(17:00 – 18:00 JST)"), "{}", both.plain);
            assert!(
                both.plain.contains("(Wed 00:30 – 01:00 JST)"),
                "{}",
                both.plain
            );
            assert_eq!(available_text(&[], BERLIN, None), AvailableText::default());
            // At most MOST_DAYS_LISTED days.
            let many: Vec<(i64, i64)> = (0..30)
                .map(|n| {
                    let s = at(d, 9, 0) + n * 86_400;
                    (s, s + 3600)
                })
                .collect();
            assert_eq!(available_text(&many, BERLIN, None).days, MOST_DAYS_LISTED);
        });
    }

    #[test]
    fn focus_blocks_link_back_to_their_email_or_task() {
        crate::i18n::in_source(|| {
            let mail = FocusItem::Mail {
                subject: "Budget\r\nX-INJECTED:1 \u{202e}review".into(),
                from: "Bo <bo@example.org>".into(),
                date: 1_800_000_000,
                message_id: "<q1/2@example.org>".into(),
            };
            let e = focus_event(&mail, 3600, 7200);
            assert_eq!(e.summary, "Focus: Budget X-INJECTED:1 review");
            assert_eq!(e.url, "mid:q1%2F2@example.org");
            assert!(e.description.starts_with("Focus time for an email from Bo"));
            assert_eq!(focus_link(&e), Some(FocusLink::Mail(e.url.clone())));
            // Written and read back, it keeps both.
            let text = ical::write_event(&Event {
                uid: "f@x".into(),
                ..e.clone()
            });
            assert!(!text.contains("\r\nX-INJECTED"), "{text}");
            let back = ical::parse(&wrapped(&text)).events.remove(0);
            assert_eq!(focus_link(&back), Some(FocusLink::Mail(e.url.clone())));

            let task = FocusItem::Task {
                uid: "task-1@picacho".into(),
                summary: "Write report".into(),
                length: TASK_LENGTH,
            };
            let t = focus_event(&task, 1_800_000_000, 1_800_000_000 + TASK_LENGTH);
            assert_eq!(
                focus_link(&t),
                Some(FocusLink::Task("task-1@picacho".into()))
            );
            let text = ical::write_event(&Event {
                uid: "g@x".into(),
                ..t
            });
            let back = ical::parse(&wrapped(&text)).events.remove(0);
            assert_eq!(back.parent, "");
            assert_eq!(
                focus_link(&back),
                Some(FocusLink::Task("task-1@picacho".into()))
            );
            // A UID that could break a property line isn't written in
            // one; the notes' link, percent-encoded, still names it.
            let odd = focus_event(
                &FocusItem::Task {
                    uid: "a;b\r\nX:1".into(),
                    summary: "x".into(),
                    length: 60,
                },
                0,
                60,
            );
            assert!(!odd.kept.contains("RELATED-TO"));
            assert!(odd.description.ends_with("picacho-task:a%3Bb%0D%0AX%3A1"));
            // Read back, a UID with line breaks isn't taken.
            assert_eq!(focus_link(&odd), None);
            let semicolon = focus_event(
                &FocusItem::Task {
                    uid: "a;b".into(),
                    summary: "x".into(),
                    length: 60,
                },
                0,
                60,
            );
            assert_eq!(focus_link(&semicolon), Some(FocusLink::Task("a;b".into())));

            // A server that keeps only the title and notes (Google,
            // Microsoft 365): the notes' link still says what it's for.
            let stripped = |e: &Event| Event {
                summary: e.summary.clone(),
                description: e.description.clone(),
                start: e.start,
                end: e.end,
                ..Default::default()
            };
            let mail_block = focus_event(&mail, 3600, 7200);
            assert_eq!(
                focus_link(&stripped(&mail_block)),
                Some(FocusLink::Mail("mid:q1%2F2@example.org".into()))
            );
            let task_block = focus_event(&task, 3600, 7200);
            assert_eq!(
                focus_link(&stripped(&task_block)),
                Some(FocusLink::Task("task-1@picacho".into()))
            );
            // Through Google's JSON and back.
            let mut json = crate::sync::google::event_json(
                &Event {
                    uid: "t@x".into(),
                    utc: true,
                    ..task_block.clone()
                },
                false,
            );
            json["id"] = "g1".into();
            let google = crate::sync::google::event_of(&json, &[]).expect("read back");
            assert_eq!(
                focus_link(&google),
                Some(FocusLink::Task("task-1@picacho".into()))
            );
            // Through Microsoft Graph's JSON and back.
            let graph = crate::sync::graph::dav::event_of(&crate::sync::graph::dav::event_json(
                &mail_block,
                true,
            ));
            assert_eq!(
                focus_link(&graph),
                Some(FocusLink::Mail("mid:q1%2F2@example.org".into()))
            );
            // A link in the middle of someone's notes isn't one.
            assert_eq!(
                focus_link(&Event {
                    description: "see mid:a@b for more\nthanks".into(),
                    ..Default::default()
                }),
                None
            );
            // Ordinary events link to nothing; any linking to an email (a
            // server kept the URL alone) to it.
            assert_eq!(focus_link(&Event::default()), None);
            assert_eq!(
                focus_link(&Event {
                    url: "https://example.org".into(),
                    ..Default::default()
                }),
                None
            );
            assert_eq!(
                focus_link(&Event {
                    url: "mid:a@b".into(),
                    ..Default::default()
                }),
                Some(FocusLink::Mail("mid:a@b".into()))
            );
        });
    }

    /// A backend whose calendar is a CalDAV server at `port`, its one
    /// calendar "Home" with "Standup" on `day` from 9:00 to 10:00 here.
    fn backend_with_standup(port: u16, day: NaiveDate) -> (Backend, String, std::path::PathBuf) {
        let path = crate::sys::temp_dir().join(format!("picacho-blocks-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path).unwrap()));
        b.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let home = format!("http://127.0.0.1:{port}/cal/");
        let set = |k: &str, v: String| b.store.set_preference(k, &v).unwrap();
        set(
            "calendar_server",
            serde_json::to_string(&crate::sync::caldav::Server {
                url: format!("http://127.0.0.1:{port}"),
                user: "ana".into(),
                ..Default::default()
            })
            .unwrap(),
        );
        set(
            "calendars",
            serde_json::to_string(&[crate::sync::caldav::Calendar {
                href: home.clone(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            }])
            .unwrap(),
        );
        set(
            "calendar_events",
            serde_json::to_string(&[Stored {
                event: Event {
                    uid: "standup".into(),
                    summary: "Standup".into(),
                    start: at_minutes(day, 9 * 60, here()),
                    end: at_minutes(day, 10 * 60, here()),
                    ..Default::default()
                },
                calendar: home.clone(),
                href: format!("{home}standup.ics"),
                ..Default::default()
            }])
            .unwrap(),
        );
        (b, home, path)
    }

    #[test]
    fn the_way_there_takes_time_too() {
        let day = next_monday();
        let (b, home, path) = backend_with_standup(0, day);
        let nine = at_minutes(day, 9 * 60, here());
        let mut standup = Event {
            uid: "standup".into(),
            summary: "Standup".into(),
            start: nine,
            end: nine + 3600,
            ..Default::default()
        };
        standup.set_travel_time(Some(1800));
        b.store
            .set_preference(
                "calendar_events",
                &serde_json::to_string(&[Stored {
                    event: standup,
                    calendar: home.clone(),
                    href: format!("{home}standup.ics"),
                    ..Default::default()
                }])
                .unwrap(),
            )
            .unwrap();
        let (from, to) = (at_minutes(day, 0, here()), at_minutes(day, 24 * 60, here()));
        assert_eq!(b.busy_between(from, to), vec![(nine - 1800, nine + 3600)]);
        drop(b);
        crate::sys::fs::remove_dir_all(path).unwrap();
    }

    /// The Monday at least a week from now, here.
    fn next_monday() -> NaiveDate {
        let mut d = chrono::Local::now().date_naive() + chrono::Duration::days(7);
        while d.weekday() != chrono::Weekday::Mon {
            d += chrono::Duration::days(1);
        }
        d
    }

    #[test]
    fn focus_blocks_go_in_the_first_free_time_and_take_it() {
        let (port, server) = crate::sync::dav::test_server(2, |method, _, _| match method {
            "PUT" => ("201 Created", String::new()),
            "DELETE" => ("204 No Content", String::new()),
            _ => ("404 Not Found", String::new()),
        });
        let day = next_monday();
        let (b, home, path) = backend_with_standup(port, day);
        let (from, to) = (at_minutes(day, 0, here()), at_minutes(day, 24 * 60, here()));
        let ten = at_minutes(day, 10 * 60, here());
        // Standup takes 9:00 to 10:00: the first free half hour is at 10.
        assert_eq!(b.next_free_slot(from, to, MAIL_LENGTH), Some(ten));
        assert_eq!(b.busy_between(from, to), vec![(ten - 3600, ten)]);
        let item = FocusItem::Mail {
            subject: "Budget".into(),
            from: "Bo <bo@example.org>".into(),
            date: 1_800_000_000,
            message_id: "<budget@example.org>".into(),
        };
        let saved = b.add_focus_block(&item, ten, ten + MAIL_LENGTH).unwrap();
        assert_eq!(saved.calendar, home);
        assert_eq!(
            focus_link(&b.stored_event(&saved.event.uid).unwrap().event),
            Some(FocusLink::Mail("mid:budget@example.org".into()))
        );
        // Taken now: the next is after it.
        assert_eq!(
            b.next_free_slot(from, to, MAIL_LENGTH),
            Some(ten + MAIL_LENGTH)
        );
        // Undone.
        b.delete_event(&saved.event.uid).unwrap();
        assert_eq!(b.next_free_slot(from, to, MAIL_LENGTH), Some(ten));
        let seen = server.join().unwrap();
        assert!(seen[0].0 == "PUT" && seen[1].0 == "DELETE", "{seen:?}");
        let put = &seen[0].2;
        assert!(put.contains("URL:mid:budget@example.org"), "{put}");
        assert!(put.contains("X-PICACHO-FOCUS:MAIL"), "{put}");
        // Blocks too long, or too far off, aren't made.
        assert!(
            b.add_focus_block(&item, ten, ten + MOST_LENGTH + 1)
                .is_err()
        );
        assert!(b.add_focus_block(&item, ten, ten).is_err());
        assert!(b.add_focus_block(&item, 0, 60).is_err());
        let _ = crate::sys::fs::remove_dir_all(path);
    }

    #[test]
    fn calendars_are_read_again_before_free_time_only_when_stale() {
        let (port, server) = crate::sync::dav::test_server(1, |_, _, _| {
            ("500 Internal Server Error", String::new())
        });
        let (b, _, path) = backend_with_standup(port, next_monday());
        let now = chrono::Utc::now().timestamp();
        // Read a minute ago: not read again.
        b.store
            .set_preference("calendar_synced", &(now - 60).to_string())
            .unwrap();
        assert_eq!(b.refresh_stale_calendars(STALE), 0);
        assert!(!server.is_finished(), "nothing was asked of the server");
        // Read an hour ago: read again (the server failing, what was read
        // before stays).
        b.store
            .set_preference("calendar_synced", &(now - 3600).to_string())
            .unwrap();
        assert_eq!(b.refresh_stale_calendars(STALE), 0);
        assert_eq!(server.join().unwrap().len(), 1);
        assert!(b.stored_event("standup").is_some());
        let _ = crate::sys::fs::remove_dir_all(path);
    }

    #[test]
    fn flagged_and_unread_mail_is_offered_once_newest_first() {
        let path = crate::sys::temp_dir().join(format!("picacho-plan-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path).unwrap()));
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.org".into();
        b.store.save_account(&a).unwrap();
        let mail = |id: &str, folder: Folder, date: i64, unread: bool, starred: bool| Mail {
            id: id.into(),
            account: a.id.as_str().into(),
            folder,
            subject: id.into(),
            date,
            unread,
            starred,
            message_id: format!("<{id}@x>"),
            ..Default::default()
        };
        b.store
            .save_messages(&[
                mail("old-flag", Folder::Archive, 100, false, true),
                mail("new-unread", Folder::Inbox, 300, true, false),
                mail("both", Folder::Inbox, 200, true, true),
                mail("read", Folder::Inbox, 400, false, false),
                mail("spam", Folder::Junk, 500, true, true),
            ])
            .unwrap();
        let ids: Vec<String> = b
            .schedulable_mail(10)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, ["new-unread", "both", "old-flag"]);
        assert_eq!(b.schedulable_mail(1).unwrap().len(), 1);
        let _ = crate::sys::fs::remove_dir_all(path);
    }

    #[test]
    fn long_titles_are_cut_to_one_line() {
        let long = "word ".repeat(100);
        let t = one_line(&long);
        assert!(t.chars().count() <= MOST_TITLE + 1);
        assert!(t.ends_with('…'));
        assert_eq!(markdown_escaped("a *b* [c]"), "a \\*b\\* \\[c\\]");
    }

    /// A task's estimate (RFC 10051) is how long its focus time is.
    #[test]
    fn tasks_block_out_their_estimate() {
        let estimated = |d: &str| Event {
            kept: format!("ESTIMATED-DURATION:{d}\r\n"),
            ..Default::default()
        };
        assert_eq!(task_length(&Event::default()), TASK_LENGTH);
        assert_eq!(task_length(&estimated("PT50M")), 60 * 60);
        assert_eq!(task_length(&estimated("PT5M")), STEP);
        assert_eq!(task_length(&estimated("P2D")), MOST_TASK_LENGTH);
        assert_eq!(task_length(&estimated("-PT1H")), TASK_LENGTH);
        let item = FocusItem::from_task(&estimated("PT2H"));
        assert_eq!(item.length(), 2 * 60 * 60);
    }
}
