//! Items as iOS's EventKit and Contacts hold them, and back. Built on the
//! fields Android's side uses (`android_rows`), so merging onto the item
//! as Picacho keeps it and writing it go the same way: what iOS can't hold
//! (other apps' properties, a rule's parts EventKit lacks, removed
//! occurrences, a contact's note) comes from the kept item.
//!
//! Times are milliseconds since the epoch. An all-day time is midnight UTC
//! of its date; the Swift side puts it at the date's local midnight.
//! Fields:
//!
//! - an event: `title`, `notes`, `location`, `url`, `start`, `end`,
//!   `allDay`, `tz` (empty: floating), `alarms` (minutes before), `rule`,
//!   `exdates` (occurrences removed, and those the series' EXRULEs leave
//!   out, which EventKit can't hold as a rule: written, never read back, as
//!   EventKit doesn't tell them), `exceptions` (changed occurrences, each its
//!   `occurrence`, the time it replaces, and `title`, `notes`, `location`,
//!   `start`, `end`, `allDay`). Read back, a repeating event also gives
//!   `occurrences`, the times it happens on in `occurrenceWindow` (`start`,
//!   `end`): one Picacho expects there that iOS no longer has was removed
//!   there (`removed_occurrences`);
//! - a reminder: `title`, `notes`, `location`, `url`, `due`, `allDay`, `tz`,
//!   `priority` (0 to 9, as iCalendar's), `completed`, `completedAt`,
//!   `rule`;
//! - a contact: `given`, `family`, `org`, `title`, `emails`, `phones`,
//!   `addresses` (one line each), `birthday` (`YYYY-MM-DD` or `--MM-DD`),
//!   `nickname`, `note` (written and read only by a build with Apple's
//!   contact notes entitlement), `photo` (base64).
//!
//! A rule: `freq` (`daily`, `weekly`, `monthly`, `yearly`), `interval`,
//! `count` (0: none), `until` (a time or null), `days` (each `day`, 1 for
//! Sunday to 7, as EKWeekday, and `week`, 0 for every one), `monthDays`,
//! `months`, `setPositions`. A rule EventKit can't hold is null.
// Called by the Swift side's bridge alone.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use super::android_bridge::rows;
use super::dav_server::Holds;
use crate::sync::ical::{self, Rule};
use serde_json::{Value, json};

/// The most occurrences taken as removed in iOS at once; more is more
/// likely EventKit expanding the rule otherwise than the person removing
/// each, and nothing is taken.
const MOST_REMOVED_OCCURRENCES: usize = 5;

/// The fields of item `text` as iOS holds them, for a collection holding
/// `holds`; None where iOS doesn't take it (notes; a calendar's tasks).
pub fn fields_of(holds: Holds, text: &str) -> Option<Value> {
    let f = rows::fields_of(holds, text)?;
    Some(match holds {
        Holds::Calendar => event_to_ios(&f),
        Holds::Tasks => task_to_ios(&f),
        Holds::Contacts => card_to_ios(&f),
        Holds::Notes => return None,
    })
}

/// Android's fields of an item changed on iOS (`ios`), over those of the
/// item as kept (`base`), so what iOS doesn't hold stays.
pub fn from_ios(holds: Holds, ios: &Value, base: Option<&str>) -> Value {
    let fields = base
        .and_then(|b| rows::fields_of(holds, b))
        .unwrap_or_else(|| json!({}));
    match holds {
        Holds::Calendar => {
            let removed = base
                .map(|b| removed_occurrences(ios, b))
                .unwrap_or_default();
            let mut f = event_from_ios(ios, fields);
            if !removed.is_empty() {
                let mut all = f["exdate"].as_array().cloned().unwrap_or_default();
                all.extend(removed.iter().map(|t| json!(t)));
                f["exdate"] = json!(all);
                if let Some(x) = f["exceptions"].as_array_mut() {
                    x.retain(|x| !removed.iter().any(|t| x["recurrenceId"] == json!(t)));
                }
            }
            f
        }
        Holds::Tasks => task_from_ios(ios, fields),
        Holds::Contacts => card_from_ios(ios, fields),
        Holds::Notes => fields,
    }
}

