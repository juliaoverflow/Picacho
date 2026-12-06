//! The triage commands (`message mark`, `move`, `archive`, `trash`,
//! `snooze`) and their undo: read as typed, and printed in every format.
use super::*;
use crate::manage::automation::{
    MarkRequest, MessagesRequest, MoveRequest, SnoozeRequest, TriageFailure, Triaged,
    TriagedMessage, UndoInfo, UndoRequest,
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

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn triaged(failed: bool) -> Triaged {
    Triaged {
        affected: vec![
            TriagedMessage {
                id: "m1".into(),
                new_id: None,
                account: "a1".into(),
                mailbox: "inbox".into(),
                unread: true,
                starred: false,
            },
            TriagedMessage {
                id: "m|2".into(),
                new_id: Some("m9".into()),
                account: "a1".into(),
                mailbox: "remote:Bills".into(),
                unread: false,
                starred: true,
            },
        ],
        unchanged: vec!["m3".into()],
        failed: if failed {
            vec![TriageFailure {
                account: "a2".into(),
                ids: vec!["m4".into()],
                error: "The server didn't answer.".into(),
            }]
        } else {
            Vec::new()
        },
        to: Some("archive".into()),
        until: None,
        undo: Some(UndoInfo {
            token: "0123456789abcdef".into(),
            expires_at: 1_700_086_400,
            command: "message_undo".into(),
        }),
    }
}

#[test]
fn triage_commands_are_typed_as_two_words() {
    assert_eq!(
        request_of(&["message", "mark", "--read", "m1", " m2 ", "--unstar"]),
        Request::MessageMark(MarkRequest {
            ids: ids(&["m1", "m2"]),
            read: Some(true),
            starred: Some(false),
        })
    );
    assert_eq!(
        request_of(&["message", "mark", "--star", "m1"]),
        Request::MessageMark(MarkRequest {
            ids: ids(&["m1"]),
            read: None,
            starred: Some(true),
        })
    );
    assert_eq!(
        request_of(&["message", "move", "--to", " remote:Bills ", "m1", "m2"]),
        Request::MessageMove(MoveRequest {
            ids: ids(&["m1", "m2"]),
            to: "remote:Bills".into(),
        })
    );
    assert_eq!(
        request_of(&["message", "archive", "m1"]),
        Request::MessageArchive(MessagesRequest { ids: ids(&["m1"]) })
    );
    assert_eq!(
        request_of(&["message", "trash", "--", "-m1"]),
        Request::MessageTrash(MessagesRequest { ids: ids(&["-m1"]) })
    );
    assert_eq!(
        request_of(&["message", "snooze", "--until", "1900000000", "m1"]),
        Request::MessageSnooze(SnoozeRequest {
            ids: ids(&["m1"]),
            until: 1_900_000_000,
        })
    );
    assert_eq!(
        request_of(&["message", "undo", " tok-1 "]),
        Request::MessageUndo(UndoRequest {
            token: "tok-1".into(),
        })
    );
    // From now, as typed.
    let before = chrono::Utc::now().timestamp();
    let Request::MessageSnooze(s) = request_of(&["message", "snooze", "--for", "2h", "m1"]) else {
        panic!("a snooze");
    };
    let after = chrono::Utc::now().timestamp();
    assert!((before + 7200..=after + 7200).contains(&s.until));
    // A batch waits longer than a read does.
    assert_eq!(run_of(&["message", "archive", "m1"]).wait, TRIAGE_WAIT);
    assert_eq!(run_of(&["message", "undo", "t"]).wait, TRIAGE_WAIT);
    // The ids typed add to those given as input.
    let run = run_of(&["message", "archive", "--input-json", "-", "m2"]);
    assert_eq!(
        run.request(Some(serde_json::json!({"ids": ["m1"]})))
            .unwrap(),
        Request::MessageArchive(MessagesRequest {
            ids: ids(&["m1", "m2"])
        })
    );
}

#[test]
fn triage_mistakes_are_named() {
    assert_eq!(usage_of(&["message", "archive"]), Usage::NoId);
    assert_eq!(usage_of(&["message", "mark", "--read"]), Usage::NoId);
    assert_eq!(
        usage_of(&["message", "mark", "m1"]),
        Usage::NeedsValue("--read | --unread | --star | --unstar".into())
    );
    assert_eq!(
        usage_of(&["message", "mark", "--read", "--unread", "m1"]),
        Usage::Unexpected("message mark".into(), "--unread".into())
    );
    assert_eq!(
        usage_of(&["message", "move", "m1"]),
        Usage::NeedsValue("--to".into())
    );
    assert_eq!(
        usage_of(&["message", "snooze", "m1"]),
        Usage::NeedsValue("--until | --for".into())
    );
    assert_eq!(
        usage_of(&[
            "message",
            "snooze",
            "--until",
            "1900000000",
            "--for",
            "1h",
            "m1"
        ]),
        Usage::Unexpected("message snooze".into(), "--for".into())
    );
    for when in ["tomorrow", "2026-13-01T09:00", "", "1.5"] {
        assert_eq!(
            usage_of(&["message", "snooze", "--until", when, "m1"]),
            Usage::BadTime("--until".into(), when.into()),
            "{when}"
        );
    }
    for span in ["0h", "2", "h", "2y", "-1h", "9999999999d", "3é"] {
        assert_eq!(
            usage_of(&["message", "snooze", "--for", span, "m1"]),
            Usage::BadTime("--for".into(), span.into()),
            "{span}"
        );
    }
    assert_eq!(
        usage_of(&["message", "undo"]),
        Usage::NeedsValue("TOKEN".into())
    );
    assert_eq!(
        usage_of(&["message", "undo", "a", "b"]),
        Usage::Unexpected("message undo".into(), "b".into())
    );
    // Each command's own options only.
    assert_eq!(
        usage_of(&["message", "archive", "--to", "trash", "m1"]),
        Usage::UnknownOption("--to".into())
    );
    assert_eq!(
        usage_of(&["message", "trash", "--read", "m1"]),
        Usage::UnknownOption("--read".into())
    );
    assert_eq!(
        usage_of(&["message", "delete", "m1"]),
        Usage::UnknownCommand("message delete".into())
    );
    assert_eq!(
        Usage::BadTime("--for".into(), "x".into()).code(),
        "invalid_time"
    );
    assert!(
        !Usage::BadTime("--for".into(), "x".into())
            .message()
            .is_empty()
    );
}

#[test]
fn times_are_read_as_typed() {
    assert_eq!(snooze_time("1900000000"), Some(1_900_000_000));
    assert_eq!(snooze_time("2030-03-01T09:00:00Z"), Some(1_898_586_000));
    assert_eq!(
        snooze_time("2030-03-01T10:00:00+01:00"),
        Some(1_898_586_000)
    );
    let local = chrono::NaiveDate::from_ymd_opt(2030, 3, 1)
        .unwrap()
        .and_hms_opt(9, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap()
        .timestamp();
    for typed in [
        "2030-03-01T09:00",
        "2030-03-01 09:00",
        "2030-03-01T09:00:00",
    ] {
        assert_eq!(snooze_time(typed), Some(local), "{typed}");
    }
    assert_eq!(snooze_time(&"1".repeat(65)), None);
    assert_eq!(snooze_time("99999999999999999999"), None);
    assert_eq!(duration_secs("30m"), Some(1800));
    assert_eq!(duration_secs(" 3d "), Some(3 * 86_400));
    assert_eq!(duration_secs("1w"), Some(604_800));
    assert_eq!(duration_secs("m"), None);
}

#[test]
fn triage_prints_in_every_format() {
    let reply = Reply::Archived(Box::new(triaged(false)));
    // Markdown: a table of the messages, then the rest.
    let text = markdown(&reply);
    assert!(
        text.starts_with("| id | new\\_id | account | mailbox | unread | starred |"),
        "{text}"
    );
    assert!(
        text.contains("| `m 2` | `m9` | a1 | remote:Bills | false | true |"),
        "{text}"
    );
    assert!(text.contains("- **to**: archive"), "{text}");
    assert!(text.contains("- **unchanged**: `m3`"), "{text}");
    assert!(
        text.contains("- **undo\\_token**: `0123456789abcdef`"),
        "{text}"
    );
    // JSON lines: a record each, then the summary.
    let run = run_of(&["message", "archive", "m1", "--format", "jsonl"]);
    let lines = jsonl(&run, &reply, None);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].record.as_deref(), Some("message"));
    let summary = lines[2].data.as_ref().unwrap();
    assert_eq!(summary["count"], 2);
    assert_eq!(summary["unchanged"], serde_json::json!(["m3"]));
    assert_eq!(summary["undo"]["token"], "0123456789abcdef");
    assert_eq!(summary["to"], "archive");
    let schemas: std::collections::HashMap<_, _> = (automation::MESSAGE_ARCHIVE.records)()
        .into_iter()
        .collect();
    for line in &lines {
        let schema = &schemas[line.record.as_deref().unwrap()];
        automation::schema::validate(schema, line.data.as_ref().unwrap()).unwrap();
    }
    // A dry run's plan is printed with the request.
    let planned = Reply::DryRun {
        request: Box::new(Request::MessageArchive(MessagesRequest {
            ids: ids(&["m1"]),
        })),
        plan: Some(Box::new(Triaged {
            undo: None,
            ..triaged(false)
        })),
        event: None,
        task: None,
        tasks: None,
    };
    let text = markdown(&planned);
    assert!(text.starts_with("- **dry\\_run**: true"), "{text}");
    assert!(
        text.contains("| `m1` |  | a1 | inbox | true | false |"),
        "{text}"
    );
    assert!(text.contains("- **undo**: null"), "{text}");
    automation::schema::validate(
        &automation::schema::dry_run_output(&automation::MESSAGE_ARCHIVE),
        &planned.data().unwrap(),
    )
    .unwrap();
}

#[test]
fn some_messages_not_changed_is_said_and_exits_failed() {
    let run = run_of(&["message", "move", "--to", "trash", "m1", "--format", "json"]);
    assert_eq!(show(&run, Reply::Moved(Box::new(triaged(true)))), FAILED);
    assert_eq!(show(&run, Reply::Moved(Box::new(triaged(false)))), OK);
    let reply = Reply::Moved(Box::new(triaged(true)));
    let run = run_of(&[
        "message", "move", "--to", "trash", "m1", "--format", "jsonl",
    ]);
    let problem = Problem::new("not_all_done", "The server didn't answer.", FAILED);
    let lines = jsonl(&run, &reply, Some(&problem));
    let summary = lines.last().unwrap();
    assert!(!summary.ok);
    assert_eq!(summary.error.as_ref().unwrap().code, "not_all_done");
    assert_eq!(summary.data.as_ref().unwrap()["failed"][0]["account"], "a2");
}
