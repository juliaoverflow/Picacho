//! Items as the phone's providers' columns hold them, and back: what
//! Android's side writes into a row (`fields_of`) and what a row a phone's
//! app changed makes of the item (`apply`), merged onto the item as kept
//! so what the phone can't hold (other apps' properties, alarms in full,
//! guests' answers, photos' types) stays.
//!
//! Times are milliseconds since the epoch, as the providers keep them.
//! Fields:
//!
//! - an event: `title`, `description`, `location`, `dtstart`, `dtend`,
//!   `allDay`, `tz` (empty: the device's), `url`, `rrule`, `rdate` and `exdate`
//!   (lists of times), `exrule` (written only: the series' EXRULEs, a line
//!   each; kept as they were whatever the phone does), `exruleDates`
//!   (written only: the times they leave out, for iOS), `status` (`TENTATIVE`, `CONFIRMED`, `CANCELLED`),
//!   `reminders` (minutes before), `organizer` and `attendees` (to show:
//!   not taken back), `exceptions` (changed or cancelled occurrences, each
//!   with its `recurrenceId` and the same fields);
//! - a task: `title`, `description`, `location`, `url`, `due`, `allDay`,
//!   `tz`, `priority`, `status` (OpenTasks': 0 to do, 1 under way, 2 done,
//!   3 cancelled), `completed`, `rrule`;
//! - a note: `summary`, `description`, `dtstart`, `journal` (about a day
//!   of its own, rather than dated the day it was made: jtx Board files it
//!   among journal entries, not notes), `categories`, `url`;
//! - a card: `name`, `emails`, `phones`, `org`, `title`, `note`,
//!   `addresses`, `birthday` (`YYYY-MM-DD` or `--MM-DD`), `nicknames`,
//!   `photo` (base64; empty for none, or one kept elsewhere).
use super::*;
use crate::sync::caldav::Journal;
use crate::sync::carddav::Card;
use crate::sync::ical::{self, Event};
use serde_json::{Value, json};

/// The most exceptions, reminders and list entries taken from a row.
const MAX_LIST: usize = 200;
/// How far past now, and how many, the times a series' EXRULEs leave out
/// are written as removed occurrences where only those can be kept.
const EXRULE_AHEAD: i64 = 2 * 366 * 86_400;
const MAX_EXRULE_DATES: usize = 1000;
/// The longest text taken of a field.
const MAX_TEXT: usize = 256 * 1024;
/// The largest photo taken, in octets of base64.
const MAX_PHOTO: usize = 2 * 1024 * 1024;

fn ms(seconds: i64) -> Value {
    if seconds == 0 {
        Value::Null
    } else {
        json!(seconds.saturating_mul(1000))
    }
}
fn seconds(v: &Value) -> i64 {
    v.as_i64().map(|m| m.div_euclid(1000)).unwrap_or(0)
}
fn text(v: &Value) -> String {
    let t = v.as_str().unwrap_or_default();
    let mut at = t.len().min(MAX_TEXT);
    while !t.is_char_boundary(at) {
        at -= 1;
    }
    t[..at].to_owned()
}
fn texts(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .take(MAX_LIST)
                .map(text)
                .map(|t| t.trim().to_owned())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default()
}
fn times(v: &Value) -> Vec<i64> {
    v.as_array()
        .map(|a| {
            a.iter()
                .take(MAX_LIST)
                .map(seconds)
                .filter(|t| *t != 0)
                .collect()
        })
        .unwrap_or_default()
}

/// The fields of item `text` of a collection holding `holds`; None where
/// it isn't one (a part the provider can't hold): a calendar's tasks (a
/// CalDAV calendar can keep both) aren't the phone's calendar's events.
pub fn fields_of(holds: Holds, text: &str) -> Option<Value> {
    match holds {
        Holds::Tasks => ical::parse_tasks(text)
            .into_iter()
            .next()
            .map(|t| task_fields(&t)),
        Holds::Calendar => {
            if !ical::parse_tasks(text).is_empty() {
                return None;
            }
            let events = ical::parse(text).events;
            let (series, overrides) = ical::files::grouped(events).into_iter().next()?;
            Some(event_fields(&series, &overrides))
        }
        Holds::Notes => crate::sync::caldav::parse_journal(text).map(|j| note_fields(&j)),
        Holds::Contacts => crate::sync::carddav::parse_vcards(text)
            .into_iter()
            .next()
            .map(|c| card_fields(&c)),
    }
}

