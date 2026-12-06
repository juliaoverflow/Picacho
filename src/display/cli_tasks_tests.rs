//! The tasks commands and action items added as tasks: read as typed,
//! and printed in every format.
use super::*;
use crate::manage::automation::{
    ActionItemInfo, ActionItemsRequest, ActionTasks, ActionThread, BodyStatus, DueFilter, TaskAdd,
    TaskInfo, TaskRequest, TasksListRequest,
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

fn task() -> TaskInfo {
    TaskInfo {
        uid: "t1@example.org".into(),
        list: "https://dav.example.org/errands/".into(),
        list_name: "Errands".into(),
        account: "ana@example.com".into(),
        title: "Send\tthe contract |*".into(),
        notes: "Signed.\nBoth copies.".into(),
        due: Some(1_800_000_000),
        due_local: "2027-01-15".into(),
        all_day: true,
        priority: 1,
        tags: vec!["legal".into(), "deal".into()],
        url: "mid:deal@example.org".into(),
        status: "not_started".into(),
        writable: true,
        content_status: BodyStatus::Ok,
        ..TaskInfo::default()
    }
}

fn action_items(tasks: Option<ActionTasks>) -> Reply {
    Reply::ActionItems {
        thread: ActionThread {
            id: "m1".into(),
            subject: "Deal".into(),
            total: 1,
            read: 1,
            ..ActionThread::default()
        },
        items: vec![ActionItemInfo {
            summary: "Send the contract".into(),
            sentence: "Could you send the contract?".into(),
            id: "m1".into(),
            ..ActionItemInfo::default()
        }],
        tasks: tasks.map(Box::new),
        untrusted_content: true,
    }
}

fn added(failed: Option<&str>) -> ActionTasks {
    ActionTasks {
        list: "https://dav.example.org/errands/".into(),
        list_name: "Errands".into(),
        added: vec![task()],
        already: 1,
        not_added: usize::from(failed.is_some()),
        failed: failed.map(str::to_owned),
    }
}

#[test]
fn tasks_commands_are_read_as_typed() {
    assert_eq!(
        request_of(&[
            "tasks",
            "list",
            "--list",
            " Errands ",
            "--completed",
            "--due",
            "Today",
            "--limit",
            "5",
        ]),
        Request::TasksList(TasksListRequest {
            list: Some("Errands".into()),
            completed: true,
            due: Some(DueFilter::Today),
            limit: 5,
            ..TasksListRequest::default()
        })
    );
    assert_eq!(
        request_of(&["tasks", "list"]),
        Request::TasksList(TasksListRequest::default())
    );
    assert_eq!(
        request_of(&[
            "tasks",
            "add",
            "--due",
            "2026-12-24",
            "--priority",
            "high",
            "--tag",
            "legal",
            "--tag",
            " deal ",
            "--parent",
            "p1@x",
            "--list",
            "Errands",
            "--notes",
            "Both copies",
            "Send",
            "the",
            "contract",
        ]),
        Request::TasksAdd(TaskAdd {
            title: "Send the contract".into(),
            notes: Some("Both copies".into()),
            due: Some("2026-12-24".into()),
            list: Some("Errands".into()),
            priority: Some(1),
            tags: vec!["legal".into(), "deal".into()],
            parent: Some("p1@x".into()),
        })
    );
    let Request::TasksAdd(t) = request_of(&["tasks", "add", "--title", "Call", "--priority", "7"])
    else {
        panic!("a task");
    };
    assert_eq!((t.title.as_str(), t.priority), ("Call", Some(7)));
    for (word, priority) in [("medium", 5), ("LOW", 9), ("none", 0), ("0", 0)] {
        let Request::TasksAdd(t) = request_of(&["tasks", "add", "--priority", word, "x"]) else {
            panic!("a task");
        };
        assert_eq!(t.priority, Some(priority), "{word}");
    }
    assert_eq!(
        request_of(&["tasks", "complete", " t1@x "]),
        Request::TasksComplete(TaskRequest { uid: "t1@x".into() })
    );
    // Action items, added as tasks where asked.
    assert_eq!(
        request_of(&["action-items", "extract", "m1"]),
        Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            ..ActionItemsRequest::default()
        })
    );
    assert_eq!(
        request_of(&[
            "action-items",
            "extract",
            "--add-tasks",
            "--list",
            "Work",
            "m1"
        ]),
        Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            add_tasks: true,
            list: Some("Work".into()),
        })
    );
    // Writing waits for a server.
    for words in [
        &["tasks", "add", "x"][..],
        &["tasks", "complete", "t1"],
        &["action-items", "extract", "--add-tasks", "m1"],
    ] {
        assert_eq!(run_of(words).wait, PIM_WAIT, "{words:?}");
    }
    // Their help.
    for (topic, text) in [
        ("tasks_list", HELP_TASKS_LIST),
        ("tasks_add", HELP_TASKS_ADD),
        ("tasks_complete", HELP_TASKS_COMPLETE),
    ] {
        assert_eq!(help_text(Some(topic)), text);
        assert!(text.contains(&automation::typed_as(topic)), "{topic}");
    }
    assert!(HELP_ACTION_ITEMS_EXTRACT.contains("--add-tasks"));
    assert!(HELP.contains("tasks complete UID"));
    assert!(matches!(
        parse(&args(&["tasks", "--help"])),
        Some(Ok(Invocation {
            command: Command::Help(Some("tasks_list")),
            ..
        }))
    ));
    // --fields chooses among a task's, uid always kept.
    let run = run_of(&["tasks", "list", "--fields", "title,due_local"]);
    assert_eq!(run.columns(), Some(vec!["uid", "title", "due_local"]));
}

