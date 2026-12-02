//! Outlook's appointments, tasks and contacts as iCalendar and vCard:
//! their properties built as a PST file holds them, read back by
//! Picacho's own readers.
use super::*;
use chrono::NaiveDate;

/// Little-endian bytes being written, as Outlook writes its structures.
#[derive(Default)]
struct W(Vec<u8>);
impl W {
    fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn i32(&mut self, v: i32) -> &mut Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn bytes(&mut self, b: &[u8]) -> &mut Self {
        self.0.extend(b);
        self
    }
    fn utf16(&mut self, s: &str) -> &mut Self {
        for u in s.encode_utf16() {
            self.u16(u);
        }
        self
    }
}

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, 0)
        .unwrap()
}

fn base() -> NaiveDateTime {
    at(1601, 1, 1, 0, 0)
}

/// Minutes since 1601, as recurrence patterns keep times.
fn mins(t: NaiveDateTime) -> u32 {
    (t - base()).num_minutes() as u32
}

/// A FILETIME.
fn ft(t: NaiveDateTime) -> Value {
    Value::Time((t - base()).num_microseconds().unwrap() * 10)
}

fn txt(s: &str) -> Value {
    Value::Text(s.to_owned())
}

/// A name-to-id map giving each (set, number) asked for an id of its own.
fn named(wanted: &[(Guid, u32)]) -> Named {
    let mut named = Named::default();
    for (i, key) in wanted.iter().enumerate() {
        named.numbers.insert(*key, 0x8000 + i as u16);
    }
    named
        .names
        .insert((PS_PUBLIC_STRINGS, "Keywords".into()), 0x9000);
    named
}

fn set(p: &mut ItemProps, named: &Named, set: Guid, number: u32, value: Value) {
    p.0.insert(named.id(set, number).expect("mapped"), value);
}

/// A recurrence pattern ([MS-OXOCAL] 2.2.1.44.1) with `specific` its
/// pattern's own fields.
#[allow(clippy::too_many_arguments)]
fn pattern(
    frequency: u16,
    kind: u16,
    period: u32,
    specific: &[u32],
    end_type: u32,
    count: u32,
    deleted: &[u32],
    modified: &[u32],
    start: u32,
    end: u32,
) -> W {
    let mut w = W::default();
    w.u16(0x3004).u16(0x3004).u16(frequency).u16(kind).u16(0);
    w.u32(0).u32(period).u32(0);
    for v in specific {
        w.u32(*v);
    }
    w.u32(end_type).u32(count).u32(1);
    w.u32(deleted.len() as u32);
    for d in deleted {
        w.u32(*d);
    }
    w.u32(modified.len() as u32);
    for d in modified {
        w.u32(*d);
    }
    w.u32(start).u32(end);
    w
}

/// A time zone definition named `name`: UTC+1, daylight time (UTC+2)
/// from March's last Sunday to October's, as Central Europe has it.
fn zone_definition_blob(name: &str) -> Vec<u8> {
    let chars = name.encode_utf16().count() as u16;
    let mut w = W::default();
    w.bytes(&[2, 1])
        .u16(4 + 2 * chars)
        .u16(2)
        .u16(chars)
        .utf16(name);
    w.u16(1);
    // TZRULE: effective, 2024.
    w.bytes(&[2, 1])
        .u16(0x3E)
        .u16(0x0002)
        .u16(2024)
        .bytes(&[0; 14]);
    w.i32(-60).i32(0).i32(-60);
    // Standard from October's last Sunday 03:00; daylight from March's
    // last Sunday 02:00.
    for v in [0u16, 10, 0, 5, 3, 0, 0, 0, 0, 3, 0, 5, 2, 0, 0, 0] {
        w.u16(v);
    }
    w.0
}

const APPOINTMENT_PROPS: &[(Guid, u32)] = &[
    (PSETID_APPOINTMENT, 0x820D),
    (PSETID_APPOINTMENT, 0x820E),
    (PSETID_APPOINTMENT, 0x8208),
    (PSETID_APPOINTMENT, 0x8215),
    (PSETID_APPOINTMENT, 0x8216),
    (PSETID_APPOINTMENT, 0x8223),
    (PSETID_APPOINTMENT, 0x8205),
    (PSETID_APPOINTMENT, 0x8260),
    (PSETID_APPOINTMENT, 0x8233),
    (PSETID_COMMON, 0x8503),
    (PSETID_COMMON, 0x8501),
    (PSETID_MEETING, 0x0003),
    (PSETID_APPOINTMENT, 0x8228),
];

