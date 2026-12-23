//! Thunderbird's calendars kept on this computer: its "Home" calendar and
//! any other made "On My Computer" (`calendar.registry.<id>.type` =
//! `storage` in `prefs.js`), whose events and tasks are in the profile's
//! `calendar-data/local.sqlite` (`storage.sdb` before Thunderbird 60).
//!
//! The database keeps each item's fields in columns (`cal_events`,
//! `cal_todos`: times in microseconds since 1970 with their zone's name,
//! or `floating`) and the rest as iCalendar lines beside them
//! (`cal_recurrence`, `cal_attendees`, `cal_alarms`, `cal_relations`,
//! `cal_attachments`) or properties (`cal_properties`). Each item is put
//! back together as the VEVENT or VTODO Thunderbird would export, its
//! changed occurrences (a RECURRENCE-ID) VEVENTs of their own. Network
//! calendars (CalDAV, iCalendar subscriptions, Google) live on their
//! servers, where Picacho reads them itself; an iCalendar calendar kept
//! in a file on this computer (`ics` with a `file://` address) is read
//! from its file.
use super::super::ical_text::{self, Lines};
use super::*;
use chrono::{NaiveDateTime, TimeZone};
use rusqlite::OptionalExtension as _;
use std::collections::HashMap;

/// The most items read from one calendar.
const MAX_ITEMS: usize = 100_000;
/// The most iCalendar lines (recurrence rules, attendees, alarms…) kept
/// for one item.
const MAX_LINES: usize = 2_000;

/// Thunderbird's item flags (`CAL_ITEM_FLAG`): an all-day event, an
/// occurrence changed in an all-day series.
const EVENT_ALLDAY: i64 = 8;
const RECURRENCE_ID_ALLDAY: i64 = 512;

/// The calendar database in profile `dir`.
pub(super) fn database(dir: &Path) -> Option<PathBuf> {
    ["calendar-data/local.sqlite", "storage.sdb"]
        .iter()
        .map(|f| dir.join(f))
        .find(|p| p.is_file())
}

