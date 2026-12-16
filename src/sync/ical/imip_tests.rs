use super::super::{PartStat, from_message, reply};
use super::*;

fn mail(method: &str, calendar: &str) -> Vec<u8> {
    format!(
        "From: bo@example.se\r\nTo: ana@example.org\r\nSubject: x\r\nMIME-Version: 1.0\r\nContent-Type: text/calendar; method={method}; charset=utf-8\r\n\r\n{calendar}"
    )
    .into_bytes()
}

const TASK: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VTODO\r\nUID:report@example.se\r\nDTSTAMP:20261201T090000Z\r\nSUMMARY:Write the report\r\nDUE:20261210T170000Z\r\nPRIORITY:1\r\nSEQUENCE:2\r\nORGANIZER;CN=Bo:mailto:bo@example.se\r\nATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:ana@example.org\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

#[test]
fn a_task_assigned_by_mail_is_read() {
    let cal = from_message(&mail("REQUEST", TASK)).expect("a task is found");
    assert_eq!(cal.method, "REQUEST");
    assert!(cal.events.is_empty(), "a task isn't an event");
    let task = &cal.tasks[0];
    assert!(task.task);
    assert_eq!(task.uid, "report@example.se");
    assert_eq!(task.summary, "Write the report");
    assert_eq!(task.priority, 1);
    assert_eq!(task.start, 1_796_922_000, "due");
    assert_eq!(task.organizer.as_ref().unwrap().email, "bo@example.se");
    assert_eq!(task.attendees[0].email, "ana@example.org");
}

#[test]
fn a_task_answer_is_a_vtodo_without_times() {
    let cal = from_message(&mail("REQUEST", TASK)).unwrap();
    let answer = reply(&cal.tasks[0], "ana@example.org", "Ana", PartStat::Accepted).unwrap();
    assert!(answer.contains("METHOD:REPLY"));
    assert!(answer.contains("BEGIN:VTODO") && answer.contains("END:VTODO"));
    assert!(!answer.contains("VEVENT"));
    assert!(!answer.contains("DTSTART") && !answer.contains("DUE"));
    assert!(answer.contains("SEQUENCE:2"));
    assert!(answer.contains("ATTENDEE;PARTSTAT=ACCEPTED;CN=\"Ana\":mailto:ana@example.org"));
}

#[test]
fn a_journal_entry_by_mail_is_read_on_its_own() {
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Stockholm\r\nBEGIN:STANDARD\r\nDTSTART:19701025T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\nBEGIN:VJOURNAL\r\nUID:minutes@example.se\r\nDTSTAMP:20261201T090000Z\r\nDTSTART;VALUE=DATE:20261201\r\nSUMMARY:Minutes\r\nDESCRIPTION:We agreed\\, at last.\r\nCATEGORIES:Board,Notes\r\nORGANIZER:mailto:bo@example.se\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
    let cal = from_message(&mail("PUBLISH", text)).expect("a note is found");
    let note = &cal.journals[0];
    assert_eq!(note.uid, "minutes@example.se");
    assert_eq!(note.summary, "Minutes");
    assert_eq!(note.description, "We agreed, at last.");
    assert_eq!(note.categories, ["Board", "Notes"]);
    assert_ne!(note.date, 0);
    // Kept as a calendar object of its own: no METHOD, its zone with it.
    assert!(!note.source.contains("METHOD"));
    assert!(note.source.contains("BEGIN:VTIMEZONE"));
    assert_eq!(organizer_in(&note.source).as_deref(), Some("bo@example.se"));
}