/// A weekly meeting on Mondays and Wednesdays at 09:00 Berlin time from
/// 4 March 2024, ten times; 6 March's taken out, 11 March's moved to
/// 10:00 and renamed.
#[test]
fn a_repeating_appointment_becomes_a_series_with_its_changes() {
    let named = named(APPOINTMENT_PROPS);
    let mut p = ItemProps::default();
    p.0.insert(0x0037, txt("Planning"));
    p.0.insert(0x1000, txt("Agenda first."));
    p.0.insert(0x0036, Value::Int(2));
    p.0.insert(0x9000, Value::Texts(vec!["Work".into()]));
    p.0.insert(0x5D02, txt("ana@example.org"));
    p.0.insert(0x0042, txt("Ana Lima"));
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x820D,
        ft(at(2024, 3, 4, 8, 0)),
    );
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x820E,
        ft(at(2024, 3, 4, 9, 0)),
    );
    set(&mut p, &named, PSETID_APPOINTMENT, 0x8208, txt("Room 1"));
    set(&mut p, &named, PSETID_APPOINTMENT, 0x8223, Value::Int(1));
    set(&mut p, &named, PSETID_APPOINTMENT, 0x8205, Value::Int(2));
    set(&mut p, &named, PSETID_COMMON, 0x8503, Value::Int(1));
    set(&mut p, &named, PSETID_COMMON, 0x8501, Value::Int(15));
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x8260,
        Value::Binary(zone_definition_blob("W. Europe Standard Time")),
    );
    let mut goid = vec![0u8; 40];
    goid.extend(b"vCal-Uid\x01\x00\x00\x00planning@example.org\x00");
    set(&mut p, &named, PSETID_MEETING, 0x0003, Value::Binary(goid));

    let day = |d: u32| mins(at(2024, 3, d, 0, 0));
    let mut w = pattern(
        0x200B,
        0x0001,
        1,
        &[0b0000_1010],
        END_AFTER_COUNT,
        10,
        &[day(6), day(11)],
        &[day(11)],
        day(4),
        day(31),
    );
    // The appointment's part: 09:00-10:00, one changed occurrence.
    w.u32(0x3006).u32(0x3009).u32(540).u32(600);
    w.u16(1);
    let (from, to, original) = (
        mins(at(2024, 3, 11, 10, 0)),
        mins(at(2024, 3, 11, 11, 0)),
        mins(at(2024, 3, 11, 9, 0)),
    );
    w.u32(from)
        .u32(to)
        .u32(original)
        .u16(ARO_SUBJECT | ARO_EXCEPTIONAL_BODY);
    w.u16(6).u16(5).bytes(b"Moved");
    w.u32(0); // ReservedBlock1
    // Its ExtendedException: a change highlight, then its Unicode subject.
    w.u32(4).u32(0).u32(0);
    w.u32(from)
        .u32(to)
        .u32(original)
        .u16(6)
        .utf16("Moved!")
        .u32(0);
    w.u32(0); // ReservedBlock2
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x8216,
        Value::Binary(w.0),
    );

    let mut bo = MapiProps::default();
    bo.strings.insert(0x3001, "Bo".into());
    bo.strings.insert(0x39FE, "bo@example.org".into());
    bo.fixed.insert(0x0C15, 1);
    bo.fixed.insert(0x5FFF, 3);

    // The changed occurrence's own item, with its own text.
    assert!(changes_texts(&p, &named));
    let mut own = ItemProps::default();
    own.0.insert(0x1000, txt("A new agenda."));
    set(
        &mut own,
        &named,
        PSETID_APPOINTMENT,
        0x8228,
        ft(at(2024, 3, 11, 8, 0)),
    );
    let lines = appointment(&p, &[bo], &[own], &named).expect("an event");
    let text = ical_text::calendar(&lines.into_string());
    let events = crate::sync::ical::parse(&text).events;
    assert_eq!(events.len(), 2, "{text}");
    let series = events.iter().find(|e| e.recurrence_id.is_none()).unwrap();
    assert_eq!(series.uid, "planning@example.org");
    assert_eq!(series.summary, "Planning");
    assert_eq!(series.location, "Room 1");
    assert_eq!(series.description, "Agenda first.");
    assert_eq!(series.tzid, "Europe/Berlin");
    assert_eq!(series.start, at(2024, 3, 4, 8, 0).and_utc().timestamp());
    assert_eq!(series.end, at(2024, 3, 4, 9, 0).and_utc().timestamp());
    assert!(series.recurrence.contains("FREQ=WEEKLY"), "{text}");
    assert!(series.recurrence.contains("BYDAY=MO,WE"), "{text}");
    assert!(series.recurrence.contains("COUNT=10"), "{text}");
    assert_eq!(
        series.exdates,
        [at(2024, 3, 6, 8, 0).and_utc().timestamp()],
        "only the occurrence taken out, not the changed one"
    );
    assert_eq!(series.alarms, [900]);
    assert_eq!(series.categories, ["Work"]);
    assert_eq!(series.class, "PRIVATE");
    assert_eq!(series.organizer.as_ref().unwrap().email, "ana@example.org");
    assert_eq!(series.attendees.len(), 1);
    assert_eq!(series.attendees[0].email, "bo@example.org");
    let moved = events.iter().find(|e| e.recurrence_id.is_some()).unwrap();
    assert_eq!(
        moved.recurrence_id,
        Some(at(2024, 3, 11, 8, 0).and_utc().timestamp())
    );
    assert_eq!(moved.start, at(2024, 3, 11, 9, 0).and_utc().timestamp());
    assert_eq!(moved.summary, "Moved!", "the Unicode subject");
    assert_eq!(moved.description, "A new agenda.");
    assert_eq!(moved.location, "Room 1");
    // After daylight time starts (31 March), still 09:00 in Berlin.
    let all = crate::sync::ical::occurrences(
        series,
        std::slice::from_ref(moved),
        at(2024, 3, 1, 0, 0).and_utc().timestamp(),
        at(2024, 5, 1, 0, 0).and_utc().timestamp(),
    );
    assert_eq!(all.len(), 9, "ten less the one taken out");
    assert!(
        all.iter()
            .any(|o| o.start == at(2024, 4, 1, 7, 0).and_utc().timestamp())
    );
}