#[test]
fn tasks_mistakes_are_named() {
    assert_eq!(
        usage_of(&["tasks", "add"]),
        Usage::NeedsValue("--title".into())
    );
    assert_eq!(
        usage_of(&["tasks", "add", "--title", "a", "b"]),
        Usage::Unexpected("tasks add".into(), "b".into())
    );
    assert_eq!(
        usage_of(&["tasks", "add", "--priority", "urgent", "x"]),
        Usage::NotANumber("--priority".into(), "urgent".into())
    );
    assert_eq!(
        usage_of(&["tasks", "add", "--priority", "10", "x"]),
        Usage::NotANumber("--priority".into(), "10".into())
    );
    assert_eq!(
        usage_of(&["tasks", "add", "--due", "next week", "x"]),
        Usage::BadTime("--due".into(), "next week".into())
    );
    assert_eq!(
        usage_of(&["tasks", "add", "--notes", "a", "--notes-file", "f", "x"]),
        Usage::Unexpected("tasks add".into(), "--notes-file".into())
    );
    assert_eq!(
        usage_of(&["tasks", "list", "--due", "later"]),
        Usage::Unexpected("tasks list".into(), "later".into())
    );
    assert_eq!(usage_of(&["tasks", "complete"]), Usage::NoId);
    assert_eq!(
        usage_of(&["tasks", "complete", "a", "b"]),
        Usage::Unexpected("tasks complete".into(), "b".into())
    );
    assert_eq!(
        usage_of(&["tasks", "list", "--add-tasks"]),
        Usage::UnknownOption("--add-tasks".into())
    );
    assert_eq!(
        usage_of(&["action-items", "extract", "--list", "Work", "m1"]),
        Usage::NeedsValue("--add-tasks".into())
    );
    assert_eq!(
        usage_of(&["tasks", "delete", "t1"]),
        Usage::UnknownCommand("tasks delete".into())
    );
    // From --input-json too.
    let run = run_of(&["tasks", "add", "--input-json", "-"]);
    assert_eq!(
        run.request(Some(serde_json::json!({"title": " "}))),
        Err(Usage::NeedsValue("--title".into()))
    );
    assert!(matches!(
        run.request(Some(
            serde_json::json!({"title": "x", "recurrence": "FREQ=DAILY"})
        )),
        Err(Usage::InvalidInput(_))
    ));
    let run = run_of(&["action-items", "extract", "--input-json", "-"]);
    assert_eq!(
        run.request(Some(serde_json::json!({"id": "m1", "list": "Work"}))),
        Err(Usage::NeedsValue("--add-tasks".into()))
    );
    assert!(
        run.request(Some(
            serde_json::json!({"id": "m1", "add_tasks": true, "list": "Work"})
        ))
        .is_ok()
    );
}