fn tz_of(e: &Event) -> String {
    if e.all_day || (e.utc && e.tzid.is_empty()) {
        "UTC".into()
    } else {
        e.tzid.clone()
    }
}

fn event_times(e: &Event) -> Value {
    json!({
        "title": e.summary,
        "description": e.description,
        "location": e.location,
        "dtstart": ms(e.start),
        "dtend": ms(e.end.max(e.start)),
        "allDay": e.all_day,
        "tz": tz_of(e),
        "status": if e.cancelled { "CANCELLED".to_owned() } else { e.status.clone() },
    })
}

fn event_fields(series: &Event, overrides: &[Event]) -> Value {
    let mut v = event_times(series);
    v["url"] = json!(series.url);
    v["rrule"] = json!(series.recurrence);
    v["rdate"] = json!(series.rdates.iter().map(|t| t * 1000).collect::<Vec<_>>());
    v["exdate"] = json!(series.exdates.iter().map(|t| t * 1000).collect::<Vec<_>>());
    v["exrule"] = json!(series.exrules.join("\n"));
    // The times those rules leave out, for iOS, which has no EXRULE: from
    // the start to `EXRULE_AHEAD` past now.
    let until = chrono::Utc::now().timestamp() + EXRULE_AHEAD;
    v["exruleDates"] = json!(
        ical::exrule_starts(series, series.start, until, MAX_EXRULE_DATES)
            .iter()
            .map(|t| t * 1000)
            .collect::<Vec<_>>()
    );
    v["reminders"] = json!(
        series
            .alarms
            .iter()
            .filter(|a| **a >= 0)
            .map(|a| a / 60)
            .collect::<Vec<_>>()
    );
    v["organizer"] = json!(
        series
            .organizer
            .as_ref()
            .map(|o| o.email.clone())
            .unwrap_or_default()
    );
    v["attendees"] = json!(
        series
            .attendees
            .iter()
            .map(|a| json!({
                "email": a.email,
                "name": a.name,
                "status": a.status.map(|s| format!("{s:?}")).unwrap_or_default(),
            }))
            .collect::<Vec<_>>()
    );
    // The phone's RDATEs are times alone: a repeat of its own length goes
    // as an exception.
    v["exceptions"] = json!(
        ical::with_period_overrides(series, overrides)
            .iter()
            .filter_map(|o| {
                let mut x = event_times(o);
                x["recurrenceId"] = ms(o.recurrence_id?);
                x["cancelled"] = json!(o.cancelled);
                Some(x)
            })
            .collect::<Vec<_>>()
    );
    v
}

fn task_fields(t: &Event) -> Value {
    let status = if t.completed {
        2
    } else {
        match t.status.as_str() {
            "IN-PROCESS" => 1,
            "CANCELLED" => 3,
            _ => 0,
        }
    };
    json!({
        "title": t.summary,
        "description": t.description,
        "location": t.location,
        "url": t.url,
        "due": ms(t.start),
        "allDay": t.all_day,
        "tz": tz_of(t),
        "priority": t.priority,
        "status": status,
        "completed": ms(t.completed_at),
        "rrule": t.recurrence,
    })
}

/// Whether a note is a journal entry, about a day of its own, rather than
/// a note dated the day it was made (as Picacho dates its notes).
fn dated(j: &Journal) -> bool {
    let day = |t: i64| t.div_euclid(86_400);
    j.date != 0 && (j.created == 0 || day(j.date) != day(j.created))
}

fn note_fields(j: &Journal) -> Value {
    json!({
        "summary": j.summary,
        "description": j.description,
        "journal": dated(j),
        "dtstart": ms(j.date),
        "categories": j.categories,
        "url": j.url,
    })
}

fn card_fields(c: &Card) -> Value {
    let photo = c
        .photo
        .strip_prefix("data:")
        .and_then(|d| d.split_once(";base64,"))
        .map(|(_, b)| b.to_owned())
        .unwrap_or_default();
    json!({
        "name": c.name,
        "emails": c.emails,
        "phones": c.phones,
        "org": c.org,
        "title": c.title,
        "note": c.note,
        "addresses": c.addresses,
        "birthday": c.birthday,
        "nicknames": c.nicknames,
        "photo": photo,
    })
}

