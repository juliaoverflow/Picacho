//! Tasks for other programs (`picacho tasks list`, `tasks add`, `tasks
//! complete`, and `picacho action-items extract --add-tasks`): every
//! calendar source's task lists as the Tasks view has them, read from the
//! store (nothing is fetched to list them), and tasks written through the
//! answering process's `Backend`, which takes them to their server as the
//! Tasks view does.
//!
//! What programs reach keeps to the request's `Gate`: a source signed in
//! as an account programs don't see is left out with its lists and tasks,
//! and what a zero-access list's tasks say (Proton, Pinal Mail) is never
//! given (`BodyStatus::KeptInMemory`: their due dates and status alone).
//! Listing needs `read_body` (a task made from mail holds what its sender
//! wrote) and isn't answered while Picacho is locked; titles and notes have
//! sign-in codes and secrets hidden (`Guard`), and the page says
//! `untrusted_content`.
//!
//! Writing needs `pim_write` and isn't done while Picacho is locked: a task
//! added goes to a list programs may write (the one named, its parent's
//! for a subtask, else where new tasks go), and only such a list's tasks
//! are completed (`Failure::ReadOnly` otherwise). Nothing is deleted: a
//! task done goes to the Completed history, from which the window opens it
//! again. A dry run checks all of it and gives the task as it would be
//! saved (`Reply::DryRun::task`).
//!
//! A conversation's action items (`intelligence::read_action_items`) are
//! added as tasks with `add_tasks`, which needs `pim_write` as well as
//! reading the conversation: each that isn't a task yet (the same name
//! linking to the same message, still to do or done lately, in any list:
//! `Backend::plan_action_items`) becomes one, so asking again adds nothing
//! twice. A dry run gives the tasks that would be added.
//!
//! An idempotency key keeps a new task from being made twice beyond what
//! `Replays` remembers (which is the process's): the task's UID is made
//! from the key (`keyed_task_uid`) where its list keeps the UIDs it's
//! given (CalDAV, JMAP), and the UID it was saved under is remembered with
//! a fingerprint of the request (`KeyedTask`, the `automation_task_keys`
//! preference: at most `MAX_TASK_KEYS`, for `TASK_KEYS_FOR`), so a To Do,
//! Google Tasks or Exchange task, whose service names it, is found again
//! too. Asking again in another process gives the task made the first
//! time; another request with the same key is refused
//! (`Failure::KeyReused`), and one whose task is gone since is
//! `Failure::NoSuchTask`, never made twice.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::calendars::{
    backend_of, local_text, pim_read_allowed, shown_line, shown_text, source_seen,
};
use super::extracts::page_of;
use super::intelligence::read_action_items;
use super::*;
use crate::manage::backend::Backend;
use crate::manage::backend::calendar::tasks::{
    self as domain, Due as TaskDue, TaskDraft, TaskStatus,
};
use crate::sync::caldav::{self, Stored};
use crate::sync::ical::Event;
use std::collections::{HashMap, HashSet};

fn internal(e: anyhow::Error) -> Reply {
    Reply::failed(Failure::Internal, format!("{e:#}"))
}

/// Whether tasks may be written now: within `gate`'s tier (`pim_write`),
/// and not while Picacho is locked.
fn writing_allowed(store: &Store, gate: &Gate) -> Result<(), Reply> {
    pim_read_allowed(store, gate, Scope::PimWrite)
}

/// A task list programs see.
#[derive(Clone, Debug, Default)]
struct TaskList {
    href: String,
    name: String,
    /// Its calendar source's id.
    source: String,
    /// The account or server it's on (`calendar_source_label`).
    label: String,
    /// Programs may add tasks to it and complete its tasks: one a new task
    /// can go to (`Backend::task_list_choices`).
    writable: bool,
    /// Kept end-to-end encrypted: what its tasks say isn't given.
    zero_access: bool,
}

