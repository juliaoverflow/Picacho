//! Exchange calendars, contacts and the organization's directory through
//! Microsoft Graph, for an Outlook account that uses it: what CalDAV and
//! CardDAV are for other servers.
//!
//! Events are read as they happen in the range shown (`calendarView`). A
//! repeating event is kept as its series: the series' own event (with its
//! repeat rule as an RRULE, in its own time zone), the occurrences changed
//! on their own (overrides, by their original start), and those cancelled
//! (EXDATE: expected by the rule, but not at Exchange). Changing a series,
//! one occurrence or deleting one changes just that at Exchange. Times are
//! asked for in UTC. Exchange sends invitations, updates and
//! cancellations itself for events with guests.
use super::{Session, graph_time};
use crate::sync::carddav::Card;
use crate::sync::ical::{Attendee, Event, FreeBusy, PartStat};
use crate::sync::rest::escape;
use anyhow::{Context, Result};
use serde_json::{Value, json};

/// What an event read for the calendar shows.
const EVENT_SELECT: &str = "id,iCalUId,subject,body,bodyPreview,start,end,isAllDay,location,organizer,attendees,isCancelled,isReminderOn,reminderMinutesBeforeStart,categories,sensitivity,type,seriesMasterId,showAs,originalStart,originalStartTimeZone,recurrence";
/// Asks for times in UTC and text bodies.
const PREFER: &str = "outlook.timezone=\"UTC\", outlook.body-content-type=\"text\"";
/// Where an occurrence keeps its id at Exchange, in `Event::kept`.
const GRAPH_ID: &str = "X-PICACHO-GRAPH-ID:";
/// How far an occurrence may be from where its rule puts it and still be
/// that one (a daylight saving hour, with room).
const SLACK: i64 = 2 * 3600;
/// What a contact read shows.
const CONTACT_SELECT: &str = "id,displayName,emailAddresses,businessPhones,homePhones,mobilePhone,companyName,jobTitle,personalNotes,birthday,nickName,businessHomePage,changeKey,categories,profession,homeAddress,businessAddress,otherAddress";
/// The named property (in PS_PUBLIC_STRINGS) a card's further properties
/// Exchange has no field for are kept in (`fields::Extras`).
pub const EXTRAS_PROPERTY: &str = "String {00020329-0000-0000-C000-000000000046} Name PicachoCard";
/// `$expand` reading `EXTRAS_PROPERTY` with a contact, escaped for a URL.
const EXPAND_EXTRAS: &str = "singleValueExtendedProperties($filter=id%20eq%20%27String%20%7B00020329-0000-0000-C000-000000000046%7D%20Name%20PicachoCard%27)";

/// A calendar: (id, name, whether it can be written, colour, the default).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphCalendar {
    pub id: String,
    pub name: String,
    pub writable: bool,
    pub color: String,
    pub default: bool,
    /// The account may share it (`canShare`): its own, not one shared
    /// with it.
    pub can_share: bool,
}

/// An event as read: the event (a series' own, for a repeating one), the
/// occurrences changed on their own, its calendar, its id and version.
#[derive(Clone, Debug, Default)]
pub struct GraphEvent {
    pub event: Event,
    pub overrides: Vec<Event>,
    pub calendar: String,
    pub id: String,
    pub etag: String,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}
/// A `dateTimeTimeZone` asked for in UTC, as Unix seconds.
/// The time over `from`..`to` outside a schedule's `workingHours` (its
/// days, start and end times, in its zone: an IANA or Windows name).
/// Empty where they aren't given or their zone isn't known.
fn working_hours_away(hours: &Value, from: i64, to: i64) -> Vec<(i64, i64)> {
    use chrono::TimeZone;
    let Some(zone) = crate::sync::ical::iana_zone(&text(&hours["timeZone"]["name"]))
        .and_then(|z| z.parse::<chrono_tz::Tz>().ok())
    else {
        return Vec::new();
    };
    // "08:00:00.0000000": minutes after midnight.
    let minutes = |v: &Value| {
        let t = v.as_str()?;
        let mut parts = t.split(':');
        let h: u32 = parts.next()?.parse().ok()?;
        let m: u32 = parts.next()?.parse().ok()?;
        Some(h * 60 + m)
    };
    let (Some(start), Some(end)) = (minutes(&hours["startTime"]), minutes(&hours["endTime"]))
    else {
        return Vec::new();
    };
    let days = hours["daysOfWeek"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d.as_str()?.parse::<chrono::Weekday>().ok())
        .collect();
    crate::sync::ical::away_from_work(
        from,
        to,
        &[crate::sync::ical::WorkWeek { days, start, end }],
        |t| {
            zone.from_local_datetime(&t)
                .earliest()
                .map(|d| d.timestamp())
        },
    )
}

fn utc(v: &Value) -> i64 {
    let date = v["dateTime"].as_str().unwrap_or_default();
    let date = date.split('.').next().unwrap_or(date);
    chrono::NaiveDateTime::parse_from_str(date, "%Y-%m-%dT%H:%M:%S")
        .map_or(0, |d| d.and_utc().timestamp())
}
fn date_time(at: i64) -> Value {
    json!({"dateTime": graph_time(at).trim_end_matches('Z'), "timeZone": "UTC"})
}
fn status(response: &str) -> Option<PartStat> {
    Some(match response {
        "accepted" | "organizer" => PartStat::Accepted,
        "tentativelyAccepted" => PartStat::Tentative,
        "declined" => PartStat::Declined,
        "notResponded" | "none" => PartStat::NeedsAction,
        _ => return None,
    })
}
fn person(v: &Value) -> Attendee {
    Attendee {
        email: text(&v["emailAddress"]["address"]),
        name: text(&v["emailAddress"]["name"]),
        status: status(v["status"]["response"].as_str().unwrap_or_default()),
        ..Default::default()
    }
}

