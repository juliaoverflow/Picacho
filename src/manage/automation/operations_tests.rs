//! The registry: each request's operation, the limits it lists, the
//! capabilities a Picacho says it has, and how requests needing more are
//! refused.
use super::*;
use std::collections::HashSet;
use std::path::PathBuf;

/// A request of each operation the socket answers.
pub(crate) fn sample_requests() -> Vec<Request> {
    vec![
        Request::Unread {
            account: Some("work".into()),
        },
        Request::Search(SearchRequest {
            query: "from:ana invoice".into(),
            limit: 5,
            account: None,
            all_folders: true,
            ..Default::default()
        }),
        Request::Sync { account: None },
        Request::Lock {},
        Request::Compose(Compose {
            from: Some("work".into()),
            to: vec!["ana@example.com".into()],
            subject: "Notes".into(),
            body: "Hi\n\nBo".into(),
            ..Compose::default()
        }),
        Request::Hello {},
        Request::Status {},
        Request::Accounts(ListRequest {
            limit: 10,
            offset: Some(10),
            ..ListRequest::default()
        }),
        Request::Folders(FoldersRequest {
            account: Some("work".into()),
            offset: Some(5),
            ..FoldersRequest::default()
        }),
        Request::Workspaces(ListRequest {
            offset: Some(1),
            ..ListRequest::default()
        }),
        Request::MessageGet(ReadRequest {
            id: "m1".into(),
            ..ReadRequest::default()
        }),
        Request::ThreadGet(ReadRequest {
            id: "m1".into(),
            body_format: BodyFormat::Markdown,
            ..ReadRequest::default()
        }),
        Request::AttachmentList(AttachmentListRequest { id: "m1".into() }),
        Request::AttachmentSave(AttachmentSaveRequest {
            id: "m1".into(),
            part: 1,
            out: PathBuf::from("/home/ana/Downloads"),
            ..AttachmentSaveRequest::default()
        }),
        Request::SummaryGet(ThreadRequest { id: "m1".into() }),
        Request::Ask(AskRequest {
            question: "When does my car insurance renew?".into(),
            account: Some("ana@example.com".into()),
        }),
        Request::Find(FindRequest {
            query: "car insurance".into(),
            kinds: vec![FoundKind::Message, FoundKind::Event],
            account: Some("ana@example.com".into()),
            limit: Some(5),
        }),
        Request::DigestShow(DigestRequest::default()),
        Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            ..ActionItemsRequest::default()
        }),
        Request::ParcelsList(ExtractsRequest {
            account: Some("work".into()),
            ..ExtractsRequest::default()
        }),
        Request::ReceiptsList(ExtractsRequest {
            offset: Some(5),
            ..ExtractsRequest::default()
        }),
        Request::TripsList(TripsRequest {
            upcoming: true,
            ..TripsRequest::default()
        }),
        Request::DraftCreate(DraftCreate {
            to: vec!["ana@example.com".into()],
            body: "Hi".into(),
            reply_to: Some("m1".into()),
            reply_all: true,
            ..DraftCreate::default()
        }),
        Request::DraftList(DraftListRequest {
            account: Some("work".into()),
            ..DraftListRequest::default()
        }),
        Request::DraftUpdate(DraftUpdate {
            id: "d1".into(),
            subject: Some("Notes".into()),
            ..DraftUpdate::default()
        }),
        Request::DraftDelete(DraftRequest { id: "d1".into() }),
        Request::Open(OpenRequest {
            link: "picacho://widget/draft?account=a1&id=d1".into(),
        }),
        Request::MessageMark(MarkRequest {
            ids: vec!["m1".into(), "m2".into()],
            read: Some(true),
            starred: Some(false),
        }),
        Request::MessageMove(MoveRequest {
            ids: vec!["m1".into()],
            to: "remote:Bills".into(),
        }),
        Request::MessageArchive(MessagesRequest {
            ids: vec!["m1".into()],
        }),
        Request::MessageTrash(MessagesRequest {
            ids: vec!["m1".into()],
        }),
        Request::MessageSnooze(SnoozeRequest {
            ids: vec!["m1".into()],
            // Within the bounds whenever the tests run.
            until: chrono::Utc::now().timestamp() + 24 * 60 * 60,
        }),
        Request::MessageUndo(UndoRequest {
            token: "0123456789abcdef0123456789abcdef".into(),
        }),
        Request::CalendarList(ListRequest {
            offset: Some(2),
            ..ListRequest::default()
        }),
        Request::CalendarEvents(EventsRequest {
            from: Some("2026-12-01".into()),
            to: Some("2026-12-31T18:00".into()),
            calendar: Some("Work".into()),
            offset: Some(10),
            ..EventsRequest::default()
        }),
        Request::CalendarFreebusy(FreeBusyRequest {
            from: Some("2026-12-07".into()),
            to: Some("1796688000".into()),
            attendees: vec!["bo@example.org".into()],
            account: Some("work".into()),
            length_minutes: Some(60),
        }),
        Request::CalendarEventCreate(EventCreate {
            calendar: Some("Home".into()),
            title: "Dentist".into(),
            start: "2026-12-24T09:00".into(),
            duration_minutes: Some(45),
            time_zone: Some("Europe/Berlin".into()),
            location: Some("Main St 1".into()),
            description: Some("Bring the card.\nAnd the form.".into()),
            busy: Some(true),
            ..EventCreate::default()
        }),
        Request::CalendarEventUpdate(EventUpdate {
            uid: "e1@example.org".into(),
            calendar: Some("Work".into()),
            title: Some("Dentist".into()),
            start: Some("2026-12-24".into()),
            end: Some("2026-12-25".into()),
            time_zone: Some("Europe/Berlin".into()),
            location: Some(String::new()),
            description: Some("Moved.".into()),
            busy: Some(false),
            ..EventUpdate::default()
        }),
        Request::ContactsSearch(ContactsSearchRequest {
            query: "ana example".into(),
            offset: Some(5),
            ..ContactsSearchRequest::default()
        }),
        Request::ContactsGet(ContactRequest { id: "c1".into() }),
        Request::TasksList(TasksListRequest {
            list: Some("Errands".into()),
            due: Some(DueFilter::Today),
            offset: Some(5),
            ..TasksListRequest::default()
        }),
        Request::TasksAdd(TaskAdd {
            title: "Send the contract".into(),
            notes: Some("Signed.\nBoth copies.".into()),
            due: Some("2026-12-24".into()),
            list: Some("Errands".into()),
            priority: Some(1),
            tags: vec!["legal".into()],
            parent: Some("t1@example.org".into()),
        }),
        Request::TasksComplete(TaskRequest {
            uid: "t1@example.org".into(),
        }),
    ]
}