/// The task lists programs see whose tasks' text they may read (not kept
/// end-to-end encrypted), by href.
pub(super) fn readable_lists(backend: &Backend, gate: &Gate) -> HashSet<String> {
    seen(backend, gate)
        .lists
        .into_iter()
        .filter(|l| !l.zero_access)
        .map(|l| l.href)
        .collect()
}

/// The task lists and tasks programs see: every calendar source's but
/// those of a source signed in as an account the gate doesn't see (and
/// feeds, which have none).
#[derive(Default)]
struct Seen {
    lists: Vec<TaskList>,
    /// Lists by href (`lists`' index).
    by_href: HashMap<String, usize>,
    /// Tasks still to do.
    open: Vec<Stored>,
    /// Tasks done lately, newest first.
    done: Vec<Stored>,
}

impl Seen {
    /// The list `href` is, if programs see it.
    fn list(&self, href: &str) -> Option<&TaskList> {
        self.by_href.get(href).map(|&i| &self.lists[i])
    }

    /// The open task programs see with UID `uid`.
    fn open_task(&self, uid: &str) -> Option<&Stored> {
        self.open.iter().find(|t| t.event.uid == uid)
    }

    /// The task done lately programs see with UID `uid`.
    fn done_task(&self, uid: &str) -> Option<&Stored> {
        self.done.iter().find(|t| t.event.uid == uid)
    }

    /// Adds `list` from a source, once.
    fn add_list(&mut self, list: TaskList) {
        if !self.by_href.contains_key(&list.href) {
            self.by_href.insert(list.href.clone(), self.lists.len());
            self.lists.push(list);
        }
    }
}

/// What programs see of the task lists and tasks (`Seen`).
fn seen(backend: &Backend, gate: &Gate) -> Seen {
    let takes_tasks =
        |c: &caldav::Calendar| c.components.is_empty() || c.components.iter().any(|k| k == "VTODO");
    let mut out = Seen::default();
    for id in backend.calendar_source_ids() {
        let Some((server, lists, calendars, choices, open, done)) =
            backend.in_calendar_source(&id, || {
                let server = backend.calendar_server()?;
                Some((
                    server,
                    backend.task_lists(),
                    backend.calendars(),
                    backend.task_list_choices(),
                    backend.calendar_tasks(),
                    backend.completed_tasks(),
                ))
            })
        else {
            continue;
        };
        if server.feed || !source_seen(gate, &server) {
            continue;
        }
        let label = backend.calendar_source_label(&id);
        let zero_access = !server.proton_account.is_empty() || !server.pinal_account.is_empty();
        let writable: HashSet<String> = choices.into_iter().map(|c| c.href).collect();
        let list = |href: String, name: String| TaskList {
            writable: writable.contains(&href),
            href,
            name,
            source: id.clone(),
            label: label.clone(),
            zero_access,
        };
        for l in lists
            .into_iter()
            .chain(calendars.into_iter().filter(takes_tasks))
        {
            out.add_list(list(l.href, l.name));
        }
        // A task in a list not listed (read before its list was): known by
        // its href alone.
        for t in open.iter().chain(&done) {
            if !out.by_href.contains_key(&t.calendar) {
                out.add_list(list(t.calendar.clone(), String::new()));
            }
        }
        out.open.extend(open);
        out.done.extend(done);
    }
    out.done
        .sort_by_key(|t| std::cmp::Reverse(t.event.completed_at));
    out
}

/// The list `key` names among those programs see: by id, else by name
/// (case aside) where one list has it.
fn named_list<'a>(seen: &'a Seen, key: &str) -> Result<&'a TaskList, Reply> {
    let key = key.trim();
    if let Some(l) = seen.list(key) {
        return Ok(l);
    }
    let lower = key.to_lowercase();
    let mut by_name = seen
        .lists
        .iter()
        .filter(|l| !l.name.trim().is_empty() && l.name.trim().to_lowercase() == lower);
    match (by_name.next(), by_name.next()) {
        (Some(l), None) => Ok(l),
        (Some(_), Some(_)) => Err(Reply::failed(Failure::BadRequest, "list")),
        (None, _) => Err(Reply::failed(Failure::NoSuchTaskList, clean(key))),
    }
}

