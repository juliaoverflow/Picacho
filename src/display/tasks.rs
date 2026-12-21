//! The Tasks view: every source's tasks in a workspace of their own, from
//! the sidebar (and from Mailboxes on phones) beside Calendar and Contacts.
//! Today (with what's overdue), Upcoming, Overdue, All and the Completed
//! history; tasks by list and by tag; a priority, tags, notes and subtasks;
//! and tasks made from email ("Add to Tasks" on a message or the text
//! chosen in it), which open that email again. Task services that aren't
//! calendars (Microsoft To Do, Google Tasks, an Exchange account's tasks)
//! are added here too; their lists are made, renamed and deleted here, and
//! Exchange's tasks can repeat.
//!
//! The same tasks are shown as a list or as a Board: columns by status
//! (Not started, In progress, Waiting, Completed) or by priority, a card
//! dragged from one column to another moving the task there (done, opened
//! again, under way, waiting, or given that priority), or moved with its
//! Move menu from the keyboard and on phones. Which is shown, and how the
//! Board groups, is remembered.
//!
//! What tasks are and where they're kept is the backend's
//! (`manage::backend::calendar::tasks`).
use super::item_editors::{ItemForm, ItemKind, ItemMark};
use super::multi_input::MultiField;
use super::*;
use crate::manage::backend::calendar::tasks::{
    self as model, BoardColumn, BoardGrouping, Due, PriorityBand, TaskDraft, TaskStatus,
};
use crate::sync::caldav::Stored;

/// Whether the tasks are shown as a list or a Board (the preference).
pub(super) const TASKS_LAYOUT: &str = "tasks_layout";
/// How the Board groups its columns (the preference).
pub(super) const TASKS_BOARD_GROUP: &str = "tasks_board_group";
/// The most cards a column shows until all are asked for: a column of
/// thousands is laid out on each frame otherwise.
pub(super) const BOARD_CARDS: usize = 100;
/// The most cards moved while a save is under way that wait their turn.
const MOST_QUEUED_MOVES: usize = 50;

/// How the open tasks are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum TaskLayout {
    #[default]
    List,
    Board,
}

/// A card dragged on the Board: its task (its UID), named as it follows
/// the pointer.
#[derive(Clone, Debug)]
pub(super) struct TaskCardDrag {
    pub(super) uid: String,
    pub(super) label: String,
}

/// A column's name on the Board.
pub(super) fn column_label(column: BoardColumn) -> &'static str {
    match column {
        BoardColumn::Status(s) => status_label(s),
        BoardColumn::Priority(PriorityBand::High) => t!("tasks-priority-high"),
        BoardColumn::Priority(PriorityBand::Medium) => t!("tasks-priority-medium"),
        BoardColumn::Priority(PriorityBand::Low) => t!("tasks-priority-low"),
        BoardColumn::Priority(PriorityBand::None) => t!("tasks-board-no-priority"),
    }
}

fn status_label(s: TaskStatus) -> &'static str {
    match s {
        TaskStatus::NotStarted => t!("tasks-status-not-started"),
        TaskStatus::InProgress => t!("tasks-status-in-progress"),
        TaskStatus::Waiting => t!("tasks-status-waiting"),
        TaskStatus::Failed => t!("tasks-status-failed"),
        TaskStatus::Completed => t!("tasks-completed"),
    }
}

/// A column's mark: by status, grey to do, blue under way, yellow waiting,
/// green done; by priority, as tasks' priorities are drawn.
fn column_color(column: BoardColumn, c: Colors) -> u32 {
    match column {
        BoardColumn::Status(TaskStatus::NotStarted) => c.muted,
        BoardColumn::Status(TaskStatus::InProgress) => Hue::Blue.ink(c),
        BoardColumn::Status(TaskStatus::Waiting) => c.warning,
        BoardColumn::Status(TaskStatus::Failed) => c.danger,
        BoardColumn::Status(TaskStatus::Completed) => c.success,
        BoardColumn::Priority(PriorityBand::High) => c.danger,
        BoardColumn::Priority(PriorityBand::Medium) => c.warning,
        BoardColumn::Priority(PriorityBand::Low) => Hue::Blue.ink(c),
        BoardColumn::Priority(PriorityBand::None) => c.muted,
    }
}

/// A status's icon beside its name.
fn status_icon(s: TaskStatus) -> &'static str {
    match s {
        TaskStatus::NotStarted => "circle",
        TaskStatus::InProgress => "circle-dot",
        TaskStatus::Waiting => "hourglass",
        TaskStatus::Failed => "circle-x",
        TaskStatus::Completed => "circle-check",
    }
}

/// How long a task should take (RFC 10051's ESTIMATED-DURATION), short:
/// minutes under an hour, else hours and minutes.
pub(super) fn estimate_text(seconds: i64) -> String {
    let minutes = (seconds + 59) / 60;
    let (hours, minutes) = (minutes / 60, minutes % 60);
    if hours == 0 {
        t!("tasks-estimate-minutes", minutes = minutes)
    } else if minutes == 0 {
        t!("tasks-estimate-hours", hours = hours)
    } else {
        t!(
            "tasks-estimate-hours-minutes",
            hours = hours,
            minutes = minutes
        )
    }
}

/// What every card of a Board is drawn with: today (for what's overdue),
/// each open task's name (a subtask's parent) and how many subtasks it has,
/// and each list's name.
struct CardContext<'a> {
    today: chrono::NaiveDate,
    names: &'a HashMap<String, String>,
    subtasks: &'a HashMap<String, usize>,
    list_name: &'a dyn Fn(&str) -> String,
}

/// The estimates the task editor offers, in minutes (RFC 10051's
/// ESTIMATED-DURATION); one made elsewhere shows beside them.
const ESTIMATES: [i64; 6] = [15, 30, 60, 120, 240, 480];

/// The statuses the task editor offers: done is its checkbox's.
const OPEN_STATUSES: [TaskStatus; 4] = [
    TaskStatus::NotStarted,
    TaskStatus::InProgress,
    TaskStatus::Waiting,
    TaskStatus::Failed,
];

/// Which tasks the view lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum TaskFilter {
    /// Due today, and what's overdue above it.
    #[default]
    Today,
    Upcoming,
    Overdue,
    All,
    Completed,
}

impl TaskFilter {
    const ALL: [Self; 5] = [
        Self::Today,
        Self::Upcoming,
        Self::Overdue,
        Self::All,
        Self::Completed,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Today => t!("tasks-today"),
            Self::Upcoming => t!("tasks-upcoming"),
            Self::Overdue => t!("tasks-overdue"),
            Self::All => t!("tasks-all"),
            Self::Completed => t!("tasks-completed"),
        }
    }
    /// Whether a task due as `due` is listed.
    fn lists(self, due: Due) -> bool {
        match self {
            Self::Today => matches!(due, Due::Today | Due::Overdue),
            Self::Upcoming => due == Due::Upcoming,
            Self::Overdue => due == Due::Overdue,
            Self::All => true,
            Self::Completed => false,
        }
    }
}

/// The priorities offered, as RFC 5545 has them: none, low, medium, high.
const PRIORITIES: [u8; 4] = [0, 9, 5, 1];

fn priority_label(p: u8) -> &'static str {
    match p {
        1..=4 => t!("tasks-priority-high"),
        5 => t!("tasks-priority-medium"),
        6..=9 => t!("tasks-priority-low"),
        _ => t!("tasks-priority-none"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum TaskAction {
    Filter(TaskFilter),
    /// Only this list's tasks (its href), or every list's.
    List(Option<String>),
    /// Only tasks with this tag, or all.
    Tag(Option<String>),
    /// Adds the task typed in the quick-add field.
    QuickAdd,
    /// Opens the editor for a new task, a subtask of this one (its UID).
    New(Option<String>),
    /// Opens the editor on a task (its UID).
    Edit(String),
    Priority(u8),
    /// The list the edited task goes to (its href).
    TargetList(String),
    Save,
    Cancel,
    Delete(String),
    /// Marks a task (its UID) done.
    Done(String),
    /// Opens a done task (its UID) again.
    Reopen(String),
    ClearCompleted,
    /// Opens the email a task links to (its `mid:` link), or the link.
    OpenLink(String),
    /// Adds a task about a message (its id), with the text chosen in it.
    FromMail(String, Option<String>),
    /// Adds a task for each deadline and action item in a message's (its
    /// id) conversation.
    Extract(String),
    Sync,
    /// Adds a mail account's task service (its id): To Do or Google Tasks.
    ConnectService(String),
    /// Makes a list (its href) the one new tasks go to.
    DefaultList(String),
    /// Reads a task service (its source id) again, or removes it.
    SyncSource(String),
    RemoveSource(String),
    /// Shows the task services in place of the tasks, or hides them.
    Services(bool),
    /// Shows the tasks as a list or a Board.
    Layout(TaskLayout),
    /// Groups the Board's columns by status or by priority.
    Group(BoardGrouping),
    /// Moves a task (its UID) to a column of the Board: dropped there, or
    /// chosen from its Move menu.
    MoveTo(String, BoardColumn),
    /// Shows every card of a column, past `BOARD_CARDS`.
    ShowColumn(BoardColumn),
    /// Where the edited task stands while to do.
    Status(TaskStatus),
    /// How the edited task repeats (an RRULE; empty: it doesn't).
    Repeat(String),
    /// How long the edited task should take (seconds; `None`: unsaid).
    Estimate(Option<i64>),
    /// Starts naming a new list.
    NewList,
    /// The source a new list goes to (its id).
    ListSource(String),
    /// Starts renaming a list (its href).
    RenameList(String),
    /// Makes or renames the list being named.
    SaveList,
    CancelList,
    /// Deletes a list (its href) with its tasks.
    DeleteList(String),
}

/// A list being named: a new one in a source (its id), or one (its href)
/// being renamed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ListNaming {
    New(String),
    Rename(String),
}

/// The task editor: a new task, or the one being changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Editing {
    New,
    Task(String),
}

pub(super) struct TasksView {
    pub(super) filter: TaskFilter,
    pub(super) list: Option<String>,
    pub(super) tag: Option<String>,
    pub(super) quick: Entity<InputState>,
    pub(super) quick_due: Entity<InputState>,
    pub(super) title: Entity<InputState>,
    pub(super) due: Entity<InputState>,
    pub(super) notes: Entity<TextareaState>,
    pub(super) tags: super::multi_input::MultiInput,
    pub(super) editing: Option<Editing>,
    pub(super) priority: u8,
    pub(super) target: String,
    pub(super) parent: String,
    pub(super) url: String,
    /// How the edited task repeats, and how it did when opened (a rule
    /// changed only when chosen).
    pub(super) repeat: String,
    pub(super) repeat_before: String,
    /// How long the edited task should take (seconds), and how long when
    /// opened (an estimate changed only when chosen).
    pub(super) estimate: Option<i64>,
    pub(super) estimate_before: Option<i64>,
    /// The list being named, and its name as typed.
    pub(super) naming: Option<ListNaming>,
    pub(super) list_name: Entity<InputState>,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
    /// The task services shown in place of the tasks.
    pub(super) services: bool,
    /// A list or the Board, and how the Board groups.
    pub(super) layout: TaskLayout,
    pub(super) grouping: BoardGrouping,
    /// The Board's columns showing all their cards.
    pub(super) columns_shown: std::collections::HashSet<BoardColumn>,
    /// A card moved and not yet saved: shown in its new column meanwhile.
    pub(super) moving: Option<(String, BoardColumn)>,
    /// Cards moved while another job ran, oldest first, each to move once
    /// it's done (whether its notice can put it back): shown where they're
    /// going meanwhile. At most `MOST_QUEUED_MOVES`.
    pub(super) queued_moves: std::collections::VecDeque<(String, BoardColumn, bool)>,
    /// Action items being read by the summary model (`extract_action_items`):
    /// raising it stops them.
    pub(super) extracting: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// Where the edited task stands, and stood when opened (a status
    /// changed only when chosen).
    pub(super) status: TaskStatus,
    pub(super) status_before: TaskStatus,
    /// The sidebar's count of tasks due now, with what it was counted from
    /// (`tasks_due_now`): the sidebar is drawn often, the tasks seldom change.
    due_now: std::cell::Cell<Option<(u64, usize)>>,
}