/// A single appointment without a zone is in UTC; an all-day one is its
/// dates, whatever zone its midnight was given in.
#[test]
fn single_and_all_day_appointments() {
    let named = named(APPOINTMENT_PROPS);
    let mut p = ItemProps::default();
    p.0.insert(0x0037, txt("Dentist"));
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x820D,
        ft(at(2024, 6, 3, 13, 30)),
    );
    set(
        &mut p,
        &named,
        PSETID_APPOINTMENT,
        0x820E,
        ft(at(2024, 6, 3, 14, 0)),
    );
    set(&mut p, &named, PSETID_APPOINTMENT, 0x8205, Value::Int(0));
    let text = ical_text::calendar(&appointment(&p, &[], &[], &named).unwrap().into_string());
    let e = &crate::sync::ical::parse(&text).events[0];
    assert_eq!(e.start, at(2024, 6, 3, 13, 30).and_utc().timestamp());
    assert!(text.contains("TRANSP:TRANSPARENT"));
    assert!(e.uid.ends_with("@outlook-pst"));
    // The same item again: the same UID, so importing again replaces it.
    let again = ical_text::calendar(&appointment(&p, &[], &[], &named).unwrap().into_string());
    assert_eq!(crate::sync::ical::parse(&again).events[0].uid, e.uid);

    // 1-2 August, from midnight in UTC+2 (22:00 the day before in UTC).
    let mut day = ItemProps::default();
    day.0.insert(0x0037, txt("Holiday"));
    set(
        &mut day,
        &named,
        PSETID_APPOINTMENT,
        0x820D,
        ft(at(2024, 7, 31, 22, 0)),
    );
    set(
        &mut day,
        &named,
        PSETID_APPOINTMENT,
        0x820E,
        ft(at(2024, 8, 2, 22, 0)),
    );
    set(&mut day, &named, PSETID_APPOINTMENT, 0x8215, Value::Int(1));
    let text = ical_text::calendar(&appointment(&day, &[], &[], &named).unwrap().into_string());
    assert!(text.contains("DTSTART;VALUE=DATE:20240801"), "{text}");
    assert!(text.contains("DTEND;VALUE=DATE:20240803"), "{text}");
    let e = &crate::sync::ical::parse(&text).events[0];
    assert!(e.all_day);
    // No start: nothing.
    assert!(appointment(&ItemProps::default(), &[], &[], &named).is_none());
}

