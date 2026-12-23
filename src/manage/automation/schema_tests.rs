//! Each schema against what Picacho writes: requests, replies, envelopes
//! and the socket's lines, and what breaks a limit.
use super::*;
use serde_json::json;

/// The sample requests (`operations_tests`), by command: together,
/// every field of each command's request.
fn samples() -> Vec<Request> {
    let mut samples = super::super::operations::tests::sample_requests();
    samples.extend(super::super::operations::tests::more_requests());
    samples
}

/// A reply of each operation the socket answers, by command.
pub(crate) fn sample_reply(command: &str) -> Reply {
    match command {
        "unread" => Reply::Unread(UnreadReport {
            total: 3,
            accounts: vec![AccountUnread {
                id: "a1".into(),
                email: "ana@example.com".into(),
                name: "Work".into(),
                unread: 3,
                shown: true,
            }],
        }),
        "search" => Reply::Found {
            messages: vec![Found {
                id: "m1".into(),
                account: "a1".into(),
                account_email: "ana@example.com".into(),
                mailbox: "inbox".into(),
                date: 1_700_000_000,
                from: "bo@example.org".into(),
                sender: "Bo".into(),
                subject: "Invoice".into(),
                preview: "p".repeat(PREVIEW_CHARS),
                unread: true,
                starred: false,
                link: "picacho://widget/message?account=a1&id=m1".into(),
                body: Some("Hello\n\nThe invoice is attached.".into()),
                body_truncated: true,
            }],
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
            total: Some(42),
        },
        "status" => Reply::Status(StatusReport {
            version: "1.2.3".into(),
            protocol: PROTOCOL,
            schema_version: SCHEMA_VERSION,
            answered_by: Answerer::Background,
            app_lock: true,
            locked: false,
            database_encrypted: true,
            scope: Scope::ReadBody,
            paused: false,
            blocked_by_policy: None,
            accounts: Some(2),
            unread: Some(5),
            workspace: Some("Work".into()),
        }),
        "accounts" => Reply::Accounts {
            accounts: vec![AccountInfo {
                id: "a1".into(),
                email: "ana@example.com".into(),
                name: "Work".into(),
                provider: "imap".into(),
                shown: true,
                unread: None,
                zero_access: false,
            }],
            total: 3,
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
        },
        "folders" => Reply::Folders {
            folders: vec![
                FolderInfo {
                    account: "a1".into(),
                    account_email: "ana@example.com".into(),
                    key: "starred".into(),
                    name: "Starred".into(),
                    kind: "starred".into(),
                    depth: 0,
                    is_virtual: true,
                    unread: None,
                },
                FolderInfo {
                    account: "a1".into(),
                    account_email: "ana@example.com".into(),
                    key: "remote:Projects/2024".into(),
                    name: "2024".into(),
                    kind: "folder".into(),
                    depth: 1,
                    is_virtual: false,
                    unread: Some(4),
                },
            ],
            total: 2,
            next_cursor: None,
            has_more: false,
        },
        "workspaces" => Reply::Workspaces {
            workspaces: vec![WorkspaceInfo {
                id: "ws-1".into(),
                name: "Work".into(),
                current: true,
                all_accounts: false,
                accounts: vec!["a1".into()],
                scheduled: true,
            }],
            total: 1,
            next_cursor: None,
            has_more: false,
        },
        "sync" => Reply::Synced {
            accounts: [
                SyncOutcome::Checked { new: 2 },
                SyncOutcome::Failed {
                    error: "timed out".into(),
                },
                SyncOutcome::Skipped {
                    reason: SkipReason::NeedsAttention,
                },
            ]
            .into_iter()
            .map(|outcome| AccountSync {
                id: "a1".into(),
                email: "ana@example.com".into(),
                name: "Work".into(),
                outcome,
            })
            .collect(),
        },
        "lock" => Reply::Locked { was_locked: false },
        "compose" => Reply::Composing {
            waits_for_unlock: true,
        },
        "hello" => Reply::Hello(Hello::here()),
        "message_get" => Reply::Message {
            message: Box::new(read_message(
                "m1",
                Some("Hello Ana,\n\nThe invoice is attached."),
            )),
        },
        "thread_get" => Reply::Thread {
            thread: ThreadInfo {
                id: "m2".into(),
                subject: "Invoice".into(),
                total: 3,
                left_out: 1,
            },
            messages: vec![read_message("m1", None), read_message("m2", Some(""))],
            untrusted_content: true,
        },
        "attachment_list" => Reply::Attachments {
            id: "m1".into(),
            attachments: vec![
                AttachmentInfo {
                    part: 1,
                    name: "invoice.pdf".into(),
                    file_name: "invoice.pdf".into(),
                    mime: "application/pdf".into(),
                    size: 8,
                    status: AttachmentStatus::Ok,
                },
                AttachmentInfo {
                    part: 2,
                    name: "../../.bashrc".into(),
                    file_name: "bashrc".into(),
                    mime: "text/plain".into(),
                    size: 23,
                    status: AttachmentStatus::NotDownloaded,
                },
            ],
            total: 2,
            untrusted_content: true,
        },
        "attachment_save" => Reply::AttachmentSaved {
            saved: Box::new(SavedAttachment {
                id: "m1".into(),
                part: 1,
                name: "invoice.pdf".into(),
                mime: "application/pdf".into(),
                path: "/home/ana/Downloads/invoice.pdf".into(),
                size: 8,
                sha256: "a".repeat(64),
                replaced: false,
            }),
        },
        "summary_get" => Reply::ThreadSummary {
            summary: Box::new(SummaryInfo {
                id: "m2".into(),
                status: SummaryStatus::Ok,
                kind: Some(SummaryKind::Thread),
                text: Some("- Bo sent the invoice.\n- Ana pays by Friday.".into()),
                service: Some("local".into()),
                messages: 3,
                untrusted_content: true,
            }),
        },
        "find" => Reply::Results {
            query: "car insurance".into(),
            results: vec![
                FoundItem {
                    kind: FoundKind::Message,
                    title: "Your car insurance renewal".into(),
                    detail: "Insurer".into(),
                    snippet: "…your car insurance renews on 1 May…".into(),
                    date: Some(1_700_000_000),
                    all_day: false,
                    id: Some("m2".into()),
                    part: None,
                    uid: None,
                    occurrence: None,
                },
                FoundItem {
                    kind: FoundKind::Event,
                    title: "Car insurance call".into(),
                    detail: "Work".into(),
                    snippet: String::new(),
                    date: Some(1_700_100_000),
                    all_day: false,
                    id: None,
                    part: None,
                    uid: Some("e1@example.org".into()),
                    occurrence: Some(1_700_100_000),
                },
            ],
            counts: FoundCounts {
                messages: 3,
                attachments: 0,
                events: 1,
                tasks: 0,
                contacts: 0,
            },
            untrusted_content: true,
        },
        "ask" => Reply::Answer {
            answer: Box::new(AnswerInfo {
                question: "When does my car insurance renew?".into(),
                status: AnswerStatus::Ok,
                text: Some("It renews on 1 May 2026[1], as the quote says[2].".into()),
                grounded: true,
                sources: vec![
                    AnswerSource {
                        number: 1,
                        kind: AnswerSourceKind::Message,
                        title: "Your car insurance renewal".into(),
                        who: "Insurer".into(),
                        date: 1_700_000_000,
                        id: Some("m2".into()),
                        part: None,
                        page: None,
                        uid: None,
                    },
                    AnswerSource {
                        number: 2,
                        kind: AnswerSourceKind::Attachment,
                        title: "quote.pdf".into(),
                        who: "Insurer".into(),
                        date: 1_700_000_000,
                        id: Some("m2".into()),
                        part: Some(2),
                        page: Some(3),
                        uid: None,
                    },
                ],
                read: 6,
                model: Some("qwen3:32b".into()),
                untrusted_content: true,
            }),
        },
        "digest_show" => Reply::Digest {
            digest: Some(Box::new(sample_digest())),
            kept: vec![DigestRef {
                scope: String::new(),
                account_email: String::new(),
                day: "2026-03-15".into(),
                period: crate::manage::summarize::digest::Period::Yesterday,
                built: 1_700_000_000,
                available: true,
            }],
            untrusted_content: true,
        },
        "action_items_extract" => Reply::ActionItems {
            thread: ActionThread {
                id: "m2".into(),
                subject: "Launch".into(),
                total: 3,
                read: 3,
                not_downloaded: 1,
                kept_in_memory: 0,
            },
            items: vec![
                ActionItemInfo {
                    summary: "Send the slides".into(),
                    sentence: "Please send the slides by Friday.".into(),
                    due: Some(DueInfo {
                        at: 1_700_000_000,
                        all_day: true,
                        local: "2023-11-14".into(),
                    }),
                    urgent: false,
                    id: "m1".into(),
                    message_id: "<m1@example.org>".into(),
                    from: "Bo <bo@example.org>".into(),
                    date: 1_699_000_000,
                },
                ActionItemInfo {
                    summary: "Book the room".into(),
                    sentence: "[ ] book the room".into(),
                    due: None,
                    urgent: true,
                    ..ActionItemInfo::default()
                },
            ],
            tasks: Some(Box::new(sample_action_tasks("t1@example.org"))),
            untrusted_content: true,
        },
        "parcels_list" => Reply::Parcels {
            parcels: vec![sample_parcel()],
            total: 4,
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
            untrusted_content: true,
        },
        "receipts_list" => Reply::Receipts {
            receipts: vec![sample_receipt()],
            spent: vec![sample_amount()],
            total: 1,
            next_cursor: None,
            has_more: false,
            untrusted_content: true,
        },
        "trips_list" => Reply::Trips {
            trips: vec![sample_trip()],
            total: 1,
            next_cursor: None,
            has_more: false,
            untrusted_content: true,
        },
        "draft_create" => Reply::DraftCreated {
            draft: Box::new(sample_draft(true)),
        },
        "draft_update" => Reply::DraftUpdated {
            draft: Box::new(sample_draft(true)),
        },
        "draft_list" => Reply::Drafts {
            drafts: vec![sample_draft(false)],
            total: 3,
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
        },
        "draft_delete" => Reply::DraftDeleted {
            id: "d1".into(),
            account: "a1".into(),
        },
        "open" => Reply::Opened {
            waits_for_unlock: false,
        },
        "message_mark" => Reply::Marked(Box::new(sample_triaged(true))),
        "message_move" => Reply::Moved(Box::new(sample_triaged(true))),
        "message_archive" => Reply::Archived(Box::new(sample_triaged(true))),
        "message_trash" => Reply::Trashed(Box::new(sample_triaged(true))),
        "message_snooze" => Reply::Snoozed(Box::new(sample_triaged(true))),
        "message_undo" => Reply::Undone(Box::new(sample_triaged(true))),
        "calendar_list" => Reply::Calendars {
            calendars: vec![CalendarInfo {
                id: "https://dav.example.org/cal/home/".into(),
                name: "Home".into(),
                color: "#3366ff".into(),
                account: "ana@example.com".into(),
                writable: true,
                events: true,
                tasks: false,
                default: true,
                subscribed: false,
                zero_access: false,
            }],
            total: 2,
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
        },
        "calendar_events" => Reply::Events {
            events: vec![sample_event()],
            from: 1_700_000_000,
            to: 1_700_604_800,
            total: 1,
            next_cursor: None,
            has_more: false,
            untrusted_content: true,
        },
        "calendar_freebusy" => Reply::FreeBusy(Box::new(FreeBusyInfo {
            from: 1_700_000_000,
            to: 1_700_604_800,
            length_minutes: 30,
            busy: vec![PeriodInfo {
                start: 1_700_010_000,
                end: 1_700_013_600,
            }],
            free: vec![PeriodInfo {
                start: 1_700_013_600,
                end: 1_700_020_800,
            }],
            working_hours: WorkingHoursInfo {
                days: vec!["MO".into(), "TU".into()],
                from: "09:00".into(),
                until: "17:00".into(),
                time_zone: "Europe/Berlin".into(),
            },
            attendees: vec![AttendeeBusy {
                attendee: "bo@example.org".into(),
                busy: vec![PeriodInfo {
                    start: 1_700_010_000,
                    end: 1_700_011_800,
                }],
                away: Vec::new(),
            }],
            attendees_error: Some("The server didn't answer.".into()),
        })),
        "calendar_event_create" => Reply::CalendarEventCreated {
            event: Box::new(sample_event()),
        },
        "calendar_event_update" => Reply::CalendarEventUpdated {
            event: Box::new(sample_event()),
        },
        "contacts_search" => Reply::Contacts {
            contacts: vec![ContactInfo {
                id: "c1".into(),
                name: "Bo Lee".into(),
                emails: vec!["bo@example.org".into()],
                phones: vec!["+1 555 0100".into()],
                org: "Example".into(),
                title: "Engineer".into(),
                nicknames: vec!["Bobo".into()],
                group: false,
                address_book: "Contacts".into(),
                account: "ana@example.com".into(),
            }],
            total: 1,
            next_cursor: None,
            has_more: false,
        },
        "contacts_get" => Reply::Contact {
            contact: Box::new(ContactCard {
                id: "c1".into(),
                name: "Bo Lee".into(),
                emails: vec!["bo@example.org".into()],
                related: vec![RelatedInfo {
                    kind: "spouse".into(),
                    value: "Cy".into(),
                }],
                note: "Met at the conference.".into(),
                has_photo: true,
                ..ContactCard::default()
            }),
        },
        "tasks_list" => Reply::Tasks {
            tasks: vec![sample_task("t1@example.org")],
            total: 3,
            next_cursor: Some("eyJ2IjoxfQ".into()),
            has_more: true,
            untrusted_content: true,
        },
        "tasks_add" => Reply::TaskAdded {
            task: Box::new(sample_task("t1@example.org")),
        },
        "tasks_complete" => Reply::TaskCompleted {
            task: Box::new(TaskInfo {
                status: "completed".into(),
                completed_at: Some(1_700_100_000),
                ..sample_task("t1@example.org")
            }),
            already: false,
        },
        other => panic!("no reply for {other}"),
    }
}