/// More requests, with the fields the samples leave out (`cursor`,
/// `body`…): together with `sample_requests`, every field of each.
pub(crate) fn more_requests() -> Vec<Request> {
    let search = SearchRequest {
        query: "from:ana invoice".into(),
        account: Some("work".into()),
        ..SearchRequest::default()
    };
    let cursor = paging::cursor_after("search", &search.fingerprint(), 1_700_000_000, "m9");
    let folders = FoldersRequest::default();
    vec![
        Request::Search(SearchRequest {
            cursor: Some(cursor),
            body: true,
            max_body_chars: Some(500),
            ..search
        }),
        Request::Search(SearchRequest {
            query: "is:unread".into(),
            offset: Some(20),
            ..SearchRequest::default()
        }),
        Request::Accounts(ListRequest {
            cursor: Some(paging::cursor_at(
                "accounts",
                &paging::fingerprint(&["accounts"]),
                100,
            )),
            ..ListRequest::default()
        }),
        Request::Folders(FoldersRequest {
            cursor: Some(paging::cursor_at("folders", &folders.fingerprint(), 3)),
            ..folders
        }),
        Request::Workspaces(ListRequest {
            cursor: Some(paging::cursor_at(
                "workspaces",
                &paging::fingerprint(&["workspaces"]),
                1,
            )),
            ..ListRequest::default()
        }),
        Request::MessageGet(ReadRequest {
            id: "m1".into(),
            body_format: BodyFormat::Raw,
            quotes: true,
            max_body_chars: Some(500),
        }),
        Request::ThreadGet(ReadRequest {
            id: "m1".into(),
            body_format: BodyFormat::Html,
            quotes: true,
            max_body_chars: Some(500),
        }),
        Request::AttachmentSave(AttachmentSaveRequest {
            id: "m1".into(),
            part: 2,
            out: PathBuf::from("/home/ana/Downloads/invoice.pdf"),
            overwrite: true,
            max_bytes: Some(10_000_000),
        }),
        Request::DigestShow(DigestRequest {
            account: Some("work".into()),
            day: Some("2026-03-15".into()),
            period: Some(crate::manage::summarize::digest::Period::Today),
        }),
        Request::ParcelsList(ExtractsRequest {
            cursor: Some(paging::cursor_at(
                "parcels_list",
                &ExtractsRequest::default().fingerprint("parcels_list"),
                100,
            )),
            offset: None,
            ..ExtractsRequest::default()
        }),
        Request::ParcelsList(ExtractsRequest {
            offset: Some(3),
            limit: 10,
            ..ExtractsRequest::default()
        }),
        Request::ReceiptsList(ExtractsRequest {
            account: Some("work".into()),
            cursor: Some(paging::cursor_at(
                "receipts_list",
                &ExtractsRequest {
                    account: Some("work".into()),
                    ..ExtractsRequest::default()
                }
                .fingerprint("receipts_list"),
                100,
            )),
            ..ExtractsRequest::default()
        }),
        Request::TripsList(TripsRequest {
            account: Some("work".into()),
            cursor: Some(paging::cursor_at(
                "trips_list",
                &TripsRequest {
                    account: Some("work".into()),
                    ..TripsRequest::default()
                }
                .fingerprint(),
                1,
            )),
            ..TripsRequest::default()
        }),
        Request::TripsList(TripsRequest {
            offset: Some(2),
            ..TripsRequest::default()
        }),
        Request::DraftCreate(DraftCreate {
            from: Some("work".into()),
            to: vec!["ana@example.com".into()],
            cc: vec!["bo@example.com".into()],
            bcc: vec!["cy@example.com".into()],
            subject: Some("Notes".into()),
            body: "Hi".into(),
            ..DraftCreate::default()
        }),
        Request::DraftList(DraftListRequest {
            cursor: Some(paging::cursor_at(
                "draft_list",
                &DraftListRequest::default().fingerprint(),
                100,
            )),
            body: true,
            ..DraftListRequest::default()
        }),
        Request::DraftList(DraftListRequest {
            offset: Some(3),
            limit: 10,
            ..DraftListRequest::default()
        }),
        Request::DraftUpdate(DraftUpdate {
            id: "d1".into(),
            to: Some(vec!["ana@example.com".into()]),
            cc: Some(Vec::new()),
            bcc: Some(vec!["cy@example.com".into()]),
            subject: None,
            body: Some("Hi again".into()),
            attachments: Some(Vec::new()),
        }),
        Request::CalendarList(ListRequest {
            limit: 10,
            cursor: Some(paging::cursor_at(
                "calendar_list",
                &paging::fingerprint(&["calendar_list"]),
                10,
            )),
            ..ListRequest::default()
        }),
        Request::CalendarEvents(EventsRequest {
            limit: 5,
            cursor: Some(paging::cursor_at(
                "calendar_events",
                &EventsRequest::default().fingerprint(),
                5,
            )),
            ..EventsRequest::default()
        }),
        Request::CalendarEventCreate(EventCreate {
            title: "Holiday".into(),
            start: "2026-12-24".into(),
            end: Some("2026-12-26".into()),
            busy: Some(false),
            ..EventCreate::default()
        }),
        Request::CalendarEventUpdate(EventUpdate {
            uid: "e1@example.org".into(),
            start: Some("2026-12-24T10:00".into()),
            duration_minutes: Some(30),
            ..EventUpdate::default()
        }),
        Request::ContactsSearch(ContactsSearchRequest {
            limit: 10,
            cursor: Some(paging::cursor_at(
                "contacts_search",
                &ContactsSearchRequest::default().fingerprint(),
                10,
            )),
            ..ContactsSearchRequest::default()
        }),
        Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            add_tasks: true,
            list: Some("Errands".into()),
        }),
        Request::TasksList(TasksListRequest {
            completed: true,
            limit: 10,
            cursor: Some(paging::cursor_at(
                "tasks_list",
                &TasksListRequest {
                    completed: true,
                    ..TasksListRequest::default()
                }
                .fingerprint(),
                10,
            )),
            ..TasksListRequest::default()
        }),
        Request::TasksAdd(TaskAdd {
            title: "Water the plants".into(),
            due: Some("2026-12-24T17:00".into()),
            ..TaskAdd::default()
        }),
    ]
}