/// The profile's calendars kept on this computer, each with how many
/// events and tasks it has.
pub(super) fn calendars(dir: &Path, prefs: &HashMap<String, Pref>) -> Vec<FoundCalendar> {
    let mut found = files(prefs);
    let Some(db_path) = database(dir) else {
        return found;
    };
    let Ok(db) = open_foreign_sqlite(&db_path) else {
        return found;
    };
    let mut listed: Vec<(String, String)> = Vec::new();
    let mut any_registered = false;
    for (key, value) in prefs {
        let Some(id) = key
            .strip_prefix("calendar.registry.")
            .and_then(|k| k.strip_suffix(".type"))
        else {
            continue;
        };
        any_registered = true;
        if value.text() != "storage" {
            continue;
        }
        let name = prefs
            .get(&format!("calendar.registry.{id}.name"))
            .map(Pref::text)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| t!("manage-importers-thunderbird-calendar").to_owned());
        listed.push((id.to_owned(), name));
    }
    // A profile whose preferences name no calendars (copied without its
    // prefs.js, or older): every calendar the database has.
    if !any_registered {
        let ids: Vec<String> = db
            .prepare("SELECT DISTINCT cal_id FROM cal_events UNION SELECT DISTINCT cal_id FROM cal_todos")
            .and_then(|mut q| {
                q.query_map([], |r| r.get::<_, Option<String>>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .take(64)
            .collect();
        let many = ids.len() > 1;
        for (i, id) in ids.into_iter().enumerate() {
            let name = if many {
                format!("{} {}", t!("manage-importers-thunderbird-calendar"), i + 1)
            } else {
                t!("manage-importers-thunderbird-calendar").to_owned()
            };
            listed.push((id, name));
        }
    }
    listed.sort_by(|a, b| a.1.cmp(&b.1));
    let count = |table: &str, id: &str| -> usize {
        db.query_row(
            &format!("SELECT COUNT(DISTINCT id) FROM {table} WHERE cal_id = ?1"),
            [id],
            |r| r.get::<_, i64>(0),
        )
        .map_or(0, |n| n.max(0) as usize)
    };
    found.extend(
        listed
            .into_iter()
            .map(|(id, name)| FoundCalendar {
                events: count("cal_events", &id),
                tasks: count("cal_todos", &id),
                name,
                source: CalendarSource::Thunderbird {
                    db: db_path.clone(),
                    id,
                },
            })
            .filter(|c| c.events + c.tasks > 0),
    );
    found
}

/// The profile's calendars kept in iCalendar files on this computer
/// (`ics` calendars with a `file://` address), each counted.
fn files(prefs: &HashMap<String, Pref>) -> Vec<FoundCalendar> {
    let mut out = Vec::new();
    for (key, value) in prefs {
        let Some(id) = key
            .strip_prefix("calendar.registry.")
            .and_then(|k| k.strip_suffix(".type"))
        else {
            continue;
        };
        if value.text() != "ics" {
            continue;
        }
        let Some(path) = prefs
            .get(&format!("calendar.registry.{id}.uri"))
            .map(Pref::text)
            .and_then(|u| url::Url::parse(&u).ok())
            .filter(|u| u.scheme() == "file")
            .and_then(|u| u.to_file_path().ok())
        else {
            continue;
        };
        let Ok(meta) = crate::sys::fs::metadata(&path) else {
            continue;
        };
        if !meta.is_file() || meta.len() > ical_text::MOST_CALENDAR as u64 {
            continue;
        }
        // Counted by its components, without reading it as events yet.
        let Ok(bytes) = crate::sys::fs::read(&path) else {
            continue;
        };
        let text = crate::sync::carddav::files::decode(&bytes);
        let upper = text.to_ascii_uppercase();
        let (events, tasks) = (
            upper.matches("BEGIN:VEVENT").count(),
            upper.matches("BEGIN:VTODO").count(),
        );
        if events + tasks == 0 {
            continue;
        }
        let name = prefs
            .get(&format!("calendar.registry.{id}.name"))
            .map(Pref::text)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| file_label(&path));
        out.push(FoundCalendar {
            name,
            events,
            tasks,
            source: CalendarSource::File(path),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// A time as Thunderbird keeps one: microseconds since 1970, and its zone
/// (`UTC`, an IANA name, or `floating`: the same wall time anywhere).
fn when(micros: i64, zone: &str) -> Option<(NaiveDateTime, Option<chrono_tz::Tz>)> {
    let at = chrono::DateTime::from_timestamp_micros(micros)?.naive_utc();
    let zone = zone.trim();
    if zone.eq_ignore_ascii_case("floating") || zone.is_empty() {
        // Floating times are kept as if their wall time were UTC.
        return Some((at, None));
    }
    let tz = crate::sync::ical::iana_zone(zone)
        .and_then(|z| z.parse::<chrono_tz::Tz>().ok())
        .unwrap_or(chrono_tz::UTC);
    Some((at, Some(tz)))
}

/// `NAME…:value` for a time Thunderbird keeps, as it would write it: a
/// date for all-day items, wall time with its TZID, UTC, or floating.
fn time_line(name: &str, micros: i64, zone: &str, all_day: bool) -> Option<String> {
    let (at, tz) = when(micros, zone)?;
    if all_day {
        // All-day times are floating dates at midnight.
        let day = match tz {
            Some(tz) => tz.from_utc_datetime(&at).date_naive(),
            None => at.date(),
        };
        return Some(format!("{name};VALUE=DATE:{}", ical_text::date(day)));
    }
    Some(match tz {
        None => format!("{name}:{}", ical_text::local(at)),
        Some(chrono_tz::UTC) => format!("{name}:{}", ical_text::utc(at)),
        Some(tz) => format!(
            "{name};TZID={}:{}",
            tz.name(),
            ical_text::local(tz.from_utc_datetime(&at).naive_local())
        ),
    })
}

/// One item's row of `cal_events` or `cal_todos`.
#[derive(Default)]
struct Row {
    id: String,
    title: String,
    created: Option<i64>,
    modified: Option<i64>,
    stamp: Option<i64>,
    priority: Option<i64>,
    privacy: String,
    status: String,
    flags: i64,
    recurrence_id: Option<i64>,
    recurrence_zone: String,
    /// Events: start and end. Tasks: start (`todo_entry`), due, completed.
    times: Vec<(&'static str, Option<i64>, String)>,
    percent: Option<i64>,
}

/// A text column that may hold text or bytes.
fn text_of(value: rusqlite::types::Value) -> String {
    match value {
        rusqlite::types::Value::Text(t) => t,
        rusqlite::types::Value::Blob(b) => String::from_utf8_lossy(&b).into_owned(),
        rusqlite::types::Value::Integer(n) => n.to_string(),
        rusqlite::types::Value::Real(f) => f.to_string(),
        rusqlite::types::Value::Null => String::new(),
    }
}

/// An item's id, and the occurrence of it changed (none: the item).
type ItemKey = (String, Option<i64>);

/// The longest property value or iCalendar string read (an attachment
/// kept inline is the longest there is).
const MOST_VALUE: usize = 1024 * 1024;

/// What kind of iCalendar text a table keeps, and so which lines of it
/// are taken: only its own, so no string can end the item it's in early
/// or start another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    Recurrence,
    Attendees,
    Alarms,
    Relations,
    Attachments,
}

impl Kept {
    /// Whether `line` (unfolded) is one of its kind's.
    fn takes(self, line: &str) -> bool {
        let name = line
            .split([':', ';'])
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_uppercase();
        match self {
            Self::Recurrence => matches!(name.as_str(), "RRULE" | "RDATE" | "EXDATE" | "EXRULE"),
            Self::Attendees => matches!(name.as_str(), "ATTENDEE" | "ORGANIZER"),
            Self::Relations => name == "RELATED-TO",
            Self::Attachments => name == "ATTACH",
            // A whole VALARM: its own lines, none that begin or end
            // another component.
            Self::Alarms => {
                let upper = line.trim().to_ascii_uppercase();
                if name == "BEGIN" || name == "END" {
                    upper == "BEGIN:VALARM" || upper == "END:VALARM"
                } else {
                    !name.is_empty()
                }
            }
        }
    }
}

/// What the database keeps beside an item's row, by item: its properties
/// (name, value) and its iCalendar lines, each with its kind.
#[derive(Default)]
struct Extras {
    properties: HashMap<ItemKey, Vec<(String, String)>>,
    lines: HashMap<ItemKey, Vec<(Kept, String)>>,
}

impl Extras {
    /// What calendar `cal` keeps beside its items' rows, read up to
    /// `ical_text::MOST_CALENDAR` bytes in all.
    fn read(db: &rusqlite::Connection, cal: &str) -> Self {
        let mut extras = Self::default();
        let mut budget = ical_text::MOST_CALENDAR;
        if let Ok(mut q) = db.prepare(&format!(
            "SELECT item_id, recurrence_id, key, substr(value, 1, {MOST_VALUE}) FROM cal_properties WHERE cal_id = ?1"
        )) && let Ok(rows) = q.query_map([cal], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, String>(2)?,
                text_of(r.get(3)?),
            ))
        }) {
            for (item, occurrence, key, value) in rows.flatten() {
                let Some(left) = budget.checked_sub(key.len() + value.len()) else {
                    break;
                };
                budget = left;
                let list = extras.properties.entry((item, occurrence)).or_default();
                if list.len() < MAX_LINES {
                    list.push((key, value));
                }
            }
        }
        // Whole lines: recurrence (no occurrence of its own), attendees,
        // alarms, relations and attachments.
        let tables: [(&str, bool, Kept); 5] = [
            ("cal_recurrence", false, Kept::Recurrence),
            ("cal_attendees", true, Kept::Attendees),
            ("cal_alarms", true, Kept::Alarms),
            ("cal_relations", true, Kept::Relations),
            ("cal_attachments", true, Kept::Attachments),
        ];
        for (table, by_occurrence, kind) in tables {
            let occurrence = if by_occurrence {
                "recurrence_id"
            } else {
                "NULL"
            };
            let sql = format!(
                "SELECT item_id, {occurrence}, substr(icalString, 1, {MOST_VALUE}) FROM {table} WHERE cal_id = ?1"
            );
            let Ok(mut q) = db.prepare(&sql) else {
                continue;
            };
            let Ok(rows) = q.query_map([cal], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    text_of(r.get(2)?),
                ))
            }) else {
                continue;
            };
            for (item, occurrence, line) in rows.flatten() {
                let Some(left) = budget.checked_sub(line.len()) else {
                    break;
                };
                budget = left;
                let list = extras.lines.entry((item, occurrence)).or_default();
                if list.len() < MAX_LINES {
                    list.push((kind, line));
                }
            }
        }
        extras
    }
}