#[test]
fn tasks_print_in_every_format() {
    // A page: a line each, the chosen fields.
    let page = Reply::Tasks {
        tasks: vec![task()],
        total: 1,
        next_cursor: None,
        has_more: false,
        untrusted_content: true,
    };
    let run = run_of(&["tasks", "list", "--format", "jsonl"]);
    let lines = jsonl(&run, &page, None);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].record.as_deref(), Some("task"));
    assert_eq!(lines[1].data.as_ref().unwrap()["untrusted_content"], true);
    let schemas: std::collections::HashMap<_, _> =
        (automation::TASKS_LIST.records)().into_iter().collect();
    for line in &lines {
        let schema = &schemas[line.record.as_deref().unwrap()];
        automation::schema::validate(schema, line.data.as_ref().unwrap()).unwrap();
    }
    let table = markdown(&page);
    assert!(
        table.starts_with("| due\\_local | priority | title | list\\_name | uid |"),
        "{table}"
    );
    assert!(table.contains("the contract \\|\\*"), "{table}");
    // A task added or completed: its fields, a line each.
    let block = task_block(&task(), false);
    let fields: Vec<&str> = block.lines().collect();
    assert!(fields.contains(&"uid\tt1@example.org"), "{block}");
    assert!(fields.contains(&"title\tSend the contract |*"), "{block}");
    assert!(fields.contains(&"tags\tlegal, deal"), "{block}");
    assert!(fields.contains(&"notes\tSigned. Both copies."), "{block}");
    assert!(!fields.iter().any(|l| l.starts_with("parent")), "{block}");
    let md = task_block(&task(), true);
    assert!(md.contains("- **uid**: `t1@example.org`"), "{md}");
    let completed = Reply::TaskCompleted {
        task: Box::new(task()),
        already: true,
    };
    assert!(markdown(&completed).contains("- **already**: true"));
    let run = run_of(&["tasks", "complete", "t1", "--format", "jsonl"]);
    let lines = jsonl(&run, &completed, None);
    let schema = &(automation::TASKS_COMPLETE.records)()[0].1;
    automation::schema::validate(schema, lines[0].data.as_ref().unwrap()).unwrap();
    // A dry run gives the task as it would be saved.
    let planned = Reply::DryRun {
        request: Box::new(Request::TasksAdd(TaskAdd::default())),
        plan: None,
        event: None,
        task: Some(Box::new(TaskInfo {
            uid: String::new(),
            ..task()
        })),
        tasks: None,
    };
    assert!(markdown(&planned).contains("- **title**: Send"));
    // Action items added as tasks: the summary says what came of it.
    let reply = action_items(Some(added(None)));
    let run = run_of(&[
        "action-items",
        "extract",
        "--add-tasks",
        "m1",
        "--format",
        "jsonl",
    ]);
    let lines = jsonl(&run, &reply, None);
    let summary = lines.last().unwrap().data.as_ref().unwrap();
    assert_eq!(summary["tasks"]["already"], 1);
    let records: std::collections::HashMap<_, _> = (automation::ACTION_ITEMS_EXTRACT.records)()
        .into_iter()
        .collect();
    automation::schema::validate(&records["summary"], summary).unwrap();
    let md = markdown(&reply);
    assert!(md.contains("| `t1@example.org` | 2027-01-15 | 1 |"), "{md}");
    assert!(md.contains("- **already**: 1"), "{md}");
    let planned = Reply::DryRun {
        request: Box::new(Request::ActionItemsExtract(ActionItemsRequest::default())),
        plan: None,
        event: None,
        task: None,
        tasks: Some(Box::new(added(None))),
    };
    assert_eq!(
        planned_tasks_text(&added(None)),
        "2027-01-15\t1\tSend the contract |*\tErrands"
    );
    assert!(markdown(&planned).contains("- **list**: Errands"));
}

#[test]
fn tasks_refusals_and_partial_adds_exit_as_they_should() {
    assert_eq!(failure_status(Failure::NoSuchTask), USAGE);
    assert_eq!(failure_status(Failure::NoSuchTaskList), USAGE);
    for f in [Failure::NoSuchTask, Failure::NoSuchTaskList] {
        assert!(!failure_message(f, "x").is_empty(), "{f:?}");
    }
    assert_ne!(
        failure_message(Failure::NoSuchTaskList, ""),
        failure_message(Failure::NoSuchTaskList, "Garden")
    );
    // Some action items not added: shown, and exits failed.
    let run = run_of(&["action-items", "extract", "--add-tasks", "m1", "--json"]);
    assert_eq!(
        show(
            &run,
            action_items(Some(added(Some("The server refused it."))))
        ),
        FAILED
    );
    assert_eq!(show(&run, action_items(Some(added(None)))), OK);
    assert_eq!(show(&run, action_items(None)), OK);
}
