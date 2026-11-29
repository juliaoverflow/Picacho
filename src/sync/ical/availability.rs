//! Calendar availability (RFC 7953): when someone can be booked, as
//! VAVAILABILITY components. Each covers a stretch of time (or all of it)
//! as busy, of its BUSYTYPE, except in its AVAILABLE subcomponents
//! (working hours, repeating weekly); one with a higher PRIORITY overrides
//! those below it where they overlap (§4). A CalDAV server keeps a
//! person's availability on their scheduling inbox (§7.2.4,
//! `calendar-availability`) and counts it in their free-busy time.
use super::{Event, Utc, escape, fold, parse, split_line, stamp, unescape, unfold};

/// One AVAILABLE period, repeating as its rule says.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Available {
    pub uid: String,
    pub summary: String,
    pub location: String,
    /// The first period, as an event: its start, end, zone, RRULE,
    /// RDATE and EXDATE, read as an event's are.
    pub period: Event,
}

/// One VAVAILABILITY component.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Availability {
    pub uid: String,
    /// BUSY-UNAVAILABLE (the default), BUSY or BUSY-TENTATIVE: what the
    /// time it covers is outside its available periods.
    pub busy_type: String,
    /// PRIORITY: 1 the highest to 9 the lowest; 0 (none given) is lower
    /// than 9 (§3.1).
    pub priority: u8,
    /// What it covers: from `start`, until `end`; `None` for no bound.
    pub start: Option<i64>,
    pub end: Option<i64>,
    pub summary: String,
    pub location: String,
    pub available: Vec<Available>,
}

impl Availability {
    /// Its rank among others, 1 the strongest; none given is weakest.
    fn rank(&self) -> u8 {
        if self.priority == 0 {
            10
        } else {
            self.priority
        }
    }
    fn busy_type(&self) -> &str {
        if self.busy_type.is_empty() {
            "BUSY-UNAVAILABLE"
        } else {
            &self.busy_type
        }
    }
}

/// The VAVAILABILITY components in iCalendar text, with their AVAILABLE
/// periods (times read with the text's own VTIMEZONEs, as events are).
pub fn parse_availability(text: &str) -> Vec<Availability> {
    let lines = unfold(text);
    let zones: Vec<&String> = {
        // Every VTIMEZONE block, to read each AVAILABLE's times with.
        let mut out = Vec::new();
        let mut inside = false;
        for l in &lines {
            let u = l.to_ascii_uppercase();
            if u == "BEGIN:VTIMEZONE" {
                inside = true;
            }
            if inside {
                out.push(l);
            }
            if u == "END:VTIMEZONE" {
                inside = false;
            }
        }
        out
    };
    let mut out = Vec::new();
    let mut current: Option<Availability> = None;
    let mut block: Option<Vec<String>> = None;
    for line in &lines {
        let upper = line.to_ascii_uppercase();
        match upper.as_str() {
            "BEGIN:VAVAILABILITY" => {
                current = Some(Availability::default());
                continue;
            }
            "END:VAVAILABILITY" => {
                out.extend(current.take());
                continue;
            }
            "BEGIN:AVAILABLE" if current.is_some() => {
                block = Some(Vec::new());
                continue;
            }
            "END:AVAILABLE" => {
                if let (Some(a), Some(lines)) = (current.as_mut(), block.take()) {
                    a.available.extend(available(&zones, &lines));
                }
                continue;
            }
            _ => {}
        }
        if let Some(b) = block.as_mut() {
            b.push(line.clone());
            continue;
        }
        let (Some(a), Some((name, params, value))) = (current.as_mut(), split_line(line)) else {
            continue;
        };
        match name.as_str() {
            "UID" => a.uid = value.trim().to_owned(),
            "BUSYTYPE" => a.busy_type = value.trim().to_ascii_uppercase(),
            "PRIORITY" => a.priority = value.trim().parse::<u8>().unwrap_or(0).min(9),
            "SUMMARY" => a.summary = unescape(&value),
            "LOCATION" => a.location = unescape(&value),
            "DTSTART" => a.start = super::parse_time(&value, &params).map(|(t, _)| t),
            "DTEND" => a.end = super::parse_time(&value, &params).map(|(t, _)| t),
            "DURATION" => {
                if let (Some(s), Some(d)) = (a.start, super::parse_duration(&value)) {
                    a.end = Some(s + d);
                }
            }
            _ => {}
        }
    }
    out
}

/// An AVAILABLE block read as an event (its times, rule and exceptions).
fn available(zones: &[&String], lines: &[String]) -> Option<Available> {
    let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    for z in zones {
        text.push_str(z);
        text.push_str("\r\n");
    }
    text.push_str("BEGIN:VEVENT\r\n");
    for l in lines {
        text.push_str(l);
        text.push_str("\r\n");
    }
    text.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
    let period = parse(&text).events.into_iter().next()?;
    Some(Available {
        uid: period.uid.clone(),
        summary: period.summary.clone(),
        location: period.location.clone(),
        period,
    })
}

