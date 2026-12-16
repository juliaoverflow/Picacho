// free-busy-query: a calendar's busy times within a range, events and
// their repeats, tentative ones apart, transparent and cancelled ones and
// FREE periods left out.
use super::super::tests::{Repo, ask, body};
use super::*;

const QUERY: &str = r#"<c:free-busy-query xmlns:c="urn:ietf:params:xml:ns:caldav"><c:time-range start="20261201T000000Z" end="20261204T000000Z"/></c:free-busy-query>"#;

fn event(uid: &str, extra: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:{uid}\r\n{extra}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

#[test]
fn a_calendar_says_when_its_events_make_it_busy() {
    let standup = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:standup\r\nDTSTART:20261201T090000Z\r\nDTEND:20261201T091500Z\r\nRRULE:FREQ=DAILY\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:standup\r\nRECURRENCE-ID:20261202T090000Z\r\nDTSTART:20261202T090000Z\r\nDTEND:20261202T091500Z\r\nSTATUS:CANCELLED\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let lunch = event(
        "lunch",
        "DTSTART:20261201T120000Z\r\nDTEND:20261201T130000Z\r\n",
    );
    // Touching the lunch: one period with it.
    let coffee = event("coffee", "DTSTART:20261201T130000Z\r\nDURATION:PT30M\r\n");
    let maybe = event(
        "maybe",
        "DTSTART:20261202T150000Z\r\nDTEND:20261202T160000Z\r\nSTATUS:TENTATIVE\r\n",
    );
    let free = event(
        "free",
        "DTSTART:20261202T170000Z\r\nDTEND:20261202T180000Z\r\nTRANSP:TRANSPARENT\r\n",
    );
    let outside = event(
        "outside",
        "DTSTART:20261210T170000Z\r\nDTEND:20261210T180000Z\r\n",
    );
    let away = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VFREEBUSY\r\nUID:fb\r\nFREEBUSY;FBTYPE=BUSY-UNAVAILABLE:20261203T080000Z/PT2H\r\nFREEBUSY;FBTYPE=FREE:20261203T120000Z/20261203T130000Z\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n";
    let repo = Repo::with(&[
        ("cal1", "standup.ics", standup),
        ("cal1", "lunch.ics", &lunch),
        ("cal1", "coffee.ics", &coffee),
        ("cal1", "maybe.ics", &maybe),
        ("cal1", "free.ics", &free),
        ("cal1", "outside.ics", &outside),
        ("cal1", "away.ics", away),
    ]);
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), QUERY);
    assert_eq!(r.status, 200, "{}", body(&r));
    let b = crate::sync::ical::unfold(&body(&r)).join("\n");
    assert!(b.contains("BEGIN:VFREEBUSY"), "{b}");
    assert!(b.contains("DTSTART:20261201T000000Z") && b.contains("DTEND:20261204T000000Z"));
    assert!(
        b.contains(
            "FREEBUSY;FBTYPE=BUSY:20261201T090000Z/20261201T091500Z,20261201T120000Z/20261201T133000Z,20261203T090000Z/20261203T091500Z"
        ),
        "{b}"
    );
    assert!(b.contains("FREEBUSY;FBTYPE=BUSY-TENTATIVE:20261202T150000Z/20261202T160000Z"));
    assert!(b.contains("FREEBUSY;FBTYPE=BUSY-UNAVAILABLE:20261203T080000Z/20261203T100000Z"));
    assert!(!b.contains("20261202T090000Z"), "the cancelled repeat");
    assert!(!b.contains("20261202T170000Z"), "transparent");
    assert!(!b.contains("20261203T120000Z"), "free");
    assert!(!b.contains("20261210"), "outside the range");

    // In jCal where that's what's accepted.
    let json = handle(
        &repo,
        &Request {
            method: "REPORT".into(),
            path: "/dav/calendars/cal1/".into(),
            body: QUERY.as_bytes().to_vec(),
            accept: Some("application/calendar+json".into()),
            ..Default::default()
        },
    );
    assert_eq!(json.status, 200);
    let value: serde_json::Value = serde_json::from_slice(&json.body).unwrap();
    assert_eq!(value[0], "vcalendar");
    assert!(
        json.headers
            .iter()
            .any(|(n, v)| *n == "Content-Type" && v.starts_with("application/calendar+json"))
    );
}

#[test]
fn free_busy_queries_keep_to_a_range_of_a_year_and_their_kind() {
    let repo = Repo::with(&[]);
    let open = r#"<c:free-busy-query xmlns:c="urn:ietf:params:xml:ns:caldav"><c:time-range start="20261201T000000Z"/></c:free-busy-query>"#;
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), open);
    assert_eq!(r.status, 200);
    assert!(body(&r).contains("DTEND:20271202T000000Z"), "{}", body(&r));
    let none = r#"<c:free-busy-query xmlns:c="urn:ietf:params:xml:ns:caldav"/>"#;
    assert_eq!(
        ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), none).status,
        400
    );
    let backwards = r#"<c:free-busy-query xmlns:c="urn:ietf:params:xml:ns:caldav"><c:time-range start="20261201T000000Z" end="20261101T000000Z"/></c:free-busy-query>"#;
    assert_eq!(
        ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), backwards).status,
        400
    );
    // Address books have no free/busy.
    assert_eq!(
        ask(&repo, "REPORT", "/dav/addressbooks/book1/", Some(1), QUERY).status,
        403
    );
    assert_eq!(merged(vec![(5, 7), (1, 3), (2, 4), (4, 5)]), vec![(1, 7)]);
}
