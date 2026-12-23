//! Tasks for programs: listed from the store in the Tasks view's order,
//! added and completed through the backend in lists programs may write,
//! a conversation's action items added once, each kept to the gate.
use super::*;
use crate::manage::model::{Account, Folder, Mail, Provider, Secret};
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::Event;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The process answering: a backend over a store of its own.
struct Agent {
    backend: Backend,
    changed: AtomicUsize,
    dir: PathBuf,
}

impl Agent {
    fn new() -> Self {
        let dir = crate::sys::temp_dir().join(format!("picacho-tasks-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(crate::manage::automation::letting_programs(
            Store::open_with_keys(&dir, keys).unwrap(),
        ));
        let mut backend = Backend::new(store);
        backend.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let agent = Self {
            backend,
            changed: AtomicUsize::new(0),
            dir,
        };
        agent.set_scope(Scope::PimWrite);
        agent
    }

    fn set_scope(&self, scope: Scope) {
        let mut s = AutomationSettings::load(self.store());
        s.scope = Some(scope);
        s.save(self.store()).unwrap();
    }

    fn set(&self, key: &str, value: impl serde::Serialize) {
        self.store()
            .set_preference(key, &serde_json::to_string(&value).unwrap())
            .unwrap();
    }

    /// A calendar server with `calendars`, tasks still to do `open` and
    /// the Completed history `done`.
    fn tasks(
        &self,
        server: Server,
        calendars: Vec<Calendar>,
        open: Vec<Stored>,
        done: Vec<Stored>,
    ) {
        self.set("calendar_server", server);
        self.set("calendars", calendars);
        self.set("calendar_tasks", open);
        self.set("calendar_tasks_done", done);
    }

    fn ask(&self, request: Request) -> Reply {
        answer(self, Asked::new(request))
    }

    fn dry(&self, request: Request) -> Reply {
        answer(
            self,
            Asked {
                dry_run: true,
                ..Asked::new(request)
            },
        )
    }

    fn gate(&self) -> Gate {
        Gate::load(self.store(), Client::Cli)
    }

    fn changes(&self) -> usize {
        self.changed.load(Ordering::SeqCst)
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.dir);
    }
}

