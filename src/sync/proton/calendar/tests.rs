use super::*;

const PRODID: &str = "-//Proton AG//linux-picacho 1.0//EN";

fn wrapped(body: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\n{body}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

fn has(part: &str, name: &str) -> bool {
    inside(part, "VEVENT").iter().any(|l| property(l) == name)
}

/// An event's parts make one event (alarms from the member's own part,
/// guests' answers from Proton's list by token); written, each property
/// goes in the part Proton keeps it in, those no part names in the
/// encrypted shared one.
#[test]
fn event_parts_split_and_join_as_proton_keeps_them() {
    let token = attendee_token("u1", "bo@example.org");
    let parts = [
        wrapped(
            "UID:u1\r\nDTSTAMP:20261101T000000Z\r\nDTSTART;TZID=Europe/Zurich:20261124T090000\r\nDTEND;TZID=Europe/Zurich:20261124T100000\r\nRRULE:FREQ=WEEKLY;COUNT=2\r\nSEQUENCE:1\r\nORGANIZER;CN=Ana:mailto:ana@proton.me\r\n",
        ),
        wrapped(
            "UID:u1\r\nDTSTAMP:20261101T000000Z\r\nSUMMARY:Planning\r\nLOCATION:Room 4\r\nCATEGORIES:Work\r\n",
        ),
        wrapped("UID:u1\r\nDTSTAMP:20261101T000000Z\r\nSTATUS:CONFIRMED\r\n"),
        wrapped(&format!(
            "UID:u1\r\nATTENDEE;CN=Bo;ROLE=REQ-PARTICIPANT;RSVP=TRUE;X-PM-TOKEN={token}:mailto:bo@example.org\r\n"
        )),
        wrapped(
            "UID:u1\r\nDTSTAMP:20261101T000000Z\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\n",
        ),
    ];
    let answers = HashMap::from([(token.clone(), ACCEPTED)]);
    let text = merged_event(&parts, &answers, PRODID);
    assert!(!text.contains("X-PM-TOKEN"), "tokens stay out: {text}");
    let e = ical::parse(&text).events.into_iter().next().unwrap();
    assert_eq!(
        (e.uid.as_str(), e.summary.as_str(), e.location.as_str()),
        ("u1", "Planning", "Room 4")
    );
    assert_eq!(e.tzid, "Europe/Zurich");
    assert_eq!(e.recurrence, "FREQ=WEEKLY;COUNT=2");
    assert_eq!(e.alarms, [900]);
    assert_eq!(e.categories, ["Work"]);
    assert_eq!(e.attendees.len(), 1);
    assert_eq!(e.attendees[0].email, "bo@example.org");
    assert_eq!(e.attendees[0].status, Some(PartStat::Accepted));

    let token_of = |email: &str| attendee_token("u1", email);
    let p = split_event(&ical::write_event(&e), PRODID, &token_of);
    assert!(
        has(&p.shared_signed, "DTSTART")
            && has(&p.shared_signed, "RRULE")
            && has(&p.shared_signed, "ORGANIZER")
            && !has(&p.shared_signed, "SUMMARY"),
        "{}",
        p.shared_signed
    );
    assert!(
        has(&p.shared_encrypted, "SUMMARY")
            && has(&p.shared_encrypted, "LOCATION")
            && has(&p.shared_encrypted, "CATEGORIES")
            && !has(&p.shared_encrypted, "DTSTART")
            && !has(&p.shared_encrypted, "ATTENDEE"),
        "{}",
        p.shared_encrypted
    );
    assert!(
        has(&p.calendar_signed, "STATUS") && !has(&p.calendar_signed, "SUMMARY"),
        "{}",
        p.calendar_signed
    );
    let guests = p.attendees.as_deref().expect("a guests' part");
    assert!(has(guests, "UID") && !has(guests, "SUMMARY"), "{guests}");
    let line = inside(guests, "VEVENT")
        .into_iter()
        .find(|l| property(l) == "ATTENDEE")
        .unwrap();
    assert!(line.contains(&format!("X-PM-TOKEN={token}")), "{line}");
    assert!(!line.contains("PARTSTAT"), "answers go apart: {line}");
    assert_eq!(p.clear, [(token, ACCEPTED)]);
    for part in [&p.shared_signed, &p.shared_encrypted, &p.calendar_signed] {
        assert!(!part.contains("VALARM"), "alarms aren't parts: {part}");
        assert!(part.contains(&format!("PRODID:{PRODID}")), "{part}");
    }
    // They are the member's notifications, read back as alarms.
    let n = notifications(&e);
    assert_eq!((n[0].kind, n[0].trigger.as_str()), (1, "-PT15M"));
    assert_eq!(
        notifications(&Event {
            alarms: vec![-30],
            ..Default::default()
        })[0]
            .trigger,
        "PT30S"
    );
    assert_eq!(alarm_lines(&n)[2], "TRIGGER:-PT15M");
}

/// Without guests there's no guests' part; Picacho's own lines never
/// reach Proton.
#[test]
fn events_without_guests_have_no_guests_part_and_keep_picachos_lines_home() {
    let e = Event {
        uid: "u2".into(),
        summary: "Lunch".into(),
        start: 1_800_000_000,
        end: 1_800_003_600,
        kept: format!("{PROTON_ID}abc\r\n{PROTON_INVITE}\r\nX-OTHER:kept\r\n"),
        ..Default::default()
    };
    let p = split_event(&ical::write_event(&e), PRODID, &|e| e.to_owned());
    assert!(p.attendees.is_none() && p.clear.is_empty());
    let all = format!(
        "{}{}{}",
        p.shared_signed, p.shared_encrypted, p.calendar_signed
    );
    assert!(!all.contains("X-PICACHO"), "{all}");
    assert!(
        has(&p.shared_encrypted, "X-OTHER"),
        "{}",
        p.shared_encrypted
    );
}

/// Guests as Proton keeps them: each once, with a name, a known role,
/// RSVP and their token; their answer apart.
#[test]
fn guests_are_written_as_proton_takes_them() {
    let token_of = |email: &str| format!("t-{email}");
    let (line, token, status) = proton_attendee(
        "ATTENDEE;CUTYPE=INDIVIDUAL;ROLE=opt-participant;PARTSTAT=TENTATIVE;RSVP=true;X-PM-TOKEN=old;CN=\"Bo; B\":MAILTO:Bo@Example.org",
        &token_of,
    )
    .unwrap();
    assert_eq!(
        line,
        "ATTENDEE;CN=\"Bo; B\";ROLE=OPT-PARTICIPANT;RSVP=TRUE;X-PM-TOKEN=t-bo@example.org:mailto:bo@example.org"
    );
    assert_eq!((token.as_str(), status), ("t-bo@example.org", TENTATIVE));
    let (line, _, status) = proton_attendee("ATTENDEE:mailto:cy@example.org", &token_of).unwrap();
    assert_eq!(
        line,
        "ATTENDEE;CN=\"cy@example.org\";X-PM-TOKEN=t-cy@example.org:mailto:cy@example.org"
    );
    assert_eq!(status, NEEDS_ACTION);
    assert!(proton_attendee("ATTENDEE:urn:uuid:room-4", &token_of).is_none());
    // Twice the same guest: once.
    let e = Event {
        uid: "u3".into(),
        attendees: vec![
            ical::Attendee {
                email: "bo@example.org".into(),
                ..Default::default()
            },
            ical::Attendee {
                email: "BO@example.org".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let p = split_event(&ical::write_event(&e), PRODID, &token_of);
    assert_eq!(p.clear.len(), 1);
}

/// Proton's token: SHA-1 of the UID and the canonical address, in hex.
#[test]
fn tokens_are_protons() {
    let t = attendee_token("abc@proton.me", "bo@example.org");
    assert_eq!(t.len(), 40);
    assert!(
        t.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    use sha1::Digest;
    let expected: String = sha1::Sha1::digest(b"abc@proton.mebo@example.org")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(t, expected);
}

#[test]
fn content_lines_split_with_quotes() {
    let (name, params, value) =
        split_line("attendee;CN=\"A:B;C\";ROLE=REQ-PARTICIPANT:mailto:a@b.c").unwrap();
    assert_eq!(name, "ATTENDEE");
    assert_eq!(
        params,
        [
            ("CN".to_owned(), "\"A:B;C\"".to_owned()),
            ("ROLE".to_owned(), "REQ-PARTICIPANT".to_owned())
        ]
    );
    assert_eq!(value, "mailto:a@b.c");
    assert!(split_line("NOVALUE").is_none());
    assert_eq!(
        address_of(" MailTo:Ana@Proton.ME "),
        Some("ana@proton.me".into())
    );
    assert_eq!(address_of("mailto:not an address"), None);
}

#[test]
fn answers_read_back_by_token_only() {
    let answers = HashMap::from([("t1".to_owned(), DECLINED)]);
    assert_eq!(
        read_attendee(
            "ATTENDEE;CN=Bo;PARTSTAT=ACCEPTED;X-PM-TOKEN=t1:mailto:bo@example.org",
            &answers
        ),
        "ATTENDEE;CN=Bo;PARTSTAT=DECLINED:mailto:bo@example.org"
    );
    // Without a token, as written.
    assert_eq!(
        read_attendee("ATTENDEE;PARTSTAT=ACCEPTED:mailto:bo@example.org", &answers),
        "ATTENDEE;PARTSTAT=ACCEPTED:mailto:bo@example.org"
    );
}

#[test]
fn ids_and_names_are_checked() {
    assert!(safe_id("aB3_-=").is_ok());
    assert!(safe_id("../x").is_err());
    assert!(safe_id("a/b").is_err());
    assert!(safe_id("").is_err());
    assert_eq!(calendar_name("  Work\tstuff ").unwrap(), "Work stuff");
    assert!(calendar_name("   ").is_err());
    assert!(calendar_name(&"x".repeat(MAX_CALENDAR_NAME + 1)).is_err());
}

#[test]
fn objects_take_protons_prodid() {
    let ics = "BEGIN:VCALENDAR\r\nPRODID:-//Pinal Technologies//Picacho 1.0\r\n //EN\r\nVERSION:2.0\r\nEND:VCALENDAR\r\n";
    let out = with_prodid(ics);
    assert!(out.contains("PRODID:-//Proton AG//"), "{out}");
    assert!(!out.contains("Pinal"), "{out}");
    assert_eq!(out.matches("PRODID").count(), 1);
    assert!(out.ends_with("VERSION:2.0\r\nEND:VCALENDAR\r\n"), "{out}");
}

#[test]
fn changed_occurrences_keep_one_proton_id() {
    let e = with_occurrence_id(
        Event {
            kept: format!("X-A:1\r\n{PROTON_ID}old\r\n"),
            ..Default::default()
        },
        "new",
    );
    assert_eq!(occurrence_id(&e), Some("new"));
    assert_eq!(e.kept.matches(PROTON_ID).count(), 1);
    assert!(e.kept.contains("X-A:1"));
}