#[test]
fn recurrence_patterns_become_rules() {
    let start = at(2024, 3, 15, 9, 0);
    let rule = |frequency, kind, period, specific: &[u32]| {
        let w = pattern(frequency, kind, period, specific, 0x2023, 0, &[], &[], 0, 0);
        Pattern::read(&w.0, false).unwrap().rule(start)
    };
    assert_eq!(
        rule(0x200A, 0x0000, 2880, &[]).as_deref(),
        Some("FREQ=DAILY;INTERVAL=2")
    );
    assert_eq!(
        rule(0x200A, 0x0001, 1, &[0b0011_1110]).as_deref(),
        Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR;WKST=MO")
    );
    assert_eq!(
        rule(0x200C, 0x0004, 1, &[1 << 5, 5]).as_deref(),
        Some("FREQ=MONTHLY;INTERVAL=1;BYDAY=FR;BYSETPOS=-1")
    );
    assert_eq!(
        rule(0x200C, 0x0002, 3, &[31]).as_deref(),
        Some("FREQ=MONTHLY;INTERVAL=3;BYMONTHDAY=-1")
    );
    assert_eq!(
        rule(0x200D, 0x0002, 12, &[15]).as_deref(),
        Some("FREQ=YEARLY;INTERVAL=1;BYMONTH=3;BYMONTHDAY=15")
    );
    assert_eq!(
        rule(0x200D, 0x0004, 24, &[1 << 1, 2]).as_deref(),
        Some("FREQ=YEARLY;INTERVAL=2;BYMONTH=3;BYDAY=MO;BYSETPOS=2")
    );
    // Hijri patterns aren't Gregorian rules.
    assert_eq!(rule(0x200C, 0x000A, 1, &[1]), None);
    // A pattern cut short, or claiming more instances than it has.
    assert!(Pattern::read(&[0; 10], false).is_none());
    let mut w = W::default();
    w.u16(0x3004).u16(0x3004).u16(0x200A).u16(0).u16(0);
    w.u32(0)
        .u32(1440)
        .u32(0)
        .u32(0x2023)
        .u32(0)
        .u32(0)
        .u32(u32::MAX);
    assert!(Pattern::read(&w.0, false).is_none());
}

/// A zone named in no table is the zone whose offsets its rule has.
#[test]
fn zone_rules_are_matched_to_zones() {
    let (name, rule) = zone_definition(&zone_definition_blob("Somewhere Standard Time")).unwrap();
    assert_eq!(name, "Somewhere Standard Time");
    let rule = rule.unwrap();
    assert!(rule.has_daylight());
    assert_eq!(rule.offset_at(at(2024, 1, 15, 12, 0)), 60);
    assert_eq!(rule.offset_at(at(2024, 7, 15, 12, 0)), 120);
    assert_eq!(rule.daylight.in_year(2024), Some(at(2024, 3, 31, 2, 0)));
    assert_eq!(rule.standard.in_year(2024), Some(at(2024, 10, 27, 3, 0)));
    let zone = zone_matching(&rule, 2024).expect("a zone like it");
    assert_eq!(zone.offset_at(at(2024, 1, 15, 12, 0)), 60);
    assert_eq!(zone.offset_at(at(2024, 7, 15, 12, 0)), 120);
    // Fixed offsets in whole hours have zones of their own.
    assert_eq!(
        fixed_zone(-300).map(|z| z.offset_at(at(2024, 7, 1, 0, 0))),
        Some(-300)
    );
    assert_eq!(fixed_zone(0), Some(Zone::Utc));
    assert_eq!(fixed_zone(330), None);
}