impl Host for Agent {
    fn store(&self) -> &Store {
        &self.backend.store
    }
    fn answerer(&self) -> Answerer {
        Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        Reply::Locked { was_locked: false }
    }
    fn sync(&self, _: Option<Vec<String>>) -> Reply {
        Reply::Synced { accounts: vec![] }
    }
    fn open(&self, _: String) -> bool {
        false
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    fn calendar_changed(&self) {
        self.changed.fetch_add(1, Ordering::SeqCst);
    }
}

fn server(port: u16) -> Server {
    Server {
        url: format!("http://127.0.0.1:{port}"),
        user: "ana".into(),
        ..Default::default()
    }
}

/// A calendar taking `components` (none: everything).
fn calendar(port: u16, path: &str, name: &str, writable: bool, components: &[&str]) -> Calendar {
    Calendar {
        href: format!("http://127.0.0.1:{port}/{path}/"),
        name: name.into(),
        writable,
        components: components.iter().map(|c| (*c).to_owned()).collect(),
        ..Default::default()
    }
}

/// Unix seconds of `text` (RFC 3339).
fn at(text: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(text)
        .unwrap()
        .timestamp()
}

/// When the form was filed: yesterday, within the Completed history.
fn filed_at() -> i64 {
    static AT: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *AT.get_or_init(|| chrono::Utc::now().timestamp() - 86_400)
}

fn task(list: &Calendar, event: Event) -> Stored {
    Stored {
        href: format!("{}{}.ics", list.href, event.uid),
        calendar: list.href.clone(),
        event: Event {
            task: true,
            ..event
        },
        ..Default::default()
    }
}

fn failed(reply: Reply) -> (Failure, String) {
    match reply {
        Reply::Failed { error, detail } => (error, detail),
        other => panic!("refused: {other:?}"),
    }
}

fn tasks_of(reply: Reply) -> (Vec<TaskInfo>, usize, Option<String>) {
    match reply {
        Reply::Tasks {
            tasks,
            total,
            next_cursor,
            untrusted_content,
            ..
        } => {
            assert!(untrusted_content);
            (tasks, total, next_cursor)
        }
        other => panic!("tasks: {other:?}"),
    }
}

fn list_tasks(agent: &Agent, request: TasksListRequest) -> Vec<TaskInfo> {
    tasks_of(agent.ask(Request::TasksList(request))).0
}

fn uids(tasks: &[TaskInfo]) -> Vec<&str> {
    tasks.iter().map(|t| t.uid.as_str()).collect()
}

/// Home (events and tasks), Errands (tasks) and Shared (tasks, read-only),
/// with a bill due long ago, a call due in 2030 (high priority) and its
/// subtask, a book to read someday (shared), and a form filed lately.
fn office(agent: &Agent, port: u16) -> (Calendar, Calendar, Calendar) {
    let home = calendar(port, "home", "Home", true, &[]);
    let errands = calendar(port, "errands", "Errands", true, &["VTODO"]);
    let shared = calendar(port, "shared", "Shared", false, &["VTODO"]);
    let bill = Event {
        uid: "bill@x".into(),
        summary: "Pay the bill \u{1b}[31m".into(),
        description: "Notes\nthe code is 123456".into(),
        start: at("2020-01-01T00:00:00Z"),
        end: at("2020-01-01T00:00:00Z"),
        all_day: true,
        categories: vec!["money".into()],
        ..Default::default()
    };
    let call = Event {
        uid: "call@x".into(),
        summary: "Call the notary".into(),
        start: at("2030-06-01T15:00:00Z"),
        end: at("2030-06-01T15:00:00Z"),
        priority: 1,
        url: "mid:deal@example.org".into(),
        ..Default::default()
    };
    let documents = Event {
        uid: "documents@x".into(),
        summary: "Bring the documents".into(),
        parent: "call@x".into(),
        ..Default::default()
    };
    let book = Event {
        uid: "book@x".into(),
        summary: "Read the book".into(),
        ..Default::default()
    };
    let form = Event {
        uid: "form@x".into(),
        summary: "File the form".into(),
        completed: true,
        completed_at: filed_at(),
        status: "COMPLETED".into(),
        ..Default::default()
    };
    agent.tasks(
        server(port),
        vec![home.clone(), errands.clone(), shared.clone()],
        vec![
            task(&errands, call),
            task(&shared, book),
            task(&home, bill),
            task(&errands, documents),
        ],
        vec![task(&errands, form)],
    );
    (home, errands, shared)
}

#[test]
fn tasks_are_listed_as_the_tasks_view_orders_them() {
    let agent = Agent::new();
    let (home, errands, shared) = office(&agent, 1);
    let open = list_tasks(&agent, TasksListRequest::default());
    // Soonest due first, the subtask after its parent, then those with no
    // due date.
    assert_eq!(uids(&open), ["bill@x", "call@x", "documents@x", "book@x"]);
    let bill = &open[0];
    // Control characters out (a terminal's escapes among them).
    assert_eq!(bill.title, "Pay the bill [31m");
    assert!(!bill.notes.contains("123456"), "{}", bill.notes);
    assert_eq!(
        (bill.due_local.as_str(), bill.all_day),
        ("2020-01-01", true)
    );
    assert_eq!(bill.list, home.href);
    assert_eq!(bill.list_name, "Home");
    assert_eq!(bill.tags, ["money"]);
    assert_eq!(bill.status, "not_started");
    assert!(bill.writable);
    let call = &open[1];
    assert_eq!(
        (call.priority, call.url.as_str()),
        (1, "mid:deal@example.org")
    );
    assert_eq!(call.due, Some(at("2030-06-01T15:00:00Z")));
    assert_eq!(open[2].parent, "call@x");
    assert!(!open[3].writable, "a read-only list's");
    assert_eq!(open[3].list, shared.href);
    // One list's, by name or id.
    let named = list_tasks(
        &agent,
        TasksListRequest {
            list: Some("errands".into()),
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&named), ["call@x", "documents@x"]);
    let by_id = list_tasks(
        &agent,
        TasksListRequest {
            list: Some(errands.href.clone()),
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&by_id), uids(&named));
    // When they're due.
    let overdue = list_tasks(
        &agent,
        TasksListRequest {
            due: Some(DueFilter::Overdue),
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&overdue), ["bill@x"]);
    let someday = list_tasks(
        &agent,
        TasksListRequest {
            due: Some(DueFilter::Someday),
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&someday), ["documents@x", "book@x"]);
    // Done lately.
    let done = list_tasks(
        &agent,
        TasksListRequest {
            completed: true,
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&done), ["form@x"]);
    assert_eq!(done[0].status, "completed");
    assert_eq!(done[0].completed_at, Some(filed_at()));
    // A page at a time.
    let (page, total, next) = tasks_of(agent.ask(Request::TasksList(TasksListRequest {
        limit: 3,
        ..TasksListRequest::default()
    })));
    assert_eq!((page.len(), total), (3, 4));
    let (rest, _, last) = tasks_of(agent.ask(Request::TasksList(TasksListRequest {
        limit: 3,
        cursor: next,
        ..TasksListRequest::default()
    })));
    assert_eq!(uids(&rest), ["book@x"]);
    assert!(last.is_none());
    // A list that isn't there.
    assert_eq!(
        failed(agent.ask(Request::TasksList(TasksListRequest {
            list: Some("Garden".into()),
            ..TasksListRequest::default()
        }))),
        (Failure::NoSuchTaskList, "Garden".into())
    );
    // Reading them needs Read mail.
    agent.set_scope(Scope::ReadMetadata);
    assert_eq!(
        failed(agent.ask(Request::TasksList(TasksListRequest::default()))),
        (Failure::Scope, "read_body".into())
    );
}

#[test]
fn a_hidden_accounts_and_zero_access_lists_keep_what_they_say() {
    let agent = Agent::new();
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@gmail.example".into();
    agent.store().save_account(&a).unwrap();
    let list = calendar(1, "tasks", "Secret", true, &["VTODO"]);
    let plan = Event {
        uid: "plan@x".into(),
        summary: "Secret plan".into(),
        ..Default::default()
    };
    agent.tasks(
        Server {
            google_account: a.id.clone(),
            ..server(1)
        },
        vec![list.clone()],
        vec![task(&list, plan.clone())],
        Vec::new(),
    );
    let mut s = AutomationSettings::load(agent.store());
    s.accounts = Some(Vec::new());
    s.save(agent.store()).unwrap();
    assert!(list_tasks(&agent, TasksListRequest::default()).is_empty());
    assert_eq!(
        failed(agent.ask(Request::TasksComplete(TaskRequest {
            uid: "plan@x".into()
        })))
        .0,
        Failure::NoSuchTask
    );
    // A zero-access list gives its tasks' due dates and status alone.
    let proton = Agent::new();
    proton.tasks(
        Server {
            proton_account: "p1".into(),
            ..server(1)
        },
        vec![list.clone()],
        vec![task(
            &list,
            Event {
                description: "Details".into(),
                url: "mid:x@y".into(),
                ..plan
            },
        )],
        Vec::new(),
    );
    let tasks = list_tasks(&proton, TasksListRequest::default());
    assert_eq!(tasks.len(), 1);
    let t = &tasks[0];
    assert_eq!(t.content_status, BodyStatus::KeptInMemory);
    assert!(t.title.is_empty() && t.notes.is_empty() && t.url.is_empty());
    assert_eq!(t.uid, "plan@x");
}

#[test]
fn a_new_task_is_saved_and_a_dry_run_saves_nothing() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    let (_, errands, _) = office(&agent, port);
    let add = TaskAdd {
        title: "  Book the room ".into(),
        notes: Some("For Thursday\nTen people".into()),
        due: Some("2030-07-01".into()),
        list: Some("Errands".into()),
        priority: Some(5),
        tags: vec!["#Work".into(), "work".into(), "office".into()],
        ..TaskAdd::default()
    };
    let Reply::DryRun {
        task: Some(planned),
        ..
    } = agent.dry(Request::TasksAdd(add.clone()))
    else {
        panic!("a dry run");
    };
    assert_eq!(planned.uid, "");
    assert_eq!(planned.title, "Book the room");
    assert_eq!(planned.list, errands.href);
    assert_eq!(
        (planned.due_local.as_str(), planned.all_day),
        ("2030-07-01", true)
    );
    assert_eq!(planned.tags, ["Work", "office"]);
    assert_eq!(agent.changes(), 0);
    let Reply::TaskAdded { task } = agent.ask(Request::TasksAdd(add)) else {
        panic!("a task");
    };
    assert!(!task.uid.is_empty());
    assert_eq!(task.title, "Book the room");
    assert_eq!(task.notes, "For Thursday\nTen people");
    assert_eq!(task.priority, 5);
    assert_eq!(task.list, errands.href);
    assert_eq!(agent.changes(), 1);
    let seen = server_thread.join().unwrap();
    assert_eq!(seen.len(), 1);
    let (method, path, body) = &seen[0];
    assert_eq!(method, "PUT");
    assert!(path.starts_with("/errands/"), "{path}");
    assert!(body.contains("BEGIN:VTODO"), "{body}");
    assert!(body.contains("SUMMARY:Book the room"), "{body}");
    // Kept here as saved, listed with the rest.
    assert!(
        agent
            .backend
            .calendar_tasks()
            .iter()
            .any(|t| t.event.uid == task.uid && t.calendar == errands.href)
    );
    // A subtask goes in its parent's list.
    let Reply::DryRun {
        task: Some(sub), ..
    } = agent.dry(Request::TasksAdd(TaskAdd {
        title: "Print the forms".into(),
        parent: Some("call@x".into()),
        ..TaskAdd::default()
    }))
    else {
        panic!("a dry run");
    };
    assert_eq!(
        (sub.list.as_str(), sub.parent.as_str()),
        (errands.href.as_str(), "call@x")
    );
}