/// A dry run's answer to `request`: a triage command's with its plan, an
/// event written's with the event as it would be saved, a task written's
/// with the task, and action items added as tasks with those that would
/// be.
pub(crate) fn sample_dry_run(request: Request) -> Reply {
    let o = request.operation();
    let triage = TRIAGE_OPERATIONS.iter().any(|t| t.command == o.command);
    let writes = EVENT_WRITE_OPERATIONS
        .iter()
        .any(|t| t.command == o.command);
    let task = TASK_WRITE_OPERATIONS.iter().any(|t| t.command == o.command);
    let adds = matches!(&request, Request::ActionItemsExtract(r) if r.add_tasks);
    Reply::DryRun {
        request: Box::new(request),
        plan: triage.then(|| Box::new(sample_triaged(false))),
        event: writes.then(|| Box::new(sample_event())),
        task: task.then(|| Box::new(sample_task(""))),
        tasks: adds.then(|| Box::new(sample_action_tasks(""))),
    }
}

/// A task with every field (`uid`: empty for one not saved yet).
fn sample_task(uid: &str) -> TaskInfo {
    TaskInfo {
        uid: uid.into(),
        list: "https://dav.example.org/cal/errands/".into(),
        list_name: "Errands".into(),
        account: "ana@example.com".into(),
        title: "Send the signed contract".into(),
        notes: "Could you send it?\n\nFrom Bo".into(),
        due: Some(1_700_006_400),
        due_local: "2023-11-15".into(),
        all_day: true,
        priority: 1,
        tags: vec!["legal".into()],
        parent: "p1@example.org".into(),
        url: "mid:m1@example.org".into(),
        status: "not_started".into(),
        completed_at: None,
        repeats: false,
        writable: true,
        content_status: BodyStatus::Ok,
    }
}

