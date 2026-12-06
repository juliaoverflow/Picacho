//! The calendar and contacts commands: read as typed (three words for an
//! event written), and printed in every format.
use super::*;
use crate::manage::automation::{
    AttendeeBusy, AttendeeInfo, BodyStatus, CalendarInfo, ContactCard, ContactInfo, ContactRequest,
    ContactsSearchRequest, EventCreate, EventInfo, EventUpdate, EventsRequest, FreeBusyInfo,
    FreeBusyRequest, ListRequest, PeriodInfo, RelatedInfo, WorkingHoursInfo,
};

fn args(words: &[&str]) -> Vec<OsString> {
    words.iter().map(OsString::from).collect()
}

fn run_of(words: &[&str]) -> Run {
    match parse(&args(words)) {
        Some(Ok(Invocation {
            command: Command::Run(run),
            ..
        })) => *run,
        other => panic!("{words:?}: {other:?}"),
    }
}

fn request_of(words: &[&str]) -> Request {
    run_of(words).request(None).unwrap()
}

fn usage_of(words: &[&str]) -> Usage {
    match parse(&args(words)) {
        Some(Err(error)) => error.usage,
        other => panic!("{words:?}: {other:?}"),
    }
}

fn event() -> EventInfo {
    EventInfo {
        uid: "e1@example.org".into(),
        calendar: "https://dav.example.org/home/".into(),
        calendar_name: "Home".into(),
        account: "ana@example.com".into(),
        title: "Standup\t|*".into(),
        location: "Room 1".into(),
        description: "Daily.\nBring notes.".into(),
        start: 1_800_000_000,
        end: 1_800_000_900,
        start_local: "2027-01-15T09:00".into(),
        end_local: "2027-01-15T09:15".into(),
        time_zone: "Europe/Berlin".into(),
        status: "confirmed".into(),
        busy: true,
        recurring: true,
        occurrence: Some(1_800_000_000),
        organizer: Some("bo@example.org".into()),
        attendees: vec![AttendeeInfo {
            email: "ana@example.com".into(),
            name: "Ana".into(),
            status: "accepted".into(),
        }],
        meeting: Some("https://meet.example.org/abc".into()),
        categories: vec!["Work".into()],
        content_status: BodyStatus::Ok,
        ..EventInfo::default()
    }
}

fn free_busy() -> FreeBusyInfo {
    FreeBusyInfo {
        from: 1_800_000_000,
        to: 1_800_086_400,
        length_minutes: 30,
        busy: vec![PeriodInfo {
            start: 1_800_003_600,
            end: 1_800_007_200,
        }],
        free: vec![PeriodInfo {
            start: 1_800_007_200,
            end: 1_800_010_800,
        }],
        working_hours: WorkingHoursInfo {
            days: vec!["MO".into()],
            from: "09:00".into(),
            until: "17:00".into(),
            time_zone: "Europe/Berlin".into(),
        },
        attendees: vec![AttendeeBusy {
            attendee: "bo@example.org".into(),
            busy: vec![PeriodInfo {
                start: 1_800_003_600,
                end: 1_800_005_400,
            }],
            away: Vec::new(),
        }],
        attendees_error: None,
    }
}