#[test]
fn new_tasks_keep_to_lists_programs_may_write() {
    let agent = Agent::new();
    let (home, ..) = office(&agent, 1);
    let add = |list: Option<&str>| {
        Request::TasksAdd(TaskAdd {
            title: "Water the plants".into(),
            list: list.map(str::to_owned),
            ..TaskAdd::default()
        })
    };
    assert_eq!(
        failed(agent.dry(add(Some("Shared")))),
        (Failure::ReadOnly, "Shared".into())
    );
    assert_eq!(
        failed(agent.dry(add(Some("Garden")))),
        (Failure::NoSuchTaskList, "Garden".into())
    );
    // Where new tasks go unless named: the first list programs may write.
    let Reply::DryRun { task: Some(t), .. } = agent.dry(add(None)) else {
        panic!("a dry run");
    };
    assert_eq!(t.list, home.href);
    // A parent must be a task still to do; a subtask stays in its list.
    let child = |parent: &str, list: Option<&str>| {
        Request::TasksAdd(TaskAdd {
            title: "Step".into(),
            parent: Some(parent.into()),
            list: list.map(str::to_owned),
            ..TaskAdd::default()
        })
    };
    assert_eq!(
        failed(agent.dry(child("form@x", None))).0,
        Failure::NoSuchTask
    );
    assert_eq!(
        failed(agent.dry(child("call@x", Some("Home")))),
        (Failure::BadRequest, "parent".into())
    );
    assert_eq!(
        failed(agent.dry(child("book@x", None))),
        (Failure::ReadOnly, "Shared".into())
    );
    // A due time out of reach.
    assert_eq!(
        failed(agent.dry(Request::TasksAdd(TaskAdd {
            title: "Someday".into(),
            due: Some("2090-01-01".into()),
            ..TaskAdd::default()
        }))),
        (Failure::BadRequest, "due".into())
    );
    // What breaks a limit is refused before anything is looked at.
    for (bad, field) in [
        (
            TaskAdd {
                title: "  ".into(),
                ..TaskAdd::default()
            },
            "title",
        ),
        (
            TaskAdd {
                title: "x".into(),
                priority: Some(10),
                ..TaskAdd::default()
            },
            "priority",
        ),
        (
            TaskAdd {
                title: "x".into(),
                tags: vec!["a,b".into()],
                ..TaskAdd::default()
            },
            "tags",
        ),
        (
            TaskAdd {
                title: "x".into(),
                tags: vec!["t".into(); MAX_TASK_TAGS + 1],
                ..TaskAdd::default()
            },
            "tags",
        ),
        (
            TaskAdd {
                title: "x".into(),
                notes: Some("n".repeat(MAX_TASK_NOTES + 1)),
                ..TaskAdd::default()
            },
            "notes",
        ),
        (
            TaskAdd {
                title: "x".into(),
                due: Some("next week".into()),
                ..TaskAdd::default()
            },
            "due",
        ),
    ] {
        assert_eq!(
            failed(agent.ask(Request::TasksAdd(bad))),
            (Failure::BadRequest, field.into())
        );
    }
    // Writing needs Read, draft and calendars.
    agent.set_scope(Scope::TriageAndDrafts);
    assert_eq!(
        failed(agent.ask(add(None))),
        (Failure::Scope, "pim_write".into())
    );
    // With nothing set up, no list can take one.
    let empty = Agent::new();
    assert_eq!(
        failed(empty.dry(add(None))),
        (Failure::NoSuchTaskList, String::new())
    );
}

