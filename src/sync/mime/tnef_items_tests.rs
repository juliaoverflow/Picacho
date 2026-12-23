use crate::manage::model::{Account, Folder, Mail, Provider};
use crate::sync::ical::{self, PartStat};
use crate::sync::mime::tnef::tests::{
    Tnef, embedded, long, named, string8, tag, text_property, variable,
};
use crate::sync::mime::{parse_message, part_bytes};

/// Property sets' GUIDs, as they're written: PSETID_Appointment, _Meeting,
/// _Common, _Task and _Address.
const fn outlook_set(low: u8) -> [u8; 16] {
    [low, 0x20, 6, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46]
}
const APPOINTMENT: [u8; 16] = outlook_set(2);
const TASK: [u8; 16] = outlook_set(3);
const ADDRESS: [u8; 16] = outlook_set(4);
const COMMON: [u8; 16] = outlook_set(8);
const MEETING: [u8; 16] = [
    0x90, 0xDA, 0xD8, 0x6E, 0x0B, 0x45, 0x1B, 0x10, 0x98, 0xDA, 0, 0xAA, 0, 0x3F, 0x13, 5,
];

fn time(id: u16, at: &str) -> Vec<u8> {
    let at = chrono::NaiveDateTime::parse_from_str(at, "%Y-%m-%d %H:%M")
        .unwrap()
        .and_utc()
        .timestamp();
    let ticks = (at + 11_644_473_600) as u64 * 10_000_000;
    [tag(0x0040, id), ticks.to_le_bytes().to_vec()].concat()
}
fn flag(id: u16, on: bool) -> Vec<u8> {
    [tag(0x000B, id), vec![u8::from(on), 0, 0, 0]].concat()
}
fn binary(value: &[u8]) -> Vec<u8> {
    variable(0x0102, 0, value)
}