/// The occurrences (milliseconds) of repeating event `base` removed in iOS:
/// those Picacho expects in the `occurrenceWindow` iOS read, a day in from
/// its ends, that its `occurrences` lack. Nothing where iOS changed the
/// rule, can't hold it, or has an occurrence Picacho doesn't expect (it
/// expands the rule otherwise), nor where too many are missing.
pub fn removed_occurrences(ios: &Value, base: &str) -> Vec<i64> {
    let (Some(seen), Some(window)) = (
        ios.get("occurrences").and_then(Value::as_array),
        ios.get("occurrenceWindow"),
    ) else {
        return Vec::new();
    };
    let Some((series, overrides)) = ical::files::grouped(ical::parse(base).events)
        .into_iter()
        .next()
    else {
        return Vec::new();
    };
    if series.recurrence.is_empty()
        || !representable(&series.recurrence)
        || ios.get("rule") != Some(&rule_to_ios(&series.recurrence))
    {
        return Vec::new();
    }
    const DAY: i64 = 86_400;
    let (Some(from), Some(to)) = (window["start"].as_i64(), window["end"].as_i64()) else {
        return Vec::new();
    };
    let (from, to) = (from.div_euclid(1000) + DAY, to.div_euclid(1000) - DAY);
    if to <= from {
        return Vec::new();
    }
    let expected: std::collections::BTreeSet<i64> =
        ical::occurrences(&series, &overrides, from, to)
            .iter()
            .map(|o| o.recurrence_id.unwrap_or(o.start))
            .filter(|t| (from..to).contains(t))
            .collect();
    let there: std::collections::BTreeSet<i64> = seen
        .iter()
        .filter_map(Value::as_i64)
        .map(|ms| ms.div_euclid(1000))
        .filter(|t| (from..to).contains(t))
        .collect();
    if !there.is_subset(&expected) {
        return Vec::new();
    }
    let missing: Vec<i64> = expected.difference(&there).map(|t| t * 1000).collect();
    if missing.len() > MOST_REMOVED_OCCURRENCES {
        return Vec::new();
    }
    missing
}

/// Copies `ios[from]`, where iOS gave it, to `f[to]`.
fn take(f: &mut Value, to: &str, ios: &Value, from: &str) {
    if let Some(v) = ios.get(from) {
        f[to] = v.clone();
    }
}

fn event_to_ios(f: &Value) -> Value {
    let mut exdates: Vec<Value> = f["exdate"].as_array().cloned().unwrap_or_default();
    // EventKit has no EXRULE: the times the rules leave out, one by one.
    for t in f["exruleDates"].as_array().into_iter().flatten() {
        if !exdates.contains(t) {
            exdates.push(t.clone());
        }
    }
    let mut exceptions = Vec::new();
    for x in f["exceptions"].as_array().into_iter().flatten() {
        if x["cancelled"].as_bool().unwrap_or(false) || x["status"] == "CANCELLED" {
            if !exdates.contains(&x["recurrenceId"]) {
                exdates.push(x["recurrenceId"].clone());
            }
            continue;
        }
        exceptions.push(json!({
            "occurrence": x["recurrenceId"],
            "title": x["title"],
            "notes": x["description"],
            "location": x["location"],
            "start": x["dtstart"],
            "end": x["dtend"],
            "allDay": x["allDay"],
        }));
    }
    json!({
        "title": f["title"],
        "notes": f["description"],
        "location": f["location"],
        "url": f["url"],
        "start": f["dtstart"],
        "end": f["dtend"],
        "allDay": f["allDay"],
        "tz": f["tz"],
        "alarms": f["reminders"],
        "rule": rule_to_ios(f["rrule"].as_str().unwrap_or_default()),
        "exdates": exdates,
        "exceptions": exceptions,
    })
}