#[test]
fn free_busy_by_mail_is_read() {
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REPLY\r\nBEGIN:VFREEBUSY\r\nUID:fb-1\r\nDTSTART:20261124T000000Z\r\nDTEND:20261125T000000Z\r\nORGANIZER:mailto:ana@example.org\r\nATTENDEE;CN=Bo:mailto:bo@example.se\r\nFREEBUSY;FBTYPE=BUSY:20261124T130000Z/PT30M,20261124T090000Z/20261124T100000Z\r\nFREEBUSY;FBTYPE=FREE:20261124T100000Z/20261124T130000Z\r\nFREEBUSY;FBTYPE=BUSY-TENTATIVE:20261124T150000Z/PT1H\r\nFREEBUSY;FBTYPE=BUSY-UNAVAILABLE:20261124T000000Z/20261124T080000Z\r\nEND:VFREEBUSY\r\nEND:VCALENDAR\r\n";
    let cal = from_message(&mail("REPLY", text)).expect("free/busy is found");
    let fb = &cal.free_busy[0];
    assert_eq!(fb.uid, "fb-1");
    assert_eq!(fb.whose("REPLY").unwrap().email, "bo@example.se");
    assert_eq!(fb.whose("PUBLISH").unwrap().email, "ana@example.org");
    assert_eq!((fb.start, fb.end), (1_795_478_400, 1_795_564_800));
    let kinds: Vec<(i64, BusyKind)> = fb.busy.iter().map(|b| (b.start, b.kind)).collect();
    assert_eq!(
        kinds,
        [
            (1_795_478_400, BusyKind::Unavailable),
            (1_795_510_800, BusyKind::Busy),
            (1_795_525_200, BusyKind::Busy),
            (1_795_532_400, BusyKind::Tentative),
        ],
        "in order, free ones left out"
    );
    assert_eq!(
        fb.busy[2].end - fb.busy[2].start,
        1800,
        "a period by its length"
    );
}

#[test]
fn a_free_busy_answer_covers_what_was_asked_within_bounds() {
    let asked = BusyTimes {
        uid: "fb-2".into(),
        organizer: Some(Attendee {
            email: "bo@example.se".into(),
            name: "Bo".into(),
            ..Default::default()
        }),
        start: 1_000,
        end: 1_000 + 400 * 86_400,
        ..Default::default()
    };
    // From now, at most the longest span.
    let (from, to) = asked.answer_span(5_000);
    assert_eq!(from, 5_000);
    assert_eq!(to - from, MOST_FREE_BUSY_DAYS * 86_400);
    // None asked: two weeks.
    let open = BusyTimes::default();
    let (from, to) = open.answer_span(5_000);
    assert_eq!(to - from, DEFAULT_FREE_BUSY_DAYS * 86_400);
    let text = free_busy_reply(
        &asked,
        "ana@example.org",
        "Ana",
        10_000,
        20_000,
        &[(9_000, 11_000), (15_000, 16_000), (30_000, 31_000)],
    )
    .unwrap();
    assert!(text.contains("METHOD:REPLY\r\n"));
    assert!(text.contains("UID:fb-2\r\n"));
    assert!(text.contains("ORGANIZER;CN=Bo:mailto:bo@example.se\r\n"));
    assert!(text.contains("ATTENDEE;CN=Ana:mailto:ana@example.org\r\n"));
    // Clipped to the span; those outside it left out; nothing about events.
    assert!(text.contains("FREEBUSY;FBTYPE=BUSY:19700101T024640Z/19700101T030320Z\r\n"));
    assert!(text.contains("FREEBUSY;FBTYPE=BUSY:19700101T041000Z/19700101T042640Z\r\n"));
    assert_eq!(text.matches("FREEBUSY;").count(), 2);
    assert!(!text.contains("SUMMARY"));
    // A request that names no one to answer can't be answered.
    assert!(free_busy_reply(&BusyTimes::default(), "a@b.c", "", 0, 1, &[]).is_err());
}

#[test]
fn a_message_with_an_event_still_reads_as_before() {
    let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20261201T090000Z\r\nDTEND:20261201T100000Z\r\nSUMMARY:Meeting\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let cal = from_message(&mail("REQUEST", text)).unwrap();
    assert_eq!(cal.events.len(), 1);
    assert!(cal.tasks.is_empty() && cal.journals.is_empty() && cal.free_busy.is_empty());
}

#[test]
fn many_components_are_read_up_to_a_bound() {
    let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\n");
    for i in 0..(MOST + 10) {
        text.push_str(&format!(
            "BEGIN:VJOURNAL\r\nUID:n{i}\r\nSUMMARY:{i}\r\nEND:VJOURNAL\r\n"
        ));
    }
    text.push_str("END:VCALENDAR\r\n");
    let cal = from_message(&mail("PUBLISH", &text)).unwrap();
    assert_eq!(cal.journals.len(), MOST);
}