impl TasksView {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            filter: TaskFilter::default(),
            list: None,
            tag: None,
            quick: input(t!("tasks-add-a-task"), false, window, cx),
            quick_due: input(t!("tasks-due-placeholder"), false, window, cx),
            title: input(t!("tasks-title"), false, window, cx),
            due: input(t!("tasks-due-placeholder"), false, window, cx),
            notes: super::notes_field::notes_area(t!("tasks-notes"), window, cx),
            tags: super::multi_input::MultiInput::new(
                t!("multi-input-tag-placeholder"),
                window,
                cx,
            ),
            editing: None,
            priority: 0,
            target: String::new(),
            parent: String::new(),
            url: String::new(),
            repeat: String::new(),
            repeat_before: String::new(),
            estimate: None,
            estimate_before: None,
            naming: None,
            list_name: input(t!("tasks-list-name"), false, window, cx),
            busy: false,
            error: None,
            services: false,
            layout: TaskLayout::default(),
            grouping: BoardGrouping::default(),
            columns_shown: Default::default(),
            moving: None,
            queued_moves: Default::default(),
            extracting: None,
            status: TaskStatus::NotStarted,
            status_before: TaskStatus::NotStarted,
            due_now: std::cell::Cell::new(None),
        }
    }
    /// Shown as when Picacho was last open: a list or the Board, and how
    /// the Board grouped.
    pub(super) fn with_saved_layout(mut self, store: &crate::manage::store::Store) -> Self {
        self.layout = match store.preference(TASKS_LAYOUT).as_deref() {
            Some("board") => TaskLayout::Board,
            _ => TaskLayout::List,
        };
        self.grouping = match store.preference(TASKS_BOARD_GROUP).as_deref() {
            Some("priority") => BoardGrouping::Priority,
            _ => BoardGrouping::Status,
        };
        self
    }
    /// Whether the Board is what's shown: it is for what's to do, not the
    /// Completed history (which the Board's last column shows).
    pub(super) fn board_shown(&self) -> bool {
        self.layout == TaskLayout::Board && self.filter != TaskFilter::Completed
    }
}

/// The narrowest window the Tasks view puts its rail beside the tasks in.
const TASKS_RAIL_WINDOW: f32 = 1100.;
/// On a tablet, the room across (it has no sidebar) the rail goes beside
/// the tasks from.
const TASKS_RAIL_TABLET: f32 = 820.;

/// A field drawn without its own frame, inside a frame of the page's.
fn quiet_field(input: Input, c: Colors) -> Input {
    input.appearance(false).when(c.touch, |i| {
        i.h(px(super::mobile::TOUCH)).text_size(c.ts(16.))
    })
}

/// What extracting a conversation's action items came to.
enum Extracted {
    /// None found; `encrypted`: some of its mail was left out, encrypted.
    Nothing {
        encrypted: bool,
    },
    Added(crate::manage::backend::calendar::tasks::AddedItems),
}

/// Reads the conversation `sources` (each message with its account,
/// whether its mailbox keeps it encrypted, and whether the person sent
/// it) for its deadlines and action items, by rules and, `with_model`, by
/// the summary model too, and adds them as tasks. Off the window's thread.
/// `Stopped` once `cancel` is raised.
fn read_action_items(
    b: &Backend,
    sources: Vec<(Mail, Option<Account>, bool, bool)>,
    with_model: bool,
    cancel: &std::sync::atomic::AtomicBool,
) -> anyhow::Result<Extracted> {
    use crate::manage::action_items;
    use crate::manage::summarize::sources::{Reading, keep_in_memory, readable};
    let mut read = Vec::with_capacity(sources.len());
    let mut encrypted = false;
    for (mail, account, zero_access, mine) in sources {
        let mail = readable(b, mail, account.as_ref(), Reading::Asked);
        if keep_in_memory(b, &mail, zero_access) {
            encrypted = true;
            continue;
        }
        let new_text = action_items::new_text(&mail);
        read.push((mail, new_text, mine));
    }
    let read: Vec<(&Mail, &str, bool)> = read
        .iter()
        .map(|(m, t, mine)| (m, t.as_str(), *mine))
        .collect();
    let items =
        action_items::in_mail_with_model(&b.store, &read, &chrono::Local, with_model, cancel)?;
    if items.is_empty() {
        return Ok(Extracted::Nothing { encrypted });
    }
    Ok(Extracted::Added(b.add_action_items(&items)?))
}

/// When a task is due, as the list says it.
pub(super) fn due_text(e: &crate::sync::ical::Event) -> String {
    let Some(at) = chrono::DateTime::from_timestamp(e.start, 0).filter(|_| e.start != 0) else {
        return String::new();
    };
    if e.all_day {
        at.local(t!("dates-weekday-month-day"))
    } else {
        at.with_timezone(&chrono::Local)
            .local(t!("dates-weekday-month-day-time"))
    }
}

impl MailApp {
    /// Runs a task job in the background, the view busy meanwhile; its
    /// text is the notice shown when done, its error the view's.
    fn tasks_run(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.tasks.busy {
            return;
        }
        self.tasks.busy = true;
        self.tasks.error = None;
        self.task(cx, job, |this, result, cx| {
            this.tasks.busy = false;
            match result {
                Ok(done) => this.notice(done, false, cx),
                Err(e) => this.tasks.error = Some(format!("{e:#}")),
            }
            this.next_task_move(cx);
        });
    }

    /// Reads every source's tasks again, quietly (opening the view).
    pub(super) fn sync_tasks_quietly(&mut self, cx: &mut Context<Self>) {
        if self.backend.calendar_server().is_none() {
            return;
        }
        self.task(
            cx,
            |b| {
                let n = b.sync_tasks()?;
                // TASK-MODE's overdue failures (RFC 10051 §10.4): not worth
                // failing the read for.
                let _ = b.fail_overdue_tasks();
                Ok(n)
            },
            |_, _, cx| cx.notify(),
        );
    }

    /// Reads what was done lately on the servers into the Completed
    /// history, quietly.
    pub(super) fn sync_completed_quietly(&mut self, cx: &mut Context<Self>) {
        if self.backend.calendar_server().is_none() {
            return;
        }
        self.task(cx, |b| b.sync_completed_tasks(), |_, _, cx| cx.notify());
    }

    /// Reads the task editor's due field: empty is none; else a date, a
    /// date and time, or words ("tomorrow 5pm").
    fn read_due(&self, text: &str, zone: Option<chrono_tz::Tz>) -> Option<(i64, bool)> {
        let text = text.trim();
        if text.is_empty() {
            return Some((0, false));
        }
        // In the task's zone (this computer's for a new one), never the
        // event editor's.
        self.read_when_in(text, zone)
            .map(|(t, all_day, _)| (t, all_day))
    }

    fn set_input<M: InputModeKind>(
        input: &Entity<gpui_base::input::InputBaseState<M>>,
        text: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = text.into();
        input.update(cx, |i, cx| i.set_text(text, w, cx));
    }