/// Properties Thunderbird keeps in `cal_properties` that Picacho writes
/// from columns (or that are its own), not again.
fn written_from_columns(key: &str) -> bool {
    matches!(
        key.to_ascii_uppercase().as_str(),
        "UID"
            | "SUMMARY"
            | "DTSTART"
            | "DTEND"
            | "DUE"
            | "COMPLETED"
            | "DTSTAMP"
            | "CREATED"
            | "LAST-MODIFIED"
            | "PRIORITY"
            | "CLASS"
            | "STATUS"
            | "PERCENT-COMPLETE"
            | "RECURRENCE-ID"
            | "RRULE"
            | "RDATE"
            | "EXDATE"
            | "EXRULE"
            | "SEQUENCE"
            | "DURATION"
            // Never a component's own lines.
            | "BEGIN"
            | "END"
    ) || key.to_ascii_uppercase().starts_with("X-MOZ-GENERATION")
}

/// Properties whose values are lists or URIs, written as they are rather
/// than escaped as text.
fn written_as_is(key: &str) -> bool {
    matches!(
        key.to_ascii_uppercase().as_str(),
        "CATEGORIES" | "URL" | "GEO" | "TRANSP" | "COLOR" | "RESOURCES"
    )
}

/// An item's VEVENT or VTODO.
fn component(
    kind: &str,
    row: &Row,
    extras: &Extras,
    params: &HashMap<(String, String), String>,
) -> Lines {
    let mut lines = Lines::new();
    lines.raw(&format!("BEGIN:{kind}"));
    lines.text("UID", &row.id);
    let stamp = row
        .stamp
        .or(row.modified)
        .or(row.created)
        .and_then(chrono::DateTime::from_timestamp_micros)
        .unwrap_or_else(chrono::Utc::now);
    lines.raw(&format!("DTSTAMP:{}", ical_text::utc(stamp.naive_utc())));
    for (name, micros) in [("CREATED", row.created), ("LAST-MODIFIED", row.modified)] {
        if let Some(at) = micros.and_then(chrono::DateTime::from_timestamp_micros) {
            lines.raw(&format!("{name}:{}", ical_text::utc(at.naive_utc())));
        }
    }
    let all_day = row.flags & EVENT_ALLDAY != 0;
    if let Some(occurrence) = row.recurrence_id
        && let Some(line) = time_line(
            "RECURRENCE-ID",
            occurrence,
            &row.recurrence_zone,
            row.flags & RECURRENCE_ID_ALLDAY != 0,
        )
    {
        lines.raw(&line);
    }
    for (name, micros, zone) in &row.times {
        let Some(micros) = micros else { continue };
        // COMPLETED is always UTC; the rest as the item has them.
        let line = if *name == "COMPLETED" {
            chrono::DateTime::from_timestamp_micros(*micros)
                .map(|at| format!("COMPLETED:{}", ical_text::utc(at.naive_utc())))
        } else {
            time_line(name, *micros, zone, all_day)
        };
        if let Some(line) = line {
            lines.raw(&line);
        }
    }
    lines.text("SUMMARY", &row.title);
    if let Some(p) = row.priority.filter(|p| (1..=9).contains(p)) {
        lines.raw(&format!("PRIORITY:{p}"));
    }
    let class = row.privacy.trim().to_ascii_uppercase();
    if !class.is_empty() && class.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        lines.raw(&format!("CLASS:{class}"));
    }
    let status = row.status.trim().to_ascii_uppercase();
    if !status.is_empty() && status.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
        lines.raw(&format!("STATUS:{status}"));
    }
    if let Some(percent) = row.percent.filter(|p| (1..=100).contains(p)) {
        lines.raw(&format!("PERCENT-COMPLETE:{percent}"));
    }
    let key = (row.id.clone(), row.recurrence_id);
    // The series' recurrence (kept once, for the series).
    if row.recurrence_id.is_none()
        && let Some(rules) = extras.lines.get(&(row.id.clone(), None))
    {
        for (kind, text) in rules {
            if *kind != Kept::Recurrence {
                continue;
            }
            for line in unfold(text) {
                if Kept::Recurrence.takes(&line) {
                    lines.raw(line.trim());
                }
            }
        }
    }
    if let Some(props) = extras.properties.get(&key) {
        for (name, value) in props {
            let name = name.trim();
            if name.is_empty()
                || written_from_columns(name)
                || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                continue;
            }
            let extra = params
                .get(&(row.id.clone(), name.to_owned()))
                .map(String::as_str)
                .unwrap_or("");
            if written_as_is(name) {
                let value = ical_text::cut(value.trim(), ical_text::MOST_TEXT);
                if !value.is_empty() {
                    lines.raw(&format!("{name}{extra}:{value}"));
                }
            } else {
                lines.text(&format!("{name}{extra}"), value);
            }
        }
    }
    // Attendees, alarms (whole VALARMs), relations and attachments.
    if let Some(more) = extras.lines.get(&key) {
        for (kind, text) in more {
            if *kind == Kept::Recurrence {
                continue;
            }
            // Lines kept folded or several to a string: unfolded, each
            // written again if it's of its kind. A VALARM is taken whole
            // or not at all.
            let taken: Vec<String> = unfold(text.trim())
                .into_iter()
                .filter(|l| !l.trim().is_empty())
                .collect();
            if taken.iter().any(|l| !kind.takes(l)) {
                continue;
            }
            if *kind == Kept::Alarms
                && (taken
                    .first()
                    .map(|l| l.trim().to_ascii_uppercase())
                    .as_deref()
                    != Some("BEGIN:VALARM")
                    || taken
                        .last()
                        .map(|l| l.trim().to_ascii_uppercase())
                        .as_deref()
                        != Some("END:VALARM")
                    || taken
                        .iter()
                        .filter(|l| l.trim().eq_ignore_ascii_case("BEGIN:VALARM"))
                        .count()
                        != 1)
            {
                continue;
            }
            for line in taken {
                lines.raw(line.trim_end());
            }
        }
    }
    lines.raw(&format!("END:{kind}"));
    lines
}

