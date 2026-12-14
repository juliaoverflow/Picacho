use super::*;

fn series() -> Event {
    ical::parse(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u1@proton.me\r\nDTSTAMP:20261101T000000Z\r\n\
         DTSTART:20261123T090000Z\r\nDTEND:20261123T100000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\n\
         EXDATE:20261130T090000Z\r\nSUMMARY:Planning\r\nSEQUENCE:2\r\n\
         ORGANIZER;CN=Ana:mailto:ana@proton.me\r\n\
         ATTENDEE;CN=Bo;PARTSTAT=ACCEPTED:mailto:bo@proton.me\r\n\
         ATTENDEE;CN=Cy;PARTSTAT=NEEDS-ACTION:mailto:cy@example.org\r\n\
         BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\n\
         END:VEVENT\r\nEND:VCALENDAR\r\n",
    )
    .events
    .remove(0)
}

/// The third repeat as an event of its own: its times, the series'
/// details, no rule, the answer given only by the one answering.
#[test]
fn one_repeat_becomes_its_own_with_the_answer() {
    let s = series();
    let third = s.start + 14 * 86_400;
    let one = single_edit(&s, third, "cy@example.org", PartStat::Declined).unwrap();
    assert_eq!(one.recurrence_id, Some(third));
    assert_eq!((one.start, one.end), (third, third + 3_600));
    assert!(one.recurrence.is_empty() && one.exdates.is_empty() && one.alarms.is_empty());
    assert_eq!((one.summary.as_str(), one.sequence), ("Planning", 2));
    let status = |who: &str| {
        one.attendees
            .iter()
            .find(|a| a.email == who)
            .and_then(|a| a.status)
    };
    assert_eq!(status("cy@example.org"), Some(PartStat::Declined));
    assert_eq!(status("bo@proton.me"), Some(PartStat::Accepted));
    let written = ical::write_event(&one);
    assert!(written.contains("RECURRENCE-ID"), "{written}");
    assert!(!written.contains("RRULE"), "{written}");
    let parts = split_event(&written, "-//Proton AG//test 1//EN", &|e: &str| {
        attendee_token("u1@proton.me", e)
    });
    assert!(parts.shared_signed.contains("RECURRENCE-ID"));
    assert!(
        parts
            .clear
            .contains(&(attendee_token("u1@proton.me", "cy@example.org"), DECLINED))
    );
}

#[test]
fn only_real_repeats_of_guests_are_split() {
    let s = series();
    // Not a start of the series; one taken out; after its last.
    assert!(single_edit(&s, s.start + 3_600, "cy@example.org", PartStat::Accepted).is_none());
    assert!(
        single_edit(
            &s,
            s.start + 7 * 86_400,
            "cy@example.org",
            PartStat::Accepted
        )
        .is_none()
    );
    assert!(
        single_edit(
            &s,
            s.start + 35 * 86_400,
            "cy@example.org",
            PartStat::Accepted
        )
        .is_none()
    );
    // Not a guest.
    assert!(single_edit(&s, s.start, "dee@example.org", PartStat::Accepted).is_none());
}

/// A single edit is told by Proton's `RecurrenceID`, or else by its clear
/// signed part.
#[test]
fn single_edits_are_told_from_their_series() {
    use protected_email_bridge::mobile::calendar::Part;
    let part = |data: &str| Part {
        kind: part_type::SIGNED,
        data: data.into(),
        ..Default::default()
    };
    let listed = CalendarEvent {
        recurrence_id: Some(42),
        ..Default::default()
    };
    assert_eq!(repeat_of(&listed), Some(42));
    let edit = CalendarEvent {
        shared_events: vec![part(
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u1\r\nDTSTART:20261130T090000Z\r\nRECURRENCE-ID:20261130T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )],
        ..Default::default()
    };
    assert_eq!(repeat_of(&edit), Some(1_796_029_200));
    let series = CalendarEvent {
        shared_events: vec![part(
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:u1\r\nDTSTART:20261123T090000Z\r\nRRULE:FREQ=WEEKLY\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        )],
        ..Default::default()
    };
    assert_eq!(repeat_of(&series), None);
}
