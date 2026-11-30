//! Calendars as `.ics` files (RFC 5545 §3.4: one VCALENDAR holding many
//! components): a calendar's events written as one to export, and a file's
//! events gathered by UID (each repeating event with its changed
//! occurrences) to import.
use super::{Event, escape, fold, task_to_store, to_store, to_store_all, with_timezones};

/// An event (a repeating one's series, with its changed occurrences) or a
/// task as its own calendar object, as it is saved to a server.
pub fn object_of(event: &Event, overrides: &[Event]) -> String {
    if event.task {
        task_to_store(event)
    } else if overrides.is_empty() {
        to_store(event)
    } else {
        to_store_all(event, overrides)
    }
}

/// The parts of a calendar object, as written (folded): its time zones
/// (VTIMEZONE, by TZID) and its other components (VEVENT, VTODO,
/// VJOURNAL…). The calendar's own properties (VERSION, PRODID, METHOD…)
/// are left out.
fn parts_of(object: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut zones = Vec::new();
    let mut components = Vec::new();
    // The component being copied: its kind, its text, and how deep in
    // it (VALARMs, a VTIMEZONE's STANDARD and DAYLIGHT) the line is.
    let mut current: Option<(String, String, usize)> = None;
    for line in object.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let upper = line.to_ascii_uppercase();
        match current.as_mut() {
            None => {
                if let Some(kind) = upper.strip_prefix("BEGIN:")
                    && kind != "VCALENDAR"
                {
                    current = Some((kind.to_owned(), format!("{line}\r\n"), 0));
                }
            }
            Some((kind, text, depth)) => {
                text.push_str(line);
                text.push_str("\r\n");
                if upper.starts_with("BEGIN:") {
                    *depth += 1;
                } else if upper.starts_with("END:") {
                    if *depth > 0 {
                        *depth -= 1;
                    } else {
                        let (kind, text) = (std::mem::take(kind), std::mem::take(text));
                        current = None;
                        if kind == "VTIMEZONE" {
                            let tzid = text
                                .split("\r\n")
                                .find_map(|l| {
                                    let (name, value) = l.split_once(':')?;
                                    name.eq_ignore_ascii_case("TZID").then(|| value.trim())
                                })
                                .unwrap_or("")
                                .to_ascii_uppercase();
                            zones.push((tzid, text));
                        } else {
                            components.push(text);
                        }
                    }
                }
            }
        }
    }
    (zones, components)
}

/// Calendar objects (each a whole VCALENDAR, as `object_of` writes them or
/// a server keeps them) as one calendar named `name` (`X-WR-CALNAME`, which
/// calendar apps name an imported calendar by): every component in one
/// VCALENDAR, each time zone they use defined once.
pub fn bundle<'a>(objects: impl IntoIterator<Item = &'a str>, name: &str) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    out.push_str(concat!(
        "PRODID:-//Pinal Technologies//Picacho ",
        env!("CARGO_PKG_VERSION"),
        "//EN\r\n"
    ));
    out.push_str("CALSCALE:GREGORIAN\r\n");
    if !name.trim().is_empty() {
        out.push_str(&fold(&format!("X-WR-CALNAME:{}", escape(name.trim()))));
    }
    let mut zones: Vec<(String, String)> = Vec::new();
    let mut components = String::new();
    for object in objects {
        let (z, c) = parts_of(object);
        for (tzid, text) in z {
            if !zones.iter().any(|(id, _)| *id == tzid) {
                zones.push((tzid, text));
            }
        }
        for text in c {
            components.push_str(&text);
        }
    }
    for (_, text) in &zones {
        out.push_str(text);
    }
    out.push_str(&components);
    out.push_str("END:VCALENDAR\r\n");
    with_timezones(&out)
}