#[test]
fn every_request_has_its_operation() {
    let mut commands = HashSet::new();
    for o in OPERATIONS {
        assert!(commands.insert(o.command), "{} once", o.command);
        assert_eq!(operation(o.command).map(|f| f.command), Some(o.command));
        // What the socket answers has a capability and a reply; what the
        // command line does itself has neither.
        match o.transport {
            Transport::Socket => {
                assert_eq!(
                    o.capability,
                    Some(format!("operation.{}", o.command).as_str())
                );
                assert!(o.reply.is_some(), "{}", o.command);
            }
            Transport::Local => {
                assert!(o.capability.is_none() && o.reply.is_none() && o.typed);
            }
        }
        assert!(!o.summary.is_empty() && !o.summary.ends_with('.'));
    }
    assert!(operation("format_disk").is_none());
    for request in sample_requests() {
        let written = serde_json::to_value(&request).unwrap();
        let o = request.operation();
        assert_eq!(written["command"], o.command);
        assert_eq!(o.transport, Transport::Socket);
    }
    // Changes are what an idempotency key keeps from being done twice.
    let changing: Vec<&str> = sample_requests()
        .iter()
        .filter(|r| r.changes_something())
        .map(|r| r.operation().command)
        .collect();
    assert_eq!(
        changing,
        [
            "sync",
            "lock",
            "compose",
            "attachment_save",
            "draft_create",
            "draft_update",
            "draft_delete",
            "open",
            "message_mark",
            "message_move",
            "message_archive",
            "message_trash",
            "message_snooze",
            "message_undo",
            "calendar_event_create",
            "calendar_event_update",
            "tasks_add",
            "tasks_complete"
        ]
    );
    // Tasks are written for the Read, draft and calendars tier, read for
    // Read mail; nothing deletes one. Action items become tasks only when
    // asked, which needs the tier that writes them.
    for o in TASK_WRITE_OPERATIONS {
        assert_eq!((o.tier, o.scope), (Tier::Action, Scope::PimWrite));
        assert!(o.changes_something() && o.asks(), "{}", o.command);
    }
    assert_eq!(
        (TASKS_LIST.tier, TASKS_LIST.scope),
        (Tier::Content, Scope::ReadBody)
    );
    assert!(!TASKS_LIST.changes_something());
    for (verb, command) in [
        ("list", "tasks_list"),
        ("add", "tasks_add"),
        ("complete", "tasks_complete"),
    ] {
        assert_eq!(subcommand("tasks", verb).map(|o| o.command), Some(command));
        assert_eq!(typed_as(command), format!("tasks {verb}"));
    }
    assert!(subcommand("tasks", "delete").is_none() && operation("tasks_delete").is_none());
    let items = TASKS_LIST.items.unwrap();
    for f in items.compact.iter().chain(items.key) {
        assert!(items.fields.contains(f), "{f}");
    }
    let adding = Request::ActionItemsExtract(ActionItemsRequest {
        id: "m1".into(),
        add_tasks: true,
        list: None,
    });
    assert!(adding.changes_something());
    assert_eq!(adding.scope(), Scope::PimWrite);
    for r in sample_requests() {
        assert_eq!(r.scope(), r.operation().scope, "{}", r.operation().command);
    }
    // Events are written for the Read, draft and calendars tier, read
    // for Read mail; calendars listed and free times for Counts and
    // senders. Nothing deletes an event or sends an invitation.
    for o in EVENT_WRITE_OPERATIONS {
        assert_eq!((o.tier, o.scope), (Tier::Action, Scope::PimWrite));
        assert!(o.changes_something() && o.asks(), "{}", o.command);
        assert!(!o.summary.contains("Sends"), "{}", o.command);
    }
    for (o, tier, scope) in [
        (&CALENDAR_LIST, Tier::Metadata, Scope::ReadMetadata),
        (&CALENDAR_EVENTS, Tier::Content, Scope::ReadBody),
        (&CALENDAR_FREEBUSY, Tier::Content, Scope::ReadMetadata),
        (&CONTACTS_SEARCH, Tier::Content, Scope::ReadBody),
        (&CONTACTS_GET, Tier::Content, Scope::ReadBody),
    ] {
        assert_eq!((o.tier, o.scope), (tier, scope), "{}", o.command);
        assert!(!o.changes_something(), "{}", o.command);
    }
    for (noun, verb, command) in [
        ("calendar", "list", "calendar_list"),
        ("calendar", "events", "calendar_events"),
        ("calendar", "freebusy", "calendar_freebusy"),
        ("calendar", "event create", "calendar_event_create"),
        ("calendar", "event update", "calendar_event_update"),
        ("contacts", "search", "contacts_search"),
        ("contacts", "get", "contacts_get"),
    ] {
        assert_eq!(subcommand(noun, verb).map(|o| o.command), Some(command));
        assert_eq!(typed_as(command), format!("{noun} {verb}"));
    }
    assert!(subcommand("calendar", "event delete").is_none());
    assert!(operation("calendar_event_delete").is_none());
    for o in [&CALENDAR_LIST, &CALENDAR_EVENTS, &CONTACTS_SEARCH] {
        let items = o.items.unwrap();
        for f in items.compact.iter().chain(items.key) {
            assert!(items.fields.contains(f), "{}: {f}", o.command);
        }
    }
    // Triage needs the Read and draft tier; nothing deletes for good.
    for o in TRIAGE_OPERATIONS {
        assert_eq!((o.tier, o.scope), (Tier::Action, Scope::TriageAndDrafts));
        assert!(o.changes_something() && o.asks(), "{}", o.command);
        let verb = o.command.strip_prefix("message_").unwrap();
        assert_eq!(
            subcommand("message", verb).map(|c| c.command),
            Some(o.command)
        );
        assert_eq!(typed_as(o.command), format!("message {verb}"));
    }
    assert!(operation("message_delete").is_none());
    // Drafts are written and read for the Read and draft tier; nothing
    // sends them.
    for o in [
        &DRAFT_CREATE,
        &DRAFT_LIST,
        &DRAFT_UPDATE,
        &DRAFT_DELETE,
        &OPEN,
    ] {
        assert_eq!(o.scope, Scope::TriageAndDrafts, "{}", o.command);
        assert!(!o.summary.contains("Sends"), "{}", o.command);
    }
    assert_eq!(DRAFT_LIST.tier, Tier::Content);
    assert_eq!(OPEN.tier, Tier::Interactive);
    for (verb, command) in [
        ("create", "draft_create"),
        ("list", "draft_list"),
        ("update", "draft_update"),
        ("delete", "draft_delete"),
    ] {
        assert_eq!(subcommand("draft", verb).map(|o| o.command), Some(command));
        assert_eq!(typed_as(command), format!("draft {verb}"));
    }
    assert!(subcommand("draft", "send").is_none() && operation("send").is_none());
    assert_eq!(typed_as("open"), "open");
    assert_eq!(SEARCH.tier, Tier::Content);
    assert_eq!(UNREAD.tier, Tier::Metadata);
    assert_eq!(COMPOSE.tier, Tier::Interactive);
    // Reading what mail says needs the read_body tier: what the
    // extractors made of it too, read-only.
    for o in [
        &MESSAGE_GET,
        &THREAD_GET,
        &ATTACHMENT_LIST,
        &SUMMARY_GET,
        &DIGEST_SHOW,
        &ACTION_ITEMS_EXTRACT,
        &PARCELS_LIST,
        &RECEIPTS_LIST,
        &TRIPS_LIST,
    ] {
        assert_eq!((o.tier, o.scope), (Tier::Content, Scope::ReadBody));
        assert!(!o.changes_something(), "{}", o.command);
    }
    for (noun, verb, command) in [
        ("summary", "get", "summary_get"),
        ("digest", "show", "digest_show"),
        ("action-items", "extract", "action_items_extract"),
        ("parcels", "list", "parcels_list"),
        ("receipts", "list", "receipts_list"),
        ("trips", "list", "trips_list"),
    ] {
        assert_eq!(subcommand(noun, verb).map(|o| o.command), Some(command));
        assert_eq!(typed_as(command), format!("{noun} {verb}"));
    }
    // The lists give their items a page at a time.
    for o in [&PARCELS_LIST, &RECEIPTS_LIST, &TRIPS_LIST] {
        let items = o.items.unwrap();
        assert_eq!(items.key, ["key"]);
        for f in items.compact {
            assert!(items.fields.contains(f), "{}: {f}", o.command);
        }
    }
    // Saving one writes a file: done once for an idempotency key.
    assert_eq!(
        (ATTACHMENT_SAVE.tier, ATTACHMENT_SAVE.scope),
        (Tier::Action, Scope::ReadBody)
    );
    assert_eq!(
        subcommand("attachment", "save").map(|o| o.command),
        Some("attachment_save")
    );
    assert_eq!(typed_as("attachment_list"), "attachment list");
    // Typed as two words.
    assert_eq!(
        subcommand("message", "get").map(|o| o.command),
        Some("message_get")
    );
    assert_eq!(
        subcommand("thread", "get").map(|o| o.command),
        Some("thread_get")
    );
    assert!(subcommand("message", "delete").is_none());
    assert_eq!(typed_as("thread_get"), "thread get");
    assert_eq!(typed_as("search"), "search");
    for (noun, _, command) in SUBCOMMANDS {
        assert!(is_noun(noun) && operation(command).is_some_and(|o| o.typed));
        assert!(operation(noun).is_none(), "{noun} is no command of its own");
    }
    // Asked for by `picacho capabilities`, not typed.
    const { assert!(!HELLO.typed) };
}