/// `l`, if programs may write it; otherwise the refusal naming it.
fn writable(l: &TaskList) -> Result<&TaskList, Reply> {
    if l.writable {
        Ok(l)
    } else {
        Err(Reply::failed(
            Failure::ReadOnly,
            shown_line(
                if l.name.is_empty() { &l.href } else { &l.name },
                MAX_TASK_FIELD_CHARS,
            ),
        ))
    }
}

/// The list a new task goes to: the one `key` names (programs may write
/// it), else its parent's (`parent`), else where new tasks go
/// (`Backend::default_task_list`) where programs may write it, else the
/// first they may write in the source new events go to, else the first
/// they may write anywhere. A subtask's list is its parent's.
fn target_list<'a>(
    backend: &Backend,
    seen: &'a Seen,
    key: Option<&str>,
    parent: Option<&Stored>,
) -> Result<&'a TaskList, Reply> {
    if let Some(key) = key {
        let l = writable(named_list(seen, key)?)?;
        if parent.is_some_and(|p| p.calendar != l.href) {
            return Err(Reply::failed(Failure::BadRequest, "parent"));
        }
        return Ok(l);
    }
    if let Some(p) = parent {
        let missing = || Reply::failed(Failure::NoSuchTaskList, "");
        return writable(seen.list(&p.calendar).ok_or_else(missing)?);
    }
    if let Some(l) = backend
        .default_task_list()
        .and_then(|href| seen.list(&href))
        .filter(|l| l.writable)
    {
        return Ok(l);
    }
    let source = backend.default_calendar_source();
    seen.lists
        .iter()
        .find(|l| l.writable && l.source == source)
        .or_else(|| seen.lists.iter().find(|l| l.writable))
        .ok_or_else(|| Reply::failed(Failure::NoSuchTaskList, ""))
}

/// A task's status as programs read it.
fn status_name(e: &Event) -> &'static str {
    match TaskStatus::of(e) {
        TaskStatus::NotStarted => "not_started",
        TaskStatus::InProgress => "in_progress",
        TaskStatus::Waiting => "waiting",
        TaskStatus::Failed => "failed",
        TaskStatus::Completed => "completed",
    }
}

/// When task `e` is due on `today`, as `DueFilter` names it.
fn due_of(e: &Event, today: chrono::NaiveDate) -> DueFilter {
    match TaskDue::of(e, today) {
        TaskDue::Overdue => DueFilter::Overdue,
        TaskDue::Today => DueFilter::Today,
        TaskDue::Upcoming => DueFilter::Upcoming,
        TaskDue::Someday => DueFilter::Someday,
    }
}

/// What turns tasks into what programs read: the `Guard`.
struct Shower {
    guard: Guard,
}

impl Shower {
    fn new(store: &Store, gate: &Gate) -> Self {
        Self {
            guard: Guard::new(store, gate),
        }
    }