/// An event as Exchange describes it, as an event here.
pub fn event_of(v: &Value) -> Event {
    let all_day = v["isAllDay"].as_bool().unwrap_or(false);
    Event {
        uid: v["iCalUId"]
            .as_str()
            .filter(|u| !u.is_empty())
            .map_or_else(|| text(&v["id"]), str::to_owned),
        summary: text(&v["subject"]),
        location: text(&v["location"]["displayName"]),
        description: if v["body"]["contentType"].as_str() == Some("text") {
            text(&v["body"]["content"]).trim().to_owned()
        } else {
            text(&v["bodyPreview"])
        },
        start: utc(&v["start"]),
        end: utc(&v["end"]),
        all_day,
        utc: !all_day,
        organizer: v["organizer"]["emailAddress"]["address"]
            .as_str()
            .map(|_| person(&v["organizer"])),
        attendees: v["attendees"]
            .as_array()
            .into_iter()
            .flatten()
            .map(person)
            .collect(),
        cancelled: v["isCancelled"].as_bool().unwrap_or(false),
        alarms: if v["isReminderOn"].as_bool().unwrap_or(false) {
            vec![v["reminderMinutesBeforeStart"].as_i64().unwrap_or(15) * 60]
        } else {
            Vec::new()
        },
        categories: v["categories"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        class: match v["sensitivity"].as_str() {
            Some("private") => "PRIVATE".into(),
            Some("confidential") => "CONFIDENTIAL".into(),
            _ => String::new(),
        },
        status: if v["isCancelled"].as_bool() == Some(true) {
            "CANCELLED".into()
        } else {
            "CONFIRMED".into()
        },
        kept: shown_as(v["showAs"].as_str().unwrap_or_default()),
        ..Default::default()
    }
}

/// Exchange's `showAs` as the lines an iCalendar event says it with:
/// TRANSP, and Outlook's own busy status, which keeps tentative, away and
/// working elsewhere apart (written back as they were, `show_as`).
fn shown_as(show_as: &str) -> String {
    let (transp, status) = match show_as {
        "free" => ("TRANSPARENT", "FREE"),
        "tentative" => ("OPAQUE", "TENTATIVE"),
        "busy" => ("OPAQUE", "BUSY"),
        "oof" => ("OPAQUE", "OOF"),
        "workingElsewhere" => ("OPAQUE", "WORKINGELSEWHERE"),
        _ => return String::new(),
    };
    format!("TRANSP:{transp}\r\nX-MICROSOFT-CDO-BUSYSTATUS:{status}\r\n")
}

/// An event's TRANSP (and Outlook's busy status) as Exchange's `showAs`:
/// free when transparent, else the busy status it was read with, else
/// busy. `None` where it says neither.
fn show_as(e: &Event) -> Option<&'static str> {
    let free = e.transparency()?;
    if free {
        return Some("free");
    }
    let status = e
        .kept
        .split("\r\n")
        .find_map(|l| {
            let (name, value) = l.split_once(':')?;
            name.eq_ignore_ascii_case("X-MICROSOFT-CDO-BUSYSTATUS")
                .then(|| value.trim().to_ascii_uppercase())
        })
        .unwrap_or_default();
    Some(match status.as_str() {
        "TENTATIVE" => "tentative",
        "OOF" => "oof",
        "WORKINGELSEWHERE" => "workingElsewhere",
        _ => "busy",
    })
}

/// An event here as Exchange takes it. `new` events may repeat (from the
/// RRULE); an occurrence or a single event is changed as it is.
pub fn event_json(e: &Event, new: bool) -> Value {
    let mut v = json!({
        "subject": e.summary,
        "body": {"contentType": "text", "content": e.description},
        "location": {"displayName": e.location},
        "isAllDay": e.all_day,
        "start": date_time(e.start),
        "end": date_time(if e.end > e.start { e.end } else { e.start + if e.all_day { 86_400 } else { 3_600 } }),
        "attendees": e.attendees.iter().map(|a| json!({
            "emailAddress": {"address": a.email, "name": a.name},
            "type": "required",
        })).collect::<Vec<_>>(),
        "categories": e.categories,
        "isReminderOn": !e.alarms.is_empty(),
    });
    if let Some(before) = e.alarms.first() {
        v["reminderMinutesBeforeStart"] = (before / 60).max(0).into();
    }
    if let Some(show_as) = show_as(e) {
        v["showAs"] = show_as.into();
    }
    if new && let Some(r) = recurrence(&e.recurrence, e.start) {
        v["recurrence"] = r;
    }
    v
}

/// An RRULE as Exchange's repeat pattern, where Exchange can say it: daily,
/// weekly (on days), monthly (on a day, or the nth weekday) and yearly,
/// every so often, until a date or a number of times.
pub fn recurrence(rrule: &str, start: i64) -> Option<Value> {
    if rrule.trim().is_empty() {
        return None;
    }
    let parts: std::collections::HashMap<String, String> = rrule
        .trim()
        .trim_start_matches("RRULE:")
        .split(';')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.to_ascii_uppercase(), v.to_owned()))
        .collect();
    let day_name = |d: &str| -> Option<&'static str> {
        Some(
            match d.trim_start_matches(|c: char| c == '-' || c == '+' || c.is_ascii_digit()) {
                "MO" => "monday",
                "TU" => "tuesday",
                "WE" => "wednesday",
                "TH" => "thursday",
                "FR" => "friday",
                "SA" => "saturday",
                "SU" => "sunday",
                _ => return None,
            },
        )
    };
    let first = chrono::DateTime::from_timestamp(start, 0)?;
    let interval: i64 = parts
        .get("INTERVAL")
        .and_then(|i| i.parse().ok())
        .unwrap_or(1);
    let days: Vec<&str> = parts
        .get("BYDAY")
        .map(|d| d.split(',').filter_map(day_name).collect())
        .unwrap_or_default();
    use chrono::Datelike as _;
    let pattern = match parts.get("FREQ")?.as_str() {
        "DAILY" => json!({"type": "daily", "interval": interval}),
        "WEEKLY" => {
            let days = if days.is_empty() {
                vec![first.weekday().to_string().to_lowercase()]
            } else {
                days.iter().map(|d| d.to_string()).collect()
            };
            let days: Vec<String> = days
                .into_iter()
                .map(|d| match d.as_str() {
                    "mon" => "monday".into(),
                    "tue" => "tuesday".into(),
                    "wed" => "wednesday".into(),
                    "thu" => "thursday".into(),
                    "fri" => "friday".into(),
                    "sat" => "saturday".into(),
                    "sun" => "sunday".into(),
                    other => other.to_owned(),
                })
                .collect();
            json!({"type": "weekly", "interval": interval, "daysOfWeek": days, "firstDayOfWeek": "monday"})
        }
        "MONTHLY" => match parts.get("BYDAY") {
            Some(by) => {
                let n: i64 = by
                    .trim_end_matches(|c: char| c.is_ascii_alphabetic())
                    .parse()
                    .ok()?;
                let index = match n {
                    1 => "first",
                    2 => "second",
                    3 => "third",
                    4 => "fourth",
                    -1 => "last",
                    _ => return None,
                };
                json!({"type": "relativeMonthly", "interval": interval, "daysOfWeek": [day_name(by)?], "index": index})
            }
            None => {
                json!({"type": "absoluteMonthly", "interval": interval, "dayOfMonth": first.day()})
            }
        },
        "YEARLY" => {
            json!({"type": "absoluteYearly", "interval": interval, "dayOfMonth": first.day(), "month": first.month()})
        }
        _ => return None,
    };
    let start_date = first.format("%Y-%m-%d").to_string();
    let range = if let Some(count) = parts.get("COUNT").and_then(|c| c.parse::<i64>().ok()) {
        json!({"type": "numbered", "startDate": start_date, "numberOfOccurrences": count})
    } else if let Some(until) = parts.get("UNTIL") {
        // The first eight characters (a date), by characters: a byte slice
        // through a non-ASCII one panicked.
        let day: String = until.chars().take(8).collect();
        let date = chrono::NaiveDate::parse_from_str(&day, "%Y%m%d").ok()?;
        json!({"type": "endDate", "startDate": start_date, "endDate": date.format("%Y-%m-%d").to_string()})
    } else {
        json!({"type": "noEnd", "startDate": start_date})
    };
    Some(json!({"pattern": pattern, "range": range}))
}