#[test]
fn capabilities_are_the_operations_and_options() {
    let mut expected: Vec<&str> = OPERATIONS.iter().filter_map(|o| o.capability).collect();
    expected.extend(OPTIONS.iter().map(|o| o.capability));
    expected.extend(FIELD_CAPABILITIES);
    expected.extend([
        "protocol.requires",
        "protocol.scopes",
        "protocol.client",
        "protocol.session",
        "protocol.confirmation",
        "protocol.fingerprint",
        "protocol.cancel",
    ]);
    let mut listed = CAPABILITIES.to_vec();
    expected.sort_unstable();
    listed.sort_unstable();
    assert_eq!(listed, expected);
    for name in CAPABILITIES {
        assert!(capability_name_ok(name), "{name}");
    }
    for name in BASELINE {
        assert!(CAPABILITIES.contains(name), "{name}");
    }
    for option in OPTIONS {
        assert!(option.flag.starts_with("--"));
        assert_eq!(option.flag[2..].replace('-', "_"), option.name);
    }
}

#[test]
fn limits_are_those_the_checks_keep_to() {
    let limit = |o: &Operation, field: &str| {
        o.limits
            .iter()
            .find(|l| l.field == field)
            .copied()
            .unwrap_or_else(|| panic!("{}: {field}", o.command))
    };
    assert_eq!(limit(&SEARCH, "query").max, MAX_QUERY);
    assert_eq!(limit(&SEARCH, "limit").max, MAX_RESULTS);
    assert_eq!(limit(&SEARCH, "limit").over, Over::Clamped);
    assert_eq!(limit(&COMPOSE, "body").max, MAX_BODY);
    assert_eq!(limit(&COMPOSE, "attachments").max, MAX_ATTACHMENTS);
    let search = |query: String| {
        Request::Search(SearchRequest {
            query,
            limit: 1,
            account: None,
            all_folders: false,
            ..Default::default()
        })
        .checked()
    };
    let max = limit(&SEARCH, "query").max;
    assert!(search("q".repeat(max)).is_ok());
    assert!(search("q".repeat(max + 1)).is_err());
    let unread = |account: String| {
        Request::Unread {
            account: Some(account),
        }
        .checked()
    };
    let max = limit(&UNREAD, "account").max;
    assert!(unread("a".repeat(max)).is_ok());
    assert!(unread("a".repeat(max + 1)).is_err());
    let compose = |c: Compose| Request::Compose(c).checked();
    for (field, make) in [
        (
            "subject",
            (|n: usize| Compose {
                subject: "s".repeat(n),
                ..Compose::default()
            }) as fn(usize) -> Compose,
        ),
        ("body", |n| Compose {
            body: "b".repeat(n),
            ..Compose::default()
        }),
        ("from", |n| Compose {
            from: Some("f".repeat(n)),
            ..Compose::default()
        }),
        ("to", |n| Compose {
            to: vec!["a@b".into(); n],
            ..Compose::default()
        }),
        ("to[]", |n| Compose {
            to: vec!["a".repeat(n)],
            ..Compose::default()
        }),
    ] {
        let max = limit(&COMPOSE, field).max;
        assert!(compose(make(max)).is_ok(), "{field}");
        assert!(compose(make(max + 1)).is_err(), "{field}");
    }
    let attachments = |n: usize| Compose {
        attachments: vec![PathBuf::from("/nonexistent"); n],
        ..Compose::default()
    };
    assert!(matches!(
        compose(attachments(MAX_ATTACHMENTS + 1)),
        Err(Reply::Failed {
            error: Failure::BadRequest,
            ..
        })
    ));
    for l in REQUEST_LIMITS {
        assert!(l.max > 0, "{}", l.field);
    }
}