#[test]
fn an_idempotency_key_names_the_task_so_asking_again_finds_it() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    office(&agent, port);
    let key = format!("job-{}", uuid::Uuid::new_v4());
    let add = TaskAdd {
        title: "Renew the passport".into(),
        list: Some("Errands".into()),
        ..TaskAdd::default()
    };
    let gate = agent.gate();
    let task_of = |reply: Reply| match reply {
        Reply::TaskAdded { task } => *task,
        other => panic!("a task: {other:?}"),
    };
    // Asked as another process would: past the process's replays.
    let first = task_of(tasks_add(&agent, &gate, &add, Some(&key)).unwrap());
    assert_eq!(first.uid, keyed_task_uid(&key));
    let again = task_of(tasks_add(&agent, &gate, &add, Some(&key)).unwrap());
    assert_eq!(again.uid, first.uid);
    // Another title with the same key is refused.
    let other = TaskAdd {
        title: "Something else".into(),
        ..add.clone()
    };
    assert_eq!(
        failed(tasks_add(&agent, &gate, &other, Some(&key)).unwrap_err()).0,
        Failure::KeyReused
    );
    // Another request with the same key, the title alone the same.
    let notes = TaskAdd {
        notes: Some("Before June".into()),
        ..add.clone()
    };
    assert_eq!(
        failed(tasks_add(&agent, &gate, &notes, Some(&key)).unwrap_err()).0,
        Failure::KeyReused
    );
    // Remembered by the UID it was saved under, the key itself never kept.
    let kept = remembered_task(agent.store(), &first.uid).unwrap();
    assert_eq!(kept.uid, first.uid);
    assert!(
        !agent
            .store()
            .preference("automation_task_keys")
            .unwrap()
            .contains(&key)
    );
    assert_eq!(server_thread.join().unwrap().len(), 1);
    assert_ne!(keyed_task_uid("a"), keyed_task_uid("b"));
    assert_ne!(keyed_task_uid("a"), keyed_uid("a"));
}

