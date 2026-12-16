//! Repeating journal entries: each entry listed, one given its own text.
use super::*;

fn at(text: &str) -> i64 {
    chrono::NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S")
        .unwrap()
        .and_utc()
        .timestamp()
}

const WEEKLY: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nBEGIN:VJOURNAL\r\nUID:report\r\nDTSTART;VALUE=DATE:20261102\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nEXDATE;VALUE=DATE:20261109\r\nSUMMARY:Weekly report\r\nDESCRIPTION:What happened\r\nX-OTHER:kept\r\nEND:VJOURNAL\r\nBEGIN:VJOURNAL\r\nUID:report\r\nRECURRENCE-ID;VALUE=DATE:20261116\r\nDTSTART;VALUE=DATE:20261116\r\nSUMMARY:Week 3\r\nDESCRIPTION:Shipped it\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";

#[test]
fn a_repeating_entry_lists_each_entry() {
    let j = parse(WEEKLY).unwrap();
    assert_eq!(repeat_rule(&j).as_deref(), Some("FREQ=WEEKLY;COUNT=4"));
    let all = occurrences(&j, 0, i64::MAX / 2);
    // Four weeks, one left out.
    assert_eq!(
        all.iter().map(|o| o.at).collect::<Vec<_>>(),
        [
            at("20261102T000000"),
            at("20261116T000000"),
            at("20261123T000000")
        ]
    );
    assert!(all.iter().all(|o| o.all_day));
    assert_eq!(all[0].summary, "Weekly report");
    assert!(!all[0].changed);
    assert_eq!(all[1].summary, "Week 3");
    assert_eq!(all[1].description, "Shipped it");
    assert!(all[1].changed);
    // One that doesn't repeat has none.
    let plain = parse(&WEEKLY.replace("RRULE:FREQ=WEEKLY;COUNT=4\r\n", "")).unwrap();
    assert!(repeat_rule(&plain).is_none());
    assert!(occurrences(&plain, 0, i64::MAX / 2).is_empty());
    assert!(with_occurrence(&plain, 0, "a", "b", 0).is_err());
}

#[test]
fn an_entry_gets_text_of_its_own() {
    let j = parse(WEEKLY).unwrap();
    let now = at("20261201T120000");
    // A new override, written as the series' DTSTART is.
    let written = with_occurrence(&j, at("20261123T000000"), "Week 4", "Holidays", now).unwrap();
    assert!(
        written
            .source
            .contains("RECURRENCE-ID;VALUE=DATE:20261123\r\n")
    );
    assert!(written.source.contains("X-OTHER:kept"));
    let all = occurrences(&written, 0, i64::MAX / 2);
    assert_eq!(all[2].summary, "Week 4");
    assert_eq!(all[2].description, "Holidays");
    // The one there already, changed in place.
    let again = with_occurrence(
        &written,
        at("20261116T000000"),
        "Week 3",
        "Shipped it twice",
        now,
    )
    .unwrap();
    assert_eq!(again.source.matches("RECURRENCE-ID").count(), 2);
    assert_eq!(
        occurrences(&again, 0, i64::MAX / 2)[1].description,
        "Shipped it twice"
    );
    // Saved, the series is still the entry read, its occurrences kept.
    let text = to_text(&again, now);
    let back = parse(&text).unwrap();
    assert_eq!(back.summary, "Weekly report");
    assert_eq!(occurrences(&back, 0, i64::MAX / 2).len(), 3);
}