#[test]
fn tasks_become_vtodos() {
    let named = named(&[
        (PSETID_TASK, 0x8105),
        (PSETID_TASK, 0x8104),
        (PSETID_TASK, 0x8101),
        (PSETID_TASK, 0x8102),
        (PSETID_TASK, 0x811C),
        (PSETID_TASK, 0x810F),
        (PSETID_TASK, 0x8116),
        (PSETID_TASK, 0x8126),
        (PSETID_COMMON, 0x8503),
        (PSETID_COMMON, 0x8502),
    ]);
    let mut p = ItemProps::default();
    p.0.insert(0x0037, txt("Send the report"));
    p.0.insert(0x1000, txt("To Bo."));
    p.0.insert(0x0017, Value::Int(2));
    // Due 8 March (midnight in UTC+1).
    set(
        &mut p,
        &named,
        PSETID_TASK,
        0x8105,
        ft(at(2024, 3, 7, 23, 0)),
    );
    set(&mut p, &named, PSETID_TASK, 0x8101, Value::Int(1));
    set(&mut p, &named, PSETID_TASK, 0x8102, Value::Float(0.5));
    set(&mut p, &named, PSETID_TASK, 0x8126, Value::Int(1));
    let w = pattern(0x200B, 0x0001, 1, &[1 << 5], 0x2023, 0, &[], &[], 0, 0);
    set(&mut p, &named, PSETID_TASK, 0x8116, Value::Binary(w.0));
    set(&mut p, &named, PSETID_COMMON, 0x8503, Value::Int(1));
    set(
        &mut p,
        &named,
        PSETID_COMMON,
        0x8502,
        ft(at(2024, 3, 8, 8, 0)),
    );
    let text = ical_text::calendar(&task(&p, &named).unwrap().into_string());
    let tasks = crate::sync::ical::parse_tasks(&text);
    assert_eq!(tasks.len(), 1, "{text}");
    let t = &tasks[0];
    assert_eq!(t.summary, "Send the report");
    assert_eq!(t.description, "To Bo.");
    assert!(t.all_day);
    assert_eq!(t.start, at(2024, 3, 8, 0, 0).and_utc().timestamp());
    assert_eq!(t.priority, 1);
    assert!(!t.completed);
    assert_eq!(t.recurrence, "FREQ=WEEKLY;INTERVAL=1;BYDAY=FR;WKST=MO");
    assert!(text.contains("PERCENT-COMPLETE:50"));
    assert!(text.contains("TRIGGER;VALUE=DATE-TIME:20240308T080000Z"));

    let mut done = ItemProps::default();
    done.0.insert(0x0037, txt("Book flights"));
    set(&mut done, &named, PSETID_TASK, 0x811C, Value::Int(1));
    set(
        &mut done,
        &named,
        PSETID_TASK,
        0x810F,
        ft(at(2024, 2, 1, 0, 0)),
    );
    let text = ical_text::calendar(&task(&done, &named).unwrap().into_string());
    let t = &crate::sync::ical::parse_tasks(&text)[0];
    assert!(t.completed);
    assert_eq!(t.completed_at, at(2024, 2, 1, 0, 0).and_utc().timestamp());
    // A task without a name isn't one.
    assert!(task(&ItemProps::default(), &named).is_none());
}