#[test]
fn a_task_is_completed_once_and_only_where_programs_may_write() {
    let (port, server_thread) = crate::sync::dav::test_server(1, |method, _, _| match method {
        "PUT" => ("204 No Content", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    office(&agent, port);
    let complete = |uid: &str| Request::TasksComplete(TaskRequest { uid: uid.into() });
    // The dry run gives it as it is.
    let Reply::DryRun { task: Some(t), .. } = agent.dry(complete("bill@x")) else {
        panic!("a dry run");
    };
    assert_eq!(
        (t.uid.as_str(), t.status.as_str()),
        ("bill@x", "not_started")
    );
    assert_eq!(agent.changes(), 0);
    let Reply::TaskCompleted { task, already } = agent.ask(complete("bill@x")) else {
        panic!("completed");
    };
    assert!(!already);
    assert_eq!(
        (task.uid.as_str(), task.status.as_str()),
        ("bill@x", "completed")
    );
    assert!(task.completed_at.is_some());
    assert_eq!(agent.changes(), 1);
    let seen = server_thread.join().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].2.contains("STATUS:COMPLETED"), "{}", seen[0].2);
    // It's in the Completed history now, and done once.
    let done = list_tasks(
        &agent,
        TasksListRequest {
            completed: true,
            ..TasksListRequest::default()
        },
    );
    assert_eq!(uids(&done)[0], "bill@x");
    let Reply::TaskCompleted { already, .. } = agent.ask(complete("bill@x")) else {
        panic!("completed");
    };
    assert!(already);
    assert_eq!(agent.changes(), 1);
    // A read-only list's task, and one that isn't there.
    assert_eq!(
        failed(agent.ask(complete("book@x"))),
        (Failure::ReadOnly, "Shared".into())
    );
    assert_eq!(
        failed(agent.ask(complete("nothing@x"))),
        (Failure::NoSuchTask, "nothing@x".into())
    );
    agent.set_scope(Scope::ReadBody);
    assert_eq!(
        failed(agent.ask(complete("call@x"))),
        (Failure::Scope, "pim_write".into())
    );
}

/// A message asking for two things, in an account programs see.
fn deal(agent: &Agent) -> Mail {
    let mut a = Account::new(Provider::Gmail);
    a.email = "ana@work.example".into();
    agent.store().save_account(&a).unwrap();
    let m = Mail {
        id: "m1".into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "Bo <bo@example.org>".into(),
        sender: "Bo".into(),
        subject: "Deal".into(),
        message_id: "<deal/7@example.org>".into(),
        body: crate::manage::model::OptText::from(Some(
            "Hi Ana,\n\nCould you send the signed contract by Friday? ASAP: please call the \
             notary.\n\nBo"
                .into(),
        )),
        date: at("2026-12-01T10:00:00Z"),
        ..Mail::default()
    };
    agent
        .store()
        .save_messages(std::slice::from_ref(&m))
        .unwrap();
    m
}

fn action_tasks_of(reply: Reply) -> (Vec<ActionItemInfo>, ActionTasks) {
    match reply {
        Reply::ActionItems {
            items,
            tasks: Some(tasks),
            untrusted_content,
            ..
        } => {
            assert!(untrusted_content);
            (items, *tasks)
        }
        other => panic!("action items: {other:?}"),
    }
}

#[test]
fn action_items_become_tasks_once() {
    let (port, server_thread) = crate::sync::dav::test_server(2, |method, _, _| match method {
        "PUT" => ("201 Created", String::new()),
        _ => ("404 Not Found", String::new()),
    });
    let agent = Agent::new();
    let (_, errands, _) = office(&agent, port);
    deal(&agent);
    let asked = ActionItemsRequest {
        id: "m1".into(),
        add_tasks: true,
        list: Some("Errands".into()),
    };
    // The dry run gives the tasks that would be added.
    let Reply::DryRun {
        tasks: Some(planned),
        ..
    } = agent.dry(Request::ActionItemsExtract(asked.clone()))
    else {
        panic!("a dry run");
    };
    assert_eq!((planned.added.len(), planned.already), (2, 0));
    assert!(planned.added.iter().all(|t| t.uid.is_empty()));
    assert_eq!(planned.list, errands.href);
    assert_eq!(agent.changes(), 0);
    let (items, added) = action_tasks_of(agent.ask(Request::ActionItemsExtract(asked.clone())));
    assert_eq!(items.len(), 2);
    assert_eq!(
        (added.added.len(), added.already, added.not_added),
        (2, 0, 0)
    );
    assert!(added.failed.is_none());
    assert_eq!(added.list_name, "Errands");
    let contract = &added.added[0];
    assert!(
        contract.title.to_lowercase().contains("signed contract"),
        "{contract:?}"
    );
    assert_eq!(contract.url, "mid:deal%2F7@example.org");
    assert!(contract.all_day && contract.due.is_some());
    // "ASAP": high priority.
    assert_eq!(added.added[1].priority, 1);
    assert_eq!(agent.changes(), 1);
    // Asked again, nothing is added twice.
    let (_, again) = action_tasks_of(agent.ask(Request::ActionItemsExtract(asked.clone())));
    assert_eq!((again.added.len(), again.already), (0, 2));
    assert_eq!(agent.changes(), 1);
    assert_eq!(server_thread.join().unwrap().len(), 2);
    // Adding them needs Read, draft and calendars; reading them doesn't.
    agent.set_scope(Scope::ReadBody);
    assert_eq!(
        failed(agent.ask(Request::ActionItemsExtract(asked.clone()))),
        (Failure::Scope, "pim_write".into())
    );
    assert_eq!(
        failed(agent.dry(Request::ActionItemsExtract(asked))),
        (Failure::Scope, "pim_write".into())
    );
    let Reply::ActionItems { tasks, .. } =
        agent.ask(Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            ..ActionItemsRequest::default()
        }))
    else {
        panic!("action items");
    };
    assert!(tasks.is_none());
}