/// Content lines as kept (folded, several to a string), each whole.
fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        match (line.strip_prefix([' ', '\t']), out.last_mut()) {
            (Some(rest), Some(last)) => last.push_str(rest),
            _ => out.push(line.to_owned()),
        }
    }
    out
}

/// The parameters of each item's properties (`cal_parameters`): by
/// (item, property), as `;NAME=value…`.
fn parameters(db: &rusqlite::Connection, cal: &str) -> HashMap<(String, String), String> {
    let mut out: HashMap<(String, String), String> = HashMap::new();
    let Ok(mut q) =
        db.prepare("SELECT item_id, key1, key2, value FROM cal_parameters WHERE cal_id = ?1")
    else {
        return out;
    };
    let Ok(rows) = q.query_map([cal], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            text_of(r.get(3)?),
        ))
    }) else {
        return out;
    };
    for (item, property, name, value) in rows.flatten() {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || name.is_empty() {
            continue;
        }
        let entry = out.entry((item, property)).or_default();
        if entry.len() < 4096 {
            entry.push_str(&format!(";{name}={}", ical_text::param(&value)));
        }
    }
    out
}

/// The columns a table has.
fn columns(db: &rusqlite::Connection, table: &str) -> Vec<String> {
    db.prepare(&format!("PRAGMA table_info({table})"))
        .and_then(|mut q| {
            q.query_map([], |r| r.get::<_, String>(1))?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap_or_default()
}

/// Calendar `cal` of database `db_path` as one VCALENDAR, and how many of
/// its items were left out (past `ical_text::MOST_CALENDAR`).
pub(in crate::manage::backend::importers) fn read(
    db_path: &Path,
    cal: &str,
) -> Result<(String, usize)> {
    let db = open_foreign_sqlite(db_path)?;
    // Thunderbird 3.0 (schema 16) on keep recurrence as iCalendar lines;
    // an older database is told apart and refused.
    let version: Option<i64> = db
        .query_row("SELECT version FROM cal_calendar_schema_version", [], |r| {
            r.get(0)
        })
        .optional()
        .ok()
        .flatten();
    ensure!(
        version.is_none_or(|v| v >= 16)
            && columns(&db, "cal_recurrence")
                .iter()
                .any(|c| c == "icalString"),
        t!("manage-importers-thunderbird-calendar-old")
    );
    let extras = Extras::read(&db, cal);
    let params = parameters(&db, cal);
    let event_columns = columns(&db, "cal_events");
    let has = |name: &str| event_columns.iter().any(|c| c == name);
    let stamp = if has("event_stamp") {
        "event_stamp"
    } else {
        "NULL"
    };
    let mut body = Lines::new();
    let mut left_out = 0;
    let mut add = |lines: Lines, body: &mut Lines| {
        if body.len() + lines.len() <= ical_text::MOST_CALENDAR {
            body.append(lines);
        } else {
            left_out += 1;
        }
    };
    let mut q = db.prepare(&format!(
        "SELECT id, title, time_created, last_modified, priority, privacy, ical_status, flags,
                event_start, event_start_tz, event_end, event_end_tz, recurrence_id, recurrence_id_tz, {stamp}
         FROM cal_events WHERE cal_id = ?1 ORDER BY id, recurrence_id IS NOT NULL, recurrence_id
         LIMIT {MAX_ITEMS}"
    ))?;
    let rows = q.query_map([cal], |r| {
        Ok(Row {
            id: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
            title: text_of(r.get(1)?),
            created: r.get(2)?,
            modified: r.get(3)?,
            priority: r.get(4)?,
            privacy: text_of(r.get(5)?),
            status: text_of(r.get(6)?),
            flags: r.get::<_, Option<i64>>(7)?.unwrap_or(0),
            times: vec![
                ("DTSTART", r.get(8)?, text_of(r.get(9)?)),
                ("DTEND", r.get(10)?, text_of(r.get(11)?)),
            ],
            recurrence_id: r.get(12)?,
            recurrence_zone: text_of(r.get(13)?),
            stamp: r.get(14)?,
            percent: None,
        })
    })?;
    for row in rows {
        let row = row?;
        if row.id.trim().is_empty() {
            continue;
        }
        add(component("VEVENT", &row, &extras, &params), &mut body);
    }
    let todo_columns = columns(&db, "cal_todos");
    let has = |name: &str| todo_columns.iter().any(|c| c == name);
    let stamp = if has("todo_stamp") {
        "todo_stamp"
    } else {
        "NULL"
    };
    let mut q = db.prepare(&format!(
        "SELECT id, title, time_created, last_modified, priority, privacy, ical_status, flags,
                todo_entry, todo_entry_tz, todo_due, todo_due_tz, todo_completed, todo_completed_tz,
                todo_complete, recurrence_id, recurrence_id_tz, {stamp}
         FROM cal_todos WHERE cal_id = ?1 ORDER BY id, recurrence_id IS NOT NULL, recurrence_id
         LIMIT {MAX_ITEMS}"
    ))?;
    let rows = q.query_map([cal], |r| {
        Ok(Row {
            id: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
            title: text_of(r.get(1)?),
            created: r.get(2)?,
            modified: r.get(3)?,
            priority: r.get(4)?,
            privacy: text_of(r.get(5)?),
            status: text_of(r.get(6)?),
            flags: r.get::<_, Option<i64>>(7)?.unwrap_or(0),
            times: vec![
                ("DTSTART", r.get(8)?, text_of(r.get(9)?)),
                ("DUE", r.get(10)?, text_of(r.get(11)?)),
                ("COMPLETED", r.get(12)?, text_of(r.get(13)?)),
            ],
            percent: r.get(14)?,
            recurrence_id: r.get(15)?,
            recurrence_zone: text_of(r.get(16)?),
            stamp: r.get(17)?,
        })
    })?;
    for row in rows {
        let row = row?;
        if row.id.trim().is_empty() {
            continue;
        }
        add(component("VTODO", &row, &extras, &params), &mut body);
    }
    Ok((ical_text::calendar(&body.into_string()), left_out))
}

#[cfg(test)]
pub(in crate::manage::backend::importers) mod tests {
    use super::*;

    /// A calendar database as Thunderbird keeps one (the schema of
    /// Thunderbird 115), with what it holds of each kind of item.
    pub(in crate::manage::backend::importers) fn sample_database(path: &Path) -> Result<()> {
        let db = rusqlite::Connection::open(path)?;
        db.execute_batch(
            "CREATE TABLE cal_calendar_schema_version (version INTEGER);
             INSERT INTO cal_calendar_schema_version VALUES (23);
             CREATE TABLE cal_events (cal_id TEXT, id TEXT, time_created INTEGER, last_modified INTEGER, title TEXT, priority INTEGER, privacy TEXT, ical_status TEXT, flags INTEGER, event_start INTEGER, event_end INTEGER, event_stamp INTEGER, event_start_tz TEXT, event_end_tz TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, alarm_last_ack INTEGER, offline_journal INTEGER);
             CREATE TABLE cal_todos (cal_id TEXT, id TEXT, time_created INTEGER, last_modified INTEGER, title TEXT, priority INTEGER, privacy TEXT, ical_status TEXT, flags INTEGER, todo_entry INTEGER, todo_due INTEGER, todo_completed INTEGER, todo_complete INTEGER, todo_entry_tz TEXT, todo_due_tz TEXT, todo_completed_tz TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, alarm_last_ack INTEGER, todo_stamp INTEGER, offline_journal INTEGER);
             CREATE TABLE cal_recurrence (item_id TEXT, cal_id TEXT, icalString TEXT);
             CREATE TABLE cal_properties (item_id TEXT, key TEXT, value BLOB, recurrence_id INTEGER, recurrence_id_tz TEXT, cal_id TEXT);
             CREATE TABLE cal_attendees (item_id TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, cal_id TEXT, icalString TEXT);
             CREATE TABLE cal_alarms (cal_id TEXT, item_id TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, icalString TEXT);
             CREATE TABLE cal_relations (cal_id TEXT, item_id TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, icalString TEXT);
             CREATE TABLE cal_attachments (item_id TEXT, cal_id TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, icalString TEXT);
             CREATE TABLE cal_parameters (cal_id TEXT, item_id TEXT, recurrence_id INTEGER, recurrence_id_tz TEXT, key1 TEXT, key2 TEXT, value BLOB);",
        )?;
        // 2024-03-04 09:00 Europe/Berlin (08:00Z), an hour, weekly on
        // Mondays, four times; the second moved to 10:00 and renamed.
        let start = 1_709_539_200_000_000i64;
        let hour = 3_600_000_000i64;
        let week = 7 * 24 * hour;
        db.execute(
            "INSERT INTO cal_events (cal_id, id, title, flags, event_start, event_end, event_start_tz, event_end_tz, priority, privacy, ical_status, time_created, last_modified)
             VALUES ('home', 'standup@tb', 'Stand-up', 0, ?1, ?2, 'Europe/Berlin', 'Europe/Berlin', 1, 'PRIVATE', 'CONFIRMED', ?1, ?1)",
            [start, start + hour],
        )?;
        db.execute(
            "INSERT INTO cal_recurrence VALUES ('standup@tb', 'home', 'RRULE:FREQ=WEEKLY;COUNT=4;BYDAY=MO')",
            [],
        )?;
        db.execute(
            "INSERT INTO cal_events (cal_id, id, title, flags, event_start, event_end, event_start_tz, event_end_tz, recurrence_id, recurrence_id_tz)
             VALUES ('home', 'standup@tb', 'Stand-up (late)', 0, ?1, ?2, 'Europe/Berlin', 'Europe/Berlin', ?3, 'Europe/Berlin')",
            [start + week + 2 * hour, start + week + 3 * hour, start + week],
        )?;
        db.execute_batch(
            "INSERT INTO cal_properties VALUES ('standup@tb', 'LOCATION', 'Room 4; by the window', NULL, NULL, 'home');
             INSERT INTO cal_properties VALUES ('standup@tb', 'DESCRIPTION', 'Daily, but weekly', NULL, NULL, 'home');
             INSERT INTO cal_properties VALUES ('standup@tb', 'CATEGORIES', 'Work,Team', NULL, NULL, 'home');
             INSERT INTO cal_attendees VALUES ('standup@tb', NULL, NULL, 'home', 'ATTENDEE;PARTSTAT=ACCEPTED;CN=Bo:mailto:bo@example.org');
             INSERT INTO cal_alarms VALUES ('home', 'standup@tb', NULL, NULL, 'BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nDESCRIPTION:Stand-up\r\nEND:VALARM');",
        )?;
        // An all-day event: 2024-05-01 (a floating date).
        db.execute(
            "INSERT INTO cal_events (cal_id, id, title, flags, event_start, event_end, event_start_tz, event_end_tz)
             VALUES ('home', 'holiday@tb', 'Holiday', 8, 1714521600000000, 1714608000000000, 'floating', 'floating')",
            [],
        )?;
        // A task due 2024-03-08 12:00 UTC, half done, and one done.
        db.execute(
            "INSERT INTO cal_todos (cal_id, id, title, flags, todo_due, todo_due_tz, todo_complete, ical_status, priority)
             VALUES ('home', 'report@tb', 'Write the report', 0, 1709899200000000, 'UTC', 50, 'IN-PROCESS', 1)",
            [],
        )?;
        db.execute(
            "INSERT INTO cal_todos (cal_id, id, title, flags, todo_completed, todo_completed_tz, todo_complete, ical_status)
             VALUES ('home', 'done@tb', 'Book the flights', 0, 1709899200000000, 'UTC', 100, 'COMPLETED')",
            [],
        )?;
        // Strings that would end the item early and start another: left
        // out.
        db.execute_batch(
            "INSERT INTO cal_properties VALUES ('holiday@tb', 'END', 'VEVENT', NULL, NULL, 'home');
             INSERT INTO cal_attendees VALUES ('holiday@tb', NULL, NULL, 'home', 'ATTENDEE:mailto:a@example.org\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:planted');
             INSERT INTO cal_alarms VALUES ('home', 'holiday@tb', NULL, NULL, 'BEGIN:VALARM\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT');",
        )?;
        // Another calendar's event, not this one's.
        db.execute(
            "INSERT INTO cal_events (cal_id, id, title, flags, event_start, event_end, event_start_tz, event_end_tz)
             VALUES ('other', 'x@tb', 'Elsewhere', 0, ?1, ?2, 'UTC', 'UTC')",
            [start, start + hour],
        )?;
        Ok(())
    }

    #[test]
    fn thunderbirds_calendar_reads_as_icalendar() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-tb-cal-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(dir.join("calendar-data"))?;
        sample_database(&dir.join("calendar-data/local.sqlite"))?;
        let prefs = HashMap::from([
            (
                "calendar.registry.home.type".to_owned(),
                Pref::Text("storage".into()),
            ),
            (
                "calendar.registry.home.name".to_owned(),
                Pref::Text("Home".into()),
            ),
            (
                "calendar.registry.other.type".to_owned(),
                Pref::Text("caldav".into()),
            ),
        ]);
        // A calendar kept in a file, beside the database's.
        let file = dir.join("Birthdays.ics");
        crate::sys::fs::write(
            &file,
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:b\r\nDTSTART;VALUE=DATE:20240101\r\nSUMMARY:Bo\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )?;
        let mut with_file = prefs.clone();
        with_file.insert("calendar.registry.bd.type".into(), Pref::Text("ics".into()));
        with_file.insert(
            "calendar.registry.bd.uri".into(),
            Pref::Text(url::Url::from_file_path(&file).unwrap().to_string()),
        );
        let both = calendars(&dir, &with_file);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].source, CalendarSource::File(file.clone()));
        assert_eq!(
            (both[0].name.as_str(), both[0].events),
            ("Birthdays.ics", 1)
        );

        let found = calendars(&dir, &prefs);
        assert_eq!(found.len(), 1, "the CalDAV calendar is its server's");
        assert_eq!(found[0].name, "Home");
        assert_eq!((found[0].events, found[0].tasks), (2, 2));
        let CalendarSource::Thunderbird { db, id } = &found[0].source else {
            panic!("{:?}", found[0].source);
        };
        let (text, left_out) = read(db, id)?;
        assert_eq!(left_out, 0);
        assert!(!text.contains("Elsewhere"));

        let events = crate::sync::ical::parse(&text).events;
        let standup: Vec<_> = events.iter().filter(|e| e.uid == "standup@tb").collect();
        assert_eq!(standup.len(), 2, "the series and its moved occurrence");
        let series = standup.iter().find(|e| e.recurrence_id.is_none()).unwrap();
        assert_eq!(series.summary, "Stand-up");
        assert_eq!(series.location, "Room 4; by the window");
        assert_eq!(series.description, "Daily, but weekly");
        assert_eq!(series.start, 1_709_539_200);
        assert_eq!(series.end, 1_709_539_200 + 3600);
        assert_eq!(series.tzid, "Europe/Berlin");
        assert!(series.recurrence.contains("FREQ=WEEKLY"));
        assert_eq!(series.alarms, [900]);
        assert_eq!(series.categories, ["Work", "Team"]);
        assert_eq!(series.class, "PRIVATE");
        assert_eq!(series.attendees.len(), 1);
        assert_eq!(series.attendees[0].email, "bo@example.org");
        let moved = standup.iter().find(|e| e.recurrence_id.is_some()).unwrap();
        assert_eq!(moved.recurrence_id, Some(1_709_539_200 + 7 * 86_400));
        assert_eq!(moved.start, 1_709_539_200 + 7 * 86_400 + 7200);
        assert_eq!(moved.summary, "Stand-up (late)");
        let holiday = events.iter().find(|e| e.uid == "holiday@tb").unwrap();
        assert!(holiday.all_day);
        assert!(holiday.attendees.is_empty() && holiday.alarms.is_empty());
        assert!(events.iter().all(|e| e.uid != "planted"));
        assert_eq!(
            text.matches("BEGIN:VEVENT").count(),
            text.matches("END:VEVENT").count()
        );
        assert_eq!(holiday.start, 1_714_521_600);

        let tasks = crate::sync::ical::parse_tasks(&text);
        let report = tasks.iter().find(|t| t.uid == "report@tb").unwrap();
        assert_eq!(report.summary, "Write the report");
        assert_eq!(report.start, 1_709_899_200);
        assert_eq!(report.priority, 1);
        assert!(!report.completed);
        let done = tasks.iter().find(|t| t.uid == "done@tb").unwrap();
        assert!(done.completed);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