/// Action items added as tasks (`uid`: empty for a dry run's).
fn sample_action_tasks(uid: &str) -> ActionTasks {
    ActionTasks {
        list: "https://dav.example.org/cal/errands/".into(),
        list_name: "Errands".into(),
        added: vec![sample_task(uid)],
        already: 1,
        not_added: 0,
        failed: Some("The server didn't answer.".into()),
    }
}

/// An event with every field.
fn sample_event() -> EventInfo {
    EventInfo {
        uid: "e1@example.org".into(),
        calendar: "https://dav.example.org/cal/home/".into(),
        calendar_name: "Home".into(),
        account: "ana@example.com".into(),
        title: "Standup".into(),
        location: "Room 1".into(),
        description: "Daily.\nBring notes.".into(),
        start: 1_700_010_000,
        end: 1_700_011_800,
        all_day: false,
        start_local: "2023-11-15T02:00".into(),
        end_local: "2023-11-15T02:30".into(),
        time_zone: "Europe/Berlin".into(),
        status: "confirmed".into(),
        busy: true,
        recurring: true,
        occurrence: Some(1_700_010_000),
        organizer: Some("bo@example.org".into()),
        attendees: vec![AttendeeInfo {
            email: "ana@example.com".into(),
            name: "Ana".into(),
            status: "accepted".into(),
        }],
        url: "https://example.org/standup".into(),
        meeting: Some("https://meet.example.org/abc".into()),
        categories: vec!["Work".into()],
        writable: false,
        content_status: BodyStatus::Ok,
    }
}

/// What a triage command came to: every field, an undo token when `done`.
fn sample_triaged(done: bool) -> Triaged {
    Triaged {
        affected: vec![TriagedMessage {
            id: "m1".into(),
            new_id: Some("m1-moved".into()),
            account: "a1".into(),
            mailbox: "inbox".into(),
            unread: true,
            starred: false,
        }],
        unchanged: vec!["m2".into()],
        failed: vec![TriageFailure {
            account: "a2".into(),
            ids: vec!["m3".into()],
            error: "The server didn't answer.".into(),
        }],
        to: Some("archive".into()),
        until: Some(1_800_000_000),
        undo: done.then(|| UndoInfo {
            token: "0123456789abcdef0123456789abcdef".into(),
            expires_at: 1_700_086_400,
            command: "message_undo".into(),
        }),
    }
}

/// A draft replying to a message, with its text when `body`.
fn sample_draft(body: bool) -> DraftInfo {
    DraftInfo {
        id: "d1".into(),
        account: "a1".into(),
        account_email: "ana@example.com".into(),
        from: "ana@example.com".into(),
        to: "Bo <bo@example.org>".into(),
        cc: String::new(),
        bcc: String::new(),
        subject: "Re: Invoice".into(),
        preview: "Thanks, paid.".into(),
        body: body.then(|| "Thanks, paid.\n\nOn Monday, Bo wrote:\n> Invoice".into()),
        body_truncated: body,
        body_status: BodyStatus::Ok,
        attachments: vec!["receipt.pdf".into()],
        replying_to: Some("m1".into()),
        forwarding: false,
        encrypt: false,
        send_at: None,
        state: DraftState::Editable,
        untrusted_content: true,
        link: draft_link("a1", "d1"),
    }
}