#[test]
fn action_items_keep_to_lists_programs_may_write() {
    let agent = Agent::new();
    office(&agent, 1);
    deal(&agent);
    let asked = |list: Option<&str>| {
        Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            add_tasks: true,
            list: list.map(str::to_owned),
        })
    };
    assert_eq!(
        failed(agent.dry(asked(Some("Shared")))),
        (Failure::ReadOnly, "Shared".into())
    );
    assert_eq!(
        failed(agent.dry(asked(Some("Garden")))).0,
        Failure::NoSuchTaskList
    );
    assert_eq!(
        failed(agent.dry(Request::ActionItemsExtract(ActionItemsRequest {
            id: "nothing".into(),
            add_tasks: true,
            list: None,
        })))
        .0,
        Failure::NoSuchMessage
    );
    // A list without add_tasks isn't a request.
    assert_eq!(
        failed(agent.ask(Request::ActionItemsExtract(ActionItemsRequest {
            id: "m1".into(),
            add_tasks: false,
            list: Some("Errands".into()),
        }))),
        (Failure::BadRequest, "list".into())
    );
    // Asked to add tasks, it changes something: an idempotency key keeps it.
    assert!(asked(None).changes_something());
    assert_eq!(asked(None).scope(), Scope::PimWrite);
    assert_eq!(
        Request::ActionItemsExtract(ActionItemsRequest::default()).scope(),
        Scope::ReadBody
    );
}

