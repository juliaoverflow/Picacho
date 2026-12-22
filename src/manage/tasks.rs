//! Tasks as a workspace of their own (the Tasks view): every source's task
//! lists together, tasks made with a priority, tags, a parent (subtasks)
//! and a link, the Completed history, tasks made from email with a link
//! back to it, and the task services that aren't calendars: Microsoft To
//! Do (through Microsoft Graph) and Google Tasks.
//!
//! Tasks are kept where they always were (`calendar.rs`: each calendar
//! source's `calendar_tasks`), CalDAV's VTODOs and JMAP's Task Lists as
//! before. A To Do or Google Tasks account is a calendar source of tasks
//! alone (`Server::tasks_only`), set up beside the others; its lists are
//! that source's task lists (`todo:` and `gtasks:` hrefs), as a JMAP
//! server's are. An Exchange account's tasks (EWS) come with its
//! calendars, or as a source of tasks alone (`ews_tasks.rs`): its Tasks
//! folder and the task folders in it are its lists (`ewstasks:` hrefs).
//!
//! Task lists are made, renamed and deleted where the service keeps lists
//! of its own (Exchange, JMAP, To Do, Google Tasks): `create_task_list`,
//! `rename_task_list`, `delete_task_list`. A service's own list (Exchange's
//! Tasks, To Do's and Google's first, a JMAP server's default) stays.
//!
//! The Completed history is what was done here, newest first, per source
//! (`TASKS_DONE`): servers are read for what is still to do, and a done
//! task can be opened again from it.
use super::*;
use crate::manage::backend::dav_accounts::MailProvider;
use crate::sync::tasks::{RemoteList, RemoteTask};

#[path = "ews_tasks.rs"]
mod ews_tasks;
pub use ews_tasks::PREFIX as EWS_PREFIX;

/// The list new tasks go to when none is chosen (its href), across sources.
const DEFAULT_TASK_LIST: &str = "tasks_default_list";
/// The most done tasks kept in the history, per source.
const MOST_DONE: usize = 300;
/// How long a done task stays in the history.
const DONE_FOR: i64 = 90 * 86_400;
/// The longest name a task list takes.
const MOST_LIST_NAME: usize = 255;
/// The longest repeat rule taken.
const MOST_RULE: usize = 512;

/// A task list's name as given: trimmed, not empty, not too long, one line.
fn list_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty(), t!("manage-tasks-give-the-list-a-name"));
    ensure!(
        name.chars().count() <= MOST_LIST_NAME && !name.chars().any(char::is_control),
        t!("manage-tasks-that-list-name-cant-be-used")
    );
    Ok(name.to_owned())
}

/// The repeat choices the task editor offers, as RRULEs: each from the
/// day the task is due (the weekday, the day of the month, the date).
pub const REPEATS: [&str; 4] = ["FREQ=DAILY", "FREQ=WEEKLY", "FREQ=MONTHLY", "FREQ=YEARLY"];

/// A task as the Tasks view writes it, to add or to change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskDraft {
    pub summary: String,
    pub notes: String,
    /// When it's due (0: no due date); a date alone with `all_day`.
    pub due: i64,
    pub all_day: bool,
    /// 1 the highest … 9 the lowest; 0 none.
    pub priority: u8,
    pub tags: Vec<String>,
    /// The task it's part of (its UID), for a subtask.
    pub parent: String,
    /// Where there's more about it: an email's `mid:` link.
    pub url: String,
    /// The list it goes to (its href); empty: where new tasks go.
    pub list: String,
    /// How it repeats (an RRULE; empty: it doesn't); `None`: as it did.
    /// Only lists that repeat tasks (`task_list_repeats`) take a rule.
    pub repeat: Option<String>,
    /// Where it stands while still to do (not started, under way,
    /// waiting); `None`: as it did. Done is `complete_task`'s.
    pub status: Option<TaskStatus>,
    /// How long it should take (RFC 10051's ESTIMATED-DURATION), seconds,
    /// `Some(None)` none; `None`: as it was.
    pub estimate: Option<Option<i64>>,
}

impl TaskDraft {
    /// Tags as typed, a field each: without a `#` before them, each once
    /// (whatever its case).
    pub fn tags_from_each(tags: impl IntoIterator<Item = String>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in tags {
            let t = t.trim().trim_start_matches('#').trim();
            if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(t)) {
                out.push(t.to_owned());
            }
        }
        out
    }
    /// The task it writes, as a new one would be saved (no UID yet): what
    /// a program's dry run shows.
    pub fn to_event(&self) -> Event {
        let mut e = Event {
            task: true,
            utc: true,
            ..Default::default()
        };
        apply(&mut e, self);
        e
    }

    /// A task to do about email `m`: named after its subject (or the first
    /// line of the text chosen in it), with what was chosen, who it's from
    /// and a link back to it (RFC 2392 `mid:`) in its notes.
    pub fn from_mail(m: &Mail, selection: Option<&str>) -> Self {
        let chosen = selection.map(str::trim).filter(|s| !s.is_empty());
        let subject = m.subject.trim();
        let summary = match chosen {
            Some(text) if subject.is_empty() => first_line(text),
            _ if subject.is_empty() => t!("manage-tasks-no-subject").to_owned(),
            _ => subject.to_owned(),
        };
        let mut notes = Vec::new();
        if let Some(text) = chosen {
            notes.push(text.to_owned());
        }
        let from = m.from.trim();
        if !from.is_empty() {
            let when = chrono::DateTime::from_timestamp(m.date, 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M")
                        .to_string()
                })
                .unwrap_or_default();
            notes.push(t!("manage-tasks-from-email", from = from, when = when));
        }
        Self {
            summary,
            notes: notes.join("\n\n"),
            url: mail_link(&m.message_id),
            ..Default::default()
        }
    }

    /// A task for a deadline or action item found in a conversation
    /// (`action_items`): named by what to do, due when the mail says
    /// (high priority where it's urgent), the sentence it was found in,
    /// who wrote it and when in its notes, and a link back to its message.
    pub fn from_action_item(item: &crate::manage::action_items::Item) -> Self {
        let mut notes = vec![item.sentence.trim().to_owned()];
        let from = item.from.trim();
        if !from.is_empty() {
            let when = chrono::DateTime::from_timestamp(item.date, 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M")
                        .to_string()
                })
                .unwrap_or_default();
            notes.push(t!("manage-tasks-from-email", from = from, when = when));
        }
        let (due, all_day) = item.due.map_or((0, false), |d| (d.at, d.all_day));
        Self {
            summary: item.summary.clone(),
            notes: notes.join("\n\n"),
            due,
            all_day,
            priority: if item.urgent { 1 } else { 0 },
            url: mail_link(&item.message_id),
            ..Default::default()
        }
    }
}

/// What adding a conversation's action items came to
/// (`Backend::add_action_items`).
#[derive(Debug, Default)]
pub struct AddedItems {
    /// The tasks added, in the items' order.
    pub added: Vec<Stored>,
    /// Items already tasks (the same name, linking to the same message),
    /// still to do or done lately, or given twice.
    pub already: usize,
    /// Why the rest couldn't be added, where one failed after some were.
    pub failed: Option<String>,
}

/// The tasks a conversation's action items would add
/// (`Backend::plan_action_items`), nothing saved yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlannedItems {
    /// A task for each item that isn't one yet, in the items' order, with
    /// the item's place among them.
    pub drafts: Vec<(usize, TaskDraft)>,
    /// Items already tasks, or the same as one before them.
    pub already: usize,
}

/// What tells an action item's task apart: its message's link and its
/// name (`action_items::task_key`).
fn item_key(url: &str, summary: &str) -> (String, String) {
    (
        url.trim().to_owned(),
        crate::manage::action_items::task_key(summary),
    )
}

/// The first line of `text`, not too long to name a task.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default();
    match line.char_indices().nth(120) {
        Some((at, _)) => format!("{}…", line[..at].trim_end()),
        None => line.to_owned(),
    }
}

/// What may not stand in a `mid:` link as it is (RFC 2392, RFC 3986).
const MID: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'?')
    .add(b'<')
    .add(b'>')
    .add(b'[')
    .add(b']')
    .add(b'\\')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// A link to the email with Message-ID `id` (RFC 2392): what opens it here
/// again (`links::open_email_link`); empty without one.
pub fn mail_link(id: &str) -> String {
    let id = id
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    if id.is_empty() {
        return String::new();
    }
    format!("mid:{}", percent_encoding::utf8_percent_encode(id, MID))
}

/// Where a task stands for the Tasks view's lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Due {
    /// Due before today.
    Overdue,
    Today,
    /// Due after today.
    Upcoming,
    /// No due date.
    Someday,
}

impl Due {
    /// Where task `e` stands on `today` (the local date). An all-day
    /// task is due on its date; a timed one on its local date.
    pub fn of(e: &Event, today: chrono::NaiveDate) -> Self {
        if e.start == 0 {
            return Self::Someday;
        }
        let Some(at) = chrono::DateTime::from_timestamp(e.start, 0) else {
            return Self::Someday;
        };
        let day = if e.all_day {
            at.date_naive()
        } else {
            at.with_timezone(&chrono::Local).date_naive()
        };
        match day.cmp(&today) {
            std::cmp::Ordering::Less => Self::Overdue,
            std::cmp::Ordering::Equal => Self::Today,
            std::cmp::Ordering::Greater => Self::Upcoming,
        }
    }
}