#[test]
fn calendar_commands_are_read_as_typed() {
    assert_eq!(
        request_of(&["calendar", "list", "--limit", "5"]),
        Request::CalendarList(ListRequest {
            limit: 5,
            ..ListRequest::default()
        })
    );
    assert_eq!(
        request_of(&[
            "calendar",
            "events",
            "--from",
            " 2026-12-01 ",
            "--to=2026-12-31T18:00",
            "--calendar",
            "Work",
        ]),
        Request::CalendarEvents(EventsRequest {
            from: Some("2026-12-01".into()),
            to: Some("2026-12-31T18:00".into()),
            calendar: Some("Work".into()),
            ..EventsRequest::default()
        })
    );
    assert_eq!(
        request_of(&[
            "calendar",
            "freebusy",
            "--attendee",
            "bo@example.org",
            "cy@example.org",
            "--length",
            "1h",
            "--account",
            "work",
        ]),
        Request::CalendarFreebusy(FreeBusyRequest {
            attendees: vec!["bo@example.org".into(), "cy@example.org".into()],
            account: Some("work".into()),
            length_minutes: Some(60),
            ..FreeBusyRequest::default()
        })
    );
    assert_eq!(
        request_of(&["calendar", "freebusy", "--length", "45"]),
        Request::CalendarFreebusy(FreeBusyRequest {
            length_minutes: Some(45),
            ..FreeBusyRequest::default()
        })
    );
    // Three words.
    assert_eq!(
        request_of(&[
            "calendar",
            "event",
            "create",
            "--start",
            "2026-12-24T09:00",
            "--duration",
            "90m",
            "--time-zone",
            "Europe/Berlin",
            "--location",
            "Main St 1",
            "--free",
            "Lunch",
            "with",
            "Bo",
        ]),
        Request::CalendarEventCreate(EventCreate {
            title: "Lunch with Bo".into(),
            start: "2026-12-24T09:00".into(),
            duration_minutes: Some(90),
            time_zone: Some("Europe/Berlin".into()),
            location: Some("Main St 1".into()),
            busy: Some(false),
            ..EventCreate::default()
        })
    );
    assert_eq!(
        request_of(&[
            "calendar",
            "event",
            "update",
            "--title",
            "Dentist",
            "--end",
            "2026-12-24",
            "--description",
            "",
            " e1@example.org ",
        ]),
        Request::CalendarEventUpdate(EventUpdate {
            uid: "e1@example.org".into(),
            title: Some("Dentist".into()),
            end: Some("2026-12-24".into()),
            description: Some(String::new()),
            ..EventUpdate::default()
        })
    );
    // The description from a file.
    let run = run_of(&[
        "calendar",
        "event",
        "create",
        "--title",
        "x",
        "--start",
        "2026-12-24",
        "--description-file",
        "-",
    ]);
    assert_eq!(run.body, Some(Source::Stdin));
    // One word too.
    assert!(matches!(
        request_of(&["calendar_event_update", "uid-1", "--busy"]),
        Request::CalendarEventUpdate(EventUpdate {
            busy: Some(true),
            ..
        })
    ));
    // They reach the calendar's server: a longer wait.
    assert_eq!(
        run_of(&["calendar", "event", "update", "u", "--free"]).wait,
        PIM_WAIT
    );
    assert_eq!(run_of(&["calendar", "list"]).wait, WAIT);
}

#[test]
fn calendar_mistakes_are_named() {
    assert_eq!(
        usage_of(&["calendar", "event", "create", "--start", "2026-12-24"]),
        Usage::NeedsValue("--title".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "create", "--title", "x"]),
        Usage::NeedsValue("--start".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "update", "--free"]),
        Usage::NoId
    );
    assert_eq!(
        usage_of(&["calendar", "events", "--from", "next tuesday"]),
        Usage::BadTime("--from".into(), "next tuesday".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "create", "--duration", "forever"]),
        Usage::BadTime("--duration".into(), "forever".into())
    );
    assert_eq!(
        usage_of(&["calendar", "freebusy", "--length", "13h"]),
        Usage::BadTime("--length".into(), "13h".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "update", "--busy", "--free", "u"]),
        Usage::Unexpected("calendar event update".into(), "--free".into())
    );
    assert_eq!(
        usage_of(&[
            "calendar",
            "event",
            "create",
            "--title",
            "a",
            "--start",
            "2026-12-24",
            "b"
        ]),
        Usage::Unexpected("calendar event create".into(), "b".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "update", "u", "v"]),
        Usage::Unexpected("calendar event update".into(), "v".into())
    );
    assert_eq!(
        usage_of(&["calendar", "event", "delete", "u"]),
        Usage::UnknownCommand("calendar event".into())
    );
    assert_eq!(
        usage_of(&["calendar", "list", "extra"]),
        Usage::Unexpected("calendar_list".into(), "extra".into())
    );
    // Each command's own options only.
    assert_eq!(
        usage_of(&["calendar", "list", "--from", "2026-12-01"]),
        Usage::UnknownOption("--from".into())
    );
    // Help, for two words and three.
    for (words, topic) in [
        (&["calendar", "--help"][..], "calendar_list"),
        (
            &["calendar", "event", "--help"][..],
            "calendar_event_create",
        ),
        (
            &["calendar", "event", "update", "--help"][..],
            "calendar_event_update",
        ),
        (
            &["help", "calendar", "event", "update"][..],
            "calendar_event_update",
        ),
        (&["help", "calendar", "event"][..], "calendar_event_create"),
        (&["help", "contacts", "get"][..], "contacts_get"),
    ] {
        assert!(
            matches!(
                parse(&args(words)),
                Some(Ok(Invocation {
                    command: Command::Help(Some(t)),
                    ..
                })) if t == topic
            ),
            "{words:?}"
        );
    }
    assert!(matches!(
        parse(&args(&["schema", "calendar", "event", "create"])),
        Some(Ok(Invocation {
            command: Command::Schema(Some("calendar_event_create"), _),
            ..
        }))
    ));
    assert!(
        help_text(Some("calendar_event_create"))
            .starts_with("Usage: picacho calendar event create")
    );
}