/// MS-OXCICAL §3.3's meeting: its PidLidGlobalObjectId, with `date` for
/// one of its occurrences.
fn goid(date: [u8; 4]) -> Vec<u8> {
    let hex = "040000008200E00074C5B7101A82E0080000000010C4F838346AC8010000000000000000100000002009EB53F098B249AD66CBE6BB3B8B99";
    let mut id: Vec<u8> = (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    id[16..20].copy_from_slice(&date);
    id
}
const UID: &str = "040000008200E00074C5B7101A82E0080000000010C4F838346AC8010000000000000000100000002009EB53F098B249AD66CBE6BB3B8B99";

/// The properties of the meeting on 8 February 2008 at 20:00 UTC.
fn lunch(more: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut props = vec![
        named(MEETING, 0x03, binary(&goid([0; 4]))),
        named(MEETING, 0x23, binary(&goid([0; 4]))),
        named(APPOINTMENT, 0x820D, time(0, "2008-02-08 20:00")),
        named(APPOINTMENT, 0x820E, time(0, "2008-02-08 20:30")),
        named(APPOINTMENT, 0x8208, text_property(0, "Fourth Coffee")),
        named(APPOINTMENT, 0x8201, long(0, 3)),
        named(APPOINTMENT, 0x8205, long(0, 1)),
        named(APPOINTMENT, 0x8224, long(0, 2)),
        named(MEETING, 0x1A, time(0, "2008-02-08 17:39")),
        named(MEETING, 0x01, time(0, "2008-02-08 17:44")),
        flag(0x0063, true),
    ];
    props.extend(more);
    props
}
/// The meeting's message of class `class`, in mail with a text of its own.
fn mail(class: &[u8], props: &[Vec<u8>], headers: &str) -> Vec<u8> {
    let class = [class, b"\0"].concat();
    let stream = Tnef::new(1252)
        .attribute(1, 0x0007_8008, &class)
        .message(props);
    mail_of(&stream.build(), headers)
}
fn mail_of(stream: &[u8], headers: &str) -> Vec<u8> {
    let raw = crate::sync::mime::tnef::tests::carrying(
        stream,
        Some("Let's have lunch."),
        "application/ms-tnef; name=\"winmail.dat\"",
    );
    String::from_utf8(raw)
        .unwrap()
        .replacen(
            "From: Ana <ana@example.org>\r\nSubject: Files\r\n",
            headers,
            1,
        )
        .into_bytes()
}
const REQUEST: &[u8] = b"IPM.Microsoft Schedule.MtgReq";
const FROM_ELIZABETH: &str = "From: \"Andersen, Elizabeth\" <eliza@contoso.com>\r\nTo: Shu Ito <sito@contoso.com>, bo@example.org\r\nCc: Cy <cy@example.org>\r\nSubject: Lunch?\r\n";
const FROM_SHU: &str = "From: Shu Ito <sito@contoso.com>\r\nTo: Elizabeth <eliza@contoso.com>\r\nSubject: Accepted: Lunch?\r\n";

fn read(raw: &[u8]) -> Mail {
    let a = Account::new(Provider::Imap);
    parse_message(raw, &a, "id", Folder::Inbox, "INBOX", 1).unwrap()
}
fn names(m: &Mail) -> Vec<&str> {
    m.attachments().iter().map(|a| a.name.as_str()).collect()
}
fn at(text: &str) -> i64 {
    chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M")
        .unwrap()
        .and_utc()
        .timestamp()
}

/// A request is the invitation it would have been in iCalendar, with who it
/// is from and to as the mail says.
#[test]
fn a_meeting_request_is_an_invitation() {
    let raw = mail(REQUEST, &lunch(Vec::new()), FROM_ELIZABETH);
    let m = read(&raw);
    assert!(m.attachments().is_empty(), "{:?}", names(&m));
    let cal = ical::from_message(&raw).unwrap();
    assert_eq!(cal.method, "REQUEST");
    let e = &cal.events[0];
    assert_eq!((e.uid.as_str(), e.sequence), (UID, 3));
    assert_eq!(
        (e.start, e.end),
        (at("2008-02-08 20:00"), at("2008-02-08 20:30"))
    );
    assert_eq!(
        (e.summary.as_str(), e.location.as_str()),
        ("Lunch?", "Fourth Coffee")
    );
    assert_eq!(e.description, "Let's have lunch.");
    let organizer = e.organizer.as_ref().unwrap();
    assert_eq!(
        (organizer.name.as_str(), organizer.email.as_str()),
        ("Andersen, Elizabeth", "eliza@contoso.com")
    );
    let guests: Vec<&str> = e.attendees.iter().map(|a| a.email.as_str()).collect();
    assert_eq!(
        guests,
        ["sito@contoso.com", "bo@example.org", "cy@example.org"]
    );
    assert_eq!(e.attendees[0].name, "Shu Ito");
    assert!(cal.text.contains("ROLE=OPT-PARTICIPANT"));
    assert!(cal.text.contains("DTSTAMP:20080208T173900Z"));
    assert!(cal.text.contains("RSVP=TRUE") && cal.text.contains("TRANSP:OPAQUE"));
    assert!(!cal.text.contains("STATUS:"), "{}", cal.text);
    // It can be answered.
    let reply = ical::reply(e, "sito@contoso.com", "Shu Ito", PartStat::Accepted).unwrap();
    assert!(reply.replace("\r\n ", "").contains(&format!("UID:{UID}")));
}

/// An answer names who answers, a cancellation cancels, and a proposal has
/// the proposed times.
#[test]
fn answers_cancellations_and_proposals_are_read() {
    for (class, status) in [
        (&b"IPM.Microsoft Schedule.MtgRespP"[..], PartStat::Accepted),
        (b"IPM.Schedule.Meeting.Resp.Neg", PartStat::Declined),
        (b"IPM.Schedule.Meeting.Resp.Tent", PartStat::Tentative),
    ] {
        let cal = ical::from_message(&mail(class, &lunch(Vec::new()), FROM_SHU)).unwrap();
        assert_eq!(cal.method, "REPLY");
        let e = &cal.events[0];
        assert_eq!(e.uid, UID);
        assert_eq!(e.attendees.len(), 1);
        assert_eq!(e.attendees[0].email, "sito@contoso.com");
        assert_eq!(e.attendees[0].status, Some(status));
        assert!(cal.text.contains("COMMENT:Let's have lunch."));
        assert!(cal.text.contains("DTSTAMP:20080208T174400Z"));
    }
    let cal = ical::from_message(&mail(
        b"IPM.Schedule.Meeting.Canceled",
        &lunch(Vec::new()),
        FROM_ELIZABETH,
    ))
    .unwrap();
    assert_eq!(cal.method, "CANCEL");
    assert!(cal.events[0].cancelled);
    let proposal = lunch(vec![
        named(APPOINTMENT, 0x8257, flag(0, true)),
        named(APPOINTMENT, 0x8250, time(0, "2008-02-09 20:00")),
        named(APPOINTMENT, 0x8251, time(0, "2008-02-09 21:00")),
    ]);
    let cal = ical::from_message(&mail(
        b"IPM.Schedule.Meeting.Resp.Tent",
        &proposal,
        FROM_SHU,
    ))
    .unwrap();
    assert_eq!(cal.method, "COUNTER");
    assert_eq!(cal.events[0].start, at("2008-02-09 20:00"));
    assert!(cal.text.contains("X-MS-OLK-ORIGINALSTART:20080208T200000Z"));
}

/// One occurrence is told by its original time; without that, or for a
/// series only the oldest properties describe, nothing is offered that
/// would act on the wrong meeting, and winmail.dat stays listed.
#[test]
fn an_occurrence_says_which_it_is() {
    let one = |more: Vec<Vec<u8>>| {
        let mut props = lunch(more);
        props[0] = named(MEETING, 0x03, binary(&goid([0x07, 0xD8, 2, 8])));
        props.push(named(MEETING, 0x0A, flag(0, true)));
        mail(b"IPM.Schedule.Meeting.Canceled", &props, FROM_ELIZABETH)
    };
    let raw = one(vec![named(
        APPOINTMENT,
        0x8228,
        time(0, "2008-02-08 19:00"),
    )]);
    let cal = ical::from_message(&raw).unwrap();
    assert_eq!(cal.events[0].uid, UID);
    assert_eq!(cal.events[0].recurrence_id, Some(at("2008-02-08 19:00")));
    let unsaid = [
        one(Vec::new()),
        mail(
            REQUEST,
            &lunch(vec![named(MEETING, 0x05, flag(0, true))]),
            FROM_ELIZABETH,
        ),
    ];
    for raw in unsaid {
        assert!(ical::from_message(&raw).is_none());
        assert_eq!(names(&read(&raw)), ["winmail.dat"]);
    }
    // Nothing to tell the meeting by: only to look at.
    let mut props = lunch(Vec::new());
    props.drain(..2);
    let cal = ical::from_message(&mail(REQUEST, &props, FROM_ELIZABETH)).unwrap();
    assert_eq!((cal.method.as_str(), cal.events.len()), ("PUBLISH", 1));
    assert!(
        ical::from_message(&mail(
            b"IPM.Schedule.Meeting.Canceled",
            &props,
            FROM_ELIZABETH
        ))
        .is_none()
    );
}

/// A calendar of the message's own comes first; one attached inside
/// winmail.dat is found where there's no other.
#[test]
fn a_calendar_of_its_own_comes_first() {
    let own = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:own\r\nDTSTART:20270104T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let raw = String::from_utf8(mail(REQUEST, &lunch(Vec::new()), FROM_ELIZABETH)).unwrap();
    let raw = raw.replacen(
        "--b\r\n",
        &format!("--b\r\nContent-Type: text/calendar\r\n\r\n{own}--b\r\n"),
        1,
    );
    assert_eq!(
        ical::from_message(raw.as_bytes()).unwrap().events[0].uid,
        "own"
    );
    let stream = Tnef::new(1252)
        .plain_file(b"own.ics", own.as_bytes())
        .build();
    let raw = mail_of(&stream, FROM_ELIZABETH);
    assert_eq!(ical::from_message(&raw).unwrap().events[0].uid, "own");
    assert_eq!(names(&read(&raw)), ["own.ics"]);
    let plain = mail_of(
        &Tnef::new(1252).plain_file(b"a.txt", b"x").build(),
        FROM_SHU,
    );
    assert!(ical::from_message(&plain).is_none());
}

fn item(class: &str, props: Vec<Vec<u8>>) -> Tnef {
    let mut all = vec![string8(0x001A, class.as_bytes())];
    all.extend(props);
    Tnef::new(1252).message(&all)
}
fn attached(item: Tnef, name: &str) -> Vec<u8> {
    let stream = Tnef::new(1252)
        .object(&[
            long(0x3705, 5),
            text_property(0x3001, name),
            embedded(&item.build()),
        ])
        .build();
    mail_of(&stream, FROM_ELIZABETH)
}
fn only_file(raw: &[u8]) -> (String, String, String) {
    let m = read(raw);
    assert_eq!(m.attachments().len(), 1, "{:?}", names(&m));
    let file = &m.attachments()[0];
    let bytes = part_bytes(&mailparse::parse_mail(raw).unwrap(), file.part).unwrap();
    (
        file.name.clone(),
        file.mime.clone(),
        String::from_utf8(bytes).unwrap(),
    )
}

/// Contacts, tasks and appointments sent as Outlook items are files other
/// apps read too.
#[test]
fn attached_items_are_calendar_and_contact_files() {
    let contact = item(
        "IPM.Contact",
        vec![
            text_property(0x3001, "Ana López"),
            text_property(0x3A06, "Ana"),
            text_property(0x3A11, "López"),
            text_property(0x3A1C, "+34 600 000 000"),
            named(ADDRESS, 0x8083, text_property(0, "ana@example.org")),
        ],
    );
    let mut photo = flag(0x7FFF, true);
    photo[2..4].copy_from_slice(&0x7FFFu16.to_le_bytes());
    let contact = contact.file(b"ContactPicture.jpg", b"\xFF\xD8\xFF", &[photo]);
    let (name, mime, text) = only_file(&attached(contact.clone(), "Ana López"));
    assert_eq!(
        (name.as_str(), mime.as_str()),
        ("Ana López.vcf", "text/vcard")
    );
    let card = crate::sync::carddav::parse_vcards(&text).remove(0);
    assert_eq!(card.name, "Ana López");
    assert!(text.contains("EMAIL;TYPE=INTERNET:ana@example.org"));
    assert!(text.contains("PHOTO;ENCODING=b"));

    // One with a file of its own stays a message, with both in it.
    let with_file = contact.plain_file(b"cv.txt", b"the cv");
    let (name, mime, text) = only_file(&attached(with_file, "Ana López"));
    assert_eq!(
        (name.as_str(), mime.as_str()),
        ("Ana López.eml", "message/rfc822")
    );
    let inner = read(text.as_bytes());
    assert_eq!(
        names(&inner),
        ["ContactPicture.jpg", "cv.txt", "Ana López.vcf"]
    );

    let task = item(
        "IPM.Task",
        vec![
            text_property(0x0037, "Pay rent"),
            named(TASK, 0x8105, time(0, "2027-02-01 00:00")),
            named(COMMON, 0x8519, binary(&[7; 16])),
        ],
    );
    let raw = attached(task, "Pay rent");
    let (name, mime, text) = only_file(&raw);
    assert_eq!(
        (name.as_str(), mime.as_str()),
        ("Pay rent.ics", "text/calendar")
    );
    assert!(text.contains(&format!("UID:{}", "07".repeat(16))) && text.contains("20270201"));
    let cal = ical::from_message(&raw).unwrap();
    assert_eq!(cal.tasks[0].summary, "Pay rent");

    let appointment = item(
        "IPM.Appointment",
        lunch(vec![text_property(0x0037, "Lunch")]),
    );
    let (name, _, text) = only_file(&attached(appointment, "Lunch"));
    assert_eq!(name, "Lunch.ics");
    assert_eq!(ical::parse(&text).events[0].start, at("2008-02-08 20:00"));

    // An attached request keeps its text and gets its calendar.
    let request = item(
        "IPM.Schedule.Meeting.Request",
        lunch(vec![
            text_property(0x0037, "Lunch"),
            text_property(0x1000, "Join us"),
            text_property(0x5D02, "eliza@contoso.com"),
        ]),
    );
    let (name, _, text) = only_file(&attached(request, "Lunch"));
    assert_eq!(name, "Lunch.eml");
    let inner = read(text.as_bytes());
    assert_eq!(inner.body.as_deref().map(str::trim), Some("Join us"));
    assert_eq!(names(&inner), ["invite.ics"]);
    assert_eq!(
        ical::from_message(text.as_bytes()).unwrap().method,
        "REQUEST"
    );
}

/// Files deleted from a meeting's winmail.dat leave the meeting.
#[test]
fn a_meeting_outlives_its_files() {
    let class = [REQUEST, b"\0"].concat();
    let stream = Tnef::new(1252)
        .attribute(1, 0x0007_8008, &class)
        .message(&lunch(Vec::new()))
        .plain_file(b"menu.txt", b"soup")
        .build();
    let raw = mail_of(&stream, FROM_ELIZABETH);
    let m = read(&raw);
    assert_eq!(names(&m), ["menu.txt"]);
    let gone = crate::sync::mime::strip::Removal {
        part: m.attachments()[0].part,
        saved_as: None,
    };
    let when = chrono::Utc::now().fixed_offset();
    let out = crate::sync::mime::strip::strip(&raw, &[gone], &when).unwrap();
    assert!(read(&out.raw).attachments().is_empty());
    assert_eq!(ical::from_message(&out.raw).unwrap().events[0].uid, UID);
}

/// No cut or changed byte of an item is more than unreadable.
#[test]
fn hostile_items_are_survived() {
    let good = Tnef::new(1252)
        .attribute(1, 0x0007_8008, b"IPM.Schedule.Meeting.Request\0")
        .message(&lunch(vec![
            named(
                APPOINTMENT,
                0x8216,
                binary(&[4, 0x30, 4, 0x30, 0x0A, 0x20, 0, 0]),
            ),
            named(APPOINTMENT, 0x8233, binary(&[0xFF; 48])),
        ]))
        .build();
    let ctype = mailparse::parse_content_type("application/ms-tnef");
    for cut in (0..good.len()).step_by(3) {
        let _ = crate::sync::mime::tnef::unpack(&good[..cut], &ctype, true);
    }
    for at in 6..good.len() {
        let mut changed = good.clone();
        changed[at] ^= 0xFF;
        let _ = crate::sync::mime::tnef::unpack(&changed, &ctype, true);
    }
}

/// An item that can't be converted is said to be there, and stays when the
/// files beside it go.
#[test]
fn an_item_that_isnt_understood_keeps_winmail_dat() {
    let class = [REQUEST, b"\0"].concat();
    let stream = Tnef::new(1252)
        .attribute(1, 0x0007_8008, &class)
        .message(&lunch(vec![named(MEETING, 0x05, flag(0, true))]))
        .plain_file(b"menu.txt", b"soup")
        .build();
    let raw = mail_of(&stream, FROM_ELIZABETH);
    let m = read(&raw);
    assert_eq!(names(&m), ["menu.txt", "winmail.dat"]);
    let gone = crate::sync::mime::strip::Removal {
        part: m.attachments()[0].part,
        saved_as: None,
    };
    let when = chrono::Utc::now().fixed_offset();
    let out = crate::sync::mime::strip::strip(&raw, &[gone], &when).unwrap();
    assert_eq!(names(&read(&out.raw)), ["winmail.dat"]);

    // A contact with an address alone is a contact; one with nothing but
    // what a card has no place for stays with winmail.dat.
    let contact = item(
        "IPM.Contact",
        vec![
            text_property(0x3001, "Ana"),
            text_property(0x3A59, "Bern"),
            text_property(0x3A5D, "Street 1"),
        ],
    );
    let (name, _, text) = only_file(&attached(contact, "Ana"));
    assert_eq!(name, "Ana.vcf");
    assert!(text.contains("Street 1") && text.contains("Bern"), "{text}");
    let empty = item(
        "IPM.Task",
        vec![named(TASK, 0x8105, time(0, "2027-02-01 00:00"))],
    );
    let raw = attached(empty, "No title");
    let m = read(&raw);
    assert_eq!(names(&m), ["No title.eml", "winmail.dat"]);
    // Saved, it isn't all there is: not to be taken out after.
    use crate::sync::mime::removal::{Pick, contents, remove};
    let held = contents(&mailparse::parse_mail(&raw).unwrap());
    let part = m.attachments()[0].part;
    let mut pick = Pick {
        part,
        holds: held[&part],
        saved_as: Some("No title.eml".into()),
    };
    assert!(remove(&raw, std::slice::from_ref(&pick), &when).is_err());
    pick.saved_as = None;
    assert!(remove(&raw, &[pick], &when).is_ok());
}