/// Where a task stands in its work: the Board's columns by status. Open
/// tasks keep it in `Event::status` (RFC 5545's NEEDS-ACTION and
/// IN-PROCESS, RFC 10051's PENDING and FAILED, and `ical::WAITING`); a
/// done one is `Event::completed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaskStatus {
    NotStarted,
    InProgress,
    /// Waiting on someone else.
    Waiting,
    /// Not done, and won't be as things stand (RFC 10051 §11.2).
    Failed,
    Completed,
}

impl TaskStatus {
    pub const ALL: [Self; 5] = [
        Self::NotStarted,
        Self::InProgress,
        Self::Waiting,
        Self::Failed,
        Self::Completed,
    ];
    /// Where task `e` stands. A status Picacho doesn't offer (Exchange's
    /// and To Do's deferred, RFC 10051's PENDING) is not started.
    pub fn of(e: &Event) -> Self {
        if e.completed {
            return Self::Completed;
        }
        match e.status.as_str() {
            "IN-PROCESS" => Self::InProgress,
            "FAILED" => Self::Failed,
            crate::sync::ical::WAITING => Self::Waiting,
            _ => Self::NotStarted,
        }
    }
    /// `Event::status` for an open task standing so.
    fn word(self) -> &'static str {
        match self {
            Self::NotStarted => "NEEDS-ACTION",
            Self::InProgress => "IN-PROCESS",
            Self::Waiting => crate::sync::ical::WAITING,
            Self::Failed => "FAILED",
            Self::Completed => "COMPLETED",
        }
    }
}

/// The Board's columns by priority: RFC 5545's 1–4 high, 5 medium, 6–9
/// low, and none (0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriorityBand {
    High,
    Medium,
    Low,
    None,
}

impl PriorityBand {
    pub const ALL: [Self; 4] = [Self::High, Self::Medium, Self::Low, Self::None];
    pub fn of(priority: u8) -> Self {
        match priority {
            1..=4 => Self::High,
            5 => Self::Medium,
            6..=9 => Self::Low,
            _ => Self::None,
        }
    }
    /// The priority a task of priority `current` takes when put in this
    /// band: its own where it's of the band already (a 2 stays a 2), else
    /// the one the task editor writes for it.
    pub fn priority_for(self, current: u8) -> u8 {
        if Self::of(current) == self {
            return current;
        }
        match self {
            Self::High => 1,
            Self::Medium => 5,
            Self::Low => 9,
            Self::None => 0,
        }
    }
}

/// How the Board groups tasks into columns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BoardGrouping {
    #[default]
    Status,
    Priority,
}

/// One of the Board's columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoardColumn {
    Status(TaskStatus),
    Priority(PriorityBand),
}

impl BoardColumn {
    /// The columns of a grouping, in order. Done tasks are a column by
    /// status; by priority, only what's to do is shown.
    pub fn all(grouping: BoardGrouping) -> Vec<Self> {
        match grouping {
            BoardGrouping::Status => TaskStatus::ALL.into_iter().map(Self::Status).collect(),
            BoardGrouping::Priority => PriorityBand::ALL.into_iter().map(Self::Priority).collect(),
        }
    }
    /// The grouping it's a column of.
    pub fn grouping(self) -> BoardGrouping {
        match self {
            Self::Status(_) => BoardGrouping::Status,
            Self::Priority(_) => BoardGrouping::Priority,
        }
    }
    /// The column of `grouping` task `e` is in.
    pub fn of(e: &Event, grouping: BoardGrouping) -> Self {
        match grouping {
            BoardGrouping::Status => Self::Status(TaskStatus::of(e)),
            BoardGrouping::Priority => Self::Priority(PriorityBand::of(e.priority)),
        }
    }
}

/// The Board: each column of `grouping` with its tasks. Open tasks
/// (`open`) are ordered as the lists order them (`ordered`), a subtask
/// after its parent where both are in the column; done ones (`done`,
/// newest first, as the history keeps them) only by status.
pub fn board(
    open: Vec<Stored>,
    done: Vec<Stored>,
    grouping: BoardGrouping,
) -> Vec<(BoardColumn, Vec<(Stored, usize)>)> {
    let mut columns: Vec<(BoardColumn, Vec<Stored>)> = BoardColumn::all(grouping)
        .into_iter()
        .map(|c| (c, Vec::new()))
        .collect();
    for t in open {
        // An open task that says it's done (read so) is still to do here.
        let column = match BoardColumn::of(&t.event, grouping) {
            BoardColumn::Status(TaskStatus::Completed) => {
                BoardColumn::Status(TaskStatus::NotStarted)
            }
            c => c,
        };
        if let Some((_, tasks)) = columns.iter_mut().find(|(c, _)| *c == column) {
            tasks.push(t);
        }
    }
    let mut done = Some(done);
    columns
        .into_iter()
        .map(|(column, tasks)| {
            let rows = if column == BoardColumn::Status(TaskStatus::Completed) {
                done.take()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|t| (t, 0))
                    .collect()
            } else {
                ordered(tasks)
            };
            (column, rows)
        })
        .collect()
}

/// `tasks` with each listed once: a task shown in several lists (bound
/// there, RFC 5842, `calendar_edits`) is in `calendar_tasks` once per list,
/// and is listed at the first, as the agenda lists a bound event. Separate
/// copies with the same UID that differ stay apart.
pub fn listed_once(tasks: impl IntoIterator<Item = Stored>) -> Vec<Stored> {
    let mut seen = std::collections::HashSet::new();
    tasks
        .into_iter()
        .filter(|t| {
            t.event.uid.is_empty()
                || seen.insert((
                    t.event.uid.clone(),
                    t.event.start,
                    t.event.end,
                    t.event.recurrence.clone(),
                ))
        })
        .collect()
}

/// Tasks in the order the Tasks view lists them: soonest due first, then
/// the most important, then by name; each task's subtasks right after it.
/// Returns each with how deep it is (0, or 1 for a subtask).
pub fn ordered(tasks: Vec<Stored>) -> Vec<(Stored, usize)> {
    let rank = |s: &Stored| {
        let due = if s.event.start == 0 {
            i64::MAX
        } else {
            s.event.start
        };
        let priority = if s.event.priority == 0 {
            10
        } else {
            s.event.priority
        };
        (due, priority, s.event.summary.to_lowercase())
    };
    let uids: std::collections::HashSet<String> =
        tasks.iter().map(|t| t.event.uid.clone()).collect();
    let (mut top, mut subs): (Vec<Stored>, Vec<Stored>) = tasks
        .into_iter()
        .partition(|t| t.event.parent.is_empty() || !uids.contains(&t.event.parent));
    top.sort_by_key(rank);
    subs.sort_by_key(rank);
    let mut out = Vec::with_capacity(top.len() + subs.len());
    // Each top task's subtasks, in order, found by its UID: once each,
    // rather than going through every subtask again for every task.
    let tops: std::collections::HashSet<&str> = top.iter().map(|t| t.event.uid.as_str()).collect();
    let mut mine: std::collections::HashMap<String, Vec<Stored>> = std::collections::HashMap::new();
    let mut deeper = Vec::new();
    for s in subs {
        if tops.contains(s.event.parent.as_str()) {
            mine.entry(s.event.parent.clone()).or_default().push(s);
        } else {
            deeper.push(s);
        }
    }
    drop(tops);
    for t in top {
        let subs = mine.remove(&t.event.uid);
        out.push((t, 0));
        out.extend(subs.into_iter().flatten().map(|s| (s, 1)));
    }
    // Subtasks of subtasks: after the rest, one deep.
    out.extend(deeper.into_iter().map(|s| (s, 1)));
    out
}

impl Backend {
    /// Every list a new task can go to, in every source: CalDAV calendars
    /// that take tasks, and JMAP's, To Do's and Google's task lists.
    pub fn task_list_choices(&self) -> Vec<caldav::Calendar> {
        if !within_one() {
            return self
                .calendar_source_ids()
                .into_iter()
                .flat_map(|id| self.in_calendar_source(&id, || self.task_list_choices()))
                .collect();
        }
        let Some(server) = self.calendar_server() else {
            return Vec::new();
        };
        if server.feed {
            return Vec::new();
        }
        if !server.jmap_account.is_empty()
            || !server.ews_account.is_empty()
            || server.tasks_only
            || self.drive_tasks_on()
        {
            return self
                .task_lists()
                .into_iter()
                .filter(|l| l.writable)
                .collect();
        }
        if !server.dav() && server.pinal_account.is_empty() {
            return Vec::new();
        }
        self.calendars()
            .into_iter()
            .filter(|c| {
                c.writable && (c.components.is_empty() || c.components.iter().any(|k| k == "VTODO"))
            })
            .collect()
    }

    /// Adds a task as written in the Tasks view: in the list chosen, else
    /// where new tasks go.
    pub fn add_task_draft(&self, d: &TaskDraft) -> Result<Stored> {
        self.add_task_draft_as(d, None)
    }