#[test]
fn contacts_commands_are_read_as_typed() {
    assert_eq!(
        request_of(&["contacts", "search", "ana", " example "]),
        Request::ContactsSearch(ContactsSearchRequest {
            query: "ana example".into(),
            ..ContactsSearchRequest::default()
        })
    );
    // Without words, every contact.
    assert_eq!(
        request_of(&["contacts", "search", "--compact"]),
        Request::ContactsSearch(ContactsSearchRequest::default())
    );
    assert_eq!(
        request_of(&["contacts", "get", " c1 "]),
        Request::ContactsGet(ContactRequest { id: "c1".into() })
    );
    assert_eq!(usage_of(&["contacts", "get"]), Usage::NoId);
    assert_eq!(
        usage_of(&["contacts", "search", "--fields", "id,birthday"]),
        Usage::UnknownField("contacts_search".into(), "birthday".into())
    );
}

#[test]
fn events_and_contacts_print_in_every_format() {
    // Plain text: a line each, the chosen fields; an event's fields.
    let page = Reply::Events {
        events: vec![event()],
        from: 1_800_000_000,
        to: 1_800_604_800,
        total: 1,
        next_cursor: None,
        has_more: false,
        untrusted_content: true,
    };
    let run = run_of(&["calendar", "events", "--format", "jsonl"]);
    let lines = jsonl(&run, &page, None);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].record.as_deref(), Some("event"));
    let summary = lines[1].data.as_ref().unwrap();
    assert_eq!(summary["from"], 1_800_000_000);
    assert_eq!(summary["untrusted_content"], true);
    let schemas: std::collections::HashMap<_, _> = (automation::CALENDAR_EVENTS.records)()
        .into_iter()
        .collect();
    for line in &lines {
        let schema = &schemas[line.record.as_deref().unwrap()];
        automation::schema::validate(schema, line.data.as_ref().unwrap()).unwrap();
    }
    let table = markdown(&page);
    assert!(
        table.starts_with("| start\\_local | end\\_local | title |"),
        "{table}"
    );
    assert!(table.contains("Standup \\|\\*"), "{table}");
    // --fields chooses, uid and start always kept.
    let run = run_of(&["calendar", "events", "--fields", "title"]);
    assert_eq!(run.columns(), Some(vec!["uid", "start", "title"]));
    // An event written.
    let block = event_block(&event(), false);
    let fields: Vec<&str> = block.lines().collect();
    assert!(fields.contains(&"uid\te1@example.org"), "{block}");
    assert!(fields.contains(&"title\tStandup |*"), "{block}");
    assert!(
        fields.contains(&"attendees\tana@example.com (accepted)"),
        "{block}"
    );
    assert!(
        fields.contains(&"description\tDaily. Bring notes."),
        "{block}"
    );
    let md = event_block(&event(), true);
    assert!(md.contains("- **uid**: `e1@example.org`"), "{md}");
    // A dry run gives the event as it would be saved.
    let planned = Reply::DryRun {
        request: Box::new(Request::CalendarEventCreate(EventCreate::default())),
        plan: None,
        event: Some(Box::new(event())),
        task: None,
        tasks: None,
    };
    assert!(markdown(&planned).contains("- **title**: Standup"));
    // Free and busy times.
    let text = free_busy_text(&free_busy());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(lines[0].starts_with("busy\t"));
    assert!(lines[1].starts_with("free\t"));
    assert!(lines[2].starts_with("bo@example.org\tbusy\t"));
    let md = free_busy_markdown(&free_busy());
    assert!(md.contains("| bo@example.org | busy |"), "{md}");
    assert!(md.contains("09:00"), "{md}");
    let run = run_of(&["calendar", "freebusy", "--format", "jsonl"]);
    let reply = Reply::FreeBusy(Box::new(free_busy()));
    let lines = jsonl(&run, &reply, None);
    assert_eq!(lines.len(), 1);
    let summary = &(automation::CALENDAR_FREEBUSY.records)()[0].1;
    automation::schema::validate(summary, lines[0].data.as_ref().unwrap()).unwrap();
    // Calendars and contacts.
    let calendars = Reply::Calendars {
        calendars: vec![CalendarInfo {
            id: "https://dav.example.org/home/".into(),
            name: "Home".into(),
            writable: true,
            default: true,
            ..CalendarInfo::default()
        }],
        total: 1,
        next_cursor: None,
        has_more: false,
    };
    let run = run_of(&["calendar", "list", "--format", "jsonl"]);
    assert_eq!(
        jsonl(&run, &calendars, None)[0].record.as_deref(),
        Some("calendar")
    );
    let contacts = Reply::Contacts {
        contacts: vec![ContactInfo {
            id: "c1".into(),
            name: "Bo Lee".into(),
            emails: vec!["bo@example.org".into(), "bo@work.example".into()],
            ..ContactInfo::default()
        }],
        total: 1,
        next_cursor: None,
        has_more: false,
    };
    let table = markdown(&contacts);
    assert!(
        table.contains("| c1 | Bo Lee | bo@example.org,bo@work.example |"),
        "{table}"
    );
    let card = ContactCard {
        id: "c1".into(),
        name: "Bo Lee".into(),
        emails: vec!["bo@example.org".into()],
        related: vec![RelatedInfo {
            kind: "spouse".into(),
            value: "Cy".into(),
        }],
        note: "Line one\nline two".into(),
        has_photo: true,
        ..ContactCard::default()
    };
    let block = contact_block(&card, false);
    let fields: Vec<&str> = block.lines().collect();
    assert!(fields.contains(&"related\tCy (spouse)"), "{block}");
    assert!(fields.contains(&"note\tLine one line two"), "{block}");
    assert!(!fields.iter().any(|l| l.starts_with("group")), "{block}");
    let run = run_of(&["contacts", "get", "c1", "--format", "jsonl"]);
    let reply = Reply::Contact {
        contact: Box::new(card),
    };
    let lines = jsonl(&run, &reply, None);
    let schema = &(automation::CONTACTS_GET.records)()[0].1;
    automation::schema::validate(schema, lines[0].data.as_ref().unwrap()).unwrap();
}

#[test]
fn calendar_refusals_are_said_and_exit_as_they_should() {
    assert_eq!(failure_status(Failure::ReadOnly), REFUSED);
    assert_eq!(failure_status(Failure::NoSuchCalendar), USAGE);
    assert_eq!(failure_status(Failure::NoSuchEvent), USAGE);
    assert_eq!(failure_status(Failure::NoSuchContact), USAGE);
    assert!(failure_message(Failure::ReadOnly, "Holidays").contains("Holidays"));
    for f in [
        Failure::NoSuchCalendar,
        Failure::NoSuchEvent,
        Failure::NoSuchContact,
    ] {
        assert!(!failure_message(f, "x").is_empty(), "{f:?}");
    }
    assert_ne!(
        failure_message(Failure::NoSuchCalendar, ""),
        failure_message(Failure::NoSuchCalendar, "Gym")
    );
}