#[test]
fn requests_require_only_what_older_picachos_lack() {
    // Every request an older Picacho takes is written as before.
    for request in sample_requests() {
        let asked = Asked {
            dry_run: true,
            idempotency_key: Some("k".into()),
            non_interactive: true,
            ..Asked::new(request.clone())
        };
        let written: serde_json::Value = serde_json::from_str(&write(&asked)).unwrap();
        let needed = request.operation().capability.unwrap();
        if BASELINE.contains(&needed) {
            assert!(written.get("requires").is_none(), "{written}");
        } else {
            assert_eq!(written["requires"], serde_json::json!([needed]));
        }
        assert_eq!(parse(&write(&asked)).unwrap().request, request);
    }
    // What it lacks is named, before the rest of the request is read: a
    // newer command line's request may hold what this Picacho doesn't know.
    let newer = r#"{"v":1,"request":{"command":"lock"},"teleport":true,"requires":["option.teleport","option.dry_run","operation.beam"]}"#;
    assert_eq!(
        parse(newer),
        Err(Reply::failed(
            Failure::Unsupported,
            "option.teleport operation.beam"
        ))
    );
    // What it has passes; names that can't be capabilities, or too many,
    // aren't a request.
    assert!(
        parse(r#"{"v":1,"request":{"command":"hello"},"requires":["operation.hello"]}"#).is_ok()
    );
    for bad in [
        serde_json::json!(["Operation.Hello"]),
        serde_json::json!([""]),
        serde_json::json!(["x".repeat(MAX_CAPABILITY + 1)]),
        serde_json::json!("operation.hello"),
        serde_json::json!([1]),
        serde_json::json!(vec!["operation.lock"; MAX_REQUIRES + 1]),
    ] {
        let json = serde_json::json!({"v": 1, "request": {"command": "lock"}, "requires": bad});
        assert!(
            matches!(
                parse(&json.to_string()),
                Err(Reply::Failed {
                    error: Failure::BadRequest,
                    ..
                })
            ),
            "{bad}"
        );
    }
    // A request built here is checked the same way.
    let asked = Asked {
        requires: vec!["operation.beam".into()],
        ..Asked::new(Request::Lock {})
    };
    assert_eq!(
        asked.checked(),
        Err(Reply::failed(Failure::Unsupported, "operation.beam"))
    );
}

#[test]
fn answers_say_what_their_picacho_can_do() {
    let answered = Answered::new(Reply::Locked { was_locked: true });
    assert_eq!(answered.capabilities, CAPABILITIES);
    let json = serde_json::to_string(&answered).unwrap();
    let back: Answered = serde_json::from_str(&json).unwrap();
    assert_eq!(back.peer_capabilities(), CAPABILITIES);
    // One from before capabilities: what it had then.
    let old: Answered =
        serde_json::from_str(r#"{"v":1,"reply":{"reply":"locked","was_locked":false}}"#).unwrap();
    assert_eq!(old.peer_capabilities(), BASELINE);
    // Only what can be a capability's name, and not without end.
    let odd = Answered {
        capabilities: (0..MAX_CAPABILITIES + 10)
            .map(|i| format!("operation.x{i}"))
            .chain(["Bad Name\u{1b}".to_owned()])
            .collect(),
        ..answered
    };
    let peer = odd.peer_capabilities();
    assert_eq!(peer.len(), MAX_CAPABILITIES);
    assert!(peer.iter().all(|c| capability_name_ok(c)));
}

#[test]
fn the_running_picacho_is_described_from_its_answer() {
    let hello = Answered::new(Reply::Hello(Hello::here()));
    let instance = Instance::from_answer(&hello);
    assert!(instance.negotiated);
    assert_eq!(instance.status, InstanceStatus::Answered);
    assert_eq!(instance.version.as_deref(), Some(env!("CARGO_PKG_VERSION")));
    assert!(instance.missing.is_empty());
    // One from before capabilities refuses `hello` as a request it can't
    // read: it has the baseline, and lacks the rest.
    let old = Answered {
        v: PROTOCOL,
        reply: Reply::failed(Failure::BadRequest, "unknown variant `hello`"),
        capabilities: Vec::new(),
    };
    let instance = Instance::from_answer(&old);
    assert!(!instance.negotiated);
    assert_eq!(instance.capabilities, BASELINE);
    assert_eq!(
        instance.missing,
        [
            "operation.hello",
            "operation.status",
            "operation.accounts",
            "operation.folders",
            "operation.workspaces",
            "operation.message_get",
            "operation.thread_get",
            "operation.attachment_list",
            "operation.attachment_save",
            "operation.summary_get",
            "operation.digest_show",
            "operation.action_items_extract",
            "operation.parcels_list",
            "operation.receipts_list",
            "operation.trips_list",
            "operation.draft_create",
            "operation.draft_list",
            "operation.draft_update",
            "operation.draft_delete",
            "operation.open",
            "operation.message_mark",
            "operation.message_move",
            "operation.message_archive",
            "operation.message_trash",
            "operation.message_snooze",
            "operation.message_undo",
            "operation.calendar_list",
            "operation.calendar_events",
            "operation.calendar_freebusy",
            "operation.calendar_event_create",
            "operation.calendar_event_update",
            "operation.contacts_search",
            "operation.contacts_get",
            "operation.tasks_list",
            "operation.tasks_add",
            "operation.tasks_complete",
            "operation.ask",
            "operation.find",
            "search.paging",
            "search.body",
            "action_items_extract.add_tasks",
            "protocol.requires",
            "protocol.scopes",
            "protocol.client",
            "protocol.session",
            "protocol.confirmation",
            "protocol.fingerprint",
            "protocol.cancel"
        ]
    );
    let silent = Instance::silent(InstanceStatus::NoAnswer);
    assert_eq!(silent.missing.len(), CAPABILITIES.len());
}

/// A host for what needs none: `hello` asks nothing of it.
struct NoHost(Store);

impl Host for NoHost {
    fn store(&self) -> &Store {
        &self.0
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        unreachable!("hello doesn't lock")
    }
    fn sync(&self, _ids: Option<Vec<String>>) -> Reply {
        unreachable!("hello doesn't check")
    }
    fn open(&self, _request: String) -> bool {
        unreachable!("hello opens nothing")
    }
}

#[test]
fn hello_answers_what_this_picacho_is() {
    let dir = crate::sys::temp_dir().join(format!("picacho-hello-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    let host = NoHost(crate::manage::automation::letting_programs(
        Store::open_with_keys(&dir, keys).unwrap(),
    ));
    let asked = parse(&write(&Asked::new(Request::Hello {}))).unwrap();
    assert_eq!(answer(&host, asked), Reply::Hello(Hello::here()));
    let Reply::Hello(hello) = answer(
        &host,
        Asked {
            idempotency_key: Some("again".into()),
            ..Asked::new(Request::Hello {})
        },
    ) else {
        panic!("hello");
    };
    assert_eq!(hello.protocol, PROTOCOL);
    assert_eq!(hello.capabilities, CAPABILITIES);
    drop(host);
    let _ = crate::sys::fs::remove_dir_all(&dir);
}

#[test]
fn pages_and_texts_are_required_only_when_asked_for() {
    let required = |request: Request| Asked::new(request).requirements();
    // A plain search reaches any Picacho, as before pages.
    assert!(
        required(Request::Search(SearchRequest {
            query: "x".into(),
            ..SearchRequest::default()
        }))
        .is_empty()
    );
    let more = more_requests();
    assert_eq!(required(more[0].clone()), ["search.body", "search.paging"]);
    assert_eq!(required(more[1].clone()), ["search.paging"]);
    assert_eq!(
        required(Request::Search(SearchRequest {
            query: "x".into(),
            max_body_chars: Some(10),
            ..SearchRequest::default()
        })),
        ["search.body"]
    );
    assert_eq!(required(Request::Status {}), ["operation.status"]);
    // Action items added as tasks need a Picacho that adds them.
    let adding = more
        .iter()
        .find(|r| matches!(r, Request::ActionItemsExtract(_)))
        .unwrap();
    assert_eq!(
        required(adding.clone()),
        [
            "action_items_extract.add_tasks",
            "operation.action_items_extract"
        ]
    );
    // This Picacho has them.
    let requiring = Asked {
        requires: FIELD_CAPABILITIES.iter().map(|c| (*c).to_owned()).collect(),
        ..Asked::new(Request::Lock {})
    };
    assert!(requiring.checked().is_ok());
    // Each written as it's read back.
    for request in more {
        assert_eq!(
            parse(&write(&Asked::new(request.clone()))).unwrap().request,
            request
        );
    }
}

#[test]
fn lists_keep_to_their_limits() {
    let limit = |o: &Operation, field: &str| {
        o.limits
            .iter()
            .find(|l| l.field == field)
            .copied()
            .unwrap_or_else(|| panic!("{}: {field}", o.command))
    };
    for o in [&ACCOUNTS, &FOLDERS, &WORKSPACES, &SEARCH] {
        assert!(o.items.is_some(), "{}", o.command);
        assert!(o.info().pages);
        assert_eq!(limit(o, "cursor").max, MAX_CURSOR);
        assert_eq!(limit(o, "offset").max, MAX_OFFSET);
        let items = o.items.unwrap();
        for f in items.key.iter().chain(items.compact).chain(items.extra) {
            assert!(items.fields.contains(f), "{}: {f}", o.command);
        }
        for f in items.key {
            assert!(items.compact.contains(f), "{}: {f}", o.command);
        }
    }
    assert!(!STATUS.info().pages && STATUS.items.is_none());
    assert_eq!(STATUS.scope, Scope::Off);
    assert_eq!(limit(&ACCOUNTS, "limit").max, MAX_LIST);
    assert_eq!(limit(&ACCOUNTS, "limit").over, Over::Clamped);
    assert_eq!(limit(&SEARCH, "max_body_chars").max, MAX_BODY_CHARS);
    assert_eq!(limit(&SEARCH, "messages[].body").over, Over::Cut);
    // Limits are clamped and refused as listed.
    let Ok(Request::Accounts(clamped)) = Request::Accounts(ListRequest {
        limit: MAX_LIST + 5,
        ..ListRequest::default()
    })
    .checked() else {
        panic!("accounts");
    };
    assert_eq!(clamped.limit, MAX_LIST);
    for offset in [MAX_OFFSET, MAX_OFFSET + 1] {
        let checked = Request::Workspaces(ListRequest {
            offset: Some(offset),
            ..ListRequest::default()
        })
        .checked();
        assert_eq!(checked.is_ok(), offset <= MAX_OFFSET);
    }
    let Ok(Request::Search(search)) = Request::Search(SearchRequest {
        query: "x".into(),
        max_body_chars: Some(MAX_BODY_CHARS * 2),
        ..SearchRequest::default()
    })
    .checked() else {
        panic!("search");
    };
    assert_eq!(search.max_body_chars, Some(MAX_BODY_CHARS));
    assert!(
        Request::Folders(FoldersRequest {
            account: Some("a\u{1b}".into()),
            ..FoldersRequest::default()
        })
        .checked()
        .is_err()
    );
}