/// A service that names its tasks itself (To Do, Google Tasks, Exchange)
/// saves a task under its own UID: the key finds it by the UID remembered,
/// in any process, and never makes it twice.
#[test]
fn a_key_finds_a_task_its_service_named() {
    let agent = Agent::new();
    office(&agent, 1);
    let gate = agent.gate();
    let add = TaskAdd {
        title: "Call the notary".into(),
        list: Some("Errands".into()),
        ..TaskAdd::default()
    };
    let checked = |t: &TaskAdd| match Request::TasksAdd(t.clone()).checked() {
        Ok(Request::TasksAdd(t)) => t,
        other => panic!("{other:?}"),
    };
    let key = "job-7";
    let keyed = keyed_task_uid(key);
    // As the first time left it: the service called it call@x.
    remember_task(
        agent.store(),
        KeyedTask {
            key: keyed.clone(),
            uid: "call@x".into(),
            request: request_fingerprint(&checked(&add)),
            at: chrono::Utc::now().timestamp(),
        },
    )
    .unwrap();
    // No server is asked (none listens on port 1).
    let Reply::TaskAdded { task } = tasks_add(&agent, &gate, &checked(&add), Some(key)).unwrap()
    else {
        panic!("a task");
    };
    assert_eq!(task.uid, "call@x");
    assert_eq!(agent.changes(), 0);
    // Through `answer` too, as the command line asks.
    let Reply::TaskAdded { task } = answer(
        &agent,
        Asked {
            idempotency_key: Some(key.into()),
            ..Asked::new(Request::TasksAdd(add.clone()))
        },
    ) else {
        panic!("a task");
    };
    assert_eq!(task.uid, "call@x");
    // Another request with the key is refused.
    let other = TaskAdd {
        priority: Some(1),
        ..add.clone()
    };
    assert_eq!(
        failed(tasks_add(&agent, &gate, &checked(&other), Some(key)).unwrap_err()).0,
        Failure::KeyReused
    );
    // Its task gone since: said so, not made again.
    remember_task(
        agent.store(),
        KeyedTask {
            key: keyed_task_uid("job-8"),
            uid: "gone@x".into(),
            request: request_fingerprint(&checked(&add)),
            at: chrono::Utc::now().timestamp(),
        },
    )
    .unwrap();
    assert_eq!(
        failed(tasks_add(&agent, &gate, &checked(&add), Some("job-8")).unwrap_err()),
        (Failure::NoSuchTask, "gone@x".into())
    );
    assert_eq!(agent.changes(), 0);
}