/// A VCALENDAR holding `list` (with the VTIMEZONEs its times use), as
/// `calendar-availability` takes it (RFC 7953 §7.2.4).
pub fn write_availability(list: &[Availability]) -> String {
    let now = stamp(Utc::now().timestamp());
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        concat!(
            "PRODID:-//Pinal Technologies//Picacho ",
            env!("CARGO_PKG_VERSION"),
            "//EN"
        )
        .to_owned(),
    ];
    for a in list {
        lines.push("BEGIN:VAVAILABILITY".into());
        lines.push(format!(
            "UID:{}",
            if a.uid.is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                a.uid.clone()
            }
        ));
        lines.push(format!("DTSTAMP:{now}"));
        if !a.busy_type.is_empty() {
            lines.push(format!("BUSYTYPE:{}", a.busy_type));
        }
        if a.priority > 0 {
            lines.push(format!("PRIORITY:{}", a.priority));
        }
        if let Some(s) = a.start {
            lines.push(format!("DTSTART:{}", stamp(s)));
        }
        if let Some(e) = a.end {
            lines.push(format!("DTEND:{}", stamp(e)));
        }
        if !a.summary.is_empty() {
            lines.push(format!("SUMMARY:{}", escape(&a.summary)));
        }
        if !a.location.is_empty() {
            lines.push(format!("LOCATION:{}", escape(&a.location)));
        }
        for p in &a.available {
            lines.push("BEGIN:AVAILABLE".into());
            lines.push(format!(
                "UID:{}",
                if p.uid.is_empty() {
                    uuid::Uuid::new_v4().to_string()
                } else {
                    p.uid.clone()
                }
            ));
            lines.push(format!("DTSTAMP:{now}"));
            let e = &p.period;
            let when = |t: i64| {
                if !e.tzid.is_empty()
                    && let Ok(zone) = e.tzid.parse::<chrono_tz::Tz>()
                {
                    let local = chrono::DateTime::from_timestamp(t, 0)
                        .unwrap_or_default()
                        .with_timezone(&zone);
                    format!(";TZID={}:{}", e.tzid, local.format("%Y%m%dT%H%M%S"))
                } else {
                    format!(":{}", stamp(t))
                }
            };
            lines.push(format!("DTSTART{}", when(e.start)));
            lines.push(format!("DTEND{}", when(e.end.max(e.start))));
            if !e.recurrence.is_empty() {
                lines.push(format!("RRULE:{}", e.recurrence));
            }
            for x in &e.exdates {
                lines.push(format!("EXDATE{}", when(*x)));
            }
            for r in &e.rdates {
                lines.push(format!("RDATE{}", when(*r)));
            }
            if !p.summary.is_empty() {
                lines.push(format!("SUMMARY:{}", escape(&p.summary)));
            }
            if !p.location.is_empty() {
                lines.push(format!("LOCATION:{}", escape(&p.location)));
            }
            lines.push("END:AVAILABLE".into());
        }
        lines.push("END:VAVAILABILITY".into());
    }
    lines.push("END:VCALENDAR".into());
    super::with_timezones(&lines.iter().map(|l| fold(l)).collect::<String>())
}

/// Working hours as one VAVAILABILITY: busy (unavailable) except from
/// `from` to `until` (minutes after midnight, in `tzid`) on `days`
/// (`MO`, `TU`…), every week from `since` (Unix seconds, a day it starts).
pub fn working_hours(tzid: &str, days: &[&str], from: u32, until: u32, since: i64) -> Availability {
    let zone: chrono_tz::Tz = tzid.parse().unwrap_or(chrono_tz::UTC);
    let day = chrono::DateTime::from_timestamp(since, 0)
        .unwrap_or_default()
        .with_timezone(&zone)
        .date_naive();
    let at = |minutes: u32| {
        use chrono::TimeZone;
        let t = day
            .and_hms_opt(minutes / 60 % 24, minutes % 60, 0)
            .unwrap_or_default();
        zone.from_local_datetime(&t)
            .earliest()
            .map_or(since, |d| d.timestamp())
    };
    Availability {
        uid: uuid::Uuid::new_v4().to_string(),
        busy_type: "BUSY-UNAVAILABLE".into(),
        available: vec![Available {
            uid: uuid::Uuid::new_v4().to_string(),
            summary: String::new(),
            location: String::new(),
            period: Event {
                start: at(from),
                end: at(until.max(from)),
                tzid: if tzid.parse::<chrono_tz::Tz>().is_ok() {
                    tzid.to_owned()
                } else {
                    String::new()
                },
                recurrence: format!("FREQ=WEEKLY;BYDAY={}", days.join(",")),
                ..Default::default()
            },
        }],
        ..Default::default()
    }
}