    /// Task `t`, in list `list` (where programs see it), as programs read
    /// it.
    fn show(&self, t: &Stored, list: Option<&TaskList>) -> TaskInfo {
        let e = &t.event;
        let due = (e.start != 0).then_some(e.start);
        let mut info = TaskInfo {
            uid: clean(&e.uid).chars().take(MAX_TASK_UID).collect(),
            list: clean(&t.calendar),
            list_name: list
                .map(|l| shown_line(&l.name, MAX_TASK_FIELD_CHARS))
                .unwrap_or_default(),
            account: list
                .map(|l| shown_line(&l.label, MAX_TASK_FIELD_CHARS))
                .unwrap_or_default(),
            due,
            due_local: due.map(|at| local_text(at, e.all_day)).unwrap_or_default(),
            all_day: e.all_day && due.is_some(),
            priority: e.priority.min(9),
            parent: clean(&e.parent).chars().take(MAX_TASK_UID).collect(),
            status: status_name(e).to_owned(),
            completed_at: (e.completed && e.completed_at != 0).then_some(e.completed_at),
            repeats: !e.recurrence.trim().is_empty(),
            writable: list.is_some_and(|l| l.writable),
            ..TaskInfo::default()
        };
        if list.is_some_and(|l| l.zero_access) {
            info.content_status = BodyStatus::KeptInMemory;
            return info;
        }
        let (title, notes) = self.guard.hide(&e.summary, &e.description);
        info.title = shown_line(&title, MAX_TASK_FIELD_CHARS);
        info.notes = shown_text(&notes, MAX_TASK_NOTES_CHARS);
        info.tags = e
            .categories
            .iter()
            .take(MAX_TASK_TAGS)
            .map(|tag| shown_line(&self.guard.hide("", tag).1, MAX_TASK_FIELD_CHARS))
            .filter(|tag| !tag.is_empty())
            .collect();
        info.url = shown_line(&e.url, MAX_TASK_FIELD_CHARS);
        info
    }

    /// `t` as programs read it, its list looked up among those they see.
    fn show_seen(&self, t: &Stored, seen: &Seen) -> TaskInfo {
        self.show(t, seen.list(&t.calendar))
    }

    /// The task `draft` would make in list `list`, as programs read it
    /// (no UID yet).
    fn show_planned(&self, draft: &TaskDraft, list: &TaskList) -> TaskInfo {
        let planned = Stored {
            event: draft.to_event(),
            calendar: list.href.clone(),
            ..Default::default()
        };
        self.show(&planned, Some(list))
    }
}

/// The tasks programs see, still to do (soonest due first, each subtask
/// after its parent) or done lately (newest first), a page at a time.
pub fn tasks_list(host: &dyn Host, gate: &Gate, asked: &TasksListRequest) -> Result<Reply, Reply> {
    let store = host.store();
    pim_read_allowed(store, gate, TASKS_LIST.scope)?;
    let backend = backend_of(host)?;
    let start = asked.start()?;
    let seen = seen(backend, gate);
    let only = match asked.list.as_deref() {
        Some(key) => Some(named_list(&seen, key)?.href.clone()),
        None => None,
    };
    let today = chrono::Local::now().date_naive();
    let keep = |t: &&Stored| {
        only.as_deref().is_none_or(|href| t.calendar == href)
            && asked.due.is_none_or(|d| due_of(&t.event, today) == d)
    };
    let tasks: Vec<Stored> = if asked.completed {
        seen.done.iter().filter(keep).cloned().collect()
    } else {
        // In the Tasks view's order: its subtasks after each task.
        let open: Vec<Stored> = seen.open.iter().filter(keep).cloned().collect();
        domain::ordered(open).into_iter().map(|(t, _)| t).collect()
    };
    let shower = Shower::new(store, gate);
    let (page, next_cursor, has_more) = page_of(
        &tasks,
        &start,
        asked.limit,
        TASKS_LIST.command,
        &asked.fingerprint(),
        |t| shower.show_seen(t, &seen),
    );
    Ok(Reply::Tasks {
        tasks: page,
        total: tasks.len(),
        next_cursor,
        has_more,
        untrusted_content: true,
    })
}

/// The UID of the task a new task's idempotency key `key` makes: the same
/// for the same key, in any process.
pub fn keyed_task_uid(key: &str) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    hasher.update(b"picacho tasks_add\n");
    hasher.update(key.as_bytes());
    let hex: String = hasher.finalize()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("picacho-task-{hex}@picacho")
}

