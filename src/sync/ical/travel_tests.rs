use super::super::{Event, parse};
use super::*;

fn event(kept: &str) -> Event {
    Event {
        kept: kept.to_owned(),
        ..Default::default()
    }
}

#[test]
fn apples_travel_time_is_read() {
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:t1\r\nDTSTART:20261201T090000Z\r\nDTEND:20261201T100000Z\r\nSUMMARY:Dentist\r\nX-APPLE-TRAVEL-DURATION;VALUE=DURATION:PT45M\r\nX-APPLE-TRAVEL-START;ROUTING=CAR;VALUE=URI;X-ADDRESS=Home;X-TITLE=Home:\r\nX-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let e = &parse(text).events[0];
    assert_eq!(e.travel_time(), Some(2700));
    assert!(
        e.details()
            .iter()
            .any(|(label, text)| *label == t!("sync-ical-travel-time") && text.contains("45")),
        "shown with the event's details"
    );
}

#[test]
fn travel_time_is_set_changed_and_taken_off() {
    let mut e = event(
        "X-APPLE-TRAVEL-DURATION;VALUE=DURATION:PT15M\r\nX-APPLE-TRAVEL-START;VALUE=URI:geo:1,2\r\nX-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC\r\nTRANSP:OPAQUE\r\nBEGIN:VALARM\r\nX-APPLE-TRAVEL-DURATION:PT1H\r\nEND:VALARM\r\n",
    );
    assert_eq!(e.travel_time(), Some(900));
    // A changed time keeps where the trip starts.
    e.set_travel_time(Some(5400));
    assert_eq!(e.travel_time(), Some(5400));
    assert!(
        e.kept
            .starts_with("X-APPLE-TRAVEL-DURATION;VALUE=DURATION:PT1H30M\r\n")
    );
    assert!(e.kept.contains("X-APPLE-TRAVEL-START"));
    assert_eq!(
        e.kept.matches("X-APPLE-TRAVEL-DURATION").count(),
        2,
        "the alarm's stays"
    );
    // Taken off: where it starts goes with it; the rest stays.
    e.set_travel_time(None);
    assert_eq!(e.travel_time(), None);
    assert!(!e.kept.contains("X-APPLE-TRAVEL-START"));
    assert!(!e.kept.contains("ADVISORY"));
    assert!(e.kept.contains("TRANSP:OPAQUE"));
    assert!(
        e.kept
            .contains("BEGIN:VALARM\r\nX-APPLE-TRAVEL-DURATION:PT1H\r\nEND:VALARM")
    );
}

#[test]
fn travel_time_is_bounded() {
    assert_eq!(event("X-APPLE-TRAVEL-DURATION:P3D\r\n").travel_time(), None);
    assert_eq!(
        event("X-APPLE-TRAVEL-DURATION:-PT10M\r\n").travel_time(),
        None
    );
    let mut e = event("");
    e.set_travel_time(Some(10 * 86_400));
    assert_eq!(e.travel_time(), Some(MOST_TRAVEL));
    e.set_travel_time(Some(0));
    assert_eq!(e.travel_time(), None);
    assert_eq!(duration_text(3600), "PT1H");
    assert_eq!(duration_text(61), "PT1M1S");
}

#[test]
fn travel_time_is_written_back_with_the_event() {
    let mut e = parse("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:t2\r\nDTSTART:20261201T090000Z\r\nDTEND:20261201T100000Z\r\nSUMMARY:Lunch\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").events[0].clone();
    e.set_travel_time(Some(1200));
    // Edited: written from its fields, as saving does.
    e.source.clear();
    let text = crate::sync::ical::to_store(&e);
    assert!(
        text.contains("X-APPLE-TRAVEL-DURATION;VALUE=DURATION:PT20M"),
        "{text}"
    );
    assert_eq!(parse(&text).events[0].travel_time(), Some(1200));
}