fn event_from_ios(ios: &Value, mut f: Value) -> Value {
    take(&mut f, "title", ios, "title");
    take(&mut f, "description", ios, "notes");
    take(&mut f, "location", ios, "location");
    take(&mut f, "url", ios, "url");
    take(&mut f, "dtstart", ios, "start");
    take(&mut f, "dtend", ios, "end");
    take(&mut f, "allDay", ios, "allDay");
    take(&mut f, "tz", ios, "tz");
    take(&mut f, "reminders", ios, "alarms");
    let all_day = f["allDay"].as_bool().unwrap_or(false);
    if let Some(rule) = ios.get("rule") {
        f["rrule"] = json!(rule_from_ios(
            rule,
            f["rrule"].as_str().unwrap_or_default(),
            all_day
        ));
    }
    if let Some(dates) = ios.get("exdates").and_then(Value::as_array) {
        let mut all = f["exdate"].as_array().cloned().unwrap_or_default();
        for d in dates {
            if !all.contains(d) {
                all.push(d.clone());
            }
        }
        f["exdate"] = json!(all);
    }
    if let Some(changed) = ios.get("exceptions").and_then(Value::as_array) {
        let tz = f["tz"].clone();
        let mut out: Vec<Value> = changed
            .iter()
            .filter(|x| x["occurrence"].as_i64().is_some_and(|t| t != 0))
            .map(|x| {
                json!({
                    "recurrenceId": x["occurrence"],
                    "title": x["title"],
                    "description": x["notes"],
                    "location": x["location"],
                    "dtstart": x["start"],
                    "dtend": x["end"],
                    "allDay": x["allDay"],
                    "tz": tz,
                })
            })
            .collect();
        // Those iOS didn't tell of stay: outside the dates the Swift side
        // read, or removed there (EventKit doesn't tell those apart).
        for x in f["exceptions"].as_array().into_iter().flatten() {
            if !out.iter().any(|o| o["recurrenceId"] == x["recurrenceId"]) {
                out.push(x.clone());
            }
        }
        f["exceptions"] = json!(out);
    }
    f
}

fn task_to_ios(f: &Value) -> Value {
    json!({
        "title": f["title"],
        "notes": f["description"],
        "location": f["location"],
        "url": f["url"],
        "due": f["due"],
        "allDay": f["allDay"],
        "tz": f["tz"],
        "priority": f["priority"],
        "completed": f["status"] == 2,
        "completedAt": f["completed"],
        "rule": rule_to_ios(f["rrule"].as_str().unwrap_or_default()),
    })
}

fn task_from_ios(ios: &Value, mut f: Value) -> Value {
    take(&mut f, "title", ios, "title");
    take(&mut f, "description", ios, "notes");
    take(&mut f, "location", ios, "location");
    take(&mut f, "url", ios, "url");
    take(&mut f, "due", ios, "due");
    take(&mut f, "allDay", ios, "allDay");
    take(&mut f, "tz", ios, "tz");
    take(&mut f, "priority", ios, "priority");
    take(&mut f, "completed", ios, "completedAt");
    if let Some(done) = ios.get("completed").and_then(Value::as_bool) {
        // Reminders has done and not done: under way and cancelled stay
        // while it isn't done.
        let was = f["status"].as_i64().unwrap_or(0);
        f["status"] = json!(match (done, was) {
            (true, _) => 2,
            (false, 2) => 0,
            (false, s) => s,
        });
    }
    if let Some(rule) = ios.get("rule") {
        let all_day = f["allDay"].as_bool().unwrap_or(false);
        f["rrule"] = json!(rule_from_ios(
            rule,
            f["rrule"].as_str().unwrap_or_default(),
            all_day
        ));
    }
    f
}

/// A name as given and family name, the family name last, as Picacho
/// writes vCard's N.
fn split_name(name: &str) -> (String, String) {
    match name.trim().rsplit_once(' ') {
        Some((g, f)) => (g.trim().to_owned(), f.to_owned()),
        None => (name.trim().to_owned(), String::new()),
    }
}

fn card_to_ios(f: &Value) -> Value {
    let (given, family) = split_name(f["name"].as_str().unwrap_or_default());
    json!({
        "given": given,
        "family": family,
        "org": f["org"],
        "title": f["title"],
        "emails": f["emails"],
        "phones": f["phones"],
        "addresses": f["addresses"],
        "birthday": f["birthday"],
        "nickname": f["nicknames"].get(0).cloned().unwrap_or_else(|| json!("")),
        "note": f["note"],
        "photo": f["photo"],
    })
}

fn card_from_ios(ios: &Value, mut f: Value) -> Value {
    if ios.get("given").is_some() || ios.get("family").is_some() {
        let part = |k: &str| ios[k].as_str().unwrap_or_default().trim().to_owned();
        let name = [part("given"), part("family")]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        f["name"] = json!(name);
    }
    take(&mut f, "org", ios, "org");
    take(&mut f, "title", ios, "title");
    take(&mut f, "emails", ios, "emails");
    take(&mut f, "phones", ios, "phones");
    take(&mut f, "addresses", ios, "addresses");
    take(&mut f, "birthday", ios, "birthday");
    take(&mut f, "photo", ios, "photo");
    take(&mut f, "note", ios, "note");
    if let Some(nick) = ios.get("nickname").and_then(Value::as_str) {
        // iOS holds one; the others stay.
        let mut all: Vec<Value> = f["nicknames"].as_array().cloned().unwrap_or_default();
        if !all.is_empty() {
            all.remove(0);
        }
        if !nick.trim().is_empty() {
            all.insert(0, json!(nick.trim()));
        }
        f["nicknames"] = json!(all);
    }
    f
}