#[test]
fn contacts_become_cards() {
    let named = named(&[
        (PSETID_ADDRESS, 0x8083),
        (PSETID_ADDRESS, 0x8082),
        (PSETID_ADDRESS, 0x8093),
        (PSETID_ADDRESS, 0x8092),
        (PSETID_ADDRESS, 0x80A3),
        (PSETID_ADDRESS, 0x80A2),
        (PSETID_ADDRESS, 0x8005),
        (PSETID_ADDRESS, 0x802B),
        (PSETID_ADDRESS, 0x8045),
        (PSETID_ADDRESS, 0x8046),
        (PSETID_ADDRESS, 0x8047),
        (PSETID_ADDRESS, 0x8048),
        (PSETID_ADDRESS, 0x8049),
        (PSETID_ADDRESS, 0x8053),
        (PSETID_ADDRESS, 0x8054),
        (PSETID_ADDRESS, 0x8055),
        (PSETID_ADDRESS, 0x8062),
    ]);
    let mut p = ItemProps::default();
    p.0.insert(0x3001, txt("Ana Lima"));
    p.0.insert(0x3A06, txt("Ana"));
    p.0.insert(0x3A11, txt("Lima"));
    p.0.insert(0x3A16, txt("Pinal; Inc"));
    p.0.insert(0x3A17, txt("Engineer"));
    p.0.insert(0x3A1C, txt("+1 555 0100"));
    p.0.insert(0x3A08, txt("+1 555 0101"));
    p.0.insert(0x3A5D, txt("1 Main St"));
    p.0.insert(0x3A59, txt("Springfield"));
    p.0.insert(0x1000, txt("Met at the conference."));
    // 12 May 1980, from midnight in UTC+2.
    p.0.insert(0x3A42, ft(at(1980, 5, 11, 22, 0)));
    set(
        &mut p,
        &named,
        PSETID_ADDRESS,
        0x8083,
        txt("ana@example.org"),
    );
    set(&mut p, &named, PSETID_ADDRESS, 0x8082, txt("SMTP"));
    set(
        &mut p,
        &named,
        PSETID_ADDRESS,
        0x8093,
        txt("/o=Org/ou=Exchange/cn=Recipients/cn=ana"),
    );
    set(&mut p, &named, PSETID_ADDRESS, 0x8092, txt("EX"));
    set(
        &mut p,
        &named,
        PSETID_ADDRESS,
        0x802B,
        txt("https://ana.example.org"),
    );
    set(
        &mut p,
        &named,
        PSETID_ADDRESS,
        0x8062,
        txt("ana@chat.example.org"),
    );
    let photo = b"\x89PNG\r\n\x1a\nfake".to_vec();
    let card = contact(&p, &named, Some(&photo)).expect("a card");
    assert_eq!(card.name, "Ana Lima");
    assert_eq!(card.emails, ["ana@example.org"], "not the Exchange address");
    assert_eq!(card.phones.len(), 2);
    assert!(card.org.starts_with("Pinal; Inc"));
    assert_eq!(card.title, "Engineer");
    assert_eq!(card.birthday, "1980-05-12");
    assert_eq!(card.note, "Met at the conference.");
    assert_eq!(card.urls, ["https://ana.example.org"]);
    assert_eq!(card.impps, ["sip:ana@chat.example.org"]);
    assert_eq!(card.addresses.len(), 1);
    assert!(card.addresses[0].contains("Springfield"));
    assert!(
        card.photo.starts_with("data:image/png;base64,"),
        "{}",
        card.photo
    );
    // Without an address or a number, there's no one to keep.
    let mut nobody = ItemProps::default();
    nobody.0.insert(0x3001, txt("Nobody"));
    assert!(contact(&nobody, &named, None).is_none());

    // A distribution list of two one-off members.
    let one_off_entry = |name: &str, email: &str| {
        let mut w = W::default();
        w.u32(0).bytes(&[
            0x81, 0x2B, 0x1F, 0xA4, 0xBE, 0xA3, 0x10, 0x19, 0x9D, 0x6E, 0x00, 0xDD, 0x01, 0x0F,
            0x54, 0x02,
        ]);
        w.u16(0).u16(0x8001);
        w.utf16(name)
            .u16(0)
            .utf16("SMTP")
            .u16(0)
            .utf16(email)
            .u16(0);
        w.0
    };
    let mut list = ItemProps::default();
    list.0.insert(0x3001, txt("Team"));
    set(
        &mut list,
        &named,
        PSETID_ADDRESS,
        0x8054,
        Value::Binaries(vec![
            one_off_entry("Bo", "bo@example.org"),
            one_off_entry("Cy", "cy@example.org"),
            vec![1, 2, 3],
        ]),
    );
    let group = distribution_list(&list, &named).expect("a group");
    assert!(group.group);
    assert_eq!(group.name, "Team");
    assert_eq!(
        group.members,
        ["mailto:bo@example.org", "mailto:cy@example.org"]
    );
}

#[test]
fn item_kinds_and_names() {
    assert_eq!(kind_of("IPM.Appointment"), Kind::Appointment);
    assert_eq!(kind_of("IPM.Appointment.Occurrence"), Kind::Appointment);
    assert_eq!(kind_of("IPM.Task"), Kind::Task);
    assert_eq!(kind_of("IPM.TaskRequest"), Kind::Other);
    assert_eq!(kind_of("IPM.Contact"), Kind::Contact);
    assert_eq!(kind_of("IPM.DistList"), Kind::DistList);
    assert_eq!(kind_of("IPM.Note"), Kind::Other);
    // The name-to-id map's string stream, read within its bounds.
    let mut stream = W::default();
    stream.u32(16).utf16("Keywords");
    assert_eq!(string_at(&stream.0, 0).as_deref(), Some("Keywords"));
    assert_eq!(string_at(&stream.0, 2), None);
    assert_eq!(string_at(&[0xFF, 0xFF, 0xFF, 0x7F], 0), None);
    assert_eq!(
        filetime(0x0CB3_4557_4D80_6000),
        None,
        "Outlook's none isn't a time"
    );
    assert_eq!(
        nearest_date(at(2024, 7, 31, 22, 0)),
        NaiveDate::from_ymd_opt(2024, 8, 1).unwrap()
    );
    assert_eq!(
        nearest_date(at(2024, 8, 1, 7, 0)),
        NaiveDate::from_ymd_opt(2024, 8, 1).unwrap()
    );
}