    pub(super) fn tasks_action(
        &mut self,
        action: TaskAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TaskAction::Filter(f) => {
                // What was done elsewhere too, read when the history is shown.
                if f == TaskFilter::Completed && self.tasks.filter != f {
                    self.sync_completed_quietly(cx);
                }
                self.tasks.filter = f;
                self.tasks.services = false;
            }
            TaskAction::List(l) => {
                self.tasks.list = l;
                self.tasks.services = false;
            }
            TaskAction::Tag(t) => {
                self.tasks.tag = t;
                self.tasks.services = false;
            }
            TaskAction::Services(on) => self.tasks.services = on,
            TaskAction::Layout(layout) => {
                self.tasks.layout = layout;
                self.tasks.services = false;
                if layout == TaskLayout::Board {
                    // The Board is for what's to do; its last column is
                    // the history.
                    if self.tasks.filter == TaskFilter::Completed {
                        self.tasks.filter = TaskFilter::All;
                    }
                    if self.tasks.grouping == BoardGrouping::Status {
                        self.sync_completed_quietly(cx);
                    }
                }
                self.backend.store.set_preference_soon(
                    TASKS_LAYOUT,
                    match layout {
                        TaskLayout::List => "list",
                        TaskLayout::Board => "board",
                    },
                );
            }
            TaskAction::Group(grouping) => {
                if grouping == BoardGrouping::Status && self.tasks.grouping != grouping {
                    self.sync_completed_quietly(cx);
                }
                self.tasks.grouping = grouping;
                self.tasks.columns_shown.clear();
                self.backend.store.set_preference_soon(
                    TASKS_BOARD_GROUP,
                    match grouping {
                        BoardGrouping::Status => "status",
                        BoardGrouping::Priority => "priority",
                    },
                );
            }
            TaskAction::MoveTo(uid, to) => self.move_task_to(uid, to, true, cx),
            TaskAction::ShowColumn(column) => {
                self.tasks.columns_shown.insert(column);
            }
            TaskAction::Status(s) => {
                if OPEN_STATUSES.contains(&s) {
                    self.tasks.status = s;
                }
            }
            TaskAction::QuickAdd => {
                let summary = self.tasks.quick.read(cx).value().trim().to_owned();
                if summary.is_empty() {
                    self.tasks.error = Some(t!("manage-calendar-give-the-task-a-name").into());
                    cx.notify();
                    return;
                }
                let due_text = self.tasks.quick_due.read(cx).value().to_string();
                let Some((due, all_day)) = self.read_due(&due_text, None) else {
                    self.tasks.error = Some(t!("tasks-write-the-due-date").into());
                    cx.notify();
                    return;
                };
                Self::set_input(&self.tasks.quick, "", w, cx);
                Self::set_input(&self.tasks.quick_due, "", w, cx);
                // In the list shown, where one is.
                let draft = TaskDraft {
                    summary,
                    due,
                    all_day,
                    list: self.tasks.list.clone().unwrap_or_default(),
                    tags: self.tasks.tag.iter().cloned().collect(),
                    repeat: None,
                    ..Default::default()
                };
                self.tasks_run(cx, move |b| {
                    let t = b.add_task_draft(&draft)?;
                    Ok(t!("calendar-added-the-task", summary = t.event.summary))
                });
            }
            TaskAction::New(parent) => {
                for input in [&self.tasks.title, &self.tasks.due] {
                    Self::set_input(input, "", w, cx);
                }
                Self::set_input(&self.tasks.notes, "", w, cx);
                // In the tag shown, if one is.
                let tag = self.tasks.tag.clone();
                self.tasks.tags.set_values(tag, w, cx);
                self.tasks.priority = 0;
                self.tasks.url.clear();
                self.tasks.repeat.clear();
                self.tasks.repeat_before.clear();
                self.tasks.estimate = None;
                self.tasks.estimate_before = None;
                self.tasks.status = TaskStatus::NotStarted;
                self.tasks.status_before = TaskStatus::NotStarted;
                // A subtask goes in its parent's list.
                let parent_list = parent
                    .as_ref()
                    .and_then(|p| {
                        self.backend
                            .calendar_tasks()
                            .into_iter()
                            .find(|t| &t.event.uid == p)
                    })
                    .map(|t| t.calendar);
                self.tasks.target = parent_list
                    .or_else(|| self.tasks.list.clone())
                    .or_else(|| self.backend.default_task_list())
                    .unwrap_or_default();
                self.tasks.parent = parent.unwrap_or_default();
                self.tasks.error = None;
                self.tasks.editing = Some(Editing::New);
            }
            TaskAction::Edit(uid) => {
                let Some(t) = self
                    .backend
                    .calendar_tasks()
                    .into_iter()
                    .find(|t| t.event.uid == uid)
                else {
                    return;
                };
                let due = if t.event.start == 0 {
                    String::new()
                } else {
                    calendar::format_in(
                        t.event.start,
                        t.event.all_day,
                        calendar::find_zone(&t.event.tzid),
                    )
                };
                Self::set_input(&self.tasks.title, t.event.summary.clone(), w, cx);
                Self::set_input(&self.tasks.due, due, w, cx);
                Self::set_input(&self.tasks.notes, t.event.description.clone(), w, cx);
                self.tasks
                    .tags
                    .set_values(t.event.categories.clone(), w, cx);
                self.tasks.priority = t.event.priority;
                self.tasks.target = t.calendar.clone();
                self.tasks.parent = t.event.parent.clone();
                self.tasks.url = t.event.url.clone();
                self.tasks.repeat = t.event.recurrence.clone();
                self.tasks.repeat_before = t.event.recurrence.clone();
                self.tasks.estimate = t.event.estimated_duration();
                self.tasks.estimate_before = self.tasks.estimate;
                let status = match TaskStatus::of(&t.event) {
                    TaskStatus::Completed => TaskStatus::NotStarted,
                    s => s,
                };
                self.tasks.status = status;
                self.tasks.status_before = status;
                self.tasks.error = None;
                self.tasks.editing = Some(Editing::Task(uid));
            }
            TaskAction::Priority(p) => self.tasks.priority = p,
            TaskAction::Repeat(rule) => self.tasks.repeat = rule,
            TaskAction::Estimate(estimate) => self.tasks.estimate = estimate,
            TaskAction::NewList => {
                let sources = self.backend.task_list_sources();
                // In the source of the list shown, else the first.
                let shown = self
                    .tasks
                    .list
                    .as_ref()
                    .and_then(|l| self.backend.task_list_source(l));
                let Some(source) = shown
                    .filter(|s| sources.contains(s))
                    .or_else(|| sources.first().cloned())
                else {
                    self.tasks.error =
                        Some(t!("manage-tasks-this-account-cant-make-task-lists").into());
                    cx.notify();
                    return;
                };
                Self::set_input(&self.tasks.list_name, "", w, cx);
                self.tasks.error = None;
                self.tasks.naming = Some(ListNaming::New(source));
            }
            TaskAction::ListSource(id) => {
                if matches!(self.tasks.naming, Some(ListNaming::New(_))) {
                    self.tasks.naming = Some(ListNaming::New(id));
                }
            }
            TaskAction::RenameList(href) => {
                let name = self
                    .backend
                    .task_lists()
                    .into_iter()
                    .find(|l| l.href == href)
                    .map(|l| l.name)
                    .unwrap_or_default();
                Self::set_input(&self.tasks.list_name, name, w, cx);
                self.tasks.error = None;
                self.tasks.naming = Some(ListNaming::Rename(href));
            }
            TaskAction::CancelList => {
                self.tasks.naming = None;
                self.tasks.error = None;
            }
            TaskAction::SaveList => {
                let Some(naming) = self.tasks.naming.clone() else {
                    return;
                };
                let name = self.tasks.list_name.read(cx).value().trim().to_owned();
                if name.is_empty() {
                    self.tasks.error = Some(t!("manage-tasks-give-the-list-a-name").into());
                    cx.notify();
                    return;
                }
                self.tasks.naming = None;
                self.tasks_run(cx, move |b| match naming {
                    ListNaming::New(source) => {
                        let made = b.create_task_list(&source, &name)?;
                        Ok(t!("tasks-list-made", name = made.name))
                    }
                    ListNaming::Rename(href) => {
                        b.rename_task_list(&href, &name)?;
                        Ok(t!("tasks-list-renamed", name = name))
                    }
                });
            }
            TaskAction::DeleteList(href) => {
                if self.tasks.list.as_ref() == Some(&href) {
                    self.tasks.list = None;
                }
                if self.tasks.naming == Some(ListNaming::Rename(href.clone())) {
                    self.tasks.naming = None;
                }
                self.tasks_run(cx, move |b| {
                    b.delete_task_list(&href)
                        .map(|()| t!("tasks-list-deleted").into())
                });
            }
            TaskAction::TargetList(href) => self.tasks.target = href,
            TaskAction::Cancel => {
                self.tasks.editing = None;
                self.tasks.error = None;
            }
            TaskAction::Save => {
                let Some(editing) = self.tasks.editing.clone() else {
                    return;
                };
                // Another job running (saved twice by Ctrl+Enter, say):
                // `tasks_run` would drop this one with the editor closed.
                if self.tasks.busy {
                    return;
                }
                let summary = self.tasks.title.read(cx).value().trim().to_owned();
                if summary.is_empty() {
                    self.tasks.error = Some(t!("manage-calendar-give-the-task-a-name").into());
                    cx.notify();
                    return;
                }
                let due_text = self.tasks.due.read(cx).value().to_string();
                // In the task's own zone, where it keeps one.
                let zone = match &editing {
                    Editing::Task(uid) => self
                        .backend
                        .calendar_tasks()
                        .into_iter()
                        .find(|t| &t.event.uid == uid)
                        .and_then(|t| calendar::find_zone(&t.event.tzid)),
                    Editing::New => None,
                };
                let read = self.read_due(&due_text, zone);
                let Some((due, all_day)) = read else {
                    self.tasks.error = Some(t!("tasks-write-the-due-date").into());
                    cx.notify();
                    return;
                };
                let Some(notes) = Self::notes_value(&self.tasks.notes, cx) else {
                    self.tasks.error = Some(t!("calendar-notes-too-long").into());
                    cx.notify();
                    return;
                };
                let draft = TaskDraft {
                    summary,
                    notes,
                    due,
                    all_day,
                    priority: self.tasks.priority,
                    tags: TaskDraft::tags_from_each(self.tasks.tags.values(cx)),
                    parent: self.tasks.parent.clone(),
                    url: self.tasks.url.clone(),
                    list: self.tasks.target.clone(),
                    // Only a rule chosen here is written.
                    repeat: (self.tasks.repeat != self.tasks.repeat_before)
                        .then(|| self.tasks.repeat.clone()),
                    // Likewise a status: one another app set (Exchange's
                    // deferred) stays unless another is chosen.
                    status: (self.tasks.status != self.tasks.status_before)
                        .then_some(self.tasks.status),
                    estimate: (self.tasks.estimate != self.tasks.estimate_before)
                        .then_some(self.tasks.estimate),
                };
                self.tasks.editing = None;
                self.tasks_run(cx, move |b| {
                    let t = match editing {
                        Editing::New => b.add_task_draft(&draft)?,
                        Editing::Task(uid) => b.edit_task_draft(&uid, &draft)?,
                    };
                    Ok(t!("calendar-saved-the-task", summary = t.event.summary))
                });
            }
            TaskAction::Delete(uid) => {
                self.tasks.editing = None;
                self.tasks_run(cx, move |b| {
                    b.delete_task(&uid).map(|()| t!("tasks-deleted").into())
                });
            }
            TaskAction::Done(uid) => {
                if self.tasks.editing == Some(Editing::Task(uid.clone())) {
                    self.tasks.editing = None;
                }
                // Undone from the history; a repeating one goes on instead.
                let repeats = self
                    .backend
                    .calendar_tasks()
                    .iter()
                    .any(|t| t.event.uid == uid && !t.event.recurrence.is_empty());
                if self.tasks.busy {
                    return;
                }
                self.tasks.busy = true;
                self.tasks.error = None;
                let done = uid.clone();
                self.task(
                    cx,
                    move |b| b.complete_task(&done, true),
                    move |this, result, cx| {
                        this.tasks.busy = false;
                        match result {
                            Ok(()) if repeats => this.notice(t!("tasks-done"), false, cx),
                            Ok(()) => this.notice_undo(t!("tasks-done"), Undo::TaskDone(uid), cx),
                            Err(e) => this.tasks.error = Some(format!("{e:#}")),
                        }
                        this.next_task_move(cx);
                    },
                );
            }
            TaskAction::Reopen(uid) => self.reopen_task_now(uid, cx),
            TaskAction::ClearCompleted => {
                self.tasks_run(cx, |b| {
                    b.clear_completed_tasks()
                        .map(|()| t!("tasks-history-cleared").into())
                });
            }
            TaskAction::OpenLink(url) => {
                if url.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("mid:")) {
                    self.app_view = None;
                }
                self.open_email_link(url, cx);
            }
            TaskAction::FromMail(id, selection) => self.add_mail_task(id, selection, cx),
            TaskAction::Extract(id) => self.extract_action_items(id, cx),
            TaskAction::Sync => {
                let history = self.tasks.filter == TaskFilter::Completed;
                self.tasks_run(cx, move |b| {
                    let n = b.sync_tasks()?;
                    let _ = b.fail_overdue_tasks();
                    if history {
                        // Done elsewhere: not worth failing the tasks for.
                        let _ = b.sync_completed_tasks();
                    }
                    Ok(t!("tasks-read", n = n))
                });
            }
            TaskAction::ConnectService(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.tasks_run(cx, move |b| {
                    let cancel = Arc::new(AtomicBool::new(false));
                    let n = b.connect_task_service(&a, cancel)?;
                    Ok(t!("tasks-read-from", n = n, email = a.email))
                });
            }
            TaskAction::SyncSource(id) => {
                self.tasks_run(cx, move |b| {
                    let n = b.in_calendar_source(&id, || b.sync_tasks())?;
                    Ok(t!("tasks-read", n = n))
                });
            }
            TaskAction::RemoveSource(id) => {
                self.tasks.list = None;
                self.tasks_run(cx, move |b| {
                    b.remove_calendar_source(&id)
                        .map(|()| t!("tasks-service-removed").into())
                });
            }
            TaskAction::DefaultList(href) => {
                if let Err(e) = self.backend.set_default_task_list(&href) {
                    self.tasks.error = Some(format!("{e:#}"));
                }
            }
        }
        cx.notify();
    }

    /// Moves task `uid` to column `to` of the Board in the background, its
    /// card shown there meanwhile. Moved to Completed it's done; out of it,
    /// open again. `undoable`: the notice's Undo puts it back where it was.
    pub(super) fn move_task_to(
        &mut self,
        uid: String,
        to: BoardColumn,
        undoable: bool,
        cx: &mut Context<Self>,
    ) {
        if self.tasks.busy {
            // Its turn comes when the job under way is done; moved again
            // before then, only where it went last.
            self.tasks.queued_moves.retain(|(u, ..)| *u != uid);
            if self.tasks.queued_moves.len() < MOST_QUEUED_MOVES {
                self.tasks.queued_moves.push_back((uid, to, undoable));
            } else {
                self.tasks.error = Some(t!("tasks-board-still-saving").into());
            }
            cx.notify();
            return;
        }
        // Where it is now, in the grouping it's moved in.
        let open = self
            .backend
            .calendar_tasks()
            .into_iter()
            .find(|t| t.event.uid == uid);
        let (from, summary, priority, repeats) = match open {
            Some(t) => {
                let from = match (to, BoardColumn::of(&t.event, to.grouping())) {
                    (_, BoardColumn::Status(TaskStatus::Completed)) => {
                        BoardColumn::Status(TaskStatus::NotStarted)
                    }
                    (_, from) => from,
                };
                (
                    from,
                    t.event.summary,
                    t.event.priority,
                    !t.event.recurrence.is_empty(),
                )
            }
            None => {
                let Some(t) = self
                    .backend
                    .completed_tasks()
                    .into_iter()
                    .find(|t| t.event.uid == uid)
                else {
                    self.tasks.error = Some(t!("manage-calendar-this-task-is-no-longer-on").into());
                    cx.notify();
                    return;
                };
                // A done task has no priority's column.
                if matches!(to, BoardColumn::Priority(_)) {
                    return;
                }
                (
                    BoardColumn::Status(TaskStatus::Completed),
                    t.event.summary,
                    t.event.priority,
                    false,
                )
            }
        };
        if from == to {
            return;
        }
        // The editor open on it would save what it was.
        if self.tasks.editing == Some(Editing::Task(uid.clone())) {
            self.tasks.editing = None;
        }
        self.tasks.busy = true;
        self.tasks.error = None;
        self.tasks.moving = Some((uid.clone(), to));
        let moved = uid.clone();
        self.task(
            cx,
            move |b| b.move_on_board(&moved, to),
            move |this, result, cx| {
                this.tasks.busy = false;
                this.tasks.moving = None;
                match result {
                    Ok(false) => {}
                    Ok(true) => {
                        let done = to == BoardColumn::Status(TaskStatus::Completed);
                        let text = if done {
                            t!("tasks-done").to_owned()
                        } else {
                            t!(
                                "tasks-moved",
                                summary = Self::named(&summary),
                                column = column_label(to)
                            )
                        };
                        // A repeating task done went on to its next time:
                        // there's nothing to put back.
                        let undo = match from {
                            BoardColumn::Priority(_) => Undo::TaskPriority(uid, priority),
                            from => Undo::TaskMoved(uid, from),
                        };
                        if undoable && !(done && repeats) {
                            this.notice_undo(text, undo, cx);
                        } else {
                            this.notice(text, false, cx);
                        }
                    }
                    Err(e) => this.tasks.error = Some(format!("{e:#}")),
                }
                this.next_task_move(cx);
                cx.notify();
            },
        );
    }
    /// Starts the next card moved while a job ran (those that turn out to
    /// be where they're going already are passed over).
    pub(super) fn next_task_move(&mut self, cx: &mut Context<Self>) {
        while !self.tasks.busy
            && let Some((uid, to, undoable)) = self.tasks.queued_moves.pop_front()
        {
            self.move_task_to(uid, to, undoable, cx);
        }
    }
    /// Gives task `uid` back the priority it had (Undo of a move on the
    /// Board by priority).
    pub(super) fn restore_task_priority(
        &mut self,
        uid: String,
        priority: u8,
        cx: &mut Context<Self>,
    ) {
        self.tasks_run(cx, move |b| {
            b.set_task_priority(&uid, priority)?;
            let summary = b
                .calendar_tasks()
                .into_iter()
                .find(|t| t.event.uid == uid)
                .map(|t| t.event.summary)
                .unwrap_or_default();
            Ok(t!("tasks-put-back", summary = Self::named(&summary)))
        });
    }

    /// Makes a done task (its UID) to do again.
    pub(super) fn reopen_task_now(&mut self, uid: String, cx: &mut Context<Self>) {
        self.tasks_run(cx, move |b| {
            let t = b.reopen_task(&uid)?;
            Ok(t!("tasks-opened-again", summary = t.event.summary))
        });
    }
    /// Takes back a task just added (Undo).
    pub(super) fn remove_added_task(&mut self, uid: String, cx: &mut Context<Self>) {
        self.tasks_run(cx, move |b| {
            b.delete_task(&uid).map(|()| t!("tasks-deleted").into())
        });
    }

    /// Takes back the tasks just added from a conversation (Undo).
    pub(super) fn remove_added_tasks(&mut self, uids: Vec<String>, cx: &mut Context<Self>) {
        self.tasks_run(cx, move |b| {
            for uid in &uids {
                b.delete_task(uid)?;
            }
            Ok(t!("tasks-action-items-removed", count = uids.len()))
        });
    }

    /// "Extract Action Items": the deadlines and action items of message
    /// `id`'s conversation (its first message and newest, as summaries
    /// read it), a task each, at once, where new tasks go, each due when
    /// the mail says and linking back to its message; the notice's Undo
    /// takes them back. Read off the window's thread, downloading what
    /// isn't here as opening it would. Mail encrypted end to end, or kept
    /// encrypted by its mailbox, is left out: its words never go into
    /// tasks, which servers keep as they are.
    pub(super) fn extract_action_items(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(&id) else {
            return;
        };
        if self.backend.calendar_server().is_none() {
            self.notice(t!("tasks-set-up-a-task-list-first"), true, cx);
            return;
        }
        self.menu = None;
        let rows = self.thread(m);
        let mails: Vec<&Mail> = crate::manage::summarize::sources::thread_reads(
            self.messages
                .rows_at(&rows)
                .into_iter()
                .flatten()
                .map(|m| &**m)
                .collect(),
        );
        // Each with its account, whether its mailbox keeps it encrypted,
        // and whether the person sent it (what they said they'd do counts).
        let sources: Vec<(Mail, Option<Account>, bool, bool)> = mails
            .into_iter()
            .map(|m| {
                let account = self.account_of(m);
                let mine = crate::manage::action_items::sent_by_person(
                    m,
                    account.as_ref().map(|a| a.email.as_str()),
                );
                (m.clone(), account, self.keeps_encrypted(m), mine)
            })
            .collect();
        // The summary model reads them too where it's downloaded (seconds
        // to a minute): said so, and one conversation at a time.
        let with_model = crate::manage::action_items::model::available(&self.backend.store);
        let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        if let Some(earlier) = self.tasks.extracting.replace(cancel.clone()) {
            earlier.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if with_model {
            self.notice(t!("tasks-reading-action-items"), false, cx);
        }
        let flag = cancel.clone();
        self.task(
            cx,
            move |b| read_action_items(&b, sources, with_model, &flag),
            move |this, result, cx| {
                // Another started since: its answer is the one shown.
                let current = this
                    .tasks
                    .extracting
                    .as_ref()
                    .is_some_and(|c| Arc::ptr_eq(c, &cancel));
                if current {
                    this.tasks.extracting = None;
                    this.action_items_done(result, cx);
                }
            },
        );
    }

    /// Stops reading action items with the summary model, if it is.
    pub(super) fn stop_extracting(&mut self) {
        if let Some(cancel) = self.tasks.extracting.take() {
            cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Says what extracting action items came to, with Undo where tasks
    /// were added.
    fn action_items_done(&mut self, result: anyhow::Result<Extracted>, cx: &mut Context<Self>) {
        let this = self;
        match result {
            Ok(Extracted::Nothing { encrypted: true }) => {
                this.notice(t!("tasks-action-items-encrypted"), false, cx)
            }
            Ok(Extracted::Nothing { encrypted: false }) => {
                this.notice(t!("tasks-no-action-items-found"), false, cx)
            }
            Ok(Extracted::Added(added)) if added.added.is_empty() => {
                this.notice(t!("tasks-action-items-already-tasks"), false, cx)
            }
            Ok(Extracted::Added(added)) => {
                let uids: Vec<String> = added.added.iter().map(|t| t.event.uid.clone()).collect();
                let text = match &added.failed {
                    Some(e) => t!(
                        "tasks-added-action-items-but",
                        count = uids.len(),
                        error = e.clone()
                    ),
                    None => t!("tasks-added-action-items", count = uids.len()),
                };
                this.notice_undo(text, Undo::TasksAdded(uids), cx);
            }
            Err(e) if crate::manage::summarize::stopped(&e) => {}
            Err(e) => this.notice(format!("{e:#}"), true, cx),
        }
    }

    /// "Add to Tasks": a task about message `id` at once, where new tasks
    /// go, linking back to it; the text chosen in it in its notes.
    pub(super) fn add_mail_task(
        &mut self,
        id: String,
        selection: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.messages.find(&id) else {
            return;
        };
        if self.backend.calendar_server().is_none() {
            self.notice(t!("tasks-set-up-a-task-list-first"), true, cx);
            return;
        }
        let draft = TaskDraft::from_mail(m, selection.as_deref());
        self.menu = None;
        self.task(
            cx,
            move |b| b.add_task_draft(&draft),
            |this, result, cx| match result {
                Ok(t) => this.notice_undo(
                    t!("tasks-added-to-tasks", summary = t.event.summary),
                    Undo::TaskAdded(t.event.uid),
                    cx,
                ),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// How many tasks are due today or overdue, for the sidebar.
    pub(super) fn tasks_due_now(&self) -> usize {
        use std::hash::{Hash, Hasher};
        let today = chrono::Local::now().date_naive();
        // Counted again only when the tasks, the day or the workspace changed.
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        today.hash(&mut hasher);
        self.workspace()
            .map(|w| (w.id.clone(), w.calendars.clone()))
            .hash(&mut hasher);
        // The tasks are kept among the preferences: whether any changed,
        // without reading them (this runs as the sidebar is drawn).
        self.backend.store.preference_revision().hash(&mut hasher);
        let fingerprint = hasher.finish();
        if let Some((seen, count)) = self.tasks.due_now.get()
            && seen == fingerprint
        {
            return count;
        }
        let count = self.count_due_now(today);
        self.tasks.due_now.set(Some((fingerprint, count)));
        count
    }
    fn count_due_now(&self, today: chrono::NaiveDate) -> usize {
        self.backend
            .calendar_tasks()
            .iter()
            .filter(|t| self.shows_calendar(&t.calendar))
            .filter(|t| matches!(Due::of(&t.event, today), Due::Today | Due::Overdue))
            .count()
    }

    /// A small icon button for a row or a header: no fill until hovered,
    /// its name spoken and shown as a tooltip.
    pub(super) fn icon_action(
        &self,
        id: impl Into<SharedString>,
        label: &str,
        icon: &'static str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id = id.into();
        let selector = id.to_string();
        let tip: SharedString = label.to_owned().into();
        let size = if self.mobile.on {
            super::mobile::TOUCH
        } else {
            30.
        };
        div()
            .id(id)
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .active(|s| s.opacity(0.75))
            .child(icon_el(icon, 15., c.muted))
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }

    /// The Tasks view's page. On a wide window (or tablet) a rail beside
    /// the tasks picks what's shown (Today, Upcoming, …, a list, a tag), as
    /// the sidebar picks a mailbox; on a narrow one, and on phones, the
    /// same choices sit above the tasks.
    pub(super) fn tasks_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let act = |a: TaskAction| Action::Tasks(a);
        let today = chrono::Local::now().date_naive();
        let busy = self.tasks.busy;
        // The workspace's lists' tasks, one shown in several of them once.
        let open: Vec<Stored> = model::listed_once(
            self.backend
                .cached_tasks()
                .iter()
                .filter(|t| self.shows_calendar(&t.calendar))
                .cloned(),
        );
        let lists = self.backend.task_list_choices();
        // Each list's name, read once for the page.
        let mut names: HashMap<String, String> = HashMap::new();
        for l in self
            .backend
            .calendars()
            .into_iter()
            .chain(self.backend.task_lists())
            .chain(lists.iter().cloned())
        {
            names.insert(l.href, l.name);
        }
        let list_name = |href: &str| names.get(href).cloned().unwrap_or_default();
        // The Completed history, read once for the page: its count, and
        // the list or the Board's last column.
        // Shared, not copied: only the views listing it take a copy.
        let done_all = self.backend.cached_completed_tasks();
        let completed = done_all.len();
        let counts = TaskFilter::ALL.map(|f| match f {
            TaskFilter::Completed => completed,
            f => open
                .iter()
                .filter(|t| f.lists(Due::of(&t.event, today)))
                .count(),
        });
        let count = |f: TaskFilter| {
            TaskFilter::ALL
                .iter()
                .position(|x| *x == f)
                .map_or(0, |i| counts[i])
        };
        // Nowhere keeps tasks yet: the services that could are shown.
        let nowhere = lists.is_empty() && open.is_empty();
        let services = self.tasks.services || nowhere;
        // The rail, where the window has room for it beside the tasks.
        let rail = if self.mobile.on {
            self.mobile.pane_room >= TASKS_RAIL_TABLET
        } else {
            self.window_width.get() >= TASKS_RAIL_WINDOW
        };

        let mut shown_lists: Vec<(String, String)> = lists
            .iter()
            .map(|l| (l.href.clone(), l.name.clone()))
            .collect();
        for t in &open {
            if !shown_lists.iter().any(|(h, _)| *h == t.calendar) {
                shown_lists.push((t.calendar.clone(), list_name(&t.calendar)));
            }
        }
        shown_lists.retain(|(href, _)| self.shows_calendar(href));
        for (_, name) in &mut shown_lists {
            if name.is_empty() {
                *name = t!("tasks-unnamed-list").to_owned();
            }
        }
        let mut tags: Vec<String> = Vec::new();
        for t in &open {
            for tag in &t.event.categories {
                if !tags.iter().any(|x| x.eq_ignore_ascii_case(tag)) {
                    tags.push(tag.clone());
                }
            }
        }
        tags.sort_by_key(|t| t.to_lowercase());
        let default_list = self.backend.default_task_list();
        let tag_on = |tag: &str| {
            self.tasks
                .tag
                .as_ref()
                .is_some_and(|t| t.eq_ignore_ascii_case(tag))
        };
        // The list shown can take new tasks: it can be the default.
        let mut default_link = self
            .tasks
            .list
            .as_ref()
            .filter(|l| lists.iter().any(|x| &x.href == *l) && default_list.as_ref() != Some(*l))
            .map(|l| {
                self.link(
                    "tasks-make-default",
                    t!("tasks-make-default-list"),
                    act(TaskAction::DefaultList(l.clone())),
                    cx,
                )
            });
        // Lists are made where a service keeps lists of its own; the one
        // shown renamed or deleted where it's not the service's own.
        let list_sources = self.backend.task_list_sources();
        let makes_lists = !list_sources.is_empty() && !nowhere;
        let changeable = self
            .tasks
            .list
            .clone()
            .filter(|l| self.backend.task_list_changeable(l));
        let mut list_tools: Vec<Stateful<Div>> = default_link.take().into_iter().collect();
        // The list shown, shared from here where its server can (JMAP).
        let shareable = self
            .tasks
            .list
            .clone()
            .filter(|l| self.backend.shares_task_list(l));
        if let Some(href) = &shareable {
            let name = shown_lists
                .iter()
                .find(|(h, _)| h == href)
                .map(|(_, n)| n.clone())
                .unwrap_or_default();
            list_tools.push(self.link(
                "tasks-share-list",
                t!("sharing-share"),
                Action::OpenSharing(sharing::ShareKind::TaskList, href.clone(), name),
                cx,
            ));
        }
        if let Some(href) = &changeable {
            let name = shown_lists
                .iter()
                .find(|(h, _)| h == href)
                .map(|(_, n)| n.clone())
                .unwrap_or_default();
            list_tools.push(self.link(
                "tasks-rename-list",
                t!("tasks-rename-list"),
                act(TaskAction::RenameList(href.clone())),
                cx,
            ));
            list_tools.push(
                self.link(
                    "tasks-delete-list",
                    t!("tasks-delete-list"),
                    Self::ask(
                        t!("tasks-delete-list-title"),
                        t!("tasks-delete-list-body", name = Self::named(&name)),
                        t!("calendar-delete"),
                        act(TaskAction::DeleteList(href.clone())),
                    ),
                    cx,
                )
                .text_color(rgb(c.danger)),
            );
        }
        // The list being named: its name, and for a new one where it goes.
        let naming = self.tasks.naming.clone().map(|naming| {
            let title = match &naming {
                ListNaming::New(_) => t!("tasks-new-list"),
                ListNaming::Rename(_) => t!("tasks-rename-list"),
            };
            // Each source's name only while one is chosen (it reads the
            // accounts).
            let sources = match &naming {
                ListNaming::New(chosen) if list_sources.len() > 1 => Some(
                    self.dropdown(
                        "tasks-list-source",
                        list_sources
                            .iter()
                            .map(|id| {
                                (
                                    self.backend.calendar_source_label(id),
                                    act(TaskAction::ListSource(id.clone())),
                                    id == chosen,
                                )
                            })
                            .collect(),
                        cx,
                    ),
                ),
                _ => None,
            };
            div()
                .id("tasks-list-naming")
                .debug_selector(|| "tasks-list-naming".into())
                .role(Role::Group)
                .aria_label(title)
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(
                    div()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .children(sources)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("tasks-list-name")
                                .debug_selector(|| "tasks-list-name".into())
                                .flex_1()
                                .min_w(px(200.))
                                .child(field(Input::new(&self.tasks.list_name), c, busy)),
                        )
                        .child(self.button(
                            "tasks-list-cancel",
                            t!("calendar-cancel"),
                            "",
                            act(TaskAction::CancelList),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "tasks-list-save",
                            t!("calendar-save"),
                            "check",
                            act(TaskAction::SaveList),
                            true,
                            cx,
                        )),
                )
        });

        // The page's title: what's shown, and within which list and tag.
        let title = if services && !nowhere {
            t!("tasks-task-services").to_owned()
        } else {
            self.tasks.filter.label().to_owned()
        };
        let mut within: Vec<String> = Vec::new();
        if self.tasks.filter == TaskFilter::Today && !services {
            within.push(today.local(t!("dates-long-date")));
        }
        if let Some(l) = &self.tasks.list
            && !services
        {
            within.extend(
                shown_lists
                    .iter()
                    .find(|(h, _)| h == l)
                    .map(|(_, n)| n.clone()),
            );
        }
        if let Some(tag) = self.tasks.tag.as_ref().filter(|_| !services) {
            within.push(format!("#{tag}"));
        }
        // A list or the Board, for what's to do.
        let layout_toggle = (!services && !nowhere && self.tasks.filter != TaskFilter::Completed)
            .then(|| self.tasks_layout_toggle(cx));
        // How the Board groups.
        let grouping = (!services && !nowhere && self.tasks.board_shown()).then(|| {
            div()
                .id("tasks-board-grouping")
                .debug_selector(|| "tasks-board-grouping".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(t!("tasks-board-group-by")),
                )
                .child(
                    div().w(px(260.)).max_w_full().child(
                        self.segmented(
                            "tasks-group",
                            [
                                (BoardGrouping::Status, t!("tasks-board-by-status")),
                                (BoardGrouping::Priority, t!("tasks-priority")),
                            ]
                            .into_iter()
                            .map(|(g, label)| {
                                (
                                    label.to_owned(),
                                    act(TaskAction::Group(g)),
                                    self.tasks.grouping == g,
                                )
                            })
                            .collect(),
                            cx,
                        ),
                    ),
                )
        });
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .id("tasks-title")
                            .debug_selector(|| "tasks-title".into())
                            .role(Role::Heading)
                            .text_size(c.ts(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(!within.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(c.ts(12.5))
                                .text_color(rgb(c.muted))
                                .child(within.join(" · ")),
                        )
                    }),
            )
            .children(layout_toggle)
            .child(
                self.icon_action(
                    "tasks-sync",
                    if busy {
                        t!("tasks-reading")
                    } else {
                        t!("tasks-read-now")
                    },
                    "refresh",
                    act(TaskAction::Sync),
                    cx,
                )
                .when(busy, |d| d.opacity(0.6)),
            )
            // Beside the page's other actions, as Notes' New Notebook is.
            .when(makes_lists, |d| {
                d.child(
                    self.icon_action(
                        "tasks-new-list",
                        t!("tasks-new-list"),
                        "list-plus",
                        act(TaskAction::NewList),
                        cx,
                    )
                    .when(matches!(self.tasks.naming, Some(ListNaming::New(_))), |d| {
                        d.bg(rgb(c.soft))
                    }),
                )
            })
            .child(self.button(
                "tasks-new",
                t!("tasks-new-task"),
                "plus",
                act(TaskAction::New(None)),
                true,
                cx,
            ));

        // A task added in one line: its name, and when it's due.
        let quick_box = div()
            .id("tasks-quick-box")
            .min_h(px(if self.mobile.on {
                super::mobile::TOUCH + 8.
            } else {
                46.
            }))
            .pl_3()
            .pr(px(5.))
            .py(px(4.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(icon_el("plus", 16., c.accent))
            .child(
                div()
                    .id("tasks-quick")
                    .debug_selector(|| "tasks-quick".into())
                    .flex_1()
                    .min_w(px(180.))
                    .child(quiet_field(Input::new(&self.tasks.quick), c)),
            )
            .when(!self.mobile.on, |d| {
                d.child(div().w(px(1.)).h(px(20.)).bg(rgb(c.border)))
            })
            .child(
                div()
                    .id("tasks-quick-due")
                    .debug_selector(|| "tasks-quick-due".into())
                    .w(px(220.))
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(icon_el("calendar", 14., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(quiet_field(Input::new(&self.tasks.quick_due), c)),
                    ),
            )
            .child(
                self.button(
                    "tasks-quick-add",
                    t!("tasks-add"),
                    "",
                    act(TaskAction::QuickAdd),
                    false,
                    cx,
                )
                .when(!self.mobile.on, |d| d.h(px(34.))),
            );
        let quick = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(quick_box)
            // What the words typed are read as, with Understand dates.
            .children(
                self.when_hint(
                    "tasks-quick-due",
                    &self.tasks.quick_due.read(cx).value(),
                    None,
                )
                .map(|h| h.pl(px(38.))),
            );

        // Without the rail: the filters, then lists and tags as chips.
        let mut above = None;
        if !rail {
            let filters = self.segmented(
                "tasks-filter",
                TaskFilter::ALL
                    .into_iter()
                    .map(|f| {
                        let n = count(f);
                        let label = if n > 0 && f != TaskFilter::All {
                            format!("{} {n}", f.label())
                        } else {
                            f.label().to_owned()
                        };
                        (
                            label,
                            act(TaskAction::Filter(f)),
                            self.tasks.filter == f && !self.tasks.services,
                        )
                    })
                    .collect(),
                cx,
            );
            let chip = |id: String, label: String, on: bool, action: TaskAction| {
                let selector = id.clone();
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector)
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .px_3()
                    .h(px(if self.mobile.on { 34. } else { 26. }))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .cursor_pointer()
                    .text_size(c.ts(12.))
                    .bg(rgb(if on { c.soft } else { c.bg }))
                    .text_color(rgb(if on { c.accent } else { c.muted }))
                    .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                    .hover(move |s| s.text_color(rgb(c.text)))
                    .child(label)
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Tasks(action.clone()), w, cx)
                    }))
            };
            let mut chips = div().flex().flex_wrap().gap_1().items_center();
            if shown_lists.len() > 1 {
                chips = chips.child(chip(
                    "tasks-list-all".into(),
                    t!("tasks-all-lists").into(),
                    self.tasks.list.is_none(),
                    TaskAction::List(None),
                ));
                for (i, (href, name)) in shown_lists.iter().enumerate() {
                    let label = if default_list.as_deref() == Some(href.as_str()) {
                        format!("★ {name}")
                    } else {
                        name.clone()
                    };
                    chips = chips.child(chip(
                        format!("tasks-list-{i}"),
                        label,
                        self.tasks.list.as_deref() == Some(href.as_str()),
                        TaskAction::List(Some(href.clone())),
                    ));
                }
            }
            if !tags.is_empty() {
                if shown_lists.len() > 1 {
                    chips = chips.child(div().w(px(1.)).h(px(16.)).mx_1().bg(rgb(c.border)));
                }
                for (i, tag) in tags.iter().enumerate() {
                    let on = tag_on(tag);
                    chips = chips.child(chip(
                        format!("tasks-tag-{i}"),
                        format!("#{tag}"),
                        on,
                        TaskAction::Tag(if on { None } else { Some(tag.clone()) }),
                    ));
                }
            }
            let tools = std::mem::take(&mut list_tools);
            let has_tools = !tools.is_empty();
            let chips = chips.children(tools);
            above = Some(div().flex().flex_col().gap_3().child(filters).when(
                shown_lists.len() > 1 || !tags.is_empty() || makes_lists || has_tools,
                |d| d.child(chips),
            ));
        }

        let mut main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_5()
            .child(header)
            .children(above)
            .children(grouping)
            .children(naming)
            // Who the list shown is shared with, while its Share is open.
            .children(
                shareable
                    .as_ref()
                    .and_then(|href| self.sharing_panel(sharing::ShareKind::TaskList, href, cx)),
            )
            // An editor shows what went wrong saving itself.
            .children(
                self.tasks
                    .error
                    .clone()
                    .filter(|_| !self.item_editing(ItemKind::Task))
                    .map(|e| {
                        div()
                            .id("tasks-error")
                            .debug_selector(|| "tasks-error".into())
                            .px_3()
                            .py_2()
                            .rounded(px(radius_md()))
                            .bg(rgb(c.soft))
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(e)
                    }),
            );
        if services && !nowhere {
            main = main.child(self.task_services(cx));
        } else {
            if self.tasks.filter != TaskFilter::Completed && !nowhere {
                main = main.child(quick);
            }
            main = if self.tasks.filter == TaskFilter::Completed {
                main.child(self.completed_list(&done_all, &list_name, cx))
            } else if self.tasks.board_shown() && !nowhere {
                let done = if self.tasks.grouping == BoardGrouping::Status {
                    done_all.as_ref().clone()
                } else {
                    Vec::new()
                };
                main.child(self.task_board(open, done, today, &list_name, cx))
            } else {
                main.child(self.open_task_list(open, today, &list_name, cx))
            };
            if nowhere {
                main = main.child(self.task_services(cx));
            } else if !rail {
                main = main.child(div().flex().child(self.link(
                    "tasks-services",
                    t!("tasks-task-services"),
                    act(TaskAction::Services(true)),
                    cx,
                )));
            }
        }
        if !rail {
            return main.into_any_element();
        }

        // The rail: what's shown, then lists and tags.
        let touch = self.mobile.on;
        let item = |id: String,
                    icon: &'static str,
                    label: String,
                    n: Option<usize>,
                    on: bool,
                    alert: bool,
                    action: TaskAction| {
            let selector = id.clone();
            let spoken = match n {
                Some(n) => format!("{label}, {n}"),
                None => label.clone(),
            };
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(spoken)
                .aria_selected(on)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                // A fingertip's on a tablet.
                .h(px(if touch { super::mobile::TOUCH } else { 32. }))
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .text_size(c.ts(if touch { 15. } else { 13. }))
                .text_color(rgb(if on { c.text } else { c.muted }))
                .when(on, |d| d.bg(rgb(c.soft)).font_weight(FontWeight::MEDIUM))
                .when(!on, |d| d.hover(move |s| s.bg(rgb(c.raised))))
                .child(icon_el(icon, 15., if on { c.accent } else { c.muted }))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(n.filter(|n| *n > 0).map(|n| {
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(if alert { c.danger } else { c.muted }))
                        .child(n.to_string())
                }))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Tasks(action.clone()), w, cx)
                }))
        };
        let filter_icon = |f: TaskFilter| match f {
            TaskFilter::Today => "sun",
            TaskFilter::Upcoming => "calendar",
            TaskFilter::Overdue => "clock",
            TaskFilter::All => "inbox",
            TaskFilter::Completed => "circle-check",
        };
        let mut shown = div()
            .id("tasks-filter-track")
            .role(Role::RadioGroup)
            .flex()
            .flex_col()
            .gap(px(2.));
        for (i, f) in TaskFilter::ALL.into_iter().enumerate() {
            shown = shown.child(
                item(
                    format!("tasks-filter-{i}"),
                    filter_icon(f),
                    f.label().to_owned(),
                    (f != TaskFilter::All && f != TaskFilter::Completed).then(|| count(f)),
                    self.tasks.filter == f && !services,
                    f == TaskFilter::Overdue,
                    TaskAction::Filter(f),
                )
                .role(Role::RadioButton),
            );
        }
        let rail_section = |title: &str| self.section(title).px_2().pb_1();
        let mut side = div()
            .id("tasks-rail")
            .debug_selector(|| "tasks-rail".into())
            .w(px(if touch { 240. } else { 212. }))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_5()
            .child(shown);
        if shown_lists.len() > 1 || makes_lists {
            let mut group = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(rail_section(t!("tasks-lists")))
                .child(item(
                    "tasks-list-all".into(),
                    "tasks",
                    t!("tasks-all-lists").into(),
                    None,
                    self.tasks.list.is_none() && !services,
                    false,
                    TaskAction::List(None),
                ));
            for (i, (href, name)) in shown_lists.iter().enumerate() {
                let default = default_list.as_deref() == Some(href.as_str());
                group = group.child(item(
                    format!("tasks-list-{i}"),
                    if default { "star" } else { "list" },
                    name.clone(),
                    None,
                    self.tasks.list.as_deref() == Some(href.as_str()) && !services,
                    false,
                    TaskAction::List(Some(href.clone())),
                ));
            }
            side = side.child(
                group.children(
                    std::mem::take(&mut list_tools)
                        .into_iter()
                        .map(|l| l.px_2().pt_1()),
                ),
            );
        } else if !list_tools.is_empty() {
            side = side.child(
                div().flex().flex_col().gap(px(2.)).children(
                    std::mem::take(&mut list_tools)
                        .into_iter()
                        .map(|l| l.px_2().pt_1()),
                ),
            );
        }
        if !tags.is_empty() {
            let mut group = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(rail_section(t!("tasks-tags")));
            for (i, tag) in tags.iter().enumerate() {
                let on = tag_on(tag);
                group = group.child(item(
                    format!("tasks-tag-{i}"),
                    "tag",
                    tag.clone(),
                    None,
                    on && !services,
                    false,
                    TaskAction::Tag(if on { None } else { Some(tag.clone()) }),
                ));
            }
            side = side.child(group);
        }
        side = side.child(
            div()
                .pt_2()
                .border_t_1()
                .border_color(rgb(c.border))
                .child(item(
                    "tasks-services".into(),
                    "cloud",
                    t!("tasks-task-services").into(),
                    None,
                    services && !nowhere,
                    false,
                    TaskAction::Services(!self.tasks.services),
                )),
        );
        div()
            .flex()
            .items_start()
            .gap_8()
            .child(side)
            .child(main)
            .into_any_element()
    }

    /// The open tasks the filter, list and tag pick, grouped by when due.
    fn open_task_list(
        &self,
        open: Vec<Stored>,
        today: chrono::NaiveDate,
        list_name: &dyn Fn(&str) -> String,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let filter = self.tasks.filter;
        let tag = self.tasks.tag.clone();
        let picked: Vec<Stored> = open
            .iter()
            .filter(|t| self.tasks.list.as_ref().is_none_or(|l| &t.calendar == l))
            .filter(|t| {
                tag.as_ref()
                    .is_none_or(|g| t.event.categories.iter().any(|x| x.eq_ignore_ascii_case(g)))
            })
            .filter(|t| filter.lists(Due::of(&t.event, today)))
            .cloned()
            .collect();
        if picked.is_empty() {
            let text = if self.backend.task_list_choices().is_empty() && open.is_empty() {
                t!("tasks-no-task-lists")
            } else {
                match filter {
                    TaskFilter::Today => t!("tasks-nothing-today"),
                    TaskFilter::Upcoming => t!("tasks-nothing-upcoming"),
                    TaskFilter::Overdue => t!("tasks-nothing-overdue"),
                    _ => t!("tasks-nothing-to-do"),
                }
            };
            return self.tasks_empty("circle-check", text);
        }
        // Grouped where more than one kind is listed.
        let groups = [
            (Due::Overdue, t!("tasks-overdue")),
            (Due::Today, t!("tasks-today")),
            (Due::Upcoming, t!("tasks-upcoming")),
            (Due::Someday, t!("tasks-no-due-date")),
        ];
        let mut out = div().flex().flex_col().gap_5();
        let mut index = 0;
        let several = groups
            .iter()
            .filter(|(d, _)| picked.iter().any(|t| Due::of(&t.event, today) == *d))
            .count()
            > 1;
        for (due, title) in groups {
            let group: Vec<Stored> = picked
                .iter()
                .filter(|t| Due::of(&t.event, today) == due)
                .cloned()
                .collect();
            if group.is_empty() {
                continue;
            }
            let rows = model::ordered(group);
            let count = rows.len();
            let mut list = div()
                .id(SharedString::from(format!("tasks-group-{due:?}")))
                .role(Role::List)
                .aria_label(title)
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .overflow_hidden()
                .flex()
                .flex_col();
            for (n, (t, depth)) in rows.into_iter().enumerate() {
                list = list.child(self.task_row(index, n, count, &t, depth, due, list_name, cx));
                index += 1;
            }
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(several, |d| {
                        d.child(self.tasks_group_title(title, count, due == Due::Overdue))
                    })
                    .child(list),
            );
        }
        out.into_any_element()
    }

    /// List or Board: two icons in a track, the one shown pressed.
    fn tasks_layout_toggle(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let size = if self.mobile.on {
            super::mobile::TOUCH
        } else {
            28.
        };
        let choice = |layout: TaskLayout, icon: &'static str, label: &'static str, i: usize| {
            let on = self.tasks.layout == layout;
            let id = format!("tasks-layout-{i}");
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::RadioButton)
                .aria_label(label)
                .aria_selected(on)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .aria_position_in_set(i + 1)
                .aria_size_of_set(2)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .when(on, |d| d.bg(rgb(c.raised)).shadow_sm())
                .when(!on, |d| d.hover(move |s| s.bg(rgb(c.soft))))
                .child(icon_el(icon, 15., if on { c.accent } else { c.muted }))
                .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Tasks(TaskAction::Layout(layout)), w, cx)
                }))
        };
        div()
            .id("tasks-layout")
            .debug_selector(|| "tasks-layout".into())
            .role(Role::RadioGroup)
            .aria_label(t!("tasks-layout"))
            .p(px(2.))
            .flex()
            .gap(px(2.))
            .rounded(px(radius_md()))
            .bg(rgb(c.bg))
            .border_1()
            .border_color(rgb(c.border))
            .child(choice(TaskLayout::List, "list", t!("tasks-layout-list"), 0))
            .child(choice(
                TaskLayout::Board,
                "kanban",
                t!("tasks-layout-board"),
                1,
            ))
    }

    /// The Board: the tasks the filter, list and tag pick, in columns by
    /// status (the Completed history the last) or by priority. A card
    /// dropped on another column moves its task there.
    fn task_board(
        &self,
        open: Vec<Stored>,
        done: Vec<Stored>,
        today: chrono::NaiveDate,
        list_name: &dyn Fn(&str) -> String,
        cx: &Context<Self>,
    ) -> AnyElement {
        let grouping = self.tasks.grouping;
        let tag = self.tasks.tag.clone();
        let picks = |t: &Stored| {
            self.tasks.list.as_ref().is_none_or(|l| &t.calendar == l)
                && tag
                    .as_ref()
                    .is_none_or(|g| t.event.categories.iter().any(|x| x.eq_ignore_ascii_case(g)))
        };
        // Each task's name and how many subtasks it has to do, for the
        // cards that say whose subtask they are and how many they have.
        let mut names: HashMap<String, String> = HashMap::new();
        let mut subtasks: HashMap<String, usize> = HashMap::new();
        for t in &open {
            names.insert(t.event.uid.clone(), t.event.summary.clone());
            if !t.event.parent.is_empty() {
                *subtasks.entry(t.event.parent.clone()).or_default() += 1;
            }
        }
        let filter = self.tasks.filter;
        let picked: Vec<Stored> = open
            .into_iter()
            .filter(|t| picks(t))
            .filter(|t| filter.lists(Due::of(&t.event, today)))
            .collect();
        let done: Vec<Stored> = if grouping == BoardGrouping::Status {
            done.into_iter()
                .filter(|t| self.shows_calendar(&t.calendar))
                .filter(|t| picks(t))
                .collect()
        } else {
            Vec::new()
        };
        let mut columns = model::board(picked, done, grouping);
        // Cards being moved (and waiting their turn) are shown where
        // they're going.
        let moves: Vec<(String, BoardColumn)> = self
            .tasks
            .moving
            .iter()
            .cloned()
            .chain(
                self.tasks
                    .queued_moves
                    .iter()
                    .map(|(uid, to, _)| (uid.clone(), *to)),
            )
            .collect();
        for (uid, to) in &moves {
            if !columns.iter().any(|(c, _)| c == to) {
                continue;
            }
            let mut card = None;
            for (_, rows) in columns.iter_mut() {
                if let Some(at) = rows.iter().position(|(t, _)| &t.event.uid == uid) {
                    card = Some(rows.remove(at).0);
                }
            }
            if let Some(card) = card
                && let Some((_, rows)) = columns.iter_mut().find(|(c, _)| c == to)
            {
                rows.insert(0, (card, 0));
            }
        }
        let mut board = div()
            .id("tasks-board")
            .debug_selector(|| "tasks-board".into())
            .role(Role::Group)
            .aria_label(t!("tasks-layout-board"))
            .w_full()
            .min_w_0()
            .overflow_x_scroll()
            .pb_2()
            .flex()
            .items_start()
            .gap_3();
        let ctx = CardContext {
            today,
            names: &names,
            subtasks: &subtasks,
            list_name,
        };
        for (i, (column, rows)) in columns.into_iter().enumerate() {
            board = board.child(self.board_column(i, column, rows, &ctx, cx));
        }
        board.into_any_element()
    }

    /// A column of the Board: its name and count over its cards, the place
    /// cards are dropped to move their tasks to it.
    fn board_column(
        &self,
        i: usize,
        column: BoardColumn,
        rows: Vec<(Stored, usize)>,
        ctx: &CardContext,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let count = rows.len();
        let shown = if self.tasks.columns_shown.contains(&column) {
            count
        } else {
            count.min(BOARD_CARDS)
        };
        let title = column_label(column);
        let mark = column_color(column, c);
        let header = div()
            .px_1()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .size(px(8.))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(rgb(mark)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                div()
                    .px(px(7.))
                    .h(px(18.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(count.to_string()),
            );
        let mut cards = div().flex().flex_col().gap_2().min_h(px(96.));
        if rows.is_empty() {
            cards = cards.child(
                div()
                    .h(px(72.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if self.mobile.on {
                        t!("tasks-board-nothing-here")
                    } else {
                        t!("tasks-board-drop-here")
                    }),
            );
        }
        for (n, (t, _)) in rows.into_iter().take(shown).enumerate() {
            cards = cards.child(self.board_card(i, n, shown, column, &t, ctx, cx));
        }
        if shown < count {
            cards = cards.child(div().px_1().child(self.link(
                &format!("tasks-column-more-{i}"),
                &t!("tasks-board-show-all", n = count),
                Action::Tasks(TaskAction::ShowColumn(column)),
                cx,
            )));
        }
        let id = format!("tasks-column-{i}");
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::List)
            .aria_label(t!("tasks-board-column", column = title, n = count))
            .w(px(if self.mobile.on { 288. } else { 272. }))
            .flex_shrink_0()
            .p_2()
            .flex()
            .flex_col()
            .gap_3()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(header)
            .child(cards)
            .drag_over::<TaskCardDrag>(move |s, _, _, _| {
                s.bg(rgb(c.soft)).border_color(rgb(c.accent))
            })
            .on_drop(cx.listener(move |this, d: &TaskCardDrag, w, cx| {
                this.handle(
                    Action::Tasks(TaskAction::MoveTo(d.uid.clone(), column)),
                    w,
                    cx,
                )
            }))
            .into_any_element()
    }

    /// One card of the Board: its task's name, when it's due, its priority
    /// or status, list, tags and subtasks; done from its ring; moved by
    /// dragging it or with its Move menu. Clicking an open one edits it.
    #[allow(clippy::too_many_arguments)]
    fn board_card(
        &self,
        column_index: usize,
        position: usize,
        count: usize,
        column: BoardColumn,
        t: &Stored,
        ctx: &CardContext,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let e = &t.event;
        let uid = e.uid.clone();
        let key = format!("{column_index}-{position}");
        let done = column == BoardColumn::Status(TaskStatus::Completed);
        let moving = self.tasks.moving.as_ref().is_some_and(|(m, _)| *m == uid)
            || self.tasks.queued_moves.iter().any(|(m, ..)| *m == uid);
        let meta = |icon: &'static str, text: String, color: u32| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .min_w_0()
                .text_color(rgb(color))
                .child(icon_el(icon, 12., color))
                .child(div().min_w_0().truncate().child(text))
                .into_any_element()
        };
        let mut details: Vec<AnyElement> = Vec::new();
        if done {
            if let Some(when) =
                chrono::DateTime::from_timestamp(e.completed_at, 0).filter(|_| e.completed_at != 0)
            {
                details.push(meta(
                    "circle-check",
                    t!(
                        "tasks-done-on",
                        when = when
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-weekday-month-day"))
                    ),
                    c.muted,
                ));
            }
        } else {
            let when = due_text(e);
            if !when.is_empty() {
                let overdue = Due::of(e, ctx.today) == Due::Overdue;
                details.push(meta(
                    "calendar",
                    if overdue {
                        t!("calendar-overdue", due = when)
                    } else {
                        when
                    },
                    if overdue { c.danger } else { c.muted },
                ));
            }
        }
        let priority_color = match e.priority {
            1..=4 => Some(c.danger),
            5 => Some(c.warning),
            6..=9 => Some(Hue::Blue.ink(c)),
            _ => None,
        };
        // What the columns don't already say: its priority by status, its
        // status by priority.
        match column {
            BoardColumn::Status(_) => {
                if let Some(color) = priority_color {
                    details.push(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_color(rgb(color))
                            .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
                            .child(priority_label(e.priority))
                            .into_any_element(),
                    );
                }
            }
            BoardColumn::Priority(_) => {
                let status = TaskStatus::of(e);
                if status != TaskStatus::NotStarted {
                    let column = BoardColumn::Status(status);
                    details.push(meta(
                        status_icon(status),
                        status_label(status).to_owned(),
                        column_color(column, c),
                    ));
                }
            }
        }
        if let Some(parent) = ctx.names.get(&e.parent) {
            details.push(meta(
                "corner-down-right",
                t!("tasks-subtask-of", parent = Self::named(parent)),
                c.muted,
            ));
        }
        if let Some(n) = ctx.subtasks.get(&e.uid).filter(|n| **n > 0) {
            details.push(meta("list-checks", t!("tasks-subtasks", n = *n), c.muted));
        }
        let list = (ctx.list_name)(&t.calendar);
        if !list.is_empty() && self.tasks.list.is_none() {
            details.push(meta("list", list, c.muted));
        }
        for tag in e.categories.iter().take(6) {
            details.push(
                div()
                    .px(px(6.))
                    .max_w(px(160.))
                    .truncate()
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .text_color(rgb(c.accent))
                    .child(format!("#{tag}"))
                    .into_any_element(),
            );
        }
        // Done from its ring (open), or shown done.
        let ring = priority_color.unwrap_or(c.muted);
        let mark = if done {
            div()
                .size(px(24.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(18.))
                        .rounded_full()
                        .bg(rgb(c.accent))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("check", 11., c.on_accent)),
                )
                .into_any_element()
        } else {
            let id = format!("task-card-done-{key}");
            let group = SharedString::from(id.clone());
            let selector = id.clone();
            let to = BoardColumn::Status(TaskStatus::Completed);
            let uid = uid.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .group(group.clone())
                .role(Role::CheckBox)
                .aria_label(t!("tasks-mark-done", summary = e.summary))
                .aria_toggled(Toggled::False)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .size(px(if self.mobile.on {
                    super::mobile::TOUCH
                } else {
                    24.
                }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .child(
                    div()
                        .size(px(18.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(ring))
                        .flex()
                        .items_center()
                        .justify_center()
                        .group_hover(group.clone(), move |s| s.bg(rgb(c.soft)))
                        .child(
                            div()
                                .opacity(0.)
                                .group_hover(group, |s| s.opacity(1.))
                                .child(icon_el("check", 11., ring)),
                        ),
                )
                .on_click(cx.listener(move |this, _, w, cx| {
                    // Not the card's own click (its editor).
                    cx.stop_propagation();
                    this.handle(Action::Tasks(TaskAction::MoveTo(uid.clone(), to)), w, cx)
                }))
                .into_any_element()
        };
        // Moved from the keyboard or on a phone: a menu of the columns.
        let move_menu = self.card_move_menu(&key, &e.summary, &uid, column, cx);
        let summary = div()
            .flex_1()
            .min_w_0()
            .pt(px(2.))
            .text_size(c.ts(13.))
            .line_clamp(3)
            .when(done, |d| d.line_through().text_color(rgb(c.muted)))
            .child(Self::named(&e.summary));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(mark)
                    .child(summary)
                    .child(move_menu),
            )
            .when(!details.is_empty(), |d| {
                d.child(
                    div()
                        .pl(px(32.))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_2()
                        .gap_y_1()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .children(details),
                )
            });
        let editing = self.tasks.editing.as_ref() == Some(&Editing::Task(uid.clone()));
        let id = format!("task-card-{key}");
        let selector = id.clone();
        let spoken = if done {
            t!("tasks-board-card-done", summary = Self::named(&e.summary))
        } else {
            Self::named(&e.summary)
        };
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_position_in_set(position + 1)
            .aria_size_of_set(count)
            .when(!done, |d| {
                let uid = uid.clone();
                d.aria_description(t!("calendar-edit").to_owned())
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Tasks(TaskAction::Edit(uid.clone())), w, cx)
                    }))
            })
            .p_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(if editing { c.accent } else { c.border }))
            .bg(rgb(if editing { c.soft } else { c.raised }))
            .when(!editing, |d| d.hover(move |s| s.border_color(rgb(c.muted))))
            .when(moving, |d| d.opacity(0.6))
            .when(!self.mobile.on && !moving, |d| {
                d.on_drag(
                    TaskCardDrag {
                        uid: uid.clone(),
                        label: Self::named(&e.summary),
                    },
                    move |d: &TaskCardDrag, offset, _, cx| {
                        cx.new(|_| super::organize::MailDragPreview {
                            label: d.label.clone().into(),
                            c,
                            offset,
                        })
                    },
                )
            })
            .child(body)
            .into_any_element()
    }

    /// A card's Move menu: a small button that opens the columns to move
    /// it to (task `uid`, in `column`), the one it's in checked. The menu
    /// is made when opened, not for every card on every frame.
    fn card_move_menu(
        &self,
        key: &str,
        summary: &str,
        uid: &str,
        column: BoardColumn,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id: SharedString = format!("task-card-move-{key}").into();
        let selector = id.to_string();
        let open = self
            .menu
            .as_ref()
            .is_some_and(|m| m.owner.as_ref() == Some(&id));
        let uid = uid.to_owned();
        let anchor = Rc::new(Cell::new(Bounds::default()));
        let label = t!("tasks-move-task", summary = Self::named(summary));
        let tip: SharedString = label.clone().into();
        let size = if self.mobile.on {
            super::mobile::TOUCH
        } else {
            24.
        };
        div()
            .id(id.clone())
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(label)
            .aria_expanded(open)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .relative()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(icon_el("ellipsis", 14., c.muted))
            .child(
                canvas(
                    {
                        let anchor = anchor.clone();
                        move |bounds, _, _| anchor.set(bounds)
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| {
                // Not the card's own click (its editor).
                cx.stop_propagation();
                let entries: Vec<Entry> = BoardColumn::all(column.grouping())
                    .into_iter()
                    .map(|to| {
                        checked(
                            column_label(to),
                            to == column,
                            Action::Tasks(TaskAction::MoveTo(uid.clone(), to)),
                        )
                    })
                    .collect();
                this.open_dropdown(id.clone(), anchor.get(), entries, w, cx)
            }))
    }

    /// A group's name over its tasks, with how many there are.
    fn tasks_group_title(&self, title: &str, count: usize, alert: bool) -> Div {
        let c = self.colors();
        div()
            .px_1()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if alert { c.danger } else { c.text }))
                    .child(title.to_owned()),
            )
            .child(
                div()
                    .px(px(7.))
                    .h(px(18.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(count.to_string()),
            )
    }

    /// Nothing to list: a mark and a line saying so.
    fn tasks_empty(&self, icon: &'static str, text: &str) -> AnyElement {
        let c = self.colors();
        div()
            .id("tasks-empty")
            .debug_selector(|| "tasks-empty".into())
            .py_10()
            .px_6()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .size(px(44.))
                    .rounded_full()
                    .bg(rgb(Hue::Blue.tint(c)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_el(icon, 20., Hue::Blue.ink(c))),
            )
            .child(
                div()
                    .max_w(px(420.))
                    .text_center()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .child(text.to_owned()),
            )
            .into_any_element()
    }

    /// One open task: done, its name, when it's due, its priority, list
    /// and tags; its email and a subtask. Clicking it edits it.
    #[allow(clippy::too_many_arguments)]
    fn task_row(
        &self,
        i: usize,
        position: usize,
        count: usize,
        t: &Stored,
        depth: usize,
        due: Due,
        list_name: &dyn Fn(&str) -> String,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let e = &t.event;
        let uid = e.uid.clone();
        let when = due_text(e);
        let meta = |icon: Option<&'static str>, text: String, color: u32| {
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_color(rgb(color))
                .children(icon.map(|i| icon_el(i, 12., color)))
                .child(text)
                .into_any_element()
        };
        let mut details: Vec<AnyElement> = Vec::new();
        if !when.is_empty() {
            let overdue = due == Due::Overdue;
            details.push(meta(
                Some("calendar"),
                if overdue {
                    t!("calendar-overdue", due = when)
                } else {
                    when
                },
                if overdue { c.danger } else { c.muted },
            ));
        }
        let priority_color = match e.priority {
            1..=4 => Some(c.danger),
            5 => Some(c.warning),
            6..=9 => Some(Hue::Blue.ink(c)),
            _ => None,
        };
        if let Some(color) = priority_color {
            details.push(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(rgb(color))
                    .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
                    .child(priority_label(e.priority))
                    .into_any_element(),
            );
        }
        // Under way, waiting or failed, as the Board's columns say, with
        // why where the task says (its newest VSTATUS, RFC 10051 §12.1).
        let status = TaskStatus::of(e);
        if matches!(
            status,
            TaskStatus::InProgress | TaskStatus::Waiting | TaskStatus::Failed
        ) {
            let label = status_label(status).to_owned();
            let why = e.status_note().map(|n| n.text()).unwrap_or_default();
            details.push(meta(
                Some(status_icon(status)),
                if why.is_empty() {
                    label
                } else {
                    format!("{label} · {}", super::imip_cards::shortened(&why, 80))
                },
                column_color(BoardColumn::Status(status), c),
            ));
        }
        if let Some(estimate) = e.estimated_duration() {
            details.push(meta(Some("timer"), estimate_text(estimate), c.muted));
        }
        if !e.recurrence.is_empty() {
            details.push(meta(
                Some("refresh"),
                crate::sync::ical::Rule::parse(&e.recurrence)
                    .map(|r| r.describe())
                    .unwrap_or_else(|| t!("tasks-repeats").to_owned()),
                c.muted,
            ));
        }
        // Its list, where every list's tasks are shown.
        let list = list_name(&t.calendar);
        if !list.is_empty() && self.tasks.list.is_none() {
            details.push(meta(Some("list"), list, c.muted));
        }
        for tag in &e.categories {
            details.push(
                div()
                    .px(px(6.))
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .text_color(rgb(c.accent))
                    .child(format!("#{tag}"))
                    .into_any_element(),
            );
        }
        let ring = priority_color.unwrap_or(c.muted);
        let done = {
            let uid = uid.clone();
            let id = format!("task-done-{i}");
            let group = SharedString::from(id.clone());
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .group(group.clone())
                .role(Role::CheckBox)
                .aria_label(t!("tasks-mark-done", summary = e.summary))
                .aria_toggled(Toggled::False)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                // A touch target on a phone; the ring stays its size.
                .size(px(if self.mobile.on {
                    super::mobile::TOUCH
                } else {
                    24.
                }))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .child(
                    div()
                        .size(px(18.))
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(ring))
                        .flex()
                        .items_center()
                        .justify_center()
                        .group_hover(group.clone(), move |s| s.bg(rgb(c.soft)))
                        .child(
                            div()
                                .opacity(0.)
                                .group_hover(group, |s| s.opacity(1.))
                                .child(icon_el("check", 11., ring)),
                        ),
                )
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Tasks(TaskAction::Done(uid.clone())), w, cx)
                }))
        };
        let mut actions = div().flex().items_center().gap(px(2.));
        if !e.url.is_empty() {
            actions = actions.child(self.icon_action(
                SharedString::from(format!("task-link-{i}")),
                if e.url.to_ascii_lowercase().starts_with("mid:") {
                    t!("tasks-open-email")
                } else {
                    t!("tasks-open-link")
                },
                if e.url.to_ascii_lowercase().starts_with("mid:") {
                    "mail"
                } else {
                    "external"
                },
                Action::Tasks(TaskAction::OpenLink(e.url.clone())),
                cx,
            ));
        }
        // Focus time for it, at the next free time; or dragged onto the
        // calendar (the sidebar's Calendar opens it) where it should go.
        if self.can_block_time() {
            actions = actions.child(self.icon_action(
                SharedString::from(format!("task-block-{i}")),
                &t!("calendar-views-block-time-for", title = e.summary),
                "calendar-plus",
                Action::Calendar(super::calendar_views::CalAction::Block(
                    vec![super::time_blocks::BlockItem::Task(
                        uid.clone(),
                        crate::manage::backend::scheduling::task_length(e),
                    )],
                    super::time_blocks::BlockAt::Next,
                )),
                cx,
            ));
        }
        if depth == 0 {
            actions = actions.child(self.icon_action(
                SharedString::from(format!("task-subtask-{i}")),
                t!("tasks-add-subtask"),
                "plus",
                Action::Tasks(TaskAction::New(Some(uid.clone()))),
                cx,
            ));
        }
        let editing = self.tasks.editing.as_ref() == Some(&Editing::Task(uid.clone()));
        let body = {
            let uid = uid.clone();
            div()
                .id(SharedString::from(format!("task-edit-{i}")))
                .debug_selector(move || format!("task-edit-{i}"))
                .role(Role::Button)
                .aria_label(e.summary.clone())
                .aria_description(t!("calendar-edit").to_owned())
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .flex_1()
                .min_w_0()
                .py(px(2.))
                .flex()
                .flex_col()
                .gap(px(3.))
                .cursor_pointer()
                .child(
                    div()
                        .text_size(c.ts(13.5))
                        .truncate()
                        .child(e.summary.clone()),
                )
                .when(!details.is_empty(), |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .children(details),
                    )
                })
                .when(!e.description.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .truncate()
                            .child(e.description.lines().next().unwrap_or_default().to_owned()),
                    )
                })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Tasks(TaskAction::Edit(uid.clone())), w, cx)
                }))
        };
        div()
            .id(SharedString::from(format!("task-row-{i}")))
            .debug_selector(move || format!("task-row-{i}"))
            .role(Role::ListItem)
            .aria_label(e.summary.clone())
            .aria_position_in_set(position + 1)
            .aria_size_of_set(count)
            .pl(px(12. + 28. * depth as f32))
            .pr_2()
            .py(px(8.))
            .when(position > 0, |d| d.border_t_1().border_color(rgb(c.border)))
            .when(editing, |d| d.bg(rgb(c.soft)))
            .when(!editing, |d| d.hover(move |s| s.bg(rgb(c.surface))))
            .when(!self.mobile.on, |d| {
                d.on_drag(
                    super::time_blocks::BlockDrag {
                        items: vec![super::time_blocks::BlockItem::Task(
                            uid.clone(),
                            crate::manage::backend::scheduling::task_length(e),
                        )],
                        label: e.summary.clone(),
                    },
                    super::time_blocks::drag_preview(c, "tasks"),
                )
            })
            .flex()
            .items_center()
            .gap_3()
            .child(done)
            .child(body)
            .child(actions)
            .into_any_element()
    }

    /// The tasks done lately, each to open again.
    fn completed_list(
        &self,
        done: &[Stored],
        list_name: &dyn Fn(&str) -> String,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let done: Vec<&Stored> = done
            .iter()
            .filter(|t| self.shows_calendar(&t.calendar))
            .filter(|t| self.tasks.list.as_ref().is_none_or(|l| &t.calendar == l))
            .collect();
        if done.is_empty() {
            return self.tasks_empty("circle-check", t!("tasks-nothing-done"));
        }
        let count = done.len();
        let rows = done.into_iter().take(200).enumerate().map(|(i, t)| {
            let when = chrono::DateTime::from_timestamp(t.event.completed_at, 0)
                .filter(|_| t.event.completed_at != 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .local(t!("dates-weekday-month-day-time"))
                })
                .unwrap_or_default();
            let list = list_name(&t.calendar);
            let detail = match (when.is_empty(), list.is_empty()) {
                (false, false) => t!("tasks-done-on-in", when = when, list = list),
                (false, true) => t!("tasks-done-on", when = when),
                _ => list,
            };
            div()
                .id(SharedString::from(format!("task-completed-{i}")))
                .debug_selector(move || format!("task-completed-{i}"))
                .role(Role::ListItem)
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .pl_3()
                .pr_2()
                .py(px(8.))
                .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(24.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(18.))
                                .rounded_full()
                                .bg(rgb(c.accent))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_el("check", 11., c.on_accent)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(c.ts(13.5))
                                .truncate()
                                .line_through()
                                .text_color(rgb(c.muted))
                                .child(t.event.summary.clone()),
                        )
                        .child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .child(detail),
                        ),
                )
                .when(!t.event.url.is_empty(), |d| {
                    d.child(self.icon_action(
                        SharedString::from(format!("task-completed-link-{i}")),
                        t!("tasks-open-email"),
                        "mail",
                        Action::Tasks(TaskAction::OpenLink(t.event.url.clone())),
                        cx,
                    ))
                })
                .child(self.icon_action(
                    SharedString::from(format!("task-reopen-{i}")),
                    t!("tasks-reopen"),
                    "undo",
                    Action::Tasks(TaskAction::Reopen(t.event.uid.clone())),
                    cx,
                ))
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .id("tasks-completed")
                    .role(Role::List)
                    .aria_label(t!("tasks-completed"))
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.raised))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .children(rows),
            )
            .child(div().flex().px_1().child(self.link(
                "tasks-clear-completed",
                t!("tasks-clear-history"),
                Action::Tasks(TaskAction::ClearCompleted),
                cx,
            )))
            .into_any_element()
    }

    /// The task being added or edited (its name, due, notes, priority, tags
    /// and list), for its frame (`item_editors.rs`) to show.
    pub(super) fn task_editor(&self, cx: &Context<Self>) -> Option<ItemForm> {
        let editing = self.tasks.editing.clone()?;
        let c = self.colors();
        let lists = self.backend.task_list_choices();
        let list_name = |href: &str| {
            self.backend
                .calendars()
                .into_iter()
                .chain(self.backend.task_lists())
                .find(|l| l.href == href)
                .map(|l| l.name)
                .unwrap_or_default()
        };
        let busy = self.tasks.busy;
        let act = |a: TaskAction| Action::Tasks(a);
        let label = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text)
        };
        let labelled = |text: &'static str, id: &'static str, input: &Entity<InputState>| {
            div()
                .flex_1()
                .min_w(px(200.))
                .flex()
                .flex_col()
                .gap_1()
                .child(label(text))
                .child(div().id(id).debug_selector(move || id.into()).child(field(
                    Input::new(input),
                    c,
                    busy,
                )))
        };
        let title = match (&editing, self.tasks.parent.is_empty()) {
            (Editing::Task(_), _) => t!("calendar-edit-task-2").to_owned(),
            (_, false) => t!(
                "tasks-new-subtask",
                parent = list_parent_name(&self.backend.calendar_tasks(), &self.tasks.parent)
            ),
            _ => t!("tasks-new-task").to_owned(),
        };
        let priorities = self.segmented(
            "task-priority",
            PRIORITIES
                .into_iter()
                .map(|p| {
                    (
                        priority_label(p).to_owned(),
                        act(TaskAction::Priority(p)),
                        priority_label(self.tasks.priority) == priority_label(p),
                    )
                })
                .collect(),
            cx,
        );
        let statuses = self.segmented(
            "task-status",
            OPEN_STATUSES
                .into_iter()
                .map(|s| {
                    (
                        status_label(s).to_owned(),
                        act(TaskAction::Status(s)),
                        self.tasks.status == s,
                    )
                })
                .collect(),
            cx,
        );
        // A subtask stays in its parent's list.
        let choose_list = self.tasks.parent.is_empty() && lists.len() > 1;
        let list_choice = choose_list.then(|| {
            let target = if self.tasks.target.is_empty() {
                lists.first().map(|l| l.href.clone()).unwrap_or_default()
            } else {
                self.tasks.target.clone()
            };
            self.dropdown(
                "task-list",
                lists
                    .iter()
                    .map(|l| {
                        let name = if l.name.is_empty() {
                            list_name(&l.href)
                        } else {
                            l.name.clone()
                        };
                        (
                            name,
                            act(TaskAction::TargetList(l.href.clone())),
                            l.href == target,
                        )
                    })
                    .collect(),
                cx,
            )
        });
        // How it repeats, where its list repeats tasks (Exchange's).
        let target_list = if self.tasks.target.is_empty() {
            match &editing {
                Editing::Task(uid) => self
                    .backend
                    .calendar_tasks()
                    .into_iter()
                    .find(|t| &t.event.uid == uid)
                    .map(|t| t.calendar)
                    .unwrap_or_default(),
                Editing::New => self
                    .backend
                    .default_task_list()
                    .or_else(|| lists.first().map(|l| l.href.clone()))
                    .unwrap_or_default(),
            }
        } else {
            self.tasks.target.clone()
        };
        let repeat_choice = self.backend.task_list_repeats(&target_list).then(|| {
            let repeat = self.tasks.repeat.trim().to_owned();
            let labels = [
                t!("tasks-repeat-daily"),
                t!("tasks-repeat-weekly"),
                t!("tasks-repeat-monthly"),
                t!("tasks-repeat-yearly"),
            ];
            let mut options = vec![(
                t!("tasks-repeat-never").to_owned(),
                act(TaskAction::Repeat(String::new())),
                repeat.is_empty(),
            )];
            for (rule, label) in model::REPEATS.iter().zip(labels) {
                options.push((
                    label.to_owned(),
                    act(TaskAction::Repeat((*rule).to_owned())),
                    repeat == *rule,
                ));
            }
            // A rule made elsewhere, as it says it.
            if !repeat.is_empty() && !model::REPEATS.contains(&repeat.as_str()) {
                options.push((
                    crate::sync::ical::Rule::parse(&repeat)
                        .map(|r| r.describe())
                        .unwrap_or_else(|| t!("tasks-repeats").to_owned()),
                    act(TaskAction::Repeat(repeat.clone())),
                    true,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(label(t!("tasks-repeat")))
                .child(self.segmented("task-repeat", options, cx))
        });
        // How long it should take (RFC 10051), where its list keeps it.
        let estimate_choice = self.backend.task_list_estimates(&target_list).then(|| {
            let chosen = self.tasks.estimate;
            let mut options = vec![(
                t!("tasks-estimate-none").to_owned(),
                act(TaskAction::Estimate(None)),
                chosen.is_none(),
            )];
            for minutes in ESTIMATES {
                let seconds = minutes * 60;
                options.push((
                    estimate_text(seconds),
                    act(TaskAction::Estimate(Some(seconds))),
                    chosen == Some(seconds),
                ));
            }
            // One made elsewhere, as it is.
            if let Some(other) = chosen.filter(|s| !ESTIMATES.iter().any(|m| m * 60 == *s)) {
                options.push((
                    estimate_text(other),
                    act(TaskAction::Estimate(Some(other))),
                    true,
                ));
            }
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(label(t!("tasks-estimate")))
                .child(self.segmented("task-estimate", options, cx))
        });
        let mut buttons = div().flex().flex_wrap().items_center().gap_2();
        if let Editing::Task(uid) = &editing {
            buttons = buttons.child(
                self.button(
                    "task-delete",
                    t!("calendar-delete"),
                    "trash",
                    Self::ask(
                        t!("calendar-delete-task-title"),
                        t!(
                            "calendar-delete-task-body",
                            name = Self::named(&Self::value(&self.tasks.title, cx))
                        ),
                        t!("calendar-delete"),
                        act(TaskAction::Delete(uid.clone())),
                    ),
                    false,
                    cx,
                )
                .text_color(rgb(c.danger)),
            );
        }
        buttons = buttons
            .child(div().flex_1())
            .child(self.button(
                "task-cancel",
                t!("calendar-cancel"),
                "",
                act(TaskAction::Cancel),
                false,
                cx,
            ))
            .child(self.button(
                "task-save",
                t!("calendar-save"),
                "check",
                act(TaskAction::Save),
                true,
                cx,
            ));
        let fields = div()
            .flex()
            .flex_col()
            .gap_4()
            .children(self.item_lock_note(super::event_server::Editor::Task))
            .child(labelled(t!("tasks-title"), "task-title", &self.tasks.title))
            // The task's server's other task lists: shown in, or copied to.
            .children(self.item_server_rows(super::event_server::Editor::Task, cx))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_4()
                    .child(
                        labelled(t!("tasks-due"), "task-due", &self.tasks.due).children(
                            self.when_hint("task-due", &self.tasks.due.read(cx).value(), None),
                        ),
                    )
                    .child(self.multi_field(MultiField::TaskTags, t!("tasks-tags"), busy, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("tasks-notes")))
                    .child(self.notes_field(
                        "task-notes",
                        t!("tasks-notes"),
                        &self.tasks.notes,
                        act(TaskAction::Save),
                        busy,
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("tasks-priority")))
                    .child(priorities),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("tasks-status")))
                    .child(statuses),
            )
            .children(list_choice.map(|l| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(label(t!("tasks-list")))
                    .child(l)
            }))
            .children(repeat_choice)
            .children(estimate_choice)
            .when(!self.tasks.url.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon_el("mail", 14., c.accent))
                        .child(self.link(
                            "task-editor-link",
                            t!("tasks-open-linked-email"),
                            act(TaskAction::OpenLink(self.tasks.url.clone())),
                            cx,
                        )),
                )
            });
        Some(ItemForm {
            id: "tasks-editor",
            label: title.clone(),
            title,
            mark: ItemMark::Icon("tasks"),
            fields: fields.children(match &editing {
                Editing::Task(uid) => self.linked_notes(
                    "task",
                    &[crate::manage::note_links::Linked::Task(uid.clone())],
                    Some(super::notes::About::Task(uid.clone())),
                    cx,
                ),
                Editing::New => None,
            }),
            footer: buttons,
            error: self.tasks.error.clone(),
        })
    }

    /// Task services to add (Microsoft To Do, Google Tasks), and those added.
    fn task_services(&self, cx: &Context<Self>) -> AnyElement {
        let mut rows = Rows::new();
        for (id, server, synced) in self
            .backend
            .calendar_sources()
            .into_iter()
            .filter(|(_, s, _)| s.tasks_only)
        {
            let synced = synced
                .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map(|t| {
                    t.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-time"))
                })
                .unwrap_or_else(|| t!("calendar-never-read").to_owned());
            rows = rows.row(
                self.setting_row(
                    &server.label,
                    &t!("tasks-service-read", synced = synced),
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button(
                            SharedString::from(format!("tasks-service-sync-{id}")),
                            t!("calendar-read-now"),
                            "refresh",
                            Action::Tasks(TaskAction::SyncSource(id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            SharedString::from(format!("tasks-service-remove-{id}")),
                            t!("calendar-disconnect"),
                            "close",
                            Action::Tasks(TaskAction::RemoveSource(id.clone())),
                            false,
                            cx,
                        )),
                ),
            );
        }
        for a in self.backend.task_service_accounts() {
            let google = a.provider == Provider::Gmail;
            let exchange = a.ews();
            rows = rows.row(self.setting_row(
                &a.email,
                if exchange {
                    t!("tasks-exchange-tasks-caption")
                } else if google {
                    t!("tasks-google-tasks-caption")
                } else {
                    t!("tasks-microsoft-to-do-caption")
                },
                self.button(
                    SharedString::from(format!("tasks-connect-{}", a.id)),
                    if exchange {
                        t!("tasks-add-exchange-tasks")
                    } else if google {
                        t!("tasks-add-google-tasks")
                    } else {
                        t!("tasks-add-microsoft-to-do")
                    },
                    "plus",
                    Action::Tasks(TaskAction::ConnectService(a.id.clone())),
                    false,
                    cx,
                ),
            ));
        }
        self.settings_group(t!("tasks-task-services"), rows)
            .into_any_element()
    }
}

/// The name of task `uid` among `tasks`, for "Subtask of …".
fn list_parent_name(tasks: &[Stored], uid: &str) -> String {
    tasks
        .iter()
        .find(|t| t.event.uid == uid)
        .map(|t| t.event.summary.clone())
        .unwrap_or_default()
}