/// The due time `text` writes (`parse_when`, here): a date is that day
/// alone, at midnight UTC as tasks keep it. Refused (`bad_request` `due`)
/// unless it's within `MAX_EVENT_AHEAD` of `now`.
fn due_time(text: &str, now: i64) -> Result<(i64, bool), Reply> {
    let bad = || Reply::failed(Failure::BadRequest, "due");
    let (at, all_day) = match parse_when(text, None).ok_or_else(bad)? {
        When::At(at) => (at, false),
        When::Day(day) => (
            day.and_hms_opt(0, 0, 0)
                .ok_or_else(bad)?
                .and_utc()
                .timestamp(),
            true,
        ),
    };
    if at == 0 || (at - now).abs() > MAX_EVENT_AHEAD {
        return Err(bad());
    }
    Ok((at, all_day))
}

/// What `tasks_add` would write: what programs see, where it goes, and
/// the task.
struct PlannedAdd {
    seen: Seen,
    /// Where it goes (`seen.lists`' index).
    target: usize,
    draft: TaskDraft,
}

/// Where `asked` goes and the task it makes, checked as saving it checks:
/// a list programs see and may write, a parent among the tasks still to
/// do they see, and a due time within reach.
fn plan_add(host: &dyn Host, gate: &Gate, asked: &TaskAdd) -> Result<PlannedAdd, Reply> {
    writing_allowed(host.store(), gate)?;
    let backend = backend_of(host)?;
    let seen = seen(backend, gate);
    let parent = match asked.parent.as_deref() {
        Some(uid) => Some(
            seen.open_task(uid)
                .ok_or_else(|| Reply::failed(Failure::NoSuchTask, clean(uid)))?,
        ),
        None => None,
    };
    let target = target_list(backend, &seen, asked.list.as_deref(), parent)?;
    let (due, all_day) = match asked.due.as_deref() {
        Some(text) => due_time(text, chrono::Utc::now().timestamp())?,
        None => (0, false),
    };
    let draft = TaskDraft {
        summary: asked.title.trim().to_owned(),
        // Line breaks and tabs alone of the control characters.
        notes: asked.notes.as_deref().map(clean_text).unwrap_or_default(),
        due,
        all_day,
        priority: asked.priority.unwrap_or(0).min(9),
        tags: asked.tags.clone(),
        parent: parent.map(|p| p.event.uid.clone()).unwrap_or_default(),
        list: target.href.clone(),
        ..TaskDraft::default()
    };
    let target = seen.by_href[&target.href];
    Ok(PlannedAdd {
        seen,
        target,
        draft,
    })
}

/// A new task, as `asked` says, in a list programs may write; with an
/// idempotency key (`key`), named after it, or the one made with it
/// already given again.
pub fn tasks_add(
    host: &dyn Host,
    gate: &Gate,
    asked: &TaskAdd,
    key: Option<&str>,
) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let PlannedAdd {
        seen,
        target,
        draft,
    } = plan_add(host, gate, asked)?;
    let shower = Shower::new(store, gate);
    let uid = key.map(keyed_task_uid);
    let fingerprint = request_fingerprint(asked);
    if let Some(uid) = uid.as_deref() {
        // The task the key made, as remembered: found by the UID its
        // service gave it, whichever service named it.
        if let Some(made) = remembered_task(store, uid) {
            if made.request != fingerprint {
                return Err(Reply::failed(Failure::KeyReused, ""));
            }
            if let Some(t) = seen
                .open_task(&made.uid)
                .or_else(|| seen.done_task(&made.uid))
            {
                return Ok(Reply::TaskAdded {
                    task: Box::new(shower.show_seen(t, &seen)),
                });
            }
            // Where programs no longer see it, or gone since (deleted, or
            // done before what the history keeps): never made again.
            return Err(if exists_anywhere(backend, &made.uid) {
                Reply::failed(Failure::KeyReused, "")
            } else {
                Reply::failed(Failure::NoSuchTask, clean(&made.uid))
            });
        }
        // Made with the key before it was remembered (or forgotten since):
        // a list keeping the UIDs it's given has it by the keyed UID.
        if let Some(made) = seen.open_task(uid).or_else(|| seen.done_task(uid)) {
            if made.event.summary.trim() != draft.summary {
                return Err(Reply::failed(Failure::KeyReused, ""));
            }
            return Ok(Reply::TaskAdded {
                task: Box::new(shower.show_seen(made, &seen)),
            });
        }
        if exists_anywhere(backend, uid) {
            return Err(Reply::failed(Failure::KeyReused, ""));
        }
    }
    let list = &seen.lists[target];
    let saved = backend
        .in_calendar_source(&list.source, || {
            backend.add_task_draft_as(&draft, uid.as_deref())
        })
        .map_err(internal)?;
    if let Some(uid) = uid.as_deref() {
        // Best effort: the task is saved, and failing now would have the
        // program ask again and make a second one.
        let _ = remember_task(
            store,
            KeyedTask {
                key: uid.to_owned(),
                uid: saved.event.uid.clone(),
                request: fingerprint,
                at: chrono::Utc::now().timestamp(),
            },
        );
    }
    host.calendar_changed();
    Ok(Reply::TaskAdded {
        task: Box::new(shower.show(&saved, Some(list))),
    })
}