/// When `list` makes someone busy over `from`..`to` (RFC 7953 §4): each
/// component's time is busy of its BUSYTYPE outside its available
/// periods, stronger priorities overriding weaker. Periods in order, each
/// with its busy type.
pub fn availability_busy(list: &[Availability], from: i64, to: i64) -> Vec<(i64, i64, String)> {
    if to <= from {
        return Vec::new();
    }
    // Segments over [from, to): None free, Some(type) busy. Weakest first,
    // so the stronger paint over them.
    let mut segments: Vec<(i64, i64, Option<String>)> = vec![(from, to, None)];
    let mut order: Vec<&Availability> = list.iter().collect();
    order.sort_by_key(|a| std::cmp::Reverse(a.rank()));
    for a in order {
        let start = a.start.unwrap_or(from).max(from);
        let end = a.end.unwrap_or(to).min(to);
        if end <= start {
            continue;
        }
        paint(&mut segments, start, end, Some(a.busy_type().to_owned()));
        for p in &a.available {
            for o in super::occurrences(&p.period, &[], start, end) {
                let (s, e) = (o.start.max(start), o.end.min(end));
                if e > s {
                    paint(&mut segments, s, e, None);
                }
            }
        }
    }
    let mut out: Vec<(i64, i64, String)> = Vec::new();
    for (s, e, state) in segments {
        let Some(kind) = state else { continue };
        match out.last_mut() {
            Some(last) if last.1 == s && last.2 == kind => last.1 = e,
            _ => out.push((s, e, kind)),
        }
    }
    out
}

/// Sets [start, end) of `segments` (which tile a range, in order) to `state`.
fn paint(
    segments: &mut Vec<(i64, i64, Option<String>)>,
    start: i64,
    end: i64,
    state: Option<String>,
) {
    let mut out = Vec::with_capacity(segments.len() + 2);
    for (s, e, st) in segments.drain(..) {
        if e <= start || s >= end {
            out.push((s, e, st));
            continue;
        }
        if s < start {
            out.push((s, start, st.clone()));
        }
        if e > end {
            out.push((end, e, st));
        }
    }
    out.push((start, end, state));
    out.sort_by_key(|(s, _, _)| *s);
    *segments = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp()
    }

    #[test]
    fn working_hours_leave_the_rest_busy() {
        // Monday 2026-11-23.
        let week = working_hours(
            "Europe/Berlin",
            &["MO", "TU", "WE", "TH", "FR"],
            9 * 60,
            17 * 60,
            at("2026-11-23T00:00:00Z"),
        );
        let text = write_availability(std::slice::from_ref(&week));
        assert!(
            text.contains("BEGIN:VAVAILABILITY") && text.contains("BEGIN:AVAILABLE"),
            "{text}"
        );
        assert!(
            text.contains("DTSTART;TZID=Europe/Berlin:20261123T090000"),
            "{text}"
        );
        assert!(text.contains("BEGIN:VTIMEZONE"), "{text}");
        let read = parse_availability(&text);
        assert_eq!(read.len(), 1);
        assert_eq!(
            read[0].available[0].period.recurrence,
            "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"
        );
        let busy = availability_busy(
            &read,
            at("2026-11-23T00:00:00Z"),
            at("2026-11-24T00:00:00Z"),
        );
        // Free 09:00-17:00 Berlin (08:00-16:00 UTC); busy around it.
        assert_eq!(
            busy,
            vec![
                (
                    at("2026-11-23T00:00:00Z"),
                    at("2026-11-23T08:00:00Z"),
                    "BUSY-UNAVAILABLE".into()
                ),
                (
                    at("2026-11-23T16:00:00Z"),
                    at("2026-11-24T00:00:00Z"),
                    "BUSY-UNAVAILABLE".into()
                ),
            ]
        );
        // A Saturday: busy all day.
        let weekend = availability_busy(
            &read,
            at("2026-11-28T00:00:00Z"),
            at("2026-11-29T00:00:00Z"),
        );
        assert_eq!(weekend.len(), 1);
    }

    #[test]
    fn stronger_priorities_override() {
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VAVAILABILITY\r\nUID:base\r\nDTSTAMP:20261101T000000Z\r\nBEGIN:AVAILABLE\r\nUID:a\r\nDTSTAMP:20261101T000000Z\r\nDTSTART:20261123T080000Z\r\nDTEND:20261123T160000Z\r\nRRULE:FREQ=DAILY\r\nEND:AVAILABLE\r\nEND:VAVAILABILITY\r\nBEGIN:VAVAILABILITY\r\nUID:trip\r\nDTSTAMP:20261101T000000Z\r\nPRIORITY:1\r\nBUSYTYPE:BUSY\r\nDTSTART:20261124T000000Z\r\nDTEND:20261125T000000Z\r\nEND:VAVAILABILITY\r\nEND:VCALENDAR\r\n";
        let list = parse_availability(text);
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].priority, 1);
        let busy = availability_busy(
            &list,
            at("2026-11-24T00:00:00Z"),
            at("2026-11-25T00:00:00Z"),
        );
        // The trip covers the whole day, working hours or not.
        assert_eq!(
            busy,
            vec![(
                at("2026-11-24T00:00:00Z"),
                at("2026-11-25T00:00:00Z"),
                "BUSY".into()
            )]
        );
    }
}