/// Whether EventKit's EKRecurrenceRule can hold rule `text`.
fn representable(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    Rule::parse(text).is_some()
        && ![
            "BYHOUR",
            "BYMINUTE",
            "BYSECOND",
            "BYYEARDAY",
            "BYWEEKNO",
            "RSCALE=",
        ]
        .iter()
        .any(|k| upper.contains(k))
}

/// Rule `text` (an RRULE's value) as iOS holds it; null for none, or one
/// it can't hold.
pub fn rule_to_ios(text: &str) -> Value {
    if text.trim().is_empty() || !representable(text) {
        return Value::Null;
    }
    let Some(r) = Rule::parse(text) else {
        return Value::Null;
    };
    json!({
        "freq": r.freq.to_ascii_lowercase(),
        "interval": r.interval.max(1),
        "count": r.count.unwrap_or(0),
        "until": r.until.map(|t| t.saturating_mul(1000)),
        "days": r.by_day.iter().map(|(n, d)| json!({
            "day": d.number_from_sunday(),
            "week": n,
        })).collect::<Vec<_>>(),
        "monthDays": r.by_month_day,
        "months": r.by_month,
        "setPositions": r.by_set_pos,
    })
}

const DAYS: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

/// A rule iOS gave (`v`) as an RRULE's value: `kept`, the item's own,
/// where it says the same (or where iOS couldn't hold it and gave none),
/// else written from iOS's.
pub fn rule_from_ios(v: &Value, kept: &str, all_day: bool) -> String {
    if v.is_null() {
        // A rule EventKit can't hold was never written there.
        return if representable(kept) {
            String::new()
        } else {
            kept.to_owned()
        };
    }
    if !kept.is_empty() && rule_to_ios(kept) == *v {
        return kept.to_owned();
    }
    let freq = v["freq"].as_str().unwrap_or_default().to_ascii_uppercase();
    if !matches!(freq.as_str(), "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY") {
        return String::new();
    }
    let mut parts = vec![format!("FREQ={freq}")];
    let interval = v["interval"].as_u64().unwrap_or(1);
    if interval > 1 {
        parts.push(format!("INTERVAL={}", interval.min(1000)));
    }
    let count = v["count"].as_u64().unwrap_or(0);
    if count > 0 {
        parts.push(format!("COUNT={}", count.min(100_000)));
    } else if let Some(until) = v["until"]
        .as_i64()
        .and_then(|ms| chrono::DateTime::from_timestamp(ms.div_euclid(1000), 0))
    {
        let until = if all_day {
            until.format("%Y%m%d").to_string()
        } else {
            until.format("%Y%m%dT%H%M%SZ").to_string()
        };
        parts.push(format!("UNTIL={until}"));
    }
    let numbers = |key: &str, lo: i64, hi: i64| -> Vec<String> {
        v[key]
            .as_array()
            .into_iter()
            .flatten()
            .take(64)
            .filter_map(Value::as_i64)
            .filter(|n| *n != 0 && (lo..=hi).contains(n))
            .map(|n| n.to_string())
            .collect()
    };
    let days: Vec<String> = v["days"]
        .as_array()
        .into_iter()
        .flatten()
        .take(64)
        .filter_map(|d| {
            let day = d["day"].as_u64().filter(|d| (1..=7).contains(d))?;
            let week = d["week"].as_i64().unwrap_or(0).clamp(-53, 53);
            let code = DAYS[day as usize - 1];
            Some(if week == 0 {
                code.to_owned()
            } else {
                format!("{week}{code}")
            })
        })
        .collect();
    for (key, list) in [
        ("BYDAY", days),
        ("BYMONTHDAY", numbers("monthDays", -31, 31)),
        ("BYMONTH", numbers("months", 1, 12)),
        ("BYSETPOS", numbers("setPositions", -366, 366)),
    ] {
        if !list.is_empty() {
            parts.push(format!("{key}={}", list.join(",")));
        }
    }
    parts.join(";")
}
