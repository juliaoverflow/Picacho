use super::super::*;
use super::*;
use std::sync::{Arc, Mutex};

fn multistatus(items: &[(&str, &str)]) -> String {
    let responses: String = items
        .iter()
        .map(|(href, data)| {
            format!(
                "<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>\"{href}\"</d:getetag><c:calendar-data>{data}</c:calendar-data></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"
            )
        })
        .collect();
    format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\">{responses}</d:multistatus>"
    )
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}

fn server(port: u16) -> Server {
    Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    }
}

/// A rule in a calendar system no expander here reads.
const LUNAR: &str = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:moon\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nRRULE:FREQ=MONTHLY;RSCALE=X-MARTIAN\nSUMMARY:Moon walk\nEND:VEVENT\nEND:VCALENDAR\n";
/// The server's expansion of it: two occurrences in the range.
const LUNAR_EXPANDED: &str = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:moon\nRECURRENCE-ID:20261124T090000Z\nDTSTART:20261124T090000Z\nDTEND:20261124T100000Z\nSUMMARY:Moon walk\nEND:VEVENT\nBEGIN:VEVENT\nUID:moon\nRECURRENCE-ID:20261223T090000Z\nDTSTART:20261223T090000Z\nDTEND:20261223T100000Z\nSUMMARY:Moon walk\nEND:VEVENT\nEND:VCALENDAR\n";

#[test]
fn rules_no_expander_here_reads_are_told_apart() {
    let event = |rule: &str| ical::Event {
        start: 1_795_510_800,
        end: 1_795_514_400,
        recurrence: rule.into(),
        ..Default::default()
    };
    assert!(ical::expands_here(&event("")));
    assert!(ical::expands_here(&event("FREQ=WEEKLY;BYDAY=MO")));
    assert!(ical::expands_here(&event(
        "FREQ=MONTHLY;BYSETPOS=-1;BYDAY=FR"
    )));
    assert!(!ical::expands_here(&event("FREQ=MONTHLY;RSCALE=X-MARTIAN")));
    assert!(!ical::expands_here(&event("FREQ=X-LUNAR")));
}

#[test]
fn an_expand_answer_gives_each_occurrence_once() {
    assert_eq!(
        served_starts(LUNAR_EXPANDED),
        Some(vec![1_795_510_800, 1_798_016_400])
    );
    // A server that ignored `expand` sends the rule back.
    assert_eq!(served_starts(LUNAR), None);
    assert_eq!(served_starts(""), Some(Vec::new()));
    assert_eq!(
        expand_element((1_795_478_400, 1_798_156_800)),
        "<c:expand start=\"20261124T000000Z\" end=\"20261225T000000Z\"/>"
    );
}

/// RFC 4791 §9.6.5: a series whose rule Picacho can't expand is asked for
/// again, expanded, and shown at the server's times; the series itself is
/// kept as it was. A server that answers unexpanded isn't asked again.
#[test]
fn a_series_picacho_cant_expand_is_expanded_by_the_server() -> Result<()> {
    let expanding = Arc::new(Mutex::new(true));
    let e = expanding.clone();
    let (port, handle) = dav::test_server(4, move |method, path, body| match (method, path) {
        ("REPORT", "/cal/") if body.contains("calendar-query") => {
            assert!(
                body.contains("<c:calendar-data/>"),
                "a calendar that can be written is read whole: {body}"
            );
            ("207 Multi-Status", multistatus(&[("/cal/moon.ics", LUNAR)]))
        }
        ("REPORT", "/cal/") if body.contains("calendar-multiget") => {
            assert!(
                body.contains("<c:calendar-data><c:expand start=\""),
                "{body}"
            );
            assert!(body.contains("<d:href>/cal/moon.ics</d:href>"), "{body}");
            let data = if *e.lock().unwrap() {
                LUNAR_EXPANDED
            } else {
                LUNAR
            };
            ("207 Multi-Status", multistatus(&[("/cal/moon.ics", data)]))
        }
        _ => ("404 Not Found", String::new()),
    });
    let cal = Calendar {
        href: format!("http://127.0.0.1:{port}/cal/"),
        writable: true,
        ..Default::default()
    };
    let (from, to) = (1_795_478_400, 1_795_478_400 + 40 * 86_400);
    let (cals, events) = sync(
        &server(port),
        "secret",
        tls(),
        std::slice::from_ref(&cal),
        &[],
        &[],
        (from, to),
    )?;
    assert!(!cals[0].no_expand);
    assert_eq!(events.len(), 1);
    let moon = &events[0];
    assert_eq!(moon.event.recurrence, "FREQ=MONTHLY;RSCALE=X-MARTIAN");
    assert_eq!(
        moon.event.served_starts,
        Some(vec![1_795_510_800, 1_798_016_400])
    );
    let shown: Vec<i64> = ical::occurrences(&moon.event, &moon.overrides, from, to)
        .iter()
        .map(|o| o.start)
        .collect();
    assert_eq!(shown, [1_795_510_800, 1_798_016_400]);
    // Past what the server expanded, nothing more is known.
    let (_, until) = moon.event.served_within.unwrap();
    assert!(
        ical::occurrences(&moon.event, &moon.overrides, until, until + 400 * 86_400).is_empty()
    );
    // Expanded over a range leaving its first time out, that time still
    // shows, as before anything was expanded.
    let later = ical::Event {
        served_within: Some((from + 86_400, to)),
        ..moon.event.clone()
    };
    let shown: Vec<i64> = ical::occurrences(&later, &[], from, to)
        .iter()
        .map(|o| o.start)
        .collect();
    assert_eq!(shown, [1_795_510_800, 1_798_016_400]);
    // The series is written as it came, without what the server gave.
    assert!(!ical::to_store(&moon.event).contains("served"));

    // Read whole again, from a server that ignores `expand`: marked, and
    // shown at its first time as before.
    *expanding.lock().unwrap() = false;
    let (cals, events) = sync(&server(port), "secret", tls(), &[cal], &[], &[], (from, to))?;
    assert!(cals[0].no_expand);
    assert_eq!(events[0].event.served_starts, None);
    let seen = handle.join().unwrap();
    assert_eq!(seen.len(), 4);
    Ok(())
}

