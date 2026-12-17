use super::*;
use crate::sync::ical::{self, PartStat};

fn at(text: &str) -> i64 {
    chrono::NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S")
        .unwrap()
        .and_utc()
        .timestamp()
}

fn vcal(body: &str) -> String {
    format!("BEGIN:VCALENDAR\r\nVERSION:1.0\r\nPRODID:-//Nokia//EN\r\n{body}END:VCALENDAR\r\n")
}

#[test]
fn only_version_one_objects_are_vcalendar() {
    assert!(is_vcal(&vcal("")));
    assert!(is_vcal("BEGIN:VCALENDAR\nversion:1.0\nEND:VCALENDAR\n"));
    assert!(!is_vcal(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nEND:VCALENDAR\r\n"
    ));
    // VERSION of a component isn't the calendar's.
    assert!(!is_vcal(
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nVERSION:1.0\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    ));
    assert!(!is_vcal("VERSION:1.0\r\n"));
    assert!(!is_vcal("BEGIN:VCALENDAR\r\nVERSIONX:1.0\r\n"));
}

#[test]
fn an_event_is_read_with_its_time_zone() {
    let cal = ical::parse(&vcal(
        "TZ:-05\r\nBEGIN:VEVENT\r\nUID:e1\r\nSUMMARY:Lunch\\; with Bo\r\nLOCATION:Caf\u{e9}\r\nDTSTART:20240115T100000\r\nDTEND:20240115T113000\r\nEND:VEVENT\r\n",
    ));
    assert_eq!(cal.events.len(), 1);
    let e = &cal.events[0];
    assert_eq!(e.uid, "e1");
    assert_eq!(e.summary, "Lunch; with Bo");
    assert_eq!(e.location, "Caf\u{e9}");
    assert_eq!(e.start, at("20240115T150000"));
    assert_eq!(e.end, at("20240115T163000"));
    assert!(e.utc);
    assert!(cal.text.contains("VERSION:2.0"));
    assert!(e.source.contains("DTSTAMP:"));
}

#[test]
fn without_tz_times_float() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:f\r\nDTSTART:20240115T100000\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(e.floating);
    assert!(e.source.contains("DTSTART:20240115T100000\r\n"));
}

#[test]
fn daylight_rules_find_the_zone_that_keeps_them() {
    let cal = ical::parse(&vcal(
        "TZ:-05\r\nDAYLIGHT:TRUE;-04;20240310T020000;20241103T020000;EST;EDT\r\nBEGIN:VEVENT\r\nUID:d\r\nDTSTART:20240710T100000\r\nRRULE:W1 WE #0\r\nEND:VEVENT\r\n",
    ));
    let e = &cal.events[0];
    assert_eq!(e.start, at("20240710T140000"));
    let zone: chrono_tz::Tz = e.tzid.parse().unwrap();
    assert_eq!(
        zone.offset_from_utc_datetime(
            &chrono::NaiveDate::from_ymd_opt(2024, 1, 10)
                .unwrap()
                .and_hms_opt(12, 0, 0)
                .unwrap()
        )
        .fix()
        .local_minus_utc(),
        -5 * 3600
    );
    // After the change back, the repeat keeps 10:00 local (15:00 UTC).
    let repeats = ical::occurrences(e, &[], at("20241120T000000"), at("20241121T000000"));
    assert_eq!(repeats.len(), 1);
    assert_eq!(repeats[0].start, at("20241120T150000"));
}

#[test]
fn daylight_rules_no_zone_keeps_are_applied_as_written() {
    // No zone has +03:17 daylight time: the rule's offset is used.
    let zone = Zone::read(&[
        Prop {
            name: "TZ".into(),
            value: "+0300".into(),
            ..Default::default()
        },
        Prop {
            name: "DAYLIGHT".into(),
            value: "TRUE;+03:17;20240301T000000;20240401T000000".into(),
            ..Default::default()
        },
    ]);
    assert!(zone.iana.is_none());
    let t = |s: &str| chrono::NaiveDateTime::parse_from_str(s, STAMP).unwrap();
    assert_eq!(
        zone.to_utc(t("20240315T120000")),
        Some(t("20240315T084300"))
    );
    assert_eq!(
        zone.to_utc(t("20240415T120000")),
        Some(t("20240415T090000"))
    );
}