/// A file's events gathered by UID: each event, or a repeating one's
/// series with its changed occurrences (RECURRENCE-ID). Occurrences whose
/// series isn't in the file stand as events of their own, the first of
/// each UID. Events without a UID are kept apart, as they came.
pub fn grouped(events: Vec<Event>) -> Vec<(Event, Vec<Event>)> {
    let mut out: Vec<(Option<Event>, Vec<Event>)> = Vec::new();
    let mut at: std::collections::HashMap<String, usize> = Default::default();
    for e in events {
        if e.uid.trim().is_empty() {
            out.push((Some(e), Vec::new()));
            continue;
        }
        let i = *at.entry(e.uid.clone()).or_insert_with(|| {
            out.push((None, Vec::new()));
            out.len() - 1
        });
        let (series, overrides) = &mut out[i];
        if e.recurrence_id.is_some() {
            overrides.push(e);
        } else if series.is_none() {
            *series = Some(e);
        }
    }
    out.into_iter()
        .filter_map(|(series, overrides)| match series {
            Some(s) => Some((s, overrides)),
            None => {
                let mut first = overrides.into_iter().next()?;
                first.recurrence_id = None;
                first.this_and_future = false;
                first.source.clear();
                Some((first, Vec::new()))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\nBEGIN:VTIMEZONE\r\nTZID:Custom Zone\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:weekly\r\nDTSTART;TZID=Custom Zone:20270104T090000\r\nDTEND;TZID=Custom Zone:20270104T100000\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nSUMMARY:Standup\r\nBEGIN:VALARM\r\nTRIGGER:-PT10M\r\nACTION:DISPLAY\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:weekly\r\nRECURRENCE-ID;TZID=Custom Zone:20270111T090000\r\nDTSTART;TZID=Custom Zone:20270111T110000\r\nDTEND;TZID=Custom Zone:20270111T120000\r\nSUMMARY:Standup (moved)\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:once\r\nDTSTART;VALUE=DATE:20270201\r\nDTEND;VALUE=DATE:20270202\r\nSUMMARY:Holiday\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn a_files_events_are_gathered_by_uid() {
        let groups = grouped(super::super::parse(FILE).events);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0.summary, "Standup");
        assert_eq!(groups[0].1.len(), 1);
        assert_eq!(groups[0].1[0].summary, "Standup (moved)");
        assert_eq!(groups[1].0.summary, "Holiday");
        assert!(groups[1].1.is_empty());
    }

    #[test]
    fn calendars_are_bundled_into_one_file_with_their_zones() {
        let other = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTIMEZONE\r\nTZID:Custom Zone\r\nBEGIN:STANDARD\r\nDTSTART:19700101T000000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VTODO\r\nUID:task\r\nSUMMARY:Pay rent\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        let text = bundle([FILE, other], "Home; and away");
        assert!(text.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(text.ends_with("END:VCALENDAR\r\n"));
        assert_eq!(text.matches("BEGIN:VCALENDAR").count(), 1);
        assert_eq!(text.matches("BEGIN:VTIMEZONE").count(), 1, "{text}");
        assert_eq!(text.matches("BEGIN:VEVENT").count(), 3);
        assert_eq!(text.matches("BEGIN:VALARM").count(), 1);
        assert_eq!(text.matches("BEGIN:VTODO").count(), 1);
        assert!(!text.contains("METHOD:"));
        assert!(text.contains("X-WR-CALNAME:Home\\; and away\r\n"));
        // Read back, the same events.
        let back = super::super::parse(&text);
        assert_eq!(back.events.len(), 3);
        assert_eq!(
            back.events[0].start,
            super::super::parse(FILE).events[0].start
        );
    }

    #[test]
    fn an_event_bundled_from_its_fields_reads_back() {
        let e = Event {
            uid: "lunch".into(),
            summary: "Lunch".into(),
            start: 1_800_000_000,
            end: 1_800_003_600,
            tzid: "Europe/Stockholm".into(),
            ..Default::default()
        };
        let text = bundle([object_of(&e, &[]).as_str()], "");
        assert!(text.contains("BEGIN:VTIMEZONE"), "{text}");
        let back = super::super::parse(&text);
        assert_eq!(back.events.len(), 1);
        assert_eq!(back.events[0].start, e.start);
        assert_eq!(back.events[0].summary, "Lunch");
    }
}