/// Exchange's repeat pattern as an RRULE (the reverse of `recurrence`).
pub fn rrule_of(r: &Value) -> Option<String> {
    let p = &r["pattern"];
    let day = |d: &Value| -> Option<&'static str> {
        Some(match d.as_str()? {
            "monday" => "MO",
            "tuesday" => "TU",
            "wednesday" => "WE",
            "thursday" => "TH",
            "friday" => "FR",
            "saturday" => "SA",
            "sunday" => "SU",
            _ => return None,
        })
    };
    let days: Vec<&str> = p["daysOfWeek"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(day)
        .collect();
    let index = match p["index"].as_str().unwrap_or("first") {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "last" => -1,
        _ => return None,
    };
    // The nth of several days ("the first weekday") is a position in the set.
    let relative = |days: &[&str]| -> String {
        if days.len() == 1 {
            format!("BYDAY={index}{}", days[0])
        } else {
            format!("BYDAY={};BYSETPOS={index}", days.join(","))
        }
    };
    let mut rule = match p["type"].as_str()? {
        "daily" => "FREQ=DAILY".to_owned(),
        "weekly" => format!("FREQ=WEEKLY;BYDAY={}", days.join(",")),
        "absoluteMonthly" => format!("FREQ=MONTHLY;BYMONTHDAY={}", p["dayOfMonth"].as_i64()?),
        "relativeMonthly" if !days.is_empty() => format!("FREQ=MONTHLY;{}", relative(&days)),
        "absoluteYearly" => format!(
            "FREQ=YEARLY;BYMONTH={};BYMONTHDAY={}",
            p["month"].as_i64()?,
            p["dayOfMonth"].as_i64()?
        ),
        "relativeYearly" if !days.is_empty() => format!(
            "FREQ=YEARLY;BYMONTH={};{}",
            p["month"].as_i64()?,
            relative(&days)
        ),
        _ => return None,
    };
    let interval = p["interval"].as_i64().unwrap_or(1);
    if interval > 1 {
        rule.push_str(&format!(";INTERVAL={interval}"));
    }
    let range = &r["range"];
    match range["type"].as_str() {
        Some("numbered") => rule.push_str(&format!(
            ";COUNT={}",
            range["numberOfOccurrences"].as_i64()?
        )),
        Some("endDate") => {
            let end =
                chrono::NaiveDate::parse_from_str(range["endDate"].as_str()?, "%Y-%m-%d").ok()?;
            rule.push_str(&format!(";UNTIL={}T235959Z", end.format("%Y%m%d")));
        }
        _ => {}
    }
    Some(rule)
}

/// The id at Exchange of an occurrence read from it (see `GRAPH_ID`).
pub fn occurrence_id(e: &Event) -> Option<&str> {
    e.kept
        .lines()
        .find_map(|l| l.strip_prefix(GRAPH_ID))
        .map(str::trim)
}

/// Exchange's postal addresses (`homeAddress`…) and the labels each says.
const ADDRESS_SLOTS: [(&str, &str); 3] = [
    ("businessAddress", "work"),
    ("homeAddress", "home"),
    ("otherAddress", ""),
];