#[test]
fn quoted_printable_with_soft_breaks_and_charsets() {
    let text = vcal(
        "BEGIN:VEVENT\r\nUID:q\r\nDTSTART:20240115T100000Z\r\nSUMMARY;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Gr=C3=BC=C3=9Fe\r\nDESCRIPTION;QUOTED-PRINTABLE;CHARSET=ISO-8859-1:Caf=E9 au lait=0D=0A=\r\nsecond line, = sign=\r\n\r\nLOCATION:Room 1\r\nEND:VEVENT\r\n",
    );
    let e = &ical::parse(&text).events[0];
    assert_eq!(e.summary, "Grüße");
    assert_eq!(e.description, "Café au lait\nsecond line, = sign");
    assert_eq!(e.location, "Room 1");
}

#[test]
fn eight_bit_values_are_read_in_their_charset() {
    let mut bytes =
        vcal("BEGIN:VEVENT\r\nUID:c\r\nDTSTART:20240115T100000Z\r\nSUMMARY;CHARSET=ISO-8859-1:Fr")
            .replace("END:VCALENDAR\r\n", "")
            .into_bytes();
    bytes
        .extend_from_slice(b"\xFChst\xFCck\r\nLOCATION:K\xF6ln\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n");
    let text = to_icalendar(&bytes, Some("iso-8859-15"));
    let e = &ical::parse(&text).events[0];
    assert_eq!(e.summary, "Frühstück");
    // No CHARSET of its own: the part's.
    assert_eq!(e.location, "Köln");
    // Neither: UTF-8 where it is that, else Windows-1252.
    let e = &ical::parse_file(&bytes).events[0];
    assert_eq!(e.location, "Köln");
}

#[test]
fn utf16_files_are_read() {
    let text =
        vcal("BEGIN:VEVENT\r\nUID:u\r\nDTSTART:20240115T100000Z\r\nSUMMARY:Tee\r\nEND:VEVENT\r\n");
    let mut bytes = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    assert!(is_vcal_bytes(&bytes));
    assert_eq!(ical::parse_file(&bytes).events[0].summary, "Tee");
}