    /// Adds a task as `add_task_draft` does, with UID `uid` where one is
    /// given (a program's idempotency key names it, so asking again finds
    /// it), else a new one. A service that names its tasks itself (To Do,
    /// Google Tasks, Exchange) keeps its own.
    pub fn add_task_draft_as(&self, d: &TaskDraft, uid: Option<&str>) -> Result<Stored> {
        ensure!(
            !d.summary.trim().is_empty(),
            t!("manage-calendar-give-the-task-a-name")
        );
        if !within_one() {
            // In the list chosen; a subtask with its parent; else in the
            // list chosen for new tasks, or where new events go where it
            // keeps tasks, else the first source that does.
            let mut d = d.clone();
            if d.list.is_empty() && d.parent.is_empty() {
                d.list = self.default_task_list().unwrap_or_default();
            }
            let id = if !d.list.is_empty() {
                self.calendar_source_of(&d.list)
            } else if !d.parent.is_empty() {
                self.calendar_source_of_event(&d.parent)
            } else {
                None
            };
            let id = id.unwrap_or_else(|| {
                let takes = |id: &String| self.in_calendar_source(id, || self.takes_tasks());
                let first = self.default_calendar_source();
                std::iter::once(first.clone())
                    .chain(self.calendar_source_ids())
                    .find(takes)
                    .unwrap_or(first)
            });
            return self.in_calendar_source(&id, || self.add_task_draft_as(&d, uid));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-set-up-a-calendar-server-in"))?;
        let list = if !d.list.is_empty() {
            d.list.clone()
        } else if !d.parent.is_empty()
            && let Some(p) = self
                .calendar_tasks()
                .into_iter()
                .find(|t| t.event.uid == d.parent)
        {
            p.calendar
        } else if let Some(a) = self.calendar_jmap(&server)? {
            self.jmap_task_list(&a)?
        } else if let Some(a) = self.calendar_ews(&server)? {
            self.ews_task_list(&a)?
        } else {
            self.task_calendar()
                .with_context(|| t!("manage-calendar-none-of-your-calendars-can-take"))?
                .href
        };
        self.check_repeat(&list, d, "")?;
        let mut event = Event {
            uid: uid
                .map(str::to_owned)
                .unwrap_or_else(|| format!("{}@picacho", uuid::Uuid::new_v4())),
            task: true,
            utc: true,
            ..Default::default()
        };
        apply(&mut event, d);
        self.with_task_defaults(&list, &mut event);
        let stored = Stored {
            event,
            calendar: list.clone(),
            ..Default::default()
        };
        let saved = self.calendar_save(&server, &list, &stored)?;
        let mut tasks = self.calendar_tasks();
        tasks.push(saved.clone());
        caldav::sort_tasks(&mut tasks);
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        Ok(saved)
    }

    /// Adds the deadlines and action items found in a conversation
    /// (`action_items::extract`) as tasks, where new tasks go, each linking
    /// back to its message. One already a task (the same name, linking to
    /// the same message: extracted before, still to do or done lately) isn't
    /// added again (`plan_action_items`). Stops at the first the server
    /// refuses: an error where none was added, else what was, with why.
    pub fn add_action_items(
        &self,
        items: &[crate::manage::action_items::Item],
    ) -> Result<AddedItems> {
        self.add_planned_items(self.plan_action_items(items, ""))
    }

    /// The tasks `items` would add to list `list` (its href; empty: where
    /// new tasks go), nothing saved: one for each item that isn't a task
    /// yet. An item is one already where a task, still to do or in the
    /// Completed history, links to its message with the same name
    /// (`action_items::task_key`: case and runs of spaces aside), or where
    /// an item before it is the same.
    pub fn plan_action_items(
        &self,
        items: &[crate::manage::action_items::Item],
        list: &str,
    ) -> PlannedItems {
        let mut known: std::collections::HashSet<(String, String)> = self
            .calendar_tasks()
            .into_iter()
            .chain(self.completed_tasks())
            .map(|t| item_key(&t.event.url, &t.event.summary))
            .collect();
        let mut out = PlannedItems::default();
        for (i, item) in items.iter().enumerate() {
            let mut draft = TaskDraft::from_action_item(item);
            if !known.insert(item_key(&draft.url, &draft.summary)) {
                out.already += 1;
                continue;
            }
            draft.list = list.to_owned();
            out.drafts.push((i, draft));
        }
        out
    }

    /// Adds the tasks `planned` holds (`plan_action_items`), in order.
    /// Stops at the first the server refuses: an error where none was
    /// added, else what was, with why.
    pub fn add_planned_items(&self, planned: PlannedItems) -> Result<AddedItems> {
        let mut out = AddedItems {
            already: planned.already,
            ..AddedItems::default()
        };
        for (_, draft) in planned.drafts {
            match self.add_task_draft(&draft) {
                Ok(saved) => out.added.push(saved),
                Err(e) if out.added.is_empty() => return Err(e),
                Err(e) => {
                    out.failed = Some(format!("{e:#}"));
                    break;
                }
            }
        }
        Ok(out)
    }

    /// Adds tasks read from iCalendar (another app's) to task list `list`
    /// (its href; `None` for where new tasks go), as they are: their UIDs,
    /// notes, due dates, priorities, tags, subtasks' parents, reminders
    /// and repeat rules (where the list repeats tasks). A task already
    /// there by its UID is replaced where it is, and one done here before
    /// isn't made again, so importing again adds nothing twice. Done ones
    /// go to the Completed history. Tasks the server refuses are counted
    /// and the rest still imported; a stop asked for with `cancel` ends it
    /// with what was saved.
    pub fn import_tasks(
        &self,
        read: Vec<Event>,
        list: Option<&str>,
        cancel: Option<&AtomicBool>,
    ) -> Result<crate::manage::backend::calendar_files::Imported> {
        self.import_tasks_as(read, list, cancel, false)
    }

    /// `import_tasks` for an app's change (the local CalDAV server's): a
    /// task in the Completed history is changed where it is too (opened
    /// again where the change says it's to do), rather than left alone.
    pub(in crate::manage::backend) fn import_tasks_reviving(
        &self,
        read: Vec<Event>,
        list: Option<&str>,
    ) -> Result<crate::manage::backend::calendar_files::Imported> {
        self.import_tasks_as(read, list, None, true)
    }

    fn import_tasks_as(
        &self,
        read: Vec<Event>,
        list: Option<&str>,
        cancel: Option<&AtomicBool>,
        revive: bool,
    ) -> Result<crate::manage::backend::calendar_files::Imported> {
        let list = list
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .or_else(|| self.default_task_list());
        if !within_one() {
            let id = list
                .as_deref()
                .and_then(|l| self.calendar_source_of(l))
                .unwrap_or_else(|| {
                    let takes = |id: &String| self.in_calendar_source(id, || self.takes_tasks());
                    let first = self.default_calendar_source();
                    std::iter::once(first.clone())
                        .chain(self.calendar_source_ids())
                        .find(takes)
                        .unwrap_or(first)
                });
            return self.in_calendar_source(&id, || {
                self.import_tasks_as(read, list.as_deref(), cancel, revive)
            });
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-set-up-a-calendar-server-in"))?;
        ensure!(
            !server.feed,
            t!("manage-calendar-subscribed-calendars-are-read-only")
        );
        let list = match list {
            Some(l) => l,
            None => {
                if let Some(a) = self.calendar_jmap(&server)? {
                    self.jmap_task_list(&a)?
                } else if let Some(a) = self.calendar_ews(&server)? {
                    self.ews_task_list(&a)?
                } else {
                    self.task_calendar()
                        .with_context(|| t!("manage-calendar-none-of-your-calendars-can-take"))?
                        .href
                }
            }
        };
        let repeats = self.task_list_repeats(&list);
        let mut open = self.calendar_tasks();
        let done_here: std::collections::HashSet<String> = self
            .completed_tasks()
            .into_iter()
            .map(|t| t.event.uid)
            .collect();
        // Parents before their subtasks, so each subtask's parent is there.
        let mut read = read;
        read.sort_by_key(|t| !t.parent.is_empty());
        // A repeating task's changed occurrences go with it, written in
        // one object, not each over the series.
        let series: std::collections::HashSet<String> = read
            .iter()
            .filter(|t| t.recurrence_id.is_none())
            .map(|t| t.uid.clone())
            .collect();
        let (changed, read): (Vec<Event>, Vec<Event>) = read
            .into_iter()
            .partition(|t| t.recurrence_id.is_some() && series.contains(&t.uid));
        let mut done = crate::manage::backend::calendar_files::Imported::default();
        for mut task in read {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                done.stopped = true;
                break;
            }
            task.task = true;
            if task.uid.trim().is_empty() {
                task.uid = format!("{}@picacho", uuid::Uuid::new_v4());
                task.source.clear();
            }
            if !repeats || task.recurrence.len() > MOST_RULE {
                task.recurrence.clear();
            }
            let mut existing = open.iter().find(|t| t.event.uid == task.uid).cloned();
            let mut from_history = false;
            if existing.is_none() && revive {
                existing = self
                    .own_done()
                    .into_iter()
                    .find(|t| t.event.uid == task.uid);
                from_history = existing.is_some();
            }
            if existing.is_none() && done_here.contains(&task.uid) {
                done.already += 1;
                continue;
            }
            let replacing = existing.is_some();
            let overrides: Vec<Event> = changed
                .iter()
                .filter(|o| o.uid == task.uid)
                .cloned()
                .collect();
            let stored = match existing {
                Some(s) => Stored {
                    event: Event {
                        sequence: s.event.sequence + 1,
                        ..task
                    },
                    overrides,
                    ..s
                },
                None => Stored {
                    event: task,
                    overrides,
                    calendar: list.clone(),
                    ..Default::default()
                },
            };
            match self.calendar_save(&server, &stored.calendar, &stored) {
                Ok(saved) => {
                    open.retain(|t| t.event.uid != saved.event.uid);
                    if from_history && !saved.event.completed {
                        let mut history = self.own_done();
                        history.retain(|t| t.event.uid != saved.event.uid);
                        self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)?;
                    }
                    if saved.event.completed {
                        self.remember_done(saved)?;
                    } else {
                        open.push(saved);
                    }
                    if replacing {
                        done.replaced += 1;
                    } else {
                        done.added += 1;
                    }
                }
                Err(e)
                    if !replacing && crate::manage::backend::calendar_files::there_already(&e) =>
                {
                    done.already += 1
                }
                Err(e) => {
                    done.failed += 1;
                    done.first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
        }
        caldav::sort_tasks(&mut open);
        self.set_cal_pref(TASKS, &serde_json::to_string(&open)?)?;
        if done.added + done.replaced + done.already == 0
            && let Some(e) = &done.first_error
        {
            bail!("{e}");
        }
        Ok(done)
    }

    /// Changes a task as written in the Tasks view, keeping the rest of it
    /// as the server has it. A task moved to another list is made there
    /// and taken out of the one it was in.
    pub fn edit_task_draft(&self, uid: &str, d: &TaskDraft) -> Result<Stored> {
        ensure!(
            !d.summary.trim().is_empty(),
            t!("manage-calendar-give-the-task-a-name")
        );
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.edit_task_draft(uid, d));
        }
        let mut tasks = self.calendar_tasks();
        let index = tasks
            .iter()
            .position(|t| t.event.uid == uid)
            .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
        let list = if d.list.is_empty() {
            tasks[index].calendar.clone()
        } else {
            d.list.clone()
        };
        self.check_repeat(&list, d, &tasks[index].event.recurrence)?;
        if !d.list.is_empty() && d.list != tasks[index].calendar {
            let mut moved = tasks[index].clone();
            apply(&mut moved.event, d);
            return pim_sources::outside(Pim::Calendar, || self.move_task(moved, &d.list));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let task = &mut tasks[index];
        let due_changed = task.event.start != d.due;
        let before = task.event.clone();
        apply(&mut task.event, d);
        let tell = self.failed_assigned_task(&before, &mut task.event);
        task.event.sequence += 1;
        let calendar = task.calendar.clone();
        *task = self.calendar_save(&server, &calendar, task)?;
        // A repeating task's occurrence was read back with its own.
        if due_changed && !task.event.source.is_empty() && task.event.recurrence_id.is_none() {
            task.event.alarms = ical::task_alarms(&task.event.source, d.due);
        }
        let saved = task.clone();
        caldav::sort_tasks(&mut tasks);
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        if !saved.event.recurrence.is_empty() && self.calendar_jmap(&server)?.is_some() {
            self.sync_tasks()?;
        }
        if let Some(who) = tell {
            self.tell_task_failed(&saved.event, who)?;
        }
        Ok(saved)
    }

    /// Moves task `task` (as edited) to list `to`, with what Picacho doesn't
    /// edit of it (its alarms, other apps' properties, its link) and its
    /// subtasks. A JMAP task moves between its account's lists where it is;
    /// elsewhere it is made in the list and taken out of the one it was in.
    /// Outside any source.
    fn move_task(&self, task: Stored, to: &str) -> Result<Stored> {
        let uid = task.event.uid.clone();
        let from = self
            .calendar_source_of_event(&uid)
            .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
        let target = self
            .calendar_source_of(to)
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        let children: Vec<Stored> = self
            .in_calendar_source(&from, || self.calendar_tasks())
            .into_iter()
            .filter(|t| t.event.parent == uid && t.calendar == task.calendar)
            .collect();
        // A JMAP server changes a task's lists in place; Exchange moves it
        // to the other folder, keeping all it has; Proton Drive's file goes
        // to the other list's folder (`drive_save_task`).
        let in_place = self.in_calendar_source(&target, || {
            self.calendar_server()
                .is_some_and(|s| !s.jmap_account.is_empty() || !s.ews_account.is_empty())
                || self.drive_tasks_on()
        });
        if from == target && in_place {
            // Its list changed in place (`taskListIds`, MoveItem); its
            // subtasks with it.
            return self.in_calendar_source(&from, || {
                let server = self
                    .calendar_server()
                    .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
                let mut tasks = self.calendar_tasks();
                let mut saved = None;
                for t in std::iter::once(task.clone()).chain(children.clone()) {
                    let mut moving = t.clone();
                    moving.event.sequence += 1;
                    moving.calendar = to.to_owned();
                    let done = self.calendar_save(&server, to, &moving)?;
                    tasks.retain(|k| k.event.uid != done.event.uid);
                    tasks.push(done.clone());
                    saved.get_or_insert(done);
                }
                caldav::sort_tasks(&mut tasks);
                self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
                saved.with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))
            });
        }
        let made = self.in_calendar_source(&target, || {
            let server = self
                .calendar_server()
                .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
            let mut new = task.clone();
            new.calendar = to.to_owned();
            new.href = String::new();
            new.etag = String::new();
            new.schedule_tag = String::new();
            // What was read of it at Exchange isn't the new one's.
            new.event.kept = crate::sync::ews::tasks::without_state(&new.event.kept);
            // Its parent stays behind in the other list.
            let saved = self.calendar_save(&server, to, &new)?;
            let mut tasks = self.calendar_tasks();
            tasks.push(saved.clone());
            caldav::sort_tasks(&mut tasks);
            self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
            Ok::<_, anyhow::Error>(saved)
        })?;
        // Its subtasks go with it, under it there.
        for child in children {
            let mut child = child;
            child.event.parent = made.event.uid.clone();
            let child_uid = child.event.uid.clone();
            let mut new = child.clone();
            new.calendar = to.to_owned();
            new.href = String::new();
            new.etag = String::new();
            new.schedule_tag = String::new();
            new.event.kept = crate::sync::ews::tasks::without_state(&new.event.kept);
            let saved = self.in_calendar_source(&target, || {
                let server = self
                    .calendar_server()
                    .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
                let saved = self.calendar_save(&server, to, &new)?;
                let mut tasks = self.calendar_tasks();
                tasks.push(saved.clone());
                caldav::sort_tasks(&mut tasks);
                self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
                Ok::<_, anyhow::Error>(saved)
            });
            if saved.is_ok() {
                self.in_calendar_source(&from, || self.delete_task(&child_uid))?;
            }
        }
        self.in_calendar_source(&from, || self.delete_task(&uid))?;
        Ok(made)
    }

    /// Reads what was done lately on the servers into the Completed
    /// history, beside what was done here: CalDAV's VTODOs completed since
    /// (COMPLETED), JMAP's finished tasks, To Do's completed tasks and
    /// checked steps, Google's completed tasks. Returns how many there are.
    pub fn sync_completed_tasks(&self) -> Result<usize> {
        if !within_one() {
            return together(
                self.each_calendar_source(|| self.sync_completed_tasks()),
                |id| self.calendar_source_label(id),
            );
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let now = chrono::Utc::now().timestamp();
        let since = now - DONE_FOR;
        let found: Vec<Stored> = if server.feed {
            return Ok(0);
        } else if let Some(a) = self.calendar_ews(&server)? {
            self.ews_completed_tasks(&a, since)?
        } else if server.tasks_only {
            let (prefix, read) = if let Some(a) = self.calendar_graph(&server)? {
                (
                    "todo",
                    self.with_graph_calendars(&a, |s| s.todo_completed(&s.todo_lists()?, since))?,
                )
            } else if let Some(a) = self.calendar_google(&server)? {
                (
                    "gtasks",
                    self.with_google(&a, |s| s.completed_tasks(&s.task_lists()?, since))?,
                )
            } else {
                return Ok(0);
            };
            let mut found = remote_stored(prefix, read);
            self.merge_kept(&mut found);
            found
        } else if let Some(a) = self.calendar_jmap(&server)? {
            self.with_jmap_calendars(&a, |s| {
                let lists = crate::sync::jscal::task_lists(s)?;
                crate::sync::jscal::completed_tasks(s, &lists, since)
            })?
            .into_iter()
            .map(|t| Stored {
                etag: t.version,
                event: t.event,
                calendar: format!("jmap:{}", t.list),
                href: format!("jmap:{}", t.id),
                ..Default::default()
            })
            .collect()
        } else if !server.pinal_account.is_empty() {
            // Read with the sealed calendars' events (`sync_pinal_calendar`).
            self.pinal_done_tasks(since)
        } else if !server.proton_account.is_empty() || !server.tuta_account.is_empty() {
            // Read with the tasks still to do (`sync_drive_tasks`).
            self.drive_done_tasks(since)
        } else if server.dav() {
            let calendars: Vec<caldav::Calendar> = self
                .calendars()
                .into_iter()
                .filter(|c| c.components.is_empty() || c.components.iter().any(|k| k == "VTODO"))
                .collect();
            caldav::completed_tasks(
                &server,
                &self.calendar_password()?,
                self.calendar_tls(&server)?,
                &calendars,
                since,
            )?
        } else {
            return Ok(0);
        };
        let mut history = self.own_done();
        for t in found {
            match history.iter_mut().find(|h| h.event.uid == t.event.uid) {
                // As the server has it; when it was done as known here
                // where the server doesn't say.
                Some(h) => {
                    let at = if t.event.completed_at > 0 {
                        t.event.completed_at
                    } else {
                        h.event.completed_at
                    };
                    *h = t;
                    h.event.completed_at = at;
                }
                None => history.push(t),
            }
        }
        history.retain(|t| t.event.completed_at > since);
        history.sort_by_key(|t| std::cmp::Reverse(t.event.completed_at));
        history.truncate(MOST_DONE);
        let count = history.len();
        self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)?;
        Ok(count)
    }

    /// The list new tasks go to when none is chosen (its href), where it
    /// is still there.
    pub fn default_task_list(&self) -> Option<String> {
        let chosen = self
            .store
            .preference(DEFAULT_TASK_LIST)
            .filter(|l| !l.is_empty())?;
        pim_sources::outside(Pim::Calendar, || self.task_list_choices())
            .iter()
            .any(|l| l.href == chosen)
            .then_some(chosen)
    }
    /// Makes list `href` the one new tasks go to (empty: as before, where
    /// new events go).
    pub fn set_default_task_list(&self, href: &str) -> Result<()> {
        self.store.set_preference(DEFAULT_TASK_LIST, href)
    }

    /// Whether the source worked within can take a new task: a JMAP
    /// server (which makes a list where it has none), Exchange (unless its
    /// tasks are a task service's of their own), or one with a list for
    /// tasks.
    pub(super) fn takes_tasks(&self) -> bool {
        let Some(server) = self.calendar_server() else {
            return false;
        };
        if !server.jmap_account.is_empty() {
            return true;
        }
        if !server.ews_account.is_empty() {
            return server.tasks_only || !self.ews_tasks_elsewhere(&server.ews_account);
        }
        self.task_calendar().is_some()
    }
    /// The source that has task list `href` (its id), if any does.
    pub fn task_list_source(&self, href: &str) -> Option<String> {
        self.calendar_source_of(href)
    }
    /// Whether the source worked within keeps task lists of its own that
    /// Picacho can make, rename and delete: Exchange, a JMAP server that
    /// keeps tasks, Microsoft To Do and Google Tasks.
    fn keeps_task_lists(&self) -> bool {
        let Some(s) = self.calendar_server() else {
            return false;
        };
        !s.feed
            && ((!s.ews_account.is_empty()
                && (s.tasks_only || !self.ews_tasks_elsewhere(&s.ews_account)))
                || (!s.jmap_account.is_empty() && !self.task_lists().is_empty())
                || (s.tasks_only && (!s.graph_account.is_empty() || !s.google_account.is_empty()))
                || self.drive_tasks_on())
    }
    /// The sources a new task list can be made in (their ids; each's name
    /// is `calendar_source_label`'s).
    pub fn task_list_sources(&self) -> Vec<String> {
        self.calendar_source_ids()
            .into_iter()
            .filter(|id| self.in_calendar_source(id, || self.keeps_task_lists()))
            .collect()
    }
    /// Whether task list `href` can be renamed and deleted here: one of a
    /// source that keeps lists (`task_list_sources`), not its own first.
    pub fn task_list_changeable(&self, href: &str) -> bool {
        if !within_one() {
            return self.calendar_source_of(href).is_some_and(|id| {
                self.in_calendar_source(&id, || self.task_list_changeable(href))
            });
        }
        self.keeps_task_lists()
            && self
                .task_lists()
                .iter()
                .any(|l| l.href == href && l.writable && !l.primary)
    }
    /// Whether list `href` keeps how long a task should take: those kept as
    /// iCalendar (RFC 10051's ESTIMATED-DURATION) and JMAP's
    /// (`estimatedDuration`); Exchange, To Do and Google Tasks have none.
    pub fn task_list_estimates(&self, href: &str) -> bool {
        href.starts_with("za:")
            || href.starts_with(super::DRIVE_PREFIX)
            || href.strip_prefix("jmap:").is_some_and(|id| !id.is_empty())
            || url::Url::parse(href).is_ok_and(|u| matches!(u.scheme(), "https" | "http"))
    }
    /// Whether tasks in list `href` can repeat as the editor writes them:
    /// Exchange's (whose repeating tasks move on when done, `ews_tasks.rs`),
    /// and those kept as iCalendar: a CalDAV server's, a Pinal account's
    /// sealed calendars and a Proton or Tuta Drive's, where an RRULE is
    /// written and each occurrence is done apart (`ical::task_occurrence`).
    pub fn task_list_repeats(&self, href: &str) -> bool {
        let ical_list = href.starts_with("za:")
            || href.starts_with(super::DRIVE_PREFIX)
            || url::Url::parse(href).is_ok_and(|u| matches!(u.scheme(), "https" | "http"));
        ical_list
            || href
                .strip_prefix(EWS_PREFIX)
                .is_some_and(|id| !id.is_empty())
    }
    /// Refuses a draft's repeat rule where list `list` can't keep it (a
    /// rule left as it was, `before`, is always fine).
    fn check_repeat(&self, list: &str, d: &TaskDraft, before: &str) -> Result<()> {
        let Some(rule) = d.repeat.as_deref().map(str::trim) else {
            return Ok(());
        };
        if rule.is_empty() || rule == before.trim() {
            return Ok(());
        }
        ensure!(
            rule.len() <= MOST_RULE && !rule.chars().any(char::is_control),
            t!("sync-ews-tasks-exchange-cant-repeat-so")
        );
        ensure!(
            crate::sync::ical::Rule::parse(rule).is_some(),
            t!("sync-ews-tasks-exchange-cant-repeat-so")
        );
        ensure!(
            self.task_list_repeats(list),
            t!("manage-tasks-this-list-doesnt-repeat-tasks")
        );
        // An iCalendar task repeats from its start (RFC 5545 §3.8.5.3),
        // written from its due date: one without can't.
        ensure!(
            d.due != 0 || list.starts_with(EWS_PREFIX),
            t!("manage-tasks-repeat-needs-due")
        );
        Ok(())
    }

    /// Makes a task list called `name` in source `source` (`task_list_sources`;
    /// within a source, that one): a task folder in Exchange's Tasks, a
    /// JMAP TaskList, a To Do or Google Tasks list.
    pub fn create_task_list(&self, source: &str, name: &str) -> Result<caldav::Calendar> {
        let name = list_name(name)?;
        if !within_one() {
            return self.in_calendar_source(source, || self.create_task_list(source, &name));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-set-up-a-calendar-server-in"))?;
        ensure!(
            self.keeps_task_lists(),
            t!("manage-tasks-this-account-cant-make-task-lists")
        );
        let made = if let Some(a) = self.calendar_ews(&server)? {
            self.ews_create_task_list(&a, &name)?
        } else if let Some(a) = self.calendar_jmap(&server)? {
            let id =
                self.with_jmap_calendars(&a, |s| crate::sync::jscal::create_task_list(s, &name))?;
            caldav::Calendar {
                href: format!("jmap:{id}"),
                name: name.clone(),
                writable: true,
                components: vec!["VTODO".into()],
                ..Default::default()
            }
        } else if let Some(a) = self.calendar_graph(&server)? {
            let id = self.with_graph_calendars(&a, |s| s.create_todo_list(&name))?;
            caldav::Calendar {
                href: format!("todo:{id}"),
                name: name.clone(),
                writable: true,
                components: vec!["VTODO".into()],
                ..Default::default()
            }
        } else if let Some(a) = self.calendar_google(&server)? {
            let id = self.with_google(&a, |s| s.create_task_list(&name))?;
            caldav::Calendar {
                href: format!("gtasks:{id}"),
                name: name.clone(),
                writable: true,
                components: vec!["VTODO".into()],
                ..Default::default()
            }
        } else if let Some(a) = self.source_drive_account()? {
            self.drive_create_task_list(&a, &name)?
        } else {
            bail!(t!("manage-tasks-this-account-cant-make-task-lists"));
        };
        let mut lists = self.task_lists();
        lists.retain(|l| l.href != made.href);
        lists.push(made.clone());
        self.set_cal_pref(TASK_LISTS, &serde_json::to_string(&lists)?)?;
        Ok(made)
    }
    /// Renames task list `href` on its service.
    pub fn rename_task_list(&self, href: &str, name: &str) -> Result<()> {
        let name = list_name(name)?;
        if !within_one() {
            let id = self
                .calendar_source_of(href)
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            return self.in_calendar_source(&id, || self.rename_task_list(href, &name));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        ensure!(
            self.task_list_changeable(href),
            t!("manage-tasks-this-list-cant-be-changed")
        );
        if let Some(a) = self.calendar_ews(&server)? {
            self.ews_rename_task_list(&a, href, &name)?;
        } else if let Some(a) = self.calendar_jmap(&server)? {
            let id = href
                .strip_prefix("jmap:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_jmap_calendars(&a, |s| crate::sync::jscal::rename_task_list(s, id, &name))?;
        } else if let Some(a) = self.calendar_graph(&server)? {
            let id = href
                .strip_prefix("todo:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_graph_calendars(&a, |s| s.rename_todo_list(id, &name))?;
        } else if let Some(a) = self.calendar_google(&server)? {
            let id = href
                .strip_prefix("gtasks:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_google(&a, |s| s.rename_task_list(id, &name))?;
        } else if let Some(a) = self.source_drive_account()? {
            self.drive_rename_task_list(&a, href, &name)?;
        } else {
            bail!(t!("manage-tasks-this-list-cant-be-changed"));
        }
        let mut lists = self.task_lists();
        for l in lists.iter_mut().filter(|l| l.href == href) {
            l.name = name.clone();
        }
        self.set_cal_pref(TASK_LISTS, &serde_json::to_string(&lists)?)
    }
    /// Whether task list `href` can be shared from here: a JMAP account's
    /// whose server has a directory of people (a task list's `shareWith`,
    /// RFC 9670 §3). Never touches the network.
    pub fn shares_task_list(&self, href: &str) -> bool {
        if !within_one() {
            return self
                .calendar_source_of(href)
                .is_some_and(|id| self.in_calendar_source(&id, || self.shares_task_list(href)));
        }
        href.strip_prefix("jmap:").is_some_and(|id| !id.is_empty())
            && self.calendar_server().is_some_and(|s| {
                !s.jmap_account.is_empty() && self.jmap_has_directory(&s.jmap_account)
            })
            && self.task_lists().iter().any(|l| l.href == href)
    }
    /// Runs `work` on the JMAP session of task list `href`'s account, with
    /// the list's id there: for sharing it.
    fn with_shared_task_list<T>(
        &self,
        href: &str,
        work: impl FnOnce(&crate::sync::jmap::Session, &str) -> Result<T>,
    ) -> Result<T> {
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let a = self
            .calendar_jmap(&server)?
            .with_context(|| t!("manage-tasks-this-list-isnt-shared-from-here"))?;
        let id = href
            .strip_prefix("jmap:")
            .filter(|id| !id.is_empty())
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        self.with_jmap_calendars(&a, |s| work(s, id))
    }
    /// Who task list `href` is shared with, and with what access.
    pub fn task_list_shares(&self, href: &str) -> Result<Vec<caldav::Share>> {
        if !within_one() {
            let id = self
                .calendar_source_of(href)
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            return self.in_calendar_source(&id, || self.task_list_shares(href));
        }
        self.with_shared_task_list(href, |s, id| crate::sync::jscal::shares(s, "TaskList", id))
    }
    /// People in the directory of task list `href`'s server matching
    /// `text`, to share it with.
    pub fn find_task_list_people(
        &self,
        href: &str,
        text: &str,
    ) -> Result<Vec<crate::sync::dav::FoundPrincipal>> {
        if !within_one() {
            let id = self
                .calendar_source_of(href)
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            return self.in_calendar_source(&id, || self.find_task_list_people(href, text));
        }
        self.with_shared_task_list(href, |s, _| crate::sync::jscal::find_people(s, text))
    }
    /// Shares task list `href` with `principal` (as found), with `access`
    /// (to read, or to read and write); `None` stops sharing it with them.
    pub fn share_task_list(
        &self,
        href: &str,
        principal: &str,
        access: Option<crate::sync::dav::Access>,
    ) -> Result<()> {
        if !within_one() {
            let id = self
                .calendar_source_of(href)
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            return self.in_calendar_source(&id, || self.share_task_list(href, principal, access));
        }
        ensure!(
            !principal.is_empty() && principal.len() <= super::calendar::MOST_PRINCIPAL,
            t!("manage-calendar-not-someone-to-share-with")
        );
        self.with_shared_task_list(href, |s, id| {
            crate::sync::jscal::share_one(s, "TaskList", id, principal, access)
        })
    }
    /// Deletes task list `href` with its tasks, on its service (Exchange's
    /// into Deleted Items). Its tasks leave the Completed history too.
    pub fn delete_task_list(&self, href: &str) -> Result<()> {
        if !within_one() {
            let id = self
                .calendar_source_of(href)
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.in_calendar_source(&id, || self.delete_task_list(href))?;
            if self.store.preference(DEFAULT_TASK_LIST).as_deref() == Some(href) {
                self.set_default_task_list("")?;
            }
            return Ok(());
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        ensure!(
            self.task_list_changeable(href),
            t!("manage-tasks-this-list-cant-be-changed")
        );
        if let Some(a) = self.calendar_ews(&server)? {
            self.ews_delete_task_list(&a, href)?;
        } else if let Some(a) = self.calendar_jmap(&server)? {
            let id = href
                .strip_prefix("jmap:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_jmap_calendars(&a, |s| crate::sync::jscal::delete_task_list(s, id))?;
        } else if let Some(a) = self.calendar_graph(&server)? {
            let id = href
                .strip_prefix("todo:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_graph_calendars(&a, |s| s.delete_todo_list(id))?;
        } else if let Some(a) = self.calendar_google(&server)? {
            let id = href
                .strip_prefix("gtasks:")
                .with_context(|| t!("manage-tasks-not-a-task-list"))?;
            self.with_google(&a, |s| s.delete_task_list(id))?;
        } else if let Some(a) = self.source_drive_account()? {
            self.drive_delete_task_list(&a, href)?;
        } else {
            bail!(t!("manage-tasks-this-list-cant-be-changed"));
        }
        let mut lists = self.task_lists();
        lists.retain(|l| l.href != href);
        self.set_cal_pref(TASK_LISTS, &serde_json::to_string(&lists)?)?;
        let mut tasks = self.calendar_tasks();
        let before = tasks.len();
        tasks.retain(|t| t.calendar != href);
        if tasks.len() != before {
            self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        }
        let mut history = self.own_done();
        let before = history.len();
        history.retain(|t| t.calendar != href);
        if history.len() != before {
            self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)?;
        }
        if self.cal_pref(DEFAULT).as_deref() == Some(href) {
            self.set_cal_pref(DEFAULT, "")?;
        }
        Ok(())
    }

    /// Deletes task `uid` of the Completed history, from its server too
    /// where it's there (an app's removal, the local CalDAV server's).
    pub fn delete_done_task(&self, uid: &str) -> Result<()> {
        if !within_one() {
            let id = self.calendar_source_ids().into_iter().find(|id| {
                self.in_calendar_source(id, || self.own_done().iter().any(|t| t.event.uid == uid))
            });
            return match id {
                Some(id) => self.in_calendar_source(&id, || self.delete_done_task(uid)),
                None => Ok(()),
            };
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let mut history = self.own_done();
        if let Some(t) = history.iter().find(|t| t.event.uid == uid)
            && !t.href.is_empty()
        {
            self.calendar_delete(&server, t)?;
        }
        history.retain(|t| t.event.uid != uid);
        self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)
    }
    /// Keeps a task just done in the Completed history.
    pub(super) fn remember_done(&self, mut done: Stored) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        if done.event.completed_at == 0 {
            done.event.completed_at = now;
        }
        let mut history = self.own_done();
        history.retain(|t| t.event.uid != done.event.uid);
        history.insert(0, done);
        history.retain(|t| t.event.completed_at > now - DONE_FOR);
        history.truncate(MOST_DONE);
        self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)
    }
    pub(super) fn own_done(&self) -> Vec<Stored> {
        self.parsed_cal_pref::<Vec<Stored>>(TASKS_DONE)
            .as_ref()
            .clone()
    }
    /// The tasks done lately, newest first; outside any source, every
    /// source's.
    pub fn completed_tasks(&self) -> Vec<Stored> {
        self.cached_completed_tasks().as_ref().clone()
    }
    /// The tasks done lately as `completed_tasks` lists them, shared
    /// rather than copied (the history can be long, and the Tasks view
    /// counts it as it draws).
    pub(crate) fn cached_completed_tasks(&self) -> std::sync::Arc<Vec<Stored>> {
        self.merged_tasks(TASKS_DONE, |all| {
            all.sort_by_key(|t| std::cmp::Reverse(t.event.completed_at))
        })
    }
    /// Opens a done task (from the Completed history) again, on its server.
    pub fn reopen_task(&self, uid: &str) -> Result<Stored> {
        self.reopen_task_as(uid, TaskStatus::NotStarted)
    }
    /// Opens a done task again standing as `status` (under way, waiting,
    /// or not started), saved once.
    fn reopen_task_as(&self, uid: &str, status: TaskStatus) -> Result<Stored> {
        let status = match status {
            TaskStatus::Completed => TaskStatus::NotStarted,
            s => s,
        };
        if !within_one() {
            let id = self
                .calendar_source_ids()
                .into_iter()
                .find(|id| {
                    self.in_calendar_source(id, || {
                        self.own_done().iter().any(|t| t.event.uid == uid)
                    })
                })
                .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
            return self.in_calendar_source(&id, || self.reopen_task_as(uid, status));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let mut history = self.own_done();
        let index = history
            .iter()
            .position(|t| t.event.uid == uid)
            .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
        let mut task = history.remove(index);
        let before = task.event.clone();
        task.event.completed = false;
        task.event.completed_at = 0;
        task.event.status = status.word().into();
        let tell = self.failed_assigned_task(&before, &mut task.event);
        task.event.sequence += 1;
        let calendar = task.calendar.clone();
        let saved = self.calendar_save(&server, &calendar, &task)?;
        let mut tasks = self.calendar_tasks();
        tasks.retain(|t| t.event.uid != saved.event.uid);
        tasks.push(saved.clone());
        caldav::sort_tasks(&mut tasks);
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)?;
        if let Some(who) = tell {
            self.tell_task_failed(&saved.event, who)?;
        }
        Ok(saved)
    }
    /// Puts task `uid` where `status` says, as a card moved on the Board:
    /// done (into the Completed history, as `complete_task`), opened again
    /// from the history, or still to do and under way, waiting on others,
    /// or not started. Returns whether anything changed (nothing is sent
    /// where it stands so already).
    pub fn set_task_status(&self, uid: &str, status: TaskStatus) -> Result<bool> {
        let open = self
            .calendar_tasks()
            .into_iter()
            .find(|t| t.event.uid == uid);
        match (open, status) {
            (Some(_), TaskStatus::Completed) => {
                self.complete_task(uid, true)?;
                Ok(true)
            }
            (Some(_), s) => self.change_task(uid, &|e: &mut Event| {
                e.completed = false;
                e.status = s.word().to_owned();
            }),
            (None, TaskStatus::Completed) => {
                ensure!(
                    self.completed_tasks().iter().any(|t| t.event.uid == uid),
                    t!("manage-calendar-this-task-is-no-longer-on")
                );
                Ok(false)
            }
            (None, s) => self.reopen_task_as(uid, s).map(|_| true),
        }
    }
    /// Gives open task `uid` priority `priority` (1 the highest … 9 the
    /// lowest; 0 none). Returns whether it changed.
    pub fn set_task_priority(&self, uid: &str, priority: u8) -> Result<bool> {
        let priority = priority.min(9);
        self.change_task(uid, &|e: &mut Event| e.priority = priority)
    }
    /// Moves task `uid` to a column of the Board: its status, or a band of
    /// priority (keeping its own priority where it's of that band).
    /// Returns whether anything changed.
    pub fn move_on_board(&self, uid: &str, column: BoardColumn) -> Result<bool> {
        match column {
            BoardColumn::Status(s) => self.set_task_status(uid, s),
            BoardColumn::Priority(band) => {
                let current = self
                    .calendar_tasks()
                    .into_iter()
                    .find(|t| t.event.uid == uid)
                    .map(|t| t.event.priority)
                    .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
                self.set_task_priority(uid, band.priority_for(current))
            }
        }
    }
    /// Changes open task `uid` as `change` does, keeping the rest of it as
    /// the server has it (`ical::update_task`). Nothing is sent where
    /// nothing changed. Returns whether it changed.
    pub(in crate::manage::backend) fn change_task(
        &self,
        uid: &str,
        change: &dyn Fn(&mut Event),
    ) -> Result<bool> {
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.change_task(uid, change));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
        let mut tasks = self.calendar_tasks();
        let task = tasks
            .iter_mut()
            .find(|t| t.event.uid == uid)
            .with_context(|| t!("manage-calendar-this-task-is-no-longer-on"))?;
        let mut changed = task.event.clone();
        change(&mut changed);
        if changed == task.event {
            return Ok(false);
        }
        let tell = self.failed_assigned_task(&task.event, &mut changed);
        changed.sequence += 1;
        task.event = changed;
        let calendar = task.calendar.clone();
        *task = self.calendar_save(&server, &calendar, task)?;
        let repeats = !task.event.recurrence.is_empty();
        let told = tell.map(|who| (task.event.clone(), who));
        caldav::sort_tasks(&mut tasks);
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        // A repeating JMAP task: the occurrence to do may be another now.
        if repeats && self.calendar_jmap(&server)?.is_some() {
            self.sync_tasks()?;
        }
        if let Some((saved, who)) = told {
            self.tell_task_failed(&saved, who)?;
        }
        Ok(true)
    }
    /// Empties the Completed history (the tasks stay done on their servers).
    pub fn clear_completed_tasks(&self) -> Result<()> {
        if !within_one() {
            for id in self.calendar_source_ids() {
                self.in_calendar_source(&id, || self.clear_completed_tasks())?;
            }
            return Ok(());
        }
        if self
            .cal_pref(TASKS_DONE)
            .is_some_and(|d| !d.is_empty() && d != "[]")
        {
            self.set_cal_pref(TASKS_DONE, "[]")?;
        }
        Ok(())
    }

    /// The mail accounts whose task service can be added: Outlook on
    /// Microsoft Graph (To Do), Google (Google Tasks) and Exchange (its
    /// tasks), not set up already. An Exchange account whose calendars are
    /// a source has its tasks there.
    pub fn task_service_accounts(&self) -> Vec<Account> {
        let mut taken: Vec<String> = self
            .calendar_source_ids()
            .into_iter()
            .filter_map(|id| self.in_calendar_source(&id, || self.calendar_server()))
            .filter(|s| s.tasks_only || !s.ews_account.is_empty())
            .filter_map(|s| s.account().map(str::to_owned))
            .collect();
        taken.sort();
        taken.dedup();
        self.store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .filter(|a| match MailProvider::of(a) {
                Some(MailProvider::Graph | MailProvider::Google) => a.oauth,
                Some(MailProvider::Ews) => a.ews(),
                _ => false,
            })
            .filter(|a| !taken.contains(&a.id))
            .collect()
    }
    /// Adds mail account `a`'s task service as a source of tasks: Microsoft
    /// To Do for Outlook on Microsoft Graph, Google Tasks for Google. Asks
    /// for access in the browser first, where it wasn't given (`cancel`
    /// stops that). Returns how many tasks are to do there.
    pub fn connect_task_service(&self, a: &Account, cancel: Arc<AtomicBool>) -> Result<usize> {
        let server = match MailProvider::of(a) {
            Some(MailProvider::Graph) => {
                self.grant_graph(a, crate::sync::oauth::GRAPH_TASKS, cancel)?;
                caldav::Server {
                    url: crate::sync::graph::BASE.to_owned(),
                    user: a.email.clone(),
                    graph_account: a.id.clone(),
                    tasks_only: true,
                    label: t!("manage-tasks-microsoft-to-do", email = a.email),
                    ..Default::default()
                }
            }
            Some(MailProvider::Google) => {
                self.grant_google(a, crate::sync::oauth::GOOGLE_TASKS, cancel)?;
                caldav::Server {
                    url: crate::sync::google::CALENDAR_BASE.to_owned(),
                    user: a.email.clone(),
                    google_account: a.id.clone(),
                    tasks_only: true,
                    label: t!("manage-tasks-google-tasks", email = a.email),
                    ..Default::default()
                }
            }
            Some(MailProvider::Ews) => {
                ensure!(a.ews(), t!("manage-tasks-only-outlook-and-google"));
                caldav::Server {
                    url: a.ews_endpoint(),
                    user: a.email.clone(),
                    ews_account: a.id.clone(),
                    tasks_only: true,
                    label: t!("manage-tasks-exchange-tasks", email = a.email),
                    ..Default::default()
                }
            }
            _ => bail!(t!("manage-tasks-only-outlook-and-google")),
        };
        self.add_calendar_source(|| {
            self.start_source(&server)?;
            self.sync_remote_tasks(&server)
        })
    }
    /// Microsoft Graph: asks, in the browser, for `scope` on top of what the
    /// account was given, and keeps the sign-in that covers it all.
    pub(crate) fn grant_graph(
        &self,
        a: &Account,
        scope: &str,
        cancel: Arc<AtomicBool>,
    ) -> Result<()> {
        ensure!(
            a.graph() && a.oauth,
            t!("manage-tasks-only-outlook-and-google")
        );
        let secret = self.credentials(a)?;
        let mut asked: Vec<&str> = secret.extra_scopes.split_whitespace().collect();
        if asked.contains(&scope) {
            return Ok(());
        }
        asked.push(scope);
        let grant = crate::sync::oauth::authorize_with(a, &asked, cancel)?;
        let (secret, _) = crate::sync::oauth::redeem(a, &grant)?;
        self.save_credentials(&a.id, &secret)?;
        self.graph.lock().unwrap().remove(&a.id);
        Ok(())
    }

    /// Reads a source of tasks alone (To Do, Google Tasks, Exchange): its
    /// lists, and the tasks still to do in them.
    pub(super) fn sync_remote_tasks(&self, server: &caldav::Server) -> Result<usize> {
        if let Some(a) = self.calendar_ews(server)? {
            return self.sync_ews_tasks(&a);
        }
        let now = chrono::Utc::now().timestamp();
        let (prefix, lists, found): (&str, Vec<RemoteList>, Vec<RemoteTask>) =
            if let Some(a) = self.calendar_graph(server)? {
                let (lists, found) = self.with_graph_calendars(&a, |s| {
                    let lists = s.todo_lists()?;
                    let found = s.todo_tasks(&lists)?;
                    Ok((lists, found))
                })?;
                ("todo", lists, found)
            } else if let Some(a) = self.calendar_google(server)? {
                let (lists, found) = self.with_google(&a, |s| {
                    let lists = s.task_lists()?;
                    let found = s.tasks(&lists)?;
                    Ok((lists, found))
                })?;
                ("gtasks", lists, found)
            } else {
                bail!(t!("manage-tasks-only-outlook-and-google"));
            };
        if let Some(first) = lists
            .iter()
            .find(|l| l.default && l.writable)
            .or(lists.iter().find(|l| l.writable))
            && self.cal_pref(DEFAULT).is_none_or(|d| d.is_empty())
        {
            self.set_cal_pref(DEFAULT, &format!("{prefix}:{}", first.id))?;
        }
        let lists: Vec<caldav::Calendar> = lists
            .into_iter()
            .map(|l| caldav::Calendar {
                href: format!("{prefix}:{}", l.id),
                name: l.name,
                writable: l.writable,
                components: vec!["VTODO".into()],
                primary: l.default,
                ..Default::default()
            })
            .collect();
        let mut tasks = remote_stored(prefix, found);
        self.merge_kept(&mut tasks);
        // What's kept of tasks gone (done elsewhere and cleared, deleted)
        // goes, but not of those in the history, which can come back.
        let mut kept = self.kept();
        let done = self.own_done();
        let before = kept.len();
        kept.retain(|uid, _| tasks.iter().chain(&done).any(|t| &t.event.uid == uid));
        if kept.len() != before {
            self.set_cal_pref(TASK_EXTRAS, &serde_json::to_string(&kept)?)?;
        }
        caldav::sort_tasks(&mut tasks);
        let count = tasks.len();
        self.set_cal_pref(TASK_LISTS, &serde_json::to_string(&lists)?)?;
        self.set_cal_pref(TASKS, &serde_json::to_string(&tasks)?)?;
        self.set_cal_pref(SYNCED, &now.to_string())?;
        Ok(count)
    }
    /// Saves a task in a source of tasks alone, in list `calendar`. Its UID
    /// becomes its id there (`sync::tasks`).
    pub(super) fn save_remote_task(
        &self,
        server: &caldav::Server,
        calendar: &str,
        stored: &Stored,
    ) -> Result<Stored> {
        ensure!(
            stored.event.task,
            t!("manage-tasks-this-account-keeps-only-tasks")
        );
        let before = self
            .calendar_tasks()
            .into_iter()
            .find(|t| !stored.href.is_empty() && t.href == stored.href);
        let (prefix, list) = calendar
            .split_once(':')
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        let id = stored
            .href
            .split_once(':')
            .map(|(_, id)| id)
            .filter(|i| !i.is_empty());
        let (id, etag) = match (
            prefix,
            self.calendar_graph(server)?,
            self.calendar_google(server)?,
        ) {
            ("todo", Some(a), _) => {
                let link_added = !stored.event.url.is_empty()
                    && before.is_some_and(|b| b.event.url != stored.event.url);
                self.with_graph_calendars(&a, |s| {
                    s.save_todo_task(list, id, &stored.event, link_added)
                })?
            }
            ("gtasks", _, Some(a)) => {
                self.with_google(&a, |s| s.save_task(list, id, &stored.event))?
            }
            _ => bail!(t!("manage-tasks-not-a-task-list")),
        };
        ensure!(
            !id.is_empty(),
            t!("manage-tasks-the-service-didnt-say-which-task")
        );
        let saved = Stored {
            event: Event {
                uid: id.clone(),
                ..stored.event.clone()
            },
            calendar: calendar.to_owned(),
            href: format!("{prefix}:{id}"),
            etag,
            ..stored.clone()
        };
        self.keep_extras(&saved)?;
        Ok(saved)
    }
    /// Removes a task from a source of tasks alone.
    pub(super) fn delete_remote_task(
        &self,
        server: &caldav::Server,
        stored: &Stored,
    ) -> Result<()> {
        let Some((prefix, id)) = stored.href.split_once(':').filter(|(_, id)| !id.is_empty())
        else {
            return Ok(());
        };
        let list = stored
            .calendar
            .split_once(':')
            .map(|(_, l)| l)
            .unwrap_or_default();
        match (
            prefix,
            self.calendar_graph(server)?,
            self.calendar_google(server)?,
        ) {
            ("todo", Some(a), _) => {
                self.with_graph_calendars(&a, |s| s.delete_todo_task(list, id))?
            }
            ("gtasks", _, Some(a)) => self.with_google(&a, |s| s.delete_task(list, id))?,
            _ => bail!(t!("manage-tasks-not-a-task-list")),
        }
        let mut kept = self.kept();
        if kept.remove(&stored.event.uid).is_some() {
            self.set_cal_pref(TASK_EXTRAS, &serde_json::to_string(&kept)?)?;
        }
        Ok(())
    }

    /// What's kept here of a source's tasks that its service doesn't keep.
    fn kept(&self) -> std::collections::BTreeMap<String, Kept> {
        self.cal_pref(TASK_EXTRAS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    /// Keeps what a task service doesn't of task `t`, just saved there.
    fn keep_extras(&self, t: &Stored) -> Result<()> {
        let Some(keeps) = Keeps::of(&t.href) else {
            return Ok(());
        };
        let mut kept = self.kept();
        let mine = Kept::of(&t.event, &keeps);
        let changed = if mine == Kept::default() {
            kept.remove(&t.event.uid).is_some()
        } else {
            kept.insert(t.event.uid.clone(), mine.clone()) != Some(mine)
        };
        if changed {
            self.set_cal_pref(TASK_EXTRAS, &serde_json::to_string(&kept)?)?;
        }
        Ok(())
    }
    /// Puts back on tasks read from a service what's kept here of them.
    fn merge_kept(&self, tasks: &mut [Stored]) {
        let kept = self.kept();
        for t in tasks {
            if let (Some(keeps), Some(k)) = (Keeps::of(&t.href), kept.get(&t.event.uid)) {
                k.merge(&mut t.event, &keeps);
            }
        }
    }
}

/// Tasks read from a task service as kept: `prefix:` lists and hrefs.
fn remote_stored(prefix: &str, found: Vec<RemoteTask>) -> Vec<Stored> {
    found
        .into_iter()
        .map(|t| Stored {
            event: t.event,
            calendar: format!("{prefix}:{}", t.list),
            href: format!("{prefix}:{}", t.id),
            etag: t.etag,
            ..Default::default()
        })
        .collect()
}

/// What a task service keeps of a task itself (by its href); `None` for
/// servers that keep it all (CalDAV, JMAP).
#[derive(Clone, Copy, Debug, Default)]
struct Keeps {
    /// Exactly (`false`: To Do's three steps, or none at all).
    priority: bool,
    /// Some priority: To Do's high, normal or low.
    some_priority: bool,
    tags: bool,
    due: bool,
    due_time: bool,
    notes: bool,
    url: bool,
    /// Whether it's under way or waiting (To Do's status); every service
    /// keeps whether it's done.
    status: bool,
}

impl Keeps {
    fn of(href: &str) -> Option<Self> {
        let (prefix, id) = href.split_once(':')?;
        match prefix {
            // Google: a due day, notes (and the link on them).
            "gtasks" => Some(Self {
                due: true,
                notes: true,
                url: true,
                ..Default::default()
            }),
            // A To Do step: its name alone.
            "todo" if id.contains(crate::sync::graph::todo::STEP) => Some(Self::default()),
            "todo" => Some(Self {
                some_priority: true,
                tags: true,
                due: true,
                notes: true,
                url: true,
                status: true,
                ..Default::default()
            }),
            _ => None,
        }
    }
}

/// What's kept here of a task that its service doesn't keep.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Kept {
    #[serde(default, skip_serializing_if = "is_zero")]
    priority: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    /// A due time (or date, where the service keeps none).
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    due: i64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    all_day: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    notes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    url: String,
    /// An open task's status other than not started (`Event::status`:
    /// IN-PROCESS, `ical::WAITING`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    status: String,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}
fn is_zero_i64(n: &i64) -> bool {
    *n == 0
}

impl Kept {
    /// What `keeps` leaves out of task `e`.
    fn of(e: &Event, keeps: &Keeps) -> Self {
        Self {
            priority: if keeps.priority { 0 } else { e.priority },
            tags: if keeps.tags {
                Vec::new()
            } else {
                e.categories.clone()
            },
            due: match (keeps.due, keeps.due_time) {
                (false, _) => e.start,
                (true, false) if !e.all_day => e.start,
                _ => 0,
            },
            all_day: !keeps.due && e.all_day,
            notes: if keeps.notes {
                String::new()
            } else {
                e.description.clone()
            },
            url: if keeps.url {
                String::new()
            } else {
                e.url.clone()
            },
            status: match TaskStatus::of(e) {
                TaskStatus::InProgress | TaskStatus::Waiting if !keeps.status => e.status.clone(),
                _ => String::new(),
            },
        }
    }
    /// Puts it back on task `e` as read from the service, where the
    /// service still says what it said: a due time only on the day the
    /// service has it due, a priority only where it's To Do's same step.
    fn merge(&self, e: &mut Event, keeps: &Keeps) {
        use crate::sync::tasks::importance;
        if !keeps.priority
            && self.priority != 0
            && (!keeps.some_priority || importance(self.priority) == importance(e.priority))
        {
            e.priority = self.priority;
        }
        if !keeps.tags && e.categories.is_empty() {
            e.categories = self.tags.clone();
        }
        if !keeps.notes && e.description.is_empty() {
            e.description = self.notes.clone();
        }
        if !keeps.url && e.url.is_empty() {
            e.url = self.url.clone();
        }
        // Under way or waiting while the service still has it to do; one
        // done there is done.
        if !keeps.status
            && !e.completed
            && matches!(e.status.as_str(), "" | "NEEDS-ACTION")
            && matches!(
                self.status.as_str(),
                "IN-PROCESS" | crate::sync::ical::WAITING
            )
        {
            e.status = self.status.clone();
        }
        if !keeps.due {
            if self.due != 0 {
                e.start = self.due;
                e.end = self.due;
                e.all_day = self.all_day;
            }
        } else if !keeps.due_time && self.due != 0 && e.start != 0 && e.all_day {
            let day = chrono::DateTime::from_timestamp(self.due, 0)
                .map(|d| d.with_timezone(&chrono::Local).date_naive());
            let due = chrono::DateTime::from_timestamp(e.start, 0).map(|d| d.date_naive());
            if day.is_some() && day == due {
                e.start = self.due;
                e.end = self.due;
                e.all_day = false;
            }
        }
    }
}

/// A draft's fields on a task.
fn apply(e: &mut Event, d: &TaskDraft) {
    e.summary = d.summary.trim().to_owned();
    e.description = d.notes.trim().to_owned();
    e.start = d.due;
    e.end = d.due;
    e.all_day = d.all_day && d.due != 0;
    e.priority = d.priority.min(9);
    e.categories = d.tags.clone();
    e.parent = d.parent.clone();
    e.url = d.url.trim().to_owned();
    if let Some(rule) = &d.repeat {
        e.recurrence = rule.trim().to_owned();
    }
    if let Some(estimate) = d.estimate {
        e.set_estimated_duration(estimate);
    }
    // A task standing so already keeps its own word (PENDING).
    if let Some(s) = d
        .status
        .filter(|s| *s != TaskStatus::Completed && *s != TaskStatus::of(e))
    {
        e.status = s.word().to_owned();
    }
}

#[cfg(test)]
#[path = "tasks_tests.rs"]
mod tests;