/// A contact as Exchange describes it, as a card here.
pub fn card_of(v: &Value) -> Card {
    let id = text(&v["id"]);
    let mut phones: Vec<String> = Vec::new();
    let mut phone_types: Vec<(String, String)> = Vec::new();
    let mobile = v["mobilePhone"]
        .as_str()
        .filter(|p| !p.is_empty())
        .map(|p| (p.to_owned(), "cell"));
    let listed = |key: &'static str, types: &'static str| {
        v[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|p| !p.is_empty())
            .map(move |p| (p.to_owned(), types))
    };
    for (phone, types) in mobile
        .into_iter()
        .chain(listed("businessPhones", "work"))
        .chain(listed("homePhones", "home"))
    {
        if !phone_types.iter().any(|(p, _)| *p == phone) {
            phone_types.push((phone.clone(), types.to_owned()));
        }
        phones.push(phone);
    }
    let mut addresses = Vec::new();
    let mut address_types = Vec::new();
    for (key, types) in ADDRESS_SLOTS {
        let a = &v[key];
        let line = crate::sync::carddav::address_of_parts(&[
            a["street"].as_str().unwrap_or_default(),
            a["city"].as_str().unwrap_or_default(),
            a["state"].as_str().unwrap_or_default(),
            a["postalCode"].as_str().unwrap_or_default(),
            a["countryOrRegion"].as_str().unwrap_or_default(),
        ]);
        if !line.is_empty() {
            if !types.is_empty() {
                address_types.push((line.clone(), types.to_owned()));
            }
            addresses.push(line);
        }
    }
    let extras = v["singleValueExtendedProperties"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| {
            p["id"]
                .as_str()
                .is_some_and(|i| i.eq_ignore_ascii_case(EXTRAS_PROPERTY))
        })
        .and_then(|p| p["value"].as_str())
        .and_then(crate::sync::carddav::fields::Extras::from_json);
    let mut card = Card {
        phone_types,
        addresses,
        address_types,
        categories: v["categories"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|c| !c.is_empty())
            .map(str::to_owned)
            .collect(),
        role: text(&v["profession"]),
        model: crate::sync::carddav::fields::MODEL,
        uid: format!("graph-{id}"),
        name: text(&v["displayName"]),
        emails: v["emailAddresses"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| text(&e["address"]))
            .filter(|e| !e.is_empty())
            .collect(),
        phones,
        org: text(&v["companyName"]),
        title: text(&v["jobTitle"]),
        note: text(&v["personalNotes"]),
        birthday: v["birthday"]
            .as_str()
            .map(|b| b.get(..10).unwrap_or(b).to_owned())
            .unwrap_or_default(),
        nicknames: v["nickName"]
            .as_str()
            .filter(|n| !n.is_empty())
            .map(|n| vec![n.to_owned()])
            .unwrap_or_default(),
        urls: v["businessHomePage"]
            .as_str()
            .filter(|u| !u.is_empty())
            .map(|u| vec![u.to_owned()])
            .unwrap_or_default(),
        href: format!("graph:{id}"),
        etag: text(&v["changeKey"]),
        ..Default::default()
    };
    if let Some(extras) = extras {
        extras.apply(&mut card);
    }
    card
}
/// A card here as Exchange takes a contact.
pub fn contact_json(c: &Card) -> Value {
    let mut v = json!({
        "displayName": c.name,
        "emailAddresses": c.emails.iter().map(|e| json!({"address": e, "name": c.name})).collect::<Vec<_>>(),
        "companyName": c.org,
        "jobTitle": c.title,
        "personalNotes": c.note,
        "nickName": c.nicknames.first().cloned().unwrap_or_default(),
    });
    // Numbers by their labels: one mobile, then work and home ones; one
    // without labels goes where there's room, the mobile's first.
    use crate::sync::carddav::fields::{Extras, has_type};
    let (mut mobile, mut business, mut home) = (None, Vec::new(), Vec::new());
    let mut rest = Vec::new();
    // Each number's labels as Exchange will give them back.
    let mut read_back: Vec<(&String, &str)> = Vec::new();
    for p in &c.phones {
        let types = c.phone_types_of(p);
        if has_type(types, "cell") && mobile.is_none() {
            mobile = Some(p.clone());
            read_back.push((p, "cell"));
        } else if has_type(types, "home") {
            home.push(p.clone());
            read_back.push((p, "home"));
        } else if has_type(types, "work") {
            business.push(p.clone());
            read_back.push((p, "work"));
        } else {
            rest.push(p);
        }
    }
    for p in rest {
        if mobile.is_none() {
            mobile = Some(p.clone());
            read_back.push((p, "cell"));
        } else {
            business.push(p.clone());
            read_back.push((p, "work"));
        }
    }
    v["mobilePhone"] = json!(mobile);
    v["businessPhones"] = json!(business);
    v["homePhones"] = json!(home);
    // Postal addresses: one each of work, home and other; the rest kept
    // with the further properties.
    let mut slots: [Option<&String>; 3] = [None; 3];
    let mut more = Vec::new();
    for a in &c.addresses {
        let types = c.address_types_of(a);
        let wanted = if has_type(types, "work") {
            0
        } else if has_type(types, "home") {
            1
        } else {
            2
        };
        let slot = if slots[wanted].is_none() {
            Some(wanted)
        } else {
            (0..3).rev().find(|&i| slots[i].is_none())
        };
        match slot {
            Some(i) => slots[i] = Some(a),
            None => more.push(a.clone()),
        }
    }
    for ((key, _), a) in ADDRESS_SLOTS.iter().zip(slots) {
        v[*key] = match a {
            Some(a) => {
                let [street, city, state, code, country] = crate::sync::carddav::address_parts(a);
                json!({ "street": street, "city": city, "state": state, "postalCode": code, "countryOrRegion": country })
            }
            None => json!({}),
        };
    }
    v["categories"] = json!(c.categories);
    v["profession"] = json!(c.role);
    if !c.birthday.is_empty() {
        v["birthday"] = format!("{}T00:00:00Z", c.birthday).into();
    }
    // What Exchange has no field for, in a named property of Picacho's.
    // Labels as kept where Exchange would give back others.
    let mut extras = Extras::of(c);
    extras.phone_types = read_back
        .iter()
        .filter(|(p, says)| c.phone_types_of(p) != *says)
        .map(|(p, _)| ((*p).clone(), c.phone_types_of(p).to_owned()))
        .collect();
    extras.address_types = slots
        .iter()
        .zip(ADDRESS_SLOTS)
        .filter_map(|(a, (_, says))| a.filter(|a| c.address_types_of(a) != says))
        .map(|a| (a.clone(), c.address_types_of(a).to_owned()))
        .collect();
    extras.addresses = more;
    extras.categories.clear();
    extras.role.clear();
    v["singleValueExtendedProperties"] = json!([{
        "id": EXTRAS_PROPERTY,
        "value": extras.to_json().unwrap_or_else(|| "{}".into()),
    }]);
    v
}