/// Item text made of `fields`, merged onto `base` (the item as Picacho
/// keeps it) where there is one, else new.
pub fn apply(holds: Holds, base: Option<&str>, fields: &Value) -> Result<String> {
    match holds {
        Holds::Calendar | Holds::Tasks => {
            let base_task = base.and_then(|b| ical::parse_tasks(b).into_iter().next());
            let is_task = base_task.is_some()
                || holds == Holds::Tasks
                || (base.is_none() && fields.get("due").is_some());
            if is_task {
                Ok(apply_task(base_task, fields))
            } else {
                let base = base.and_then(|b| {
                    ical::files::grouped(ical::parse(b).events)
                        .into_iter()
                        .next()
                });
                Ok(apply_event(base, fields))
            }
        }
        Holds::Notes => Ok(apply_note(
            base.and_then(crate::sync::caldav::parse_journal),
            fields,
        )),
        Holds::Contacts => apply_card(
            base.and_then(|b| crate::sync::carddav::parse_vcards(b).into_iter().next()),
            fields,
        ),
    }
}

fn new_uid() -> String {
    format!("{}@picacho", uuid::Uuid::new_v4())
}

/// An event's times and words from `f`, onto `e`.
fn apply_times(e: &mut Event, f: &Value) {
    e.summary = text(&f["title"]);
    e.description = text(&f["description"]);
    e.location = text(&f["location"]);
    e.all_day = f["allDay"].as_bool().unwrap_or(false);
    e.start = seconds(&f["dtstart"]);
    let end = seconds(&f["dtend"]);
    e.end = if end > e.start {
        end
    } else if e.all_day {
        e.start + 86_400
    } else {
        e.start
    };
    let tz = text(&f["tz"]);
    if e.all_day || tz == "UTC" || tz.is_empty() {
        e.tzid.clear();
        e.utc = !e.floating || e.all_day;
    } else if tz.len() <= 64 && !tz.chars().any(char::is_control) {
        e.tzid = tz;
        e.utc = false;
    }
    match f["status"].as_str().unwrap_or_default() {
        "CANCELLED" => e.cancelled = true,
        s @ ("TENTATIVE" | "CONFIRMED") => {
            e.cancelled = false;
            e.status = s.to_owned();
        }
        _ => e.cancelled = false,
    }
    e.source.clear();
}

fn apply_event(base: Option<(Event, Vec<Event>)>, f: &Value) -> String {
    let (mut series, overrides) = base.unwrap_or_else(|| {
        (
            Event {
                uid: new_uid(),
                utc: true,
                ..Default::default()
            },
            Vec::new(),
        )
    });
    apply_times(&mut series, f);
    if let Some(url) = f.get("url") {
        series.url = text(url);
    }
    series.sequence = series.sequence.saturating_add(1);
    series.recurrence = text(&f["rrule"])
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    series.rdates = times(&f["rdate"]);
    series.exdates = times(&f["exdate"]);
    let rdates = &series.rdates;
    series.rdate_periods.retain(|(s, _)| rdates.contains(s));
    if let Some(reminders) = f["reminders"].as_array() {
        series.alarms = reminders
            .iter()
            .take(MAX_LIST)
            .filter_map(Value::as_i64)
            .filter(|m| (0..=40_320).contains(m))
            .map(|m| m * 60)
            .collect();
    }
    let mut kept = Vec::new();
    for x in f["exceptions"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_LIST)
    {
        let rid = seconds(&x["recurrenceId"]);
        if rid == 0 {
            continue;
        }
        if x["cancelled"].as_bool().unwrap_or(false) || x["status"] == "CANCELLED" {
            if !series.exdates.contains(&rid) {
                series.exdates.push(rid);
            }
            continue;
        }
        let mut o = overrides
            .iter()
            .find(|o| o.recurrence_id == Some(rid))
            .cloned()
            .unwrap_or_else(|| Event {
                uid: series.uid.clone(),
                recurrence_id: Some(rid),
                utc: series.utc,
                floating: series.floating,
                ..Default::default()
            });
        apply_times(&mut o, x);
        o.uid = series.uid.clone();
        kept.push(o);
    }
    if series.recurrence.is_empty() && series.rdates.is_empty() {
        kept.clear();
        series.exdates.clear();
    }
    ical::to_store_all(&series, &kept)
}