#[test]
fn dcreated_and_last_modified_become_icalendar_stamps() {
    let e = &ical::parse(&vcal(
        "TZ:+01\r\nBEGIN:VEVENT\r\nUID:s\r\nDCREATED:20240101T120000\r\nLAST-MODIFIED:20240102T080000Z\r\nDTSTART:20240115T100000\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(e.source.contains("CREATED:20240101T110000Z\r\n"));
    assert!(e.source.contains("DTSTAMP:20240102T080000Z\r\n"));
    assert!(e.source.contains("LAST-MODIFIED:20240102T080000Z\r\n"));
    assert!(!e.source.contains("DCREATED"));
}

#[test]
fn dalarm_and_aalarm_become_reminders() {
    let e = &ical::parse(&vcal(
        "TZ:+00\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Dentist\r\nDTSTART:20240115T100000\r\nDALARM:20240115T094500;;;Leave now\r\nAALARM;TYPE=WAVE;VALUE=URL:20240115T090000;PT5M;2;file:///sounds/bell.wav\r\nMALARM:20240114T100000;;;bo@example.org;Tomorrow\r\nPALARM:20240115T090000;;;C:\\\\run.exe\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    // The plain one is a reminder Picacho edits, 15 minutes before.
    assert_eq!(e.alarms, vec![900]);
    assert!(e.kept.contains("ACTION:AUDIO\r\n"));
    assert!(e.kept.contains("TRIGGER:-PT1H\r\n"));
    assert!(e.kept.contains("ATTACH:file:///sounds/bell.wav\r\n"));
    assert!(e.kept.contains("REPEAT:2\r\nDURATION:PT5M\r\n"));
    assert!(e.kept.contains("ACTION:EMAIL\r\n"));
    assert!(e.kept.contains("TRIGGER:-P1D\r\n"));
    assert!(e.kept.contains("ATTENDEE:mailto:bo@example.org\r\n"));
    // A procedure to run isn't carried over.
    assert!(!e.source.contains("run.exe"));
    assert!(
        e.source
            .contains("ACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nDESCRIPTION:Leave now\r\n")
    );
    assert_eq!(e.reminders().len(), 3);
}

#[test]
fn a_tasks_reminder_is_relative_to_when_it_is_due() {
    let tasks = ical::parse_tasks(&vcal(
        "BEGIN:VTODO\r\nUID:t\r\nSUMMARY:File taxes\r\nDUE:20240415T170000Z\r\nDALARM:20240415T160000Z\r\nSTATUS:NEEDS ACTION\r\nPRIORITY:1\r\nEND:VTODO\r\n",
    ));
    assert_eq!(tasks.len(), 1);
    let t = &tasks[0];
    assert!(t.task && !t.completed);
    assert_eq!(t.start, at("20240415T170000"));
    assert_eq!(t.priority, 1);
    assert_eq!(t.status, "NEEDS-ACTION");
    assert!(t.source.contains("TRIGGER;RELATED=END:-PT1H\r\n"));
    let done = ical::parse_tasks(&vcal(
        "BEGIN:VTODO\r\nUID:t2\r\nDUE:20240415T170000Z\r\nSTATUS:COMPLETED\r\nCOMPLETED:20240410T090000Z\r\nEND:VTODO\r\n",
    ));
    assert!(done[0].completed);
    assert_eq!(done[0].completed_at, at("20240410T090000"));
}

#[test]
fn whole_days_are_dates() {
    let e = &ical::parse(&vcal(
        "TZ:+02\r\nBEGIN:VEVENT\r\nUID:w\r\nDTSTART:20240501T000000\r\nDTEND:20240502T235900\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(e.all_day);
    assert_eq!(e.start, at("20240501T000000"));
    assert_eq!(e.end, at("20240503T000000"));
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:w2\r\nDTSTART:20240501\r\nDTEND:20240501\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(e.all_day);
    assert_eq!(e.end - e.start, 86_400);
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:w3\r\nDTSTART:20240501T080000\r\nDTEND:20240501T090000\r\nX-FUNAMBOL-ALLDAY:1\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(e.all_day);
    assert!(!e.source.contains("X-FUNAMBOL"));
}

#[test]
fn attendees_and_the_organizer() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:m\r\nDTSTART:20240115T100000Z\r\nATTENDEE;ROLE=ORGANIZER;STATUS=CONFIRMED:Ana Ruiz <ana@example.org>\r\nATTENDEE;ROLE=ATTENDEE;STATUS=NEEDS ACTION;RSVP=YES;EXPECT=REQUEST:bo@example.org\r\nATTENDEE;STATUS=DECLINED:MAILTO:cy@example.org\r\nATTENDEE:not an address\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    let organizer = e.organizer.as_ref().unwrap();
    assert_eq!(organizer.email, "ana@example.org");
    assert_eq!(organizer.name, "Ana Ruiz");
    assert_eq!(e.attendees.len(), 2);
    assert_eq!(e.attendees[0].email, "bo@example.org");
    assert_eq!(e.attendees[0].status, Some(PartStat::NeedsAction));
    assert!(e.attendees[0].extra.contains("ROLE=OPT-PARTICIPANT"));
    assert!(e.attendees[0].extra.contains("RSVP=TRUE"));
    assert_eq!(e.attendees[1].status, Some(PartStat::Declined));
}

#[test]
fn lists_status_and_transparency() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:l\r\nDTSTART:20240115T100000Z\r\nCATEGORIES:MEETING;PHONE CALL\r\nCLASS:private\r\nTRANSP:1\r\nSTATUS:TENTATIVE\r\nEXDATE:20240122T100000Z;20240129T100000Z\r\nRRULE:W1 MO #10\r\nRNUM:10\r\nX-EPOCAGENDAENTRYTYPE:APPOINTMENT\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert_eq!(e.categories, vec!["MEETING", "PHONE CALL"]);
    assert_eq!(e.class, "PRIVATE");
    assert_eq!(e.status, "TENTATIVE");
    assert!(e.kept.contains("TRANSP:TRANSPARENT"));
    assert!(e.kept.contains("X-EPOCAGENDAENTRYTYPE:APPOINTMENT"));
    assert!(!e.source.contains("RNUM"));
    assert_eq!(e.recurrence, "FREQ=WEEKLY;BYDAY=MO;COUNT=10");
    assert_eq!(
        e.exdates,
        vec![at("20240122T100000"), at("20240129T100000")]
    );
    let repeats = ical::occurrences(e, &[], at("20240101T000000"), at("20240301T000000"));
    assert_eq!(repeats.len(), 5);
}

#[test]
fn rules_in_vcalendar_grammar() {
    let start = Some(When::Utc(
        chrono::NaiveDateTime::parse_from_str("20240115T100000", STAMP).unwrap(),
    ));
    let zone = Zone::default();
    let r = |text: &str| rule(text, start, false, &zone);
    assert_eq!(r("D1 #5").as_deref(), Some("FREQ=DAILY;COUNT=5"));
    assert_eq!(
        r("W2 MO TH #0").as_deref(),
        Some("FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH")
    );
    assert_eq!(
        r("MP1 1+ 2- FR #3").as_deref(),
        Some("FREQ=MONTHLY;BYDAY=1FR,-2FR;COUNT=3")
    );
    assert_eq!(
        r("MP1 1+ MO 3+ TH #0").as_deref(),
        Some("FREQ=MONTHLY;BYDAY=1MO,3TH")
    );
    // No weekday: the start's, January 15th 2024 the third Monday.
    assert_eq!(r("MP1 #0").as_deref(), Some("FREQ=MONTHLY;BYDAY=3MO"));
    assert_eq!(r("MP1 2+ #0").as_deref(), Some("FREQ=MONTHLY;BYDAY=2MO"));
    assert_eq!(
        r("MD1 1 LD 7- #0").as_deref(),
        Some("FREQ=MONTHLY;BYMONTHDAY=1,-1,-7")
    );
    assert_eq!(
        r("YM1 6 7 #10").as_deref(),
        Some("FREQ=YEARLY;BYMONTH=6,7;COUNT=10")
    );
    assert_eq!(
        r("YD3 1 100 #5").as_deref(),
        Some("FREQ=YEARLY;INTERVAL=3;BYYEARDAY=1,100;COUNT=5")
    );
    assert_eq!(
        r("W1 MO 19971224T000000Z").as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=19971224T000000Z")
    );
    // Neither a count nor an end: the grammar's default of two.
    assert_eq!(r("D1").as_deref(), Some("FREQ=DAILY;COUNT=2"));
    assert_eq!(
        r("D1 0800 1200 #4").as_deref(),
        Some("FREQ=DAILY;BYHOUR=8,12;BYMINUTE=0;COUNT=4")
    );
    // Times no hours-by-minutes grid gives: picked out of it.
    assert_eq!(
        r("D1 0815 1200 #4").as_deref(),
        Some("FREQ=DAILY;BYHOUR=8,12;BYMINUTE=0,15;BYSETPOS=2,3;COUNT=4")
    );
    // A count and an end date: the one reached first.
    assert_eq!(
        r("W1 MO #3 20240301T000000Z").as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;COUNT=3")
    );
    assert_eq!(
        r("W1 MO #10 20240201T000000Z").as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=20240201T000000Z")
    );
    assert_eq!(
        r("W1 MO #0 20240201T000000Z").as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=20240201T000000Z")
    );
    assert_eq!(
        r("M30 #4").as_deref(),
        Some("FREQ=MINUTELY;INTERVAL=30;COUNT=4")
    );
    assert_eq!(r("d1 #3").as_deref(), Some("FREQ=DAILY;COUNT=3"));
    assert_eq!(r("X1 #3"), None);
    assert_eq!(r(""), None);
    // An all-day series ends on a date; an end given as a date lasts the day.
    let day = Some(When::Date(
        chrono::NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
    ));
    assert_eq!(
        rule("W1 MO 20240301T000000Z", day, true, &zone).as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=20240301")
    );
    let utc = Zone {
        standard: Some(0),
        ..Default::default()
    };
    assert_eq!(
        rule("W1 MO 20240301", start, false, &utc).as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO;UNTIL=20240301T235959Z")
    );
    // Every rule made is one the expander takes.
    for text in [
        "D1 #5",
        "MP1 1+ 2- FR #3",
        "MD1 1 LD #0",
        "YD3 1 100 #5",
        "M30 #4",
        "D1 0815 1200 #4",
    ] {
        assert!(ical::Rule::expandable(&r(text).unwrap()), "{text}");
    }
}

#[test]
fn a_rule_already_in_icalendar_is_kept() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:r\r\nDTSTART:20240115T100000Z\r\nRRULE:FREQ=DAILY;COUNT=3\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert_eq!(e.recurrence, "FREQ=DAILY;COUNT=3");
}

#[test]
fn a_component_without_uid_gets_the_same_one_each_time() {
    let text = vcal("BEGIN:VEVENT\r\nDTSTART:20240115T100000Z\r\nSUMMARY:x\r\nEND:VEVENT\r\n");
    let a = ical::parse(&text).events[0].uid.clone();
    assert!(a.starts_with("vcal-"));
    assert_eq!(ical::parse(&text).events[0].uid, a);
}

#[test]
fn an_invitation_in_mail_is_found() {
    let mail = "From: ana@example.org\r\nTo: bo@example.org\r\nSubject: Plan\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n--b\r\nContent-Type: text/x-vcalendar; charset=iso-8859-1\r\nContent-Disposition: attachment; filename=plan.vcs\r\nContent-Transfer-Encoding: 8bit\r\n\r\nBEGIN:VCALENDAR\r\nVERSION:1.0\r\nBEGIN:VEVENT\r\nUID:p1\r\nSUMMARY:Caf\u{e9}\r\nDTSTART:20240115T100000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n--b--\r\n";
    let mut raw = Vec::new();
    // The part is in Latin-1, as its charset says.
    for c in mail.chars() {
        raw.push(c as u32 as u8);
    }
    let cal = ical::from_message(&raw).unwrap();
    assert_eq!(cal.events[0].uid, "p1");
    assert_eq!(cal.events[0].summary, "Café");
    assert!(ical::is_calendar_part("text/x-vcalendar", ""));
    assert!(ical::is_calendar_part("application/octet-stream", "A.VCS"));
    assert!(ical::is_calendar_part("text/calendar; method=REQUEST", ""));
    assert!(!ical::is_calendar_part("text/plain", "notes.txt"));
}

#[test]
fn reminders_are_bounded_and_bad_lines_skipped() {
    let mut body = String::from("BEGIN:VEVENT\r\nUID:b\r\nDTSTART:20240115T100000Z\r\n");
    for _ in 0..(MAX_ALARMS + 10) {
        body.push_str("AALARM:20240115T090000Z;;;\r\n");
    }
    body.push_str("no colon here\r\nBAD NAME:x\r\nDTEND:garbage\r\nRRULE:W1 MO #99999999999\r\nEND:VEVENT\r\n");
    let text = from_text(&vcal(&body));
    assert_eq!(text.matches("BEGIN:VALARM").count(), MAX_ALARMS);
    assert!(!text.contains("BAD NAME"));
    let e = &ical::parse(&vcal(&body)).events[0];
    assert_eq!(e.end, e.start);
}

#[test]
fn offsets_as_tz_writes_them() {
    assert_eq!(offset("-05"), Some(-18_000));
    assert_eq!(offset("-0500"), Some(-18_000));
    assert_eq!(offset("+05:30"), Some(19_800));
    assert_eq!(offset("-5"), Some(-18_000));
    assert_eq!(offset("+0545"), Some(20_700));
    assert_eq!(offset("+99"), None);
    assert_eq!(offset("x"), None);
    assert_eq!(offset(""), None);
}

#[test]
fn a_days_times_off_the_grid_repeat_at_those_times() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:g\r\nDTSTART:20240115T081500Z\r\nRRULE:D1 0815 1200 #4\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    let starts: Vec<i64> = ical::occurrences(e, &[], at("20240101T000000"), at("20240201T000000"))
        .iter()
        .map(|o| o.start)
        .collect();
    assert_eq!(
        starts,
        vec![
            at("20240115T081500"),
            at("20240115T120000"),
            at("20240116T081500"),
            at("20240116T120000"),
        ]
    );
}

#[test]
fn a_count_and_an_end_in_a_zone_end_at_the_first() {
    // Ten weekly times would pass the end of January: it ends there.
    let e = &ical::parse(&vcal(
        "TZ:-05\r\nDAYLIGHT:TRUE;-04;20240310T020000;20241103T020000\r\nBEGIN:VEVENT\r\nUID:c\r\nDTSTART:20240115T100000\r\nRRULE:W1 MO #10 20240131T000000\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(
        e.recurrence.contains("UNTIL=20240131T050000Z"),
        "{}",
        e.recurrence
    );
    let n = ical::occurrences(e, &[], at("20240101T000000"), at("20250101T000000")).len();
    assert_eq!(n, 3);
}

#[test]
fn an_inline_sound_is_kept() {
    let e = &ical::parse(&vcal(
        "BEGIN:VEVENT\r\nUID:s\r\nDTSTART:20240115T100000Z\r\nAALARM;TYPE=WAVE;ENCODING=BASE64:20240115T090000Z;;;UklGRiQA\r\n AABXQVZF\r\nAALARM;AIFF;BASE64:20240115T091000Z;;;not base64!\r\nAALARM;VALUE=CONTENT-ID:20240115T092000Z;;;<bell@x>\r\nEND:VEVENT\r\n",
    ))
    .events[0];
    assert!(
        e.kept
            .contains("ATTACH;FMTTYPE=audio/wav;ENCODING=BASE64;VALUE=BINARY:UklGRiQAAABXQVZF\r\n"),
        "{}",
        e.kept
    );
    assert!(e.kept.contains("ATTACH:cid:bell@x\r\n"));
    // Not a sound: the reminder alone.
    assert_eq!(e.kept.matches("BEGIN:VALARM").count(), 3);
    assert_eq!(e.kept.matches("ATTACH").count(), 2);
}

#[test]
fn a_file_of_both_versions_is_read_by_each() {
    let two = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:new\r\nDTSTART;VALUE=DATE:20240116\r\nSUMMARY:Two\\, point oh\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let one = vcal(
        "BEGIN:VEVENT\r\nUID:old\r\nDTSTART:20240115T100000Z\r\nSUMMARY;ENCODING=QUOTED-PRINTABLE:One=3D1\r\nEND:VEVENT\r\n",
    );
    for text in [format!("{two}{one}"), format!("{one}{two}")] {
        assert!(is_vcal(&text));
        let cal = ical::parse(&text);
        let mut got: Vec<(&str, &str)> = cal
            .events
            .iter()
            .map(|e| (e.uid.as_str(), e.summary.as_str()))
            .collect();
        got.sort();
        assert_eq!(got, vec![("new", "Two, point oh"), ("old", "One=1")]);
        assert_eq!(ical::parse_file(text.as_bytes()).events.len(), 2);
    }
    assert!(!is_vcal(two));
}

#[test]
fn a_version_that_unfolds_otherwise_is_read_once() {
    // Line by line it says 1.0; unfolded, 1.01: read as iCalendar, once.
    let text = "BEGIN:VCALENDAR\r\nVERSION:1.0\r\n 1\r\nBEGIN:VEVENT\r\nUID:x\r\nDTSTART:20240115T100000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    assert!(is_vcal(text));
    assert_eq!(ical::parse(text).events.len(), 1);
    assert_eq!(ical::parse_tasks(text).len(), 0);
}