/// An RRULE's parts in a fixed order, to compare two.
fn normal_rule(rule: &str) -> String {
    let mut parts: Vec<String> = rule
        .trim()
        .trim_start_matches("RRULE:")
        .split(';')
        .filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case("INTERVAL=1"))
        .map(|p| p.to_ascii_uppercase())
        .collect();
    parts.sort();
    parts.join(";")
}
/// A time Graph gives as `DateTimeOffset` text, in Unix seconds.
fn time_of(v: &Value) -> Option<i64> {
    let s = v.as_str()?;
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp())
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(
                s.split('.').next()?.trim_end_matches('Z'),
                "%Y-%m-%dT%H:%M:%S",
            )
            .ok()
            .map(|d| d.and_utc().timestamp())
        })
}
fn single(v: &Value, calendar: &str) -> GraphEvent {
    GraphEvent {
        event: event_of(v),
        overrides: Vec::new(),
        calendar: calendar.to_owned(),
        id: text(&v["id"]),
        etag: v["@odata.etag"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_default(),
    }
}
/// A series from its own event and its occurrences in the range read.
fn series_of(
    master: &Value,
    instances: &[Value],
    calendar: &str,
    from: i64,
    to: i64,
) -> GraphEvent {
    let mut event = event_of(master);
    event.recurrence = rrule_of(&master["recurrence"]).unwrap_or_default();
    if let Some(zone) = master["originalStartTimeZone"]
        .as_str()
        .and_then(crate::sync::ical::iana_zone)
    {
        event.tzid = zone;
        event.utc = false;
    }
    let started = |v: &Value| time_of(&v["originalStart"]).unwrap_or_else(|| utc(&v["start"]));
    let overrides: Vec<Event> = instances
        .iter()
        .filter(|v| v["type"].as_str() == Some("exception"))
        .map(|v| {
            let mut o = event_of(v);
            o.uid = event.uid.clone();
            o.recurrence_id = Some(started(v));
            o.tzid = event.tzid.clone();
            o.utc = event.utc;
            o.kept = format!("{GRAPH_ID}{}\r\n", text(&v["id"]));
            o
        })
        .collect();
    // Expected by the rule in the range, but not at Exchange: cancelled.
    let present: Vec<i64> = instances.iter().map(started).collect();
    if !event.recurrence.is_empty() {
        event.exdates = crate::sync::ical::occurrences(&event, &[], from, to)
            .into_iter()
            .map(|o| o.start)
            .filter(|at| !present.iter().any(|p| (p - at).abs() < SLACK))
            .collect();
    }
    GraphEvent {
        event,
        overrides,
        calendar: calendar.to_owned(),
        id: text(&master["id"]),
        etag: master["@odata.etag"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_default(),
    }
}

impl Session {
    /// The calendars.
    pub fn calendars(&self) -> Result<Vec<GraphCalendar>> {
        Ok(self
            .all_pages(
                "/me/calendars?$top=250&$select=id,name,canEdit,canShare,hexColor,isDefaultCalendar",
                1000,
            )?
            .iter()
            .map(|c| GraphCalendar {
                id: text(&c["id"]),
                name: text(&c["name"]),
                writable: c["canEdit"].as_bool().unwrap_or(true),
                color: text(&c["hexColor"]),
                default: c["isDefaultCalendar"].as_bool().unwrap_or(false),
                can_share: c["canShare"].as_bool().unwrap_or(false),
            })
            .collect())
    }
    /// Every event in each calendar between `from` and `to`: single ones,
    /// and repeating ones as their series (see the module comment).
    pub fn events_in(
        &self,
        calendars: &[GraphCalendar],
        from: i64,
        to: i64,
    ) -> Result<Vec<GraphEvent>> {
        let mut out = Vec::new();
        for c in calendars {
            let path = format!(
                "/me/calendars/{}/calendarView?startDateTime={}&endDateTime={}&$top=250&$select={EVENT_SELECT}",
                escape(&c.id),
                escape(&graph_time(from)),
                escape(&graph_time(to))
            );
            let view = self.all_pages_with(&path, 20_000, &[("Prefer", PREFER)])?;
            let mut series: Vec<(String, Vec<Value>)> = Vec::new();
            for v in view {
                let master = text(&v["seriesMasterId"]);
                if master.is_empty() || v["type"].as_str() == Some("singleInstance") {
                    out.push(single(&v, &c.id));
                    continue;
                }
                match series.iter_mut().find(|(m, _)| *m == master) {
                    Some((_, list)) => list.push(v),
                    None => series.push((master, vec![v])),
                }
            }
            let requests: Vec<Value> = series
                .iter()
                .map(|(m, _)| {
                    json!({"method": "GET", "url": format!("/me/events/{}?$select={EVENT_SELECT}", escape(m)),
                           "headers": {"Prefer": PREFER}})
                })
                .collect();
            let masters = self.batch(requests)?;
            for ((_, instances), (status, master)) in series.into_iter().zip(masters) {
                match (status, master["recurrence"].is_object()) {
                    (200, true) => out.push(series_of(&master, &instances, &c.id, from, to)),
                    // A series Exchange won't show (a shared calendar's):
                    // its occurrences on their own.
                    _ => out.extend(instances.iter().map(|v| single(v, &c.id))),
                }
            }
        }
        Ok(out)
    }
    /// A series' occurrence that started (by its rule) at `at`, where it
    /// still happens: its id.
    pub fn occurrence_at(&self, master: &str, at: i64) -> Result<Option<String>> {
        let path = format!(
            "/me/events/{}/instances?startDateTime={}&endDateTime={}&$select=id,originalStart,start",
            escape(master),
            escape(&graph_time(at - 86_400)),
            escape(&graph_time(at + 86_400))
        );
        Ok(self
            .all_pages_with(&path, 50, &[("Prefer", PREFER)])?
            .iter()
            .find(|v| {
                (time_of(&v["originalStart"]).unwrap_or_else(|| utc(&v["start"])) - at).abs()
                    < SLACK
            })
            .map(|v| text(&v["id"])))
    }
    /// A series' rule as Exchange has it now (an RRULE).
    pub fn series_rule(&self, master: &str) -> Result<Option<String>> {
        let v = self.rest.get(&Self::p(&format!(
            "/me/events/{}?$select=recurrence",
            escape(master)
        )))?;
        Ok(rrule_of(&v["recurrence"]))
    }
    /// Saves an event: a new one in `calendar`, or changes to `id`. Its id.
    /// A series' rule is sent where it changed (sending it again would
    /// undo the occurrences changed on their own).
    pub fn save_event(&self, calendar: &str, id: Option<&str>, e: &Event) -> Result<String> {
        let v = match id {
            Some(id) => {
                let rule_changed = !e.recurrence.is_empty()
                    && self.series_rule(id)?.as_deref().map(normal_rule)
                        != Some(normal_rule(&e.recurrence));
                self.rest.patch(
                    &Self::p(&format!("/me/events/{}", escape(id))),
                    &event_json(e, rule_changed),
                )?
            }
            None => self.rest.post(
                &Self::p(&format!("/me/calendars/{}/events", escape(calendar))),
                &event_json(e, true),
            )?,
        };
        Ok(v["id"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| id.map(str::to_owned))
            .unwrap_or_default())
    }
    pub fn delete_event(&self, id: &str) -> Result<()> {
        match self
            .rest
            .delete(&Self::p(&format!("/me/events/{}", escape(id))))
        {
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            other => other,
        }
    }
    /// Dismisses event `id`'s reminder (an occurrence's, for one repeat),
    /// so Outlook stops reminding of it everywhere.
    pub fn dismiss_reminder(&self, id: &str) -> Result<()> {
        self.rest.post(
            &Self::p(&format!("/me/events/{}/dismissReminder", escape(id))),
            &json!({}),
        )?;
        Ok(())
    }
    /// Snoozes event `id`'s reminder until `until` (Unix seconds).
    pub fn snooze_reminder(&self, id: &str, until: i64) -> Result<()> {
        self.rest.post(
            &Self::p(&format!("/me/events/{}/snoozeReminder", escape(id))),
            &json!({"newReminderTime": {"dateTime": graph_time(until).trim_end_matches('Z'), "timeZone": "UTC"}}),
        )?;
        Ok(())
    }
    /// Answers an invitation in the calendar (accepted, maybe, declined),
    /// without Exchange sending the organizer a reply of its own.
    pub fn respond_event(&self, id: &str, status: PartStat) -> Result<()> {
        let action = match status {
            PartStat::Accepted => "accept",
            PartStat::Tentative => "tentativelyAccept",
            PartStat::Declined => "decline",
            _ => return Ok(()),
        };
        self.rest.post(
            &Self::p(&format!("/me/events/{}/{action}", escape(id))),
            &json!({"sendResponse": false}),
        )?;
        Ok(())
    }
    pub fn create_calendar(&self, name: &str, color: &str) -> Result<String> {
        let mut body = json!({"name": name});
        if !color.is_empty() {
            body["hexColor"] = color.into();
        }
        let v = self.rest.post(&Self::p("/me/calendars"), &body)?;
        Ok(text(&v["id"]))
    }
    pub fn update_calendar(&self, id: &str, name: &str, color: &str) -> Result<()> {
        let mut body = json!({"name": name});
        if !color.is_empty() {
            body["hexColor"] = color.into();
        }
        self.rest
            .patch(&Self::p(&format!("/me/calendars/{}", escape(id))), &body)?;
        Ok(())
    }
    pub fn delete_calendar(&self, id: &str) -> Result<()> {
        self.rest
            .delete(&Self::p(&format!("/me/calendars/{}", escape(id))))
    }
    /// When people are busy (`getSchedule`), from their calendars at
    /// Exchange.
    pub fn free_busy(&self, people: &[String], from: i64, to: i64) -> Result<Vec<FreeBusy>> {
        let v = self.rest.post(
            &Self::p("/me/calendar/getSchedule"),
            &json!({"schedules": people, "startTime": date_time(from), "endTime": date_time(to), "availabilityViewInterval": 30}),
        )?;
        Ok(v["value"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| FreeBusy {
                attendee: text(&s["scheduleId"]),
                busy: s["scheduleItems"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|i| i["status"].as_str() != Some("free"))
                    .map(|i| (utc(&i["start"]), utc(&i["end"])))
                    .collect(),
                away: working_hours_away(&s["workingHours"], from, to),
            })
            .collect())
    }

    /// The contacts in the default folder.
    pub fn contacts(&self) -> Result<Vec<Card>> {
        Ok(self
            .all_pages(
                &format!("/me/contacts?$top=500&$select={CONTACT_SELECT}&$expand={EXPAND_EXTRAS}"),
                50_000,
            )?
            .iter()
            .map(card_of)
            .collect())
    }
    /// Saves a contact: a new one, or changes to the one it came from.
    pub fn save_contact(&self, c: &Card) -> Result<Card> {
        let v = match c.href.strip_prefix("graph:") {
            Some(id) => self.rest.patch(
                &Self::p(&format!("/me/contacts/{}", escape(id))),
                &contact_json(c),
            )?,
            None => self.rest.post(&Self::p("/me/contacts"), &contact_json(c))?,
        };
        let mut saved = card_of(&v);
        if saved.href == "graph:" {
            saved = Card {
                href: c.href.clone(),
                ..c.clone()
            };
        }
        // The answer doesn't carry the named property back: what was
        // written in it is the card's.
        crate::sync::carddav::fields::Extras::of(c).apply(&mut saved);
        Ok(saved)
    }
    pub fn delete_contact(&self, c: &Card) -> Result<()> {
        let Some(id) = c.href.strip_prefix("graph:") else {
            return Ok(());
        };
        match self
            .rest
            .delete(&Self::p(&format!("/me/contacts/{}", escape(id))))
        {
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            other => other,
        }
    }
    /// The photo of Outlook contact `id` (a card's `graph:` href without
    /// it): `None` where it has none.
    pub fn contact_photo(&self, id: &str) -> Result<Option<Vec<u8>>> {
        match self.rest.get_bytes(&Self::p(&format!(
            "/me/contacts/{}/photo/$value",
            escape(id)
        ))) {
            Ok(bytes) if !bytes.is_empty() => Ok(Some(bytes)),
            Ok(_) => Ok(None),
            Err(e) if crate::sync::rest::not_found(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }
    /// The picture the organization's directory has of the person at
    /// `address` (needs `oauth::GRAPH_PEOPLE_PHOTOS`): `None` where there
    /// is none.
    pub fn person_photo(&self, address: &str) -> Result<Option<Vec<u8>>> {
        match self.rest.get_bytes(&Self::p(&format!(
            "/users/{}/photos/96x96/$value",
            escape(address.trim())
        ))) {
            Ok(bytes) if !bytes.is_empty() => Ok(Some(bytes)),
            Ok(_) => Ok(None),
            Err(e) if crate::sync::rest::not_found(&e) => Ok(None),
            Err(e) => Err(e),
        }
    }
    /// People whose name or address has `text`: those you work with and,
    /// for a work or school account, the organization's directory (People
    /// search). As cards, not saved anywhere.
    pub fn search_directory(&self, text_: &str, most: usize) -> Result<Vec<Card>> {
        let path = format!(
            "/me/people?$search={}&$top={most}",
            escape(&format!("\"{}\"", text_.replace('"', "")))
        );
        let mut out: Vec<Card> = Vec::new();
        for p in self.all_pages(&path, most)? {
            let email = p["scoredEmailAddresses"][0]["address"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if email.is_empty()
                || out
                    .iter()
                    .any(|c| c.emails.iter().any(|e| e.eq_ignore_ascii_case(&email)))
            {
                continue;
            }
            let mut phones: Vec<String> = Vec::new();
            for phone in p["phones"].as_array().into_iter().flatten() {
                if let Some(n) = phone["number"].as_str().filter(|n| !n.is_empty()) {
                    phones.push(n.to_owned());
                }
            }
            out.push(Card {
                uid: format!("graph-person-{}", text(&p["id"])),
                name: text(&p["displayName"]),
                emails: vec![email],
                phones,
                org: text(&p["companyName"]),
                title: text(&p["jobTitle"]),
                href: format!("graph-directory:{}", text(&p["id"])),
                ..Default::default()
            });
        }
        out.truncate(most);
        Ok(out)
    }

    /// As `all_pages`, sending `headers` with each page's request.
    pub fn all_pages_with(
        &self,
        first: &str,
        most: usize,
        headers: &[(&str, &str)],
    ) -> Result<Vec<Value>> {
        /// As `all_pages`: no page asked for twice, nor without end.
        const MAX_PAGES: usize = 1000;
        let mut out = Vec::new();
        let mut next = Some(Self::p(first));
        let mut seen = std::collections::HashSet::new();
        while let Some(path) = next.take() {
            if seen.len() >= MAX_PAGES || !seen.insert(path.clone()) {
                break;
            }
            let mut builder = self.rest.request(reqwest::Method::GET, &path)?;
            for (k, v) in headers {
                builder = builder.header(*k, *v);
            }
            let response = self.rest.send(builder)?;
            // Read within the limit any answer has (`rest`), not without end.
            let v: Value = crate::sync::rest::bounded_json(response)
                .context("Microsoft 365 sent something other than JSON")?;
            let page = v["value"].as_array().cloned().unwrap_or_default();
            let empty = page.is_empty();
            out.extend(page);
            if out.len() >= most {
                out.truncate(most);
                break;
            }
            if empty {
                break;
            }
            next = v["@odata.nextLink"].as_str().map(str::to_owned);
        }
        Ok(out)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::sync::graph::tests::Fake;
    use crate::sync::rest::test_server::{Answer, Request, json as answer};

    #[test]
    fn a_cards_further_properties_go_to_exchange_and_back() {
        use crate::sync::carddav::fields::{full_card, further_differ};
        let card = full_card();
        let mut v = contact_json(&card);
        v["id"] = json!("c1");
        assert_eq!(v["mobilePhone"], "+46 70 1");
        assert_eq!(v["homePhones"], json!(["+46 8 2"]));
        assert_eq!(v["businessPhones"], json!(["+46 8 3"]));
        assert_eq!(v["homeAddress"]["city"], "Lund");
        assert_eq!(v["otherAddress"]["city"], "Stockholm");
        assert_eq!(v["categories"], json!(["friends", "board"]));
        assert_eq!(v["profession"], "Treasurer");
        let extras = v["singleValueExtendedProperties"][0]["value"]
            .as_str()
            .unwrap();
        assert!(
            extras.contains("fax,work") && !extras.contains("Treasurer"),
            "{extras}"
        );
        let back = card_of(&v);
        assert_eq!(further_differ(&card, &back), None, "{back:#?}");
    }

    /// The fake's calendars, events, contacts and people.
    pub(crate) fn respond(
        f: &mut Fake,
        r: &Request,
        parts: &[&str],
        params: &[(String, String)],
        _base: &str,
    ) -> Answer {
        let param = |name: &str| {
            params
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        };
        let ok = |v: Value| answer(200, v);
        let missing = || {
            answer(
                404,
                json!({"error": {"code": "ErrorItemNotFound", "message": "Not found"}}),
            )
        };
        match (r.method.as_str(), parts) {
            ("GET", ["me", "calendars"]) => ok(json!({"value": f.calendars})),
            ("POST", ["me", "calendars"]) => {
                let mut c = r.json();
                c["id"] = format!("cal{}", f.calendars.len() + 1).into();
                c["canEdit"] = true.into();
                f.calendars.push(c.clone());
                ok(c)
            }
            ("PATCH", ["me", "calendars", id]) => {
                let v = r.json();
                let Some(c) = f.calendars.iter_mut().find(|c| c["id"] == *id) else {
                    return missing();
                };
                c["name"] = v["name"].clone();
                ok(c.clone())
            }
            ("DELETE", ["me", "calendars", id]) => {
                f.calendars.retain(|c| c["id"] != *id);
                answer(204, Value::Null)
            }
            ("GET", ["me", "calendars", id, "calendarView"]) => {
                assert!(param("startDateTime").is_some() && param("endDateTime").is_some());
                ok(json!({"value": f.events.iter()
                    .filter(|e| e["calendar"] == *id && e["type"] != "seriesMaster")
                    .cloned().collect::<Vec<_>>()}))
            }
            ("GET", ["me", "events", id]) => match f.events.iter().find(|e| e["id"] == *id) {
                Some(e) => ok(e.clone()),
                None => missing(),
            },
            ("GET", ["me", "events", id, "instances"]) => ok(json!({"value": f.events.iter()
                .filter(|e| e["seriesMasterId"] == *id).cloned().collect::<Vec<_>>()})),
            ("POST", ["me", "calendars", id, "events"]) => {
                let mut e = r.json();
                e["id"] = format!("ev{}", f.events.len() + 1).into();
                e["iCalUId"] = format!("uid-{}", f.events.len() + 1).into();
                e["calendar"] = (*id).into();
                e["@odata.etag"] = "W/\"1\"".into();
                f.events.push(e.clone());
                ok(e)
            }
            ("PATCH", ["me", "events", id]) => {
                let v = r.json();
                let Some(e) = f.events.iter_mut().find(|e| e["id"] == *id) else {
                    return missing();
                };
                for (k, value) in v.as_object().unwrap() {
                    e[k] = value.clone();
                }
                e["@odata.etag"] = "W/\"2\"".into();
                ok(e.clone())
            }
            ("DELETE", ["me", "events", id]) => {
                let before = f.events.len();
                f.events.retain(|e| e["id"] != *id);
                if before == f.events.len() {
                    missing()
                } else {
                    answer(204, Value::Null)
                }
            }
            (
                "POST",
                [
                    "me",
                    "events",
                    id,
                    action @ ("dismissReminder" | "snoozeReminder"),
                ],
            ) => {
                if !f.events.iter().any(|e| e["id"] == *id) {
                    return missing();
                }
                if *action == "snoozeReminder" {
                    assert!(r.json()["newReminderTime"]["dateTime"].is_string());
                }
                f.reminders.push(((*id).to_owned(), (*action).to_owned()));
                answer(202, Value::Null)
            }
            ("POST", ["me", "calendar", "getSchedule"]) => ok(
                json!({"value": r.json()["schedules"].as_array().unwrap().iter().map(|s| json!({
                "scheduleId": s, "scheduleItems": [{"status": "busy", "start": {"dateTime": "2026-12-01T10:00:00.0000000", "timeZone": "UTC"}, "end": {"dateTime": "2026-12-01T11:00:00.0000000", "timeZone": "UTC"}}],
                "workingHours": {"daysOfWeek": ["monday", "tuesday", "wednesday", "thursday", "friday"], "startTime": "08:00:00.0000000", "endTime": "17:00:00.0000000", "timeZone": {"name": "W. Europe Standard Time"}}
            })).collect::<Vec<_>>()}),
            ),
            ("GET", ["me", "contacts"]) => ok(json!({"value": f.contacts})),
            ("POST", ["me", "contacts"]) => {
                let mut c = r.json();
                c["id"] = format!("ct{}", f.contacts.len() + 1).into();
                c["changeKey"] = "1".into();
                f.contacts.push(c.clone());
                ok(c)
            }
            ("PATCH", ["me", "contacts", id]) => {
                let v = r.json();
                let Some(c) = f.contacts.iter_mut().find(|c| c["id"] == *id) else {
                    return missing();
                };
                for (k, value) in v.as_object().unwrap() {
                    c[k] = value.clone();
                }
                c["changeKey"] = "2".into();
                ok(c.clone())
            }
            ("DELETE", ["me", "contacts", id]) => {
                f.contacts.retain(|c| c["id"] != *id);
                answer(204, Value::Null)
            }
            ("GET", ["me", "people"]) => {
                let q = param("$search")
                    .unwrap_or_default()
                    .trim_matches('"')
                    .to_lowercase();
                ok(json!({"value": f.people.iter().filter(|p| {
                    p["displayName"].as_str().unwrap_or_default().to_lowercase().contains(&q)
                }).cloned().collect::<Vec<_>>()}))
            }
            (_, ["me", "calendars", _, "calendarPermissions", ..]) => {
                crate::sync::graph::share::tests::respond(f, r, parts)
            }
            _ => answer(
                400,
                json!({"error": {"code": "BadRequest", "message": format!("unknown {} {}", r.method, r.path)}}),
            ),
        }
    }

    #[test]
    fn exchange_repeats_become_rrules() {
        let weekly = json!({"pattern": {"type": "weekly", "interval": 2, "daysOfWeek": ["monday", "friday"]},
                            "range": {"type": "numbered", "numberOfOccurrences": 6}});
        assert_eq!(
            rrule_of(&weekly).as_deref(),
            Some("FREQ=WEEKLY;BYDAY=MO,FR;INTERVAL=2;COUNT=6")
        );
        let weekday = json!({"pattern": {"type": "relativeMonthly", "interval": 1, "index": "last",
                             "daysOfWeek": ["monday", "tuesday", "wednesday", "thursday", "friday"]},
                             "range": {"type": "endDate", "endDate": "2027-03-31"}});
        assert_eq!(
            rrule_of(&weekday).as_deref(),
            Some("FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1;UNTIL=20270331T235959Z")
        );
        let yearly = json!({"pattern": {"type": "absoluteYearly", "interval": 1, "month": 4, "dayOfMonth": 2}, "range": {"type": "noEnd"}});
        assert_eq!(
            rrule_of(&yearly).as_deref(),
            Some("FREQ=YEARLY;BYMONTH=4;BYMONTHDAY=2")
        );
        // There and back.
        let start = chrono::DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
            .unwrap()
            .timestamp();
        let rule = "FREQ=WEEKLY;BYDAY=TU,TH;COUNT=8";
        assert_eq!(
            normal_rule(&rrule_of(&recurrence(rule, start).unwrap()).unwrap()),
            normal_rule(rule)
        );
    }

    #[test]
    fn rrules_become_exchange_repeats() {
        let start = chrono::DateTime::parse_from_rfc3339("2026-12-01T10:00:00Z")
            .unwrap()
            .timestamp();
        let weekly = recurrence("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE;COUNT=10", start).unwrap();
        assert_eq!(weekly["pattern"]["type"], "weekly");
        assert_eq!(weekly["pattern"]["interval"], 2);
        assert_eq!(
            weekly["pattern"]["daysOfWeek"],
            json!(["monday", "wednesday"])
        );
        assert_eq!(
            weekly["range"],
            json!({"type": "numbered", "startDate": "2026-12-01", "numberOfOccurrences": 10})
        );
        let monthly = recurrence("FREQ=MONTHLY;BYDAY=-1FR;UNTIL=20270601T000000Z", start).unwrap();
        assert_eq!(monthly["pattern"]["index"], "last");
        assert_eq!(monthly["range"]["endDate"], "2027-06-01");
        assert_eq!(
            recurrence("FREQ=WEEKLY", start).unwrap()["pattern"]["daysOfWeek"],
            json!(["tuesday"])
        );
        assert!(recurrence("FREQ=HOURLY", start).is_none());
        assert!(recurrence("", start).is_none());
    }

    #[test]
    fn events_and_contacts_round_trip() {
        let e = Event {
            summary: "Review".into(),
            location: "Room 4".into(),
            description: "Bring notes".into(),
            start: 1_796_000_000,
            end: 1_796_003_600,
            attendees: vec![Attendee {
                email: "bo@example.se".into(),
                name: "Bo".into(),
                ..Default::default()
            }],
            alarms: vec![900],
            ..Default::default()
        };
        let mut v = event_json(&e, true);
        v["id"] = "ev1".into();
        v["iCalUId"] = "uid-1".into();
        v["attendees"][0]["status"] = json!({"response": "accepted"});
        let back = event_of(&v);
        assert_eq!(
            (
                back.summary.as_str(),
                back.location.as_str(),
                back.description.as_str()
            ),
            ("Review", "Room 4", "Bring notes")
        );
        assert_eq!(
            (back.start, back.end, back.alarms.as_slice()),
            (e.start, e.end, &[900][..])
        );
        assert_eq!(back.attendees[0].status, Some(PartStat::Accepted));
        assert_eq!(back.uid, "uid-1");
        let card = Card {
            name: "Ana Lima".into(),
            emails: vec!["ana@example.org".into()],
            phones: vec!["+1 555 0100".into(), "+1 555 0101".into()],
            org: "Example".into(),
            birthday: "1990-04-02".into(),
            ..Default::default()
        };
        let mut v = contact_json(&card);
        v["id"] = "ct1".into();
        let back = card_of(&v);
        assert_eq!(
            (
                back.name.as_str(),
                back.emails.as_slice(),
                back.phones.len()
            ),
            ("Ana Lima", &["ana@example.org".to_owned()][..], 2)
        );
        assert_eq!(
            (back.birthday.as_str(), back.href.as_str()),
            ("1990-04-02", "graph:ct1")
        );
    }

    /// Exchange's showAs reads as TRANSP (with Outlook's busy status, so
    /// tentative and away are written back as they were) and is written
    /// from it; an event marked free here shows as free there.
    #[test]
    fn show_as_is_transp() {
        let e = event_of(&serde_json::json!({"id": "1", "showAs": "oof"}));
        assert_eq!(e.transparency(), Some(false));
        assert_eq!(event_json(&e, false)["showAs"], "oof");
        let free = event_of(&serde_json::json!({"id": "2", "showAs": "free"}));
        assert!(!free.shows_busy());
        assert_eq!(event_json(&free, false)["showAs"], "free");
        let mut marked = e.clone();
        marked.set_busy(false);
        assert_eq!(event_json(&marked, false)["showAs"], "free");
        marked.set_busy(true);
        assert_eq!(event_json(&marked, false)["showAs"], "busy");
        // Not said: not sent, so Exchange keeps its own.
        let plain = event_of(&serde_json::json!({"id": "3"}));
        assert!(event_json(&plain, false).get("showAs").is_none());
    }
}