/// RFC 4791 §9.6.6: a calendar the account can only read is asked for its
/// series with only the changed occurrences from the range's start on;
/// before it, they show at their rule's times. A server refusing it is asked again
/// without it, and not asked with it after.
#[test]
fn a_read_only_calendar_is_read_with_a_limited_recurrence_set() -> Result<()> {
    const WEEKLY: &str = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nUID:w\nDTSTART:20261102T090000Z\nDTEND:20261102T100000Z\nRRULE:FREQ=WEEKLY\nSUMMARY:Standup\nEND:VEVENT\nBEGIN:VEVENT\nUID:w\nRECURRENCE-ID:20261130T090000Z\nDTSTART:20261130T100000Z\nDTEND:20261130T110000Z\nSUMMARY:Standup\nEND:VEVENT\nEND:VCALENDAR\n";
    let refusing = Arc::new(Mutex::new(false));
    let r = refusing.clone();
    let (port, handle) = dav::test_server(3, move |method, path, body| match (method, path) {
        ("REPORT", "/shared/") if body.contains("limit-recurrence-set") => {
            assert!(
                body.contains("<c:calendar-data><c:limit-recurrence-set start=\"20261124T000000Z\" end=\"22000101T000000Z\"/></c:calendar-data>"),
                "{body}"
            );
            if *r.lock().unwrap() {
                ("501 Not Implemented", String::new())
            } else {
                (
                    "207 Multi-Status",
                    multistatus(&[("/shared/w.ics", WEEKLY)]),
                )
            }
        }
        ("REPORT", "/shared/") => (
            "207 Multi-Status",
            multistatus(&[("/shared/w.ics", WEEKLY)]),
        ),
        _ => ("404 Not Found", String::new()),
    });
    let cal = Calendar {
        href: format!("http://127.0.0.1:{port}/shared/"),
        writable: false,
        ..Default::default()
    };
    let (from, to) = (1_795_478_400, 1_795_478_400 + 30 * 86_400);
    let (cals, events) = sync(
        &server(port),
        "secret",
        tls(),
        std::slice::from_ref(&cal),
        &[],
        &[],
        (from, to),
    )?;
    assert!(!cals[0].no_limit_set);
    let series = &events[0];
    // From the range on, as the server said, the moved one moved.
    let shown: Vec<i64> =
        ical::occurrences(&series.event, &series.overrides, from, from + 14 * 86_400)
            .iter()
            .map(|o| o.start)
            .collect();
    assert_eq!(shown, [1_796_032_800, 1_796_634_000]);
    // Before the range, the rule's times.
    let before: Vec<i64> =
        ical::occurrences(&series.event, &series.overrides, from - 14 * 86_400, from)
            .iter()
            .map(|o| o.start)
            .collect();
    assert_eq!(before, [1_794_819_600, 1_795_424_400]);

    *refusing.lock().unwrap() = true;
    let (cals, events) = sync(&server(port), "secret", tls(), &[cal], &[], &[], (from, to))?;
    assert!(cals[0].no_limit_set);
    assert_eq!(events[0].overrides.len(), 1);
    assert_eq!(handle.join().unwrap().len(), 3);
    Ok(())
}

/// A calendar read limited that may be written now is read whole again,
/// though nothing changed on the server: its series are written back
/// with every changed occurrence.
#[test]
fn a_calendar_that_may_be_written_now_is_read_whole() -> Result<()> {
    let (port, handle) = dav::test_server(1, move |method, path, body| match (method, path) {
        ("REPORT", "/shared/") => {
            assert!(body.contains("<c:calendar-data/>"), "{body}");
            ("207 Multi-Status", multistatus(&[]))
        }
        _ => ("404 Not Found", String::new()),
    });
    let (from, to) = (1_795_478_400, 1_795_478_400 + 30 * 86_400);
    let before = Calendar {
        href: format!("http://127.0.0.1:{port}/shared/"),
        writable: false,
        state: dav::State {
            ctag: "c1".into(),
            ..Default::default()
        },
        read_until: to + MARGIN,
        ..Default::default()
    };
    let now = Calendar {
        writable: true,
        ..before.clone()
    };
    let (cals, _) = sync(
        &server(port),
        "secret",
        tls(),
        &[now],
        &[before],
        &[],
        (from, to),
    )?;
    assert_eq!(cals[0].read_until, to + MARGIN);
    assert_eq!(handle.join().unwrap().len(), 1);
    Ok(())
}