#[test]
fn keys_remembered_are_bounded() {
    let agent = Agent::new();
    let now = chrono::Utc::now().timestamp();
    let made = |i: usize, at: i64| KeyedTask {
        key: format!("k{i}"),
        uid: format!("u{i}"),
        request: "f".into(),
        at,
    };
    // Past how long they're kept: forgotten.
    remember_task(agent.store(), made(0, now - TASK_KEYS_FOR - 10)).unwrap();
    assert!(remembered_task(agent.store(), "k0").is_none());
    for i in 1..=MAX_TASK_KEYS + 5 {
        remember_task(agent.store(), made(i, now)).unwrap();
    }
    assert!(remembered_task(agent.store(), "k1").is_none());
    assert!(remembered_task(agent.store(), &format!("k{}", MAX_TASK_KEYS + 5)).is_some());
    let kept: Vec<KeyedTask> =
        serde_json::from_str(&agent.store().preference("automation_task_keys").unwrap()).unwrap();
    assert_eq!(kept.len(), MAX_TASK_KEYS);
    // Asked again with a key, the newest replaces it, once.
    remember_task(agent.store(), made(3, now)).unwrap();
    remember_task(agent.store(), made(3, now)).unwrap();
    let kept: Vec<KeyedTask> =
        serde_json::from_str(&agent.store().preference("automation_task_keys").unwrap()).unwrap();
    assert_eq!(kept.iter().filter(|k| k.key == "k3").count(), 1);
    assert_eq!(kept[0].key, "k3");
}