/// A digest with a line of each kind.
fn sample_digest() -> DigestInfo {
    let line = |text: &str| DigestLine {
        text: text.into(),
        id: "m1".into(),
        account: "a1".into(),
        vip: false,
        written: true,
        link: "picacho://message/a1/m1".into(),
    };
    DigestInfo {
        scope: "a1".into(),
        account_email: "ana@example.com".into(),
        day: "2026-03-15".into(),
        period: crate::manage::summarize::digest::Period::Yesterday,
        built: 1_700_000_000,
        until: 1_699_990_000,
        overview: Some("A quiet day.".into()),
        needs_you: vec![line("Bo asks: can you sign the contract?")],
        primary: vec![line("Bo sent the contract.")],
        more_primary: 2,
        transactions: vec![line("Shop: shipped")],
        finance: Vec::new(),
        travel: Vec::new(),
        counts: vec![CategoryCount {
            category: "newsletters".into(),
            count: 4,
        }],
        written_by: Some("local".into()),
        complete: true,
        left_out: 0,
    }
}

fn sample_amount() -> AmountInfo {
    AmountInfo {
        cents: 5420,
        currency: "USD".into(),
        display: "$54.20".into(),
    }
}

fn sample_parcel() -> ParcelInfo {
    ParcelInfo {
        key: "1Z999AA10123456784".into(),
        title: "1Z999AA10123456784".into(),
        tracking_number: Some("1Z999AA10123456784".into()),
        order: Some("ORD-1".into()),
        orders: vec!["ORD-1".into()],
        carrier: Some("UPS".into()),
        service: None,
        from: "Shop".into(),
        status: "in_transit".into(),
        delivered: false,
        assumed_delivered: false,
        manual: false,
        expected_arrival: Some("2026-03-16".into()),
        tracking_url: Some("https://www.ups.com/track?tracknum=1Z999AA10123456784".into()),
        contents: None,
        products: vec!["Travel case".into()],
        updated: 1_700_000_000,
        source: "markup".into(),
        account: "a1".into(),
        account_email: "ana@example.com".into(),
        messages: vec!["m1".into(), "m2".into()],
        link: "picacho://message/a1/m2".into(),
    }
}

fn sample_receipt() -> ReceiptInfo {
    ReceiptInfo {
        key: "order:shop:ord-1".into(),
        merchant: "Shop".into(),
        date: 1_700_000_000,
        kind: "purchase".into(),
        total: Some(sample_amount()),
        order: Some("ORD-1".into()),
        source: "text".into(),
        lines: vec![ReceiptLine {
            label: "Travel case".into(),
            kind: "item".into(),
            amount: sample_amount(),
        }],
        account: "a1".into(),
        account_email: "ana@example.com".into(),
        messages: vec!["m3".into()],
        link: "picacho://message/a1/m3".into(),
    }
}

fn sample_trip() -> TripInfo {
    let when = |local: &str, date_only: bool| WhenInfo {
        local: local.into(),
        date_only,
        offset: (!date_only).then_some(-28_800),
        at: 1_700_000_000,
    };
    TripInfo {
        key: "flight:ua123:2026-03-15".into(),
        title: "Trip to New York".into(),
        destination: Some("New York".into()),
        start: Some(1_700_000_000),
        end: None,
        first_day: Some("2026-03-15".into()),
        last_day: Some("2026-03-15".into()),
        upcoming: true,
        cancelled: false,
        confirmations: vec!["K7XQ2M".into()],
        segments: vec![SegmentInfo {
            key: "flight:ua123:2026-03-15".into(),
            kind: "flight".into(),
            status: "confirmed".into(),
            title: "UA 123 · SFO → JFK".into(),
            confirmation: Some("K7XQ2M".into()),
            provider: Some("United".into()),
            number: Some("UA 123".into()),
            from: Some(PlaceInfo {
                code: Some("SFO".into()),
                name: None,
                display: "San Francisco (SFO)".into(),
            }),
            to: None,
            start: Some(when("2026-03-15T08:30", false)),
            end: Some(when("2026-03-15", true)),
            gate: Some("F12".into()),
            check_in_url: Some("https://united.com/checkin".into()),
            source: "text".into(),
            messages: vec!["m4".into()],
            ..SegmentInfo::default()
        }],
        account: "a1".into(),
        account_email: "ana@example.com".into(),
        link: "picacho://message/a1/m4".into(),
    }
}

/// A message read, with `body`.
fn read_message(id: &str, body: Option<&str>) -> ReadMessage {
    ReadMessage {
        id: id.into(),
        account: "a1".into(),
        account_email: "ana@example.com".into(),
        mailbox: "inbox".into(),
        date: 1_700_000_000,
        from: "Bo <bo@example.org>".into(),
        sender: "Bo".into(),
        to: "ana@example.com".into(),
        cc: String::new(),
        reply_to: String::new(),
        subject: "Invoice".into(),
        message_id: "<m1@example.org>".into(),
        unread: true,
        starred: false,
        attachments: vec!["invoice.pdf".into()],
        link: "picacho://message/a1/m1".into(),
        body_format: BodyFormat::Text,
        body: body.map(str::to_owned),
        body_truncated: false,
        body_status: if body.is_some() {
            BodyStatus::Ok
        } else {
            BodyStatus::KeptInMemory
        },
        untrusted_content: true,
        provenance: Provenance {
            origin: "email".into(),
            untrusted_fields: UNTRUSTED_FIELDS.iter().map(|f| (*f).to_owned()).collect(),
            sanitized: true,
            quotes_removed: true,
            hidden_elements_removed: 2,
            invisible_characters_removed: 1,
            remote_styles_not_loaded: 0,
            remote_resources_fetched: false,
        },
    }
}

std::thread_local! {
    /// Every schema checked and what it was checked against, with the
    /// verdict, while `schemas_agree_with_another_validator` collects them.
    static CHECKED: std::cell::RefCell<Option<Vec<Value>>> =
        const { std::cell::RefCell::new(None) };
}

/// Keeps `schema`, `value` and whether it should pass, when collecting.
fn record(schema: &Value, value: &Value, passes: bool) {
    CHECKED.with(|checked| {
        if let Some(checked) = checked.borrow_mut().as_mut() {
            checked.push(json!({"schema": schema, "value": value, "valid": passes}));
        }
    });
}

fn valid(schema: &Value, value: &Value) {
    record(schema, value, true);
    if let Err(why) = validate(schema, value) {
        panic!("{why}\nschema: {schema}");
    }
}

fn invalid(schema: &Value, value: &Value) {
    record(schema, value, false);
    assert!(validate(schema, value).is_err(), "{value} passed");
}