/// The preference holding the tasks idempotency keys made (`KeyedTask`),
/// as JSON.
const TASK_KEYS: &str = "automation_task_keys";
/// The most tasks made with keys remembered: older ones are forgotten.
pub const MAX_TASK_KEYS: usize = 500;
/// How long a task made with a key is remembered, in seconds.
pub const TASK_KEYS_FOR: i64 = 90 * 86_400;
/// The longest list of them read, in bytes: anything longer wasn't
/// written by Picacho.
const MAX_TASK_KEYS_BYTES: usize = 512 * 1024;

/// Read-modify-write of `TASK_KEYS` within this process (only one Picacho
/// answers for a profile at a time).
static TASK_KEYS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A task an idempotency key made: the UID its service gave it, which a
/// To Do, Google Tasks or Exchange list chooses itself.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct KeyedTask {
    /// The key's `keyed_task_uid` (never the key itself).
    pub key: String,
    pub uid: String,
    /// The request's fingerprint (`request_fingerprint`).
    pub request: String,
    /// When it was made (Unix seconds).
    pub at: i64,
}

/// The fingerprint of a new task's request: the first 8 bytes of the
/// SHA-256 of its JSON (checked, so as saved), in hex.
fn request_fingerprint(asked: &TaskAdd) -> String {
    use sha2::Digest as _;
    let json = serde_json::to_vec(asked).unwrap_or_default();
    sha2::Sha256::digest(&json)[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The tasks keys made, as remembered (none when unreadable or too long).
fn remembered(store: &Store) -> Vec<KeyedTask> {
    store
        .preference(TASK_KEYS)
        .filter(|j| j.len() <= MAX_TASK_KEYS_BYTES)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

/// The task the key whose `keyed_task_uid` is `key` made, if remembered
/// and not past `TASK_KEYS_FOR`.
pub(super) fn remembered_task(store: &Store, key: &str) -> Option<KeyedTask> {
    let since = chrono::Utc::now().timestamp() - TASK_KEYS_FOR;
    remembered(store)
        .into_iter()
        .find(|k| k.key == key && k.at > since)
}

/// Remembers `made`, newest first, the oldest forgotten past
/// `MAX_TASK_KEYS` or `TASK_KEYS_FOR`.
pub(super) fn remember_task(store: &Store, made: KeyedTask) -> anyhow::Result<()> {
    let _held = TASK_KEYS_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let since = made.at - TASK_KEYS_FOR;
    let mut kept = remembered(store);
    kept.retain(|k| k.key != made.key && k.at > since);
    kept.insert(0, made);
    kept.truncate(MAX_TASK_KEYS);
    store.set_preference(TASK_KEYS, &serde_json::to_string(&kept)?)
}

/// Whether any source has task `uid`, still to do or done lately, whether
/// programs see it or not.
fn exists_anywhere(backend: &Backend, uid: &str) -> bool {
    backend
        .calendar_tasks()
        .iter()
        .chain(backend.completed_tasks().iter())
        .any(|t| t.event.uid == uid)
}

/// The task `tasks_complete` names: still to do (in a list programs may
/// write), or done already.
enum ToComplete {
    Open(Stored),
    Done(Stored),
}

/// The task `asked.uid` names among those programs see, checked as
/// completing it checks: one still to do must be in a list programs may
/// write.
fn plan_complete(
    host: &dyn Host,
    gate: &Gate,
    asked: &TaskRequest,
) -> Result<(Seen, ToComplete), Reply> {
    writing_allowed(host.store(), gate)?;
    let backend = backend_of(host)?;
    let seen = seen(backend, gate);
    if let Some(t) = seen.open_task(&asked.uid) {
        let missing = || Reply::failed(Failure::NoSuchTaskList, "");
        writable(seen.list(&t.calendar).ok_or_else(missing)?)?;
        let t = t.clone();
        return Ok((seen, ToComplete::Open(t)));
    }
    if let Some(t) = seen.done_task(&asked.uid) {
        let t = t.clone();
        return Ok((seen, ToComplete::Done(t)));
    }
    Err(Reply::failed(Failure::NoSuchTask, clean(&asked.uid)))
}

/// Task `asked.uid` marked done, on its server as the Tasks view does it:
/// into the Completed history, or, a repeating one, on to its next time.
/// One done already is given as it is.
pub fn tasks_complete(host: &dyn Host, gate: &Gate, asked: &TaskRequest) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let (seen, found) = plan_complete(host, gate, asked)?;
    let shower = Shower::new(store, gate);
    let open = match found {
        ToComplete::Done(t) => {
            return Ok(Reply::TaskCompleted {
                task: Box::new(shower.show_seen(&t, &seen)),
                already: true,
            });
        }
        ToComplete::Open(t) => t,
    };
    let list = seen.list(&open.calendar).cloned().unwrap_or_default();
    backend
        .in_calendar_source(&list.source, || backend.complete_task(&asked.uid, true))
        .map_err(internal)?;
    host.calendar_changed();
    // As it is now: on to its next time, else in the history.
    let now = backend.in_calendar_source(&list.source, || {
        backend
            .calendar_tasks()
            .into_iter()
            .chain(backend.completed_tasks())
            .find(|t| t.event.uid == asked.uid)
    });
    let task = now.unwrap_or_else(|| {
        let mut done = open;
        done.event.completed = true;
        done.event.status = "COMPLETED".into();
        done
    });
    Ok(Reply::TaskCompleted {
        task: Box::new(shower.show(&task, Some(&list))),
        already: false,
    })
}

/// What adding a conversation's action items as tasks would write.
struct PlannedTasks {
    read: intelligence::ReadItems,
    list: TaskList,
    planned: domain::PlannedItems,
}

/// The conversation's action items `asked` reads, where they'd go and the
/// tasks they'd add, checked as adding them checks: reading the
/// conversation as `action_items_extract` does, writing tasks, and a list
/// programs may write.
fn plan_items(
    host: &dyn Host,
    gate: &Gate,
    asked: &ActionItemsRequest,
) -> Result<PlannedTasks, Reply> {
    let store = host.store();
    writing_allowed(store, gate)?;
    let backend = backend_of(host)?;
    let read = read_action_items(store, gate, &asked.id)?;
    let seen = seen(backend, gate);
    let list = target_list(backend, &seen, asked.list.as_deref(), None)?.clone();
    // Tasks already there are looked for in every list, so none is made
    // twice.
    let planned = backend.plan_action_items(&read.items, &list.href);
    Ok(PlannedTasks {
        read,
        list,
        planned,
    })
}

/// The deadlines and action items in the conversation message `asked.id`
/// is in (`action_items_extract`), each that isn't a task yet added as one
/// to the list `asked.list` names (where new tasks go unless it names
/// one), linking back to its message. Stops at the first the server
/// refuses: what was added is given, with why (`ActionTasks::failed`).
pub fn action_items_add_tasks(
    host: &dyn Host,
    gate: &Gate,
    asked: &ActionItemsRequest,
) -> Result<Reply, Reply> {
    let store = host.store();
    let backend = backend_of(host)?;
    let PlannedTasks {
        read,
        list,
        planned,
    } = plan_items(host, gate, asked)?;
    let shower = Shower::new(store, gate);
    let wanted = planned.drafts.len();
    let added = if wanted == 0 {
        domain::AddedItems {
            already: planned.already,
            ..domain::AddedItems::default()
        }
    } else {
        backend
            .in_calendar_source(&list.source, || backend.add_planned_items(planned))
            .map_err(internal)?
    };
    if !added.added.is_empty() {
        host.calendar_changed();
    }
    let tasks = ActionTasks {
        list: clean(&list.href),
        list_name: shown_line(&list.name, MAX_TASK_FIELD_CHARS),
        added: added
            .added
            .iter()
            .map(|t| shower.show(t, Some(&list)))
            .collect(),
        already: added.already,
        not_added: wanted - added.added.len(),
        failed: added.failed.map(|f| shown_line(&f, MAX_EXTRACT_FIELD)),
    };
    Ok(Reply::ActionItems {
        thread: read.thread,
        items: read.shown,
        tasks: Some(Box::new(tasks)),
        untrusted_content: true,
    })
}

/// What a dry run of a task's request answers (or action items added as
/// tasks): the checks doing it would make, and the task (or tasks) as
/// it would be saved. `None` for other requests.
pub(super) fn plan_tasks(
    host: &dyn Host,
    gate: &Gate,
    request: &Request,
) -> Option<Result<Reply, Reply>> {
    let store = host.store();
    let dry = |task: Option<TaskInfo>, tasks: Option<ActionTasks>| Reply::DryRun {
        request: Box::new(request.clone()),
        plan: None,
        event: None,
        task: task.map(Box::new),
        tasks: tasks.map(Box::new),
    };
    let planned = match request {
        Request::TasksList(l) => (|| {
            pim_read_allowed(store, gate, TASKS_LIST.scope)?;
            let backend = backend_of(host)?;
            l.start()?;
            if let Some(key) = l.list.as_deref() {
                named_list(&seen(backend, gate), key)?;
            }
            Ok(dry(None, None))
        })(),
        Request::TasksAdd(a) => plan_add(host, gate, a).map(|p| {
            let shower = Shower::new(store, gate);
            let task = shower.show_planned(&p.draft, &p.seen.lists[p.target]);
            dry(Some(task), None)
        }),
        Request::TasksComplete(c) => plan_complete(host, gate, c).map(|(seen, found)| {
            let shower = Shower::new(store, gate);
            let (ToComplete::Open(t) | ToComplete::Done(t)) = &found;
            dry(Some(shower.show_seen(t, &seen)), None)
        }),
        Request::ActionItemsExtract(r) if r.add_tasks => plan_items(host, gate, r).map(|p| {
            let shower = Shower::new(store, gate);
            let tasks = ActionTasks {
                list: clean(&p.list.href),
                list_name: shown_line(&p.list.name, MAX_TASK_FIELD_CHARS),
                added: p
                    .planned
                    .drafts
                    .iter()
                    .map(|(_, d)| shower.show_planned(d, &p.list))
                    .collect(),
                already: p.planned.already,
                not_added: 0,
                failed: None,
            };
            dry(None, Some(tasks))
        }),
        _ => return None,
    };
    Some(planned)
}

#[cfg(test)]
#[path = "tasks_tests.rs"]
mod tests;