fn apply_task(base: Option<Event>, f: &Value) -> String {
    let mut t = base.unwrap_or_else(|| Event {
        uid: new_uid(),
        task: true,
        utc: true,
        ..Default::default()
    });
    let before = (
        t.location.clone(),
        t.recurrence.clone(),
        t.url.clone(),
        t.tzid.clone(),
    );
    t.task = true;
    t.summary = text(&f["title"]);
    t.description = text(&f["description"]);
    t.location = text(&f["location"]);
    t.url = text(&f["url"]);
    t.all_day = f["allDay"].as_bool().unwrap_or(false);
    t.start = seconds(&f["due"]);
    t.end = t.start;
    let tz = text(&f["tz"]);
    if t.all_day || tz == "UTC" || tz.is_empty() {
        t.tzid.clear();
    } else if tz.len() <= 64 {
        t.tzid = tz;
    }
    t.priority = f["priority"].as_u64().unwrap_or(0).min(9) as u8;
    let status = f["status"].as_i64().unwrap_or(0);
    t.completed = status == 2;
    t.status = match status {
        1 => "IN-PROCESS",
        2 => "COMPLETED",
        3 => "CANCELLED",
        _ => "NEEDS-ACTION",
    }
    .to_owned();
    t.completed_at = if t.completed {
        Some(seconds(&f["completed"]))
            .filter(|c| *c != 0)
            .unwrap_or_else(|| chrono::Utc::now().timestamp())
    } else {
        0
    };
    t.recurrence = text(&f["rrule"])
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    t.sequence = t.sequence.saturating_add(1);
    // What its source is written back from doesn't hold these: written
    // from its fields (and what's kept of the rest) where they changed.
    if before
        != (
            t.location.clone(),
            t.recurrence.clone(),
            t.url.clone(),
            t.tzid.clone(),
        )
    {
        t.source.clear();
    }
    ical::task_to_store(&t)
}

fn apply_note(base: Option<Journal>, f: &Value) -> String {
    let now = chrono::Utc::now().timestamp();
    let mut j = base.unwrap_or_else(|| Journal {
        uid: new_uid(),
        created: now,
        ..Default::default()
    });
    j.summary = text(&f["summary"]);
    j.description = text(&f["description"]);
    j.categories = texts(&f["categories"]);
    j.url = text(&f["url"]);
    let date = seconds(&f["dtstart"]);
    if date != 0 {
        j.date = date;
    }
    j.modified = now.max(j.modified + 1);
    j.sequence = j.sequence.saturating_add(1);
    crate::sync::caldav::journal_text(&j, now)
}

fn apply_card(base: Option<Card>, f: &Value) -> Result<String> {
    let mut c = base.unwrap_or_else(|| Card {
        uid: new_uid(),
        ..Default::default()
    });
    c.name = text(&f["name"]).trim().to_owned();
    c.emails = texts(&f["emails"]);
    c.phones = texts(&f["phones"]);
    c.org = text(&f["org"]);
    c.title = text(&f["title"]);
    c.note = text(&f["note"]);
    c.addresses = texts(&f["addresses"]);
    c.nicknames = texts(&f["nicknames"]);
    let birthday = text(&f["birthday"]);
    c.birthday =
        if birthday.len() <= 10 && birthday.chars().all(|ch| ch.is_ascii_digit() || ch == '-') {
            birthday
        } else {
            String::new()
        };
    let photo = text(&f["photo"]);
    if !photo.is_empty()
        && photo.len() <= MAX_PHOTO
        && photo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+/=\n\r".contains(&b))
    {
        let kind = if photo.starts_with("iVBOR") {
            "png"
        } else {
            "jpeg"
        };
        c.photo = format!(
            "data:image/{kind};base64,{}",
            photo.replace(['\n', '\r'], "")
        );
    } else if photo.is_empty() && c.photo.starts_with("data:") {
        // Removed on the phone (one kept elsewhere, by address, stays).
        c.photo.clear();
    }
    ensure!(
        !c.name.is_empty() || !c.emails.is_empty() || !c.phones.is_empty(),
        t!("manage-contacts-give-the-contact-a-name-or")
    );
    Ok(crate::sync::carddav::write_vcard(&c))
}