/// The names of an object schema's properties, sorted.
fn property_names(schema: &Value) -> Vec<String> {
    let mut names: Vec<String> = schema["properties"]
        .as_object()
        .map(|p| p.keys().cloned().collect())
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn every_schema_is_a_closed_object() {
    for o in OPERATIONS {
        for schema in [o.input_schema(), o.output_schema()] {
            assert_eq!(schema["type"], "object", "{}", o.command);
        }
        assert_eq!(o.input_schema()["additionalProperties"], false);
        for (record, schema) in (o.records)() {
            assert_eq!(schema["type"], "object", "{}: {record}", o.command);
        }
    }
    // The command line's documents carry their dialect.
    for o in OPERATIONS.iter().filter(|o| o.typed) {
        let document = command_document(o);
        assert_eq!(document["input"]["$schema"], DIALECT);
        assert_eq!(document["output"]["$schema"], DIALECT);
        assert_eq!(document["envelope"]["$schema"], DIALECT);
        assert_eq!(document.get("dry_run").is_some(), o.asks());
    }
    let whole = document();
    let commands = whole["commands"].as_object().unwrap();
    assert_eq!(
        commands.len(),
        OPERATIONS.iter().filter(|o| o.typed).count()
    );
    assert!(commands.contains_key("search") && !commands.contains_key("hello"));
    assert_eq!(whole["socket"]["asked"]["$schema"], DIALECT);
}

#[test]
fn requests_are_what_their_input_schema_says() {
    // The fields the samples of each command have.
    let mut written_fields: std::collections::HashMap<&str, std::collections::BTreeSet<String>> =
        Default::default();
    for request in samples() {
        let o = request.operation();
        let written = serde_json::to_value(&request).unwrap();
        valid(&o.input_schema(), &written);
        valid(&schema::request(o), &written);
        written_fields
            .entry(o.command)
            .or_default()
            .extend(written.as_object().unwrap().keys().cloned());
        // The socket's line, as written.
        let line: Value = serde_json::from_str(&write(&Asked {
            dry_run: true,
            idempotency_key: Some("job-1".into()),
            ..Asked::new(request.clone())
        }))
        .unwrap();
        valid(&asked(), &line);
        let planned = sample_dry_run(request);
        valid(&dry_run_output(o), &planned.data().unwrap());
        valid(
            &answered(),
            &serde_json::to_value(Answered::new(planned)).unwrap(),
        );
    }
    // Every field the requests have is in their schema, and no more.
    for o in OPERATIONS.iter().filter(|o| o.asks()) {
        let fields: Vec<String> = written_fields
            .remove(o.command)
            .unwrap_or_else(|| panic!("no sample of {}", o.command))
            .into_iter()
            .collect();
        assert_eq!(fields, property_names(&o.input_schema()), "{}", o.command);
    }
    // `--input-json` may leave out `command` and what has a default.
    valid(&SEARCH.input_schema(), &json!({"query": "invoice"}));
    valid(&ACCOUNTS.input_schema(), &json!({}));
    valid(
        &FOLDERS.input_schema(),
        &json!({"account": "work", "offset": 3}),
    );
    valid(&COMPOSE.input_schema(), &json!({}));
    invalid(&schema::request(&SEARCH), &json!({"query": "invoice"}));
}

#[test]
fn what_breaks_a_limit_breaks_the_schema() {
    let search = SEARCH.input_schema();
    invalid(&search, &json!({"query": ""}));
    invalid(&search, &json!({"query": "a".repeat(MAX_QUERY + 1)}));
    // Bytes, not characters: a 3-byte character counts 3.
    invalid(&search, &json!({"query": "€".repeat(MAX_QUERY / 3 + 1)}));
    valid(&search, &json!({"query": "€".repeat(MAX_QUERY / 3)}));
    invalid(&search, &json!({"query": "a\u{1b}[2Jb"}));
    invalid(&search, &json!({"query": "x", "limit": 0}));
    invalid(&search, &json!({"query": "x", "limit": MAX_RESULTS + 1}));
    invalid(&search, &json!({"query": "x", "format_disk": true}));
    invalid(&search, &json!({"query": "x", "command": "lock"}));
    valid(&search, &json!({"query": "tab\there", "command": "search"}));
    let compose = COMPOSE.input_schema();
    invalid(&compose, &json!({"subject": "Hi\r\nBcc: eve@example.com"}));
    invalid(&compose, &json!({"body": "a\u{0}b"}));
    valid(&compose, &json!({"body": "a\nb\tc"}));
    invalid(&compose, &json!({"to": vec!["a@b"; MAX_ADDRESSES + 1]}));
    invalid(
        &compose,
        &json!({"attachments": vec!["/a"; MAX_ATTACHMENTS + 1]}),
    );
    invalid(&compose, &json!({"from": "a".repeat(MAX_ACCOUNT + 1)}));
    valid(&compose, &json!({"from": null}));
    invalid(&LOCK.input_schema(), &json!({"account": "a"}));
    // Pages.
    invalid(&search, &json!({"query": "x", "offset": MAX_OFFSET + 1}));
    invalid(&search, &json!({"query": "x", "cursor": "not a cursor"}));
    invalid(&search, &json!({"query": "x", "max_body_chars": 0}));
    invalid(
        &search,
        &json!({"query": "x", "max_body_chars": MAX_BODY_CHARS + 1}),
    );
    valid(
        &search,
        &json!({"query": "x", "body": true, "max_body_chars": 10}),
    );
    let accounts = ACCOUNTS.input_schema();
    invalid(&accounts, &json!({"limit": MAX_LIST + 1}));
    invalid(&accounts, &json!({"cursor": "a".repeat(MAX_CURSOR + 1)}));
    invalid(&accounts, &json!({"account": "work"}));
    invalid(&STATUS.input_schema(), &json!({"limit": 1}));
    // The socket's options.
    let line = |extra: Value| {
        let mut asked = json!({"v": PROTOCOL, "request": {"command": "lock"}});
        asked
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        asked
    };
    valid(&asked(), &line(json!({"requires": ["operation.hello"]})));
    invalid(&asked(), &line(json!({"requires": ["Operation"]})));
    invalid(&asked(), &line(json!({"idempotency_key": "has space"})));
    invalid(&asked(), &line(json!({"v": 2})));
    invalid(&asked(), &line(json!({"force": true})));
}

#[test]
fn replies_are_what_their_output_schema_says() {
    for o in OPERATIONS.iter().filter(|o| o.asks()) {
        let reply = sample_reply(o.command);
        let data = reply.data().unwrap();
        let output = o.output_schema();
        valid(&output, &data);
        let mut fields: Vec<String> = data.as_object().unwrap().keys().cloned().collect();
        fields.sort();
        assert_eq!(fields, property_names(&output), "{}", o.command);
        // As the socket writes it, tagged.
        let written = serde_json::to_value(&reply).unwrap();
        assert_eq!(written["reply"], o.reply.unwrap());
        valid(
            &answered(),
            &serde_json::to_value(Answered::new(reply.clone())).unwrap(),
        );
        // And as the command line prints it.
        let envelope = Envelope {
            schema_version: SCHEMA_VERSION,
            ok: true,
            command: o.command.into(),
            dry_run: false,
            record: None,
            data: Some(data),
            error: None,
        };
        valid(
            &schema::envelope(output),
            &serde_json::to_value(&envelope).unwrap(),
        );
    }
    let failed = Answered::new(Reply::failed(Failure::KeyReused, ""));
    valid(&answered(), &serde_json::to_value(&failed).unwrap());
    let planned = Answered::new(Reply::dry_run(Request::Lock {}));
    valid(&answered(), &serde_json::to_value(&planned).unwrap());
    // A reply of another shape isn't one.
    invalid(
        &answered(),
        &json!({"v": 1, "reply": {"reply": "locked", "was_locked": "yes"}}),
    );
    // Items may leave out what --fields doesn't ask for, never their key.
    valid(
        &SEARCH.output_schema(),
        &json!({"messages": [{"id": "m1"}], "next_cursor": null, "has_more": false, "total": null}),
    );
    invalid(
        &SEARCH.output_schema(),
        &json!({"messages": [{"subject": "Hi"}], "next_cursor": null, "has_more": false, "total": 3}),
    );
    invalid(
        &SEARCH.output_schema(),
        &json!({"messages": [{"id": "m1"}]}),
    );
    invalid(
        &FOLDERS.output_schema(),
        &json!({"folders": [{"key": "inbox"}], "total": 1, "next_cursor": null, "has_more": false}),
    );
}

#[test]
fn errors_are_what_the_envelope_schema_says() {
    let schema = schema::envelope(json!({"type": "object"}));
    let failed = Envelope {
        schema_version: SCHEMA_VERSION,
        ok: false,
        command: "search".into(),
        dry_run: true,
        record: Some("summary".into()),
        data: None,
        error: Some(EnvelopeError {
            code: Failure::NoSuchAccount.code(),
            message: "There is no account “bo”.".into(),
            detail: "bo".into(),
            exit_status: 2,
        }),
    };
    valid(&schema, &serde_json::to_value(&failed).unwrap());
    invalid(
        &schema,
        &json!({"schema_version": SCHEMA_VERSION + 1, "ok": true, "command": "x"}),
    );
    invalid(&schema, &json!({"ok": true, "command": "x"}));
}

#[test]
fn capabilities_are_what_their_schema_says() {
    const EXITS: &[ExitStatus] = &[ExitStatus {
        name: "ok",
        status: 0,
        summary: "Done",
    }];
    let schema = CAPABILITIES_COMMAND.output_schema();
    for instance in [
        None,
        Some(Instance::from_answer(&Answered::new(Reply::Hello(
            Hello::here(),
        )))),
        Some(Instance::silent(InstanceStatus::Unanswered)),
    ] {
        let capabilities = Capabilities::here(&["plain", "json"], EXITS, instance);
        let value = serde_json::to_value(&capabilities).unwrap();
        valid(&schema, &value);
    }
    valid(
        &VERSION.output_schema(),
        &json!({"version": env!("CARGO_PKG_VERSION")}),
    );
    valid(&SCHEMA.output_schema(), &document());
    valid(&SCHEMA.input_schema(), &json!({"command": "search"}));
    invalid(&SCHEMA.input_schema(), &json!({"command": "hello"}));
}

#[test]
fn attachments_listed_and_saved_are_what_their_schemas_say() {
    let list = ATTACHMENT_LIST.output_schema();
    let sample = || sample_reply("attachment_list").data().unwrap();
    valid(&list, &sample());
    for (field, value) in [
        ("status", json!("fetched")),
        ("name", json!("a\nb")),
        ("part", json!(MAX_PART + 1)),
    ] {
        let mut data = sample();
        data["attachments"][0][field] = value;
        invalid(&list, &data);
    }
    let mut data = sample();
    data["untrusted_content"] = json!(false);
    invalid(&list, &data);
    let records: std::collections::HashMap<&str, Value> =
        (ATTACHMENT_LIST.records)().into_iter().collect();
    valid(&records["attachment"], &sample()["attachments"][0]);
    valid(
        &records["summary"],
        &json!({"id": "m1", "count": 2, "total": 2, "untrusted_content": true}),
    );
    let input = ATTACHMENT_LIST.input_schema();
    valid(&input, &json!({"id": "m1"}));
    invalid(&input, &json!({}));
    invalid(&input, &json!({"id": "m1", "part": 1}));
    let save = ATTACHMENT_SAVE.input_schema();
    valid(&save, &json!({"id": "m1", "part": 0, "out": "/tmp/a.pdf"}));
    valid(
        &save,
        &json!({"id": "m1", "part": 2, "out": "/tmp", "overwrite": true, "max_bytes": 5}),
    );
    for missing in ["id", "part", "out"] {
        let mut asked = json!({"id": "m1", "part": 0, "out": "/tmp/a.pdf"});
        asked.as_object_mut().unwrap().remove(missing);
        invalid(&save, &asked);
    }
    invalid(&save, &json!({"id": "m1", "part": -1, "out": "/tmp/a.pdf"}));
    invalid(
        &save,
        &json!({"id": "m1", "part": MAX_PART + 1, "out": "/a"}),
    );
    invalid(&save, &json!({"id": "m1", "part": 0, "out": "/tmp/a\nb"}));
    invalid(&save, &json!({"id": "m1", "part": 0, "out": ""}));
    invalid(
        &save,
        &json!({"id": "m1", "part": 0, "out": "/a", "max_bytes": 0}),
    );
    invalid(
        &save,
        &json!({"id": "m1", "part": 0, "out": "/a", "max_bytes": MAX_SAVE_BYTES + 1}),
    );
    let saved = ATTACHMENT_SAVE.output_schema();
    let mut data = sample_reply("attachment_save").data().unwrap();
    valid(&saved, &data);
    data["saved"]["sha256"] = json!("not hex");
    invalid(&saved, &data);
}

#[test]
fn the_schemas_tiers_for_programs_are_every_scope() {
    let named: Vec<&str> = crate::manage::automation::Scope::ALL
        .iter()
        .map(|s| s.name())
        .collect();
    assert_eq!(SCOPES, named.as_slice());
}

#[test]
fn messages_read_are_marked_untrusted_in_their_schema() {
    let output = MESSAGE_GET.output_schema();
    let sample = || sample_reply("message_get").data().unwrap();
    valid(&output, &sample());
    for (path, value) in [
        ("untrusted_content", json!(false)),
        ("subject", json!("a\nb")),
        ("body_status", json!("fetched")),
        ("body_format", json!("pdf")),
    ] {
        let mut data = sample();
        data["message"][path] = value;
        invalid(&output, &data);
    }
    let mut data = sample();
    data["message"]["provenance"]["remote_resources_fetched"] = json!(true);
    invalid(&output, &data);
    let mut data = sample();
    data["message"]["provenance"]
        .as_object_mut()
        .unwrap()
        .remove("sanitized");
    invalid(&output, &data);
    for input in [MESSAGE_GET.input_schema(), THREAD_GET.input_schema()] {
        valid(&input, &json!({"id": "m1"}));
        valid(
            &input,
            &json!({"id": "m1", "body_format": "raw", "quotes": true}),
        );
        invalid(&input, &json!({}));
        invalid(&input, &json!({"id": ""}));
        invalid(&input, &json!({"id": "a\nb"}));
        invalid(&input, &json!({"id": "a".repeat(MAX_MESSAGE_ID + 1)}));
        invalid(&input, &json!({"id": "m1", "body_format": "pdf"}));
        invalid(&input, &json!({"id": "m1", "max_body_chars": 0}));
        invalid(
            &input,
            &json!({"id": "m1", "max_body_chars": MAX_READ_CHARS + 1}),
        );
        invalid(&input, &json!({"id": "m1", "fetch": true}));
    }
    // A conversation's JSON lines: a message each, then the summary.
    let records: std::collections::HashMap<&str, Value> =
        (THREAD_GET.records)().into_iter().collect();
    let Reply::Thread {
        thread, messages, ..
    } = sample_reply("thread_get")
    else {
        panic!("a thread");
    };
    for m in &messages {
        valid(&records["message"], &serde_json::to_value(m).unwrap());
    }
    valid(
        &records["summary"],
        &json!({"thread": thread, "count": messages.len(), "untrusted_content": true}),
    );
}

#[test]
fn what_the_extractors_made_is_what_its_schemas_say() {
    for (o, name) in [
        (&PARCELS_LIST, "parcel"),
        (&RECEIPTS_LIST, "receipt"),
        (&TRIPS_LIST, "trip"),
    ] {
        let data = sample_reply(o.command).data().unwrap();
        let output = o.output_schema();
        valid(&output, &data);
        let records: std::collections::HashMap<&str, Value> = (o.records)().into_iter().collect();
        valid(&records[name], &data[o.items.unwrap().list][0]);
        // An item may leave out what --fields doesn't ask for, never its key.
        let mut projected = data.clone();
        projected[o.items.unwrap().list] = json!([{"key": "k"}]);
        valid(&output, &projected);
        projected[o.items.unwrap().list] = json!([{"title": "t"}]);
        invalid(&output, &projected);
        let mut marked = data.clone();
        marked["untrusted_content"] = json!(false);
        invalid(&output, &marked);
        let input = o.input_schema();
        valid(&input, &json!({"account": "work", "limit": 5}));
        invalid(&input, &json!({"limit": MAX_LIST + 1}));
        invalid(&input, &json!({"query": "x"}));
    }
    // A link never names a page that isn't the web.
    let mut data = sample_reply("parcels_list").data().unwrap();
    data["parcels"][0]["tracking_url"] = json!("javascript:alert(1)");
    invalid(&PARCELS_LIST.output_schema(), &data);
    let mut data = sample_reply("parcels_list").data().unwrap();
    data["parcels"][0]["status"] = json!("lost");
    invalid(&PARCELS_LIST.output_schema(), &data);
    valid(&TRIPS_LIST.input_schema(), &json!({"upcoming": true}));
    invalid(&PARCELS_LIST.input_schema(), &json!({"upcoming": true}));
    // A summary, a digest and action items.
    let summary = SUMMARY_GET.output_schema();
    let mut data = sample_reply("summary_get").data().unwrap();
    valid(&summary, &data);
    data["summary"]["status"] = json!("written");
    invalid(&summary, &data);
    let mut data = sample_reply("summary_get").data().unwrap();
    data["summary"]["untrusted_content"] = json!(false);
    invalid(&summary, &data);
    for input in [
        SUMMARY_GET.input_schema(),
        ACTION_ITEMS_EXTRACT.input_schema(),
    ] {
        valid(&input, &json!({"id": "m1"}));
        invalid(&input, &json!({}));
        invalid(&input, &json!({"id": ""}));
        invalid(&input, &json!({"id": "m1", "write": true}));
    }
    let digest = DIGEST_SHOW.output_schema();
    let mut data = sample_reply("digest_show").data().unwrap();
    valid(&digest, &data);
    data["digest"] = Value::Null;
    valid(&digest, &data);
    data["digest"] = json!({"day": "2026-03-15"});
    invalid(&digest, &data);
    let mut data = sample_reply("digest_show").data().unwrap();
    data["digest"]["primary"][0]["text"] = json!("two\nlines");
    invalid(&digest, &data);
    let input = DIGEST_SHOW.input_schema();
    valid(
        &input,
        &json!({"account": "work", "day": "2026-03-15", "period": "today"}),
    );
    invalid(&input, &json!({"day": "15/03/2026"}));
    invalid(&input, &json!({"period": "tomorrow"}));
    let items = ACTION_ITEMS_EXTRACT.output_schema();
    let data = sample_reply("action_items_extract").data().unwrap();
    valid(&items, &data);
    // Without add_tasks, no tasks.
    let mut plain = data.clone();
    plain.as_object_mut().unwrap().remove("tasks");
    valid(&items, &plain);
    let mut unsaved = data.clone();
    unsaved["tasks"]["added"][0]["uid"] = json!(7);
    invalid(&items, &unsaved);
    let records: std::collections::HashMap<&str, Value> =
        (ACTION_ITEMS_EXTRACT.records)().into_iter().collect();
    valid(&records["item"], &data["items"][0]);
    valid(
        &records["summary"],
        &json!({"thread": data["thread"], "count": 2, "untrusted_content": true}),
    );
    valid(
        &records["summary"],
        &json!({"thread": data["thread"], "count": 2, "tasks": data["tasks"], "untrusted_content": true}),
    );
    let input = ACTION_ITEMS_EXTRACT.input_schema();
    valid(
        &input,
        &json!({"id": "m1", "add_tasks": true, "list": "Errands"}),
    );
    invalid(&input, &json!({"id": "m1", "add_tasks": "yes"}));
    invalid(&input, &json!({"id": "m1", "list": ""}));
}

#[test]
fn tasks_are_what_their_schemas_say() {
    let data = sample_reply("tasks_list").data().unwrap();
    let output = TASKS_LIST.output_schema();
    valid(&output, &data);
    let records: std::collections::HashMap<&str, Value> =
        (TASKS_LIST.records)().into_iter().collect();
    valid(&records["task"], &data["tasks"][0]);
    // An item may leave out what --fields doesn't ask for, never its uid.
    let mut projected = data.clone();
    projected["tasks"] = json!([{"uid": "t1"}]);
    valid(&output, &projected);
    projected["tasks"] = json!([{"title": "t"}]);
    invalid(&output, &projected);
    let mut marked = data.clone();
    marked["untrusted_content"] = json!(false);
    invalid(&output, &marked);
    let mut status = data.clone();
    status["tasks"][0]["status"] = json!("deleted");
    invalid(&output, &status);
    let mut priority = data;
    priority["tasks"][0]["priority"] = json!(10);
    invalid(&output, &priority);
    let input = TASKS_LIST.input_schema();
    valid(
        &input,
        &json!({"list": "Errands", "completed": true, "due": "overdue"}),
    );
    invalid(&input, &json!({"due": "tomorrow"}));
    invalid(&input, &json!({"list": ""}));
    let add = TASKS_ADD.input_schema();
    valid(&add, &json!({"title": "Water the plants"}));
    valid(
        &add,
        &json!({"title": "x", "due": "2026-12-24", "priority": 0, "tags": ["a"], "notes": "a\nb"}),
    );
    invalid(&add, &json!({}));
    invalid(&add, &json!({"title": ""}));
    invalid(&add, &json!({"title": "a\nb"}));
    invalid(&add, &json!({"title": "x", "priority": 10}));
    invalid(&add, &json!({"title": "x", "tags": ["a,b"]}));
    invalid(
        &add,
        &json!({"title": "x", "tags": vec!["t"; MAX_TASK_TAGS + 1]}),
    );
    invalid(&add, &json!({"title": "x", "notes": "a\u{0}b"}));
    invalid(&add, &json!({"title": "x", "recurrence": "FREQ=DAILY"}));
    let complete = TASKS_COMPLETE.input_schema();
    valid(&complete, &json!({"uid": "t1"}));
    invalid(&complete, &json!({"uid": ""}));
    invalid(&complete, &json!({}));
    for o in [&TASKS_ADD, &TASKS_COMPLETE] {
        let data = sample_reply(o.command).data().unwrap();
        valid(&o.output_schema(), &data);
        let mut partial = data.clone();
        partial["task"].as_object_mut().unwrap().remove("title");
        invalid(&o.output_schema(), &partial);
    }
}

/// `picacho session` reads a request or a cancelling line, never both at
/// once, as its schema says.
#[test]
fn session_lines_are_what_their_schema_says() {
    let schema = SESSION.input_schema();
    let asked = json!({"v": PROTOCOL, "request": {"command": "unread"}});
    for line in [
        json!({"id": 1, "asked": asked}),
        json!({"id": 2, "timeout": 30, "asked": asked}),
        json!({"cancel": 1}),
    ] {
        validate(&schema, &line).unwrap_or_else(|e| panic!("{line}: {e}"));
    }
    for line in [
        json!({"id": 1, "asked": asked, "cancel": 1}),
        json!({"cancel": 1, "timeout": 5}),
        json!({"id": 1}),
        json!({}),
    ] {
        assert!(validate(&schema, &line).is_err(), "{line}");
    }
}

#[test]
fn records_are_what_their_schema_says() {
    let records = |o: &Operation| -> std::collections::HashMap<&str, Value> {
        (o.records)().into_iter().collect()
    };
    // A list's items, or the summary that is a reply's data; lists'
    // summaries are built by the command line (`cli::jsonl`) and checked
    // there.
    let item = |command: &str, reply: &Reply| -> Vec<(&'static str, Value)> {
        match reply {
            Reply::Unread(r) => r
                .accounts
                .iter()
                .map(|a| ("account", serde_json::to_value(a).unwrap()))
                .collect(),
            Reply::Found { messages, .. } => messages
                .iter()
                .map(|m| ("message", serde_json::to_value(m).unwrap()))
                .collect(),
            Reply::Synced { accounts, .. } => accounts
                .iter()
                .map(|a| ("account", serde_json::to_value(a).unwrap()))
                .collect(),
            other => vec![("summary", other.data().unwrap())],
        }
        .into_iter()
        .inspect(|(record, _)| assert!(!record.is_empty(), "{command}"))
        .collect()
    };
    for o in OPERATIONS.iter().filter(|o| o.asks()) {
        let schemas = records(o);
        for (record, data) in item(o.command, &sample_reply(o.command)) {
            // A summary that is the reply's data: where it's the only record.
            if record == "summary" && schemas.len() > 1 {
                continue;
            }
            valid(&schemas[record], &data);
        }
    }
    valid(
        &records(&VERSION)["summary"],
        &json!({"version": env!("CARGO_PKG_VERSION")}),
    );
}

/// Writes every schema the tests check, with what it was checked against
/// and the verdict, and the whole `picacho schema` document, to the file
/// `PICACHO_SCHEMA_SAMPLES` names: for another JSON Schema validator to
/// agree with (`scripts/check-json-schemas.py`).
#[test]
#[ignore = "writes a file for scripts/check-json-schemas.py; needs PICACHO_SCHEMA_SAMPLES"]
fn schemas_agree_with_another_validator() {
    let path = std::env::var_os("PICACHO_SCHEMA_SAMPLES").expect("PICACHO_SCHEMA_SAMPLES");
    CHECKED.with(|checked| *checked.borrow_mut() = Some(Vec::new()));
    every_schema_is_a_closed_object();
    requests_are_what_their_input_schema_says();
    what_breaks_a_limit_breaks_the_schema();
    replies_are_what_their_output_schema_says();
    errors_are_what_the_envelope_schema_says();
    capabilities_are_what_their_schema_says();
    records_are_what_their_schema_says();
    let checked = CHECKED.with(|checked| checked.borrow_mut().take()).unwrap();
    assert!(checked.len() > 50, "{}", checked.len());
    let samples = json!({"dialect": DIALECT, "document": document(), "checked": checked});
    crate::sys::fs::write(path, serde_json::to_vec(&samples).unwrap()).unwrap();
}
