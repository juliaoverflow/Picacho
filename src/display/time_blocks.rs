//! Inbox-to-calendar time-blocking and the time grid's second time zone
//! (`manage::backend::scheduling` works out the times and writes the
//! events).
//!
//! An email or a task dropped on the Day or Week grid blocks out focus
//! time for it where it's dropped (the grid shows where while it's
//! dragged); dropped on a day of the Month or Multi-week grid, or on the
//! all-day strip, the first free time that day within the working hours.
//! Emails come from the message list (its rows' `MailDrag`: hovering the
//! sidebar's Calendar while dragging opens it, on a grid that takes them)
//! or from the planner beside the grids, which lists your open tasks and
//! your flagged and unread mail, each also blocked out at the next free
//! time by its button (for keyboards, screen readers and phones, where
//! nothing is dragged). Tasks are dragged from the Tasks view the same
//! way. Each block links back to its email or task (`scheduling::focus_link`):
//! the event editor opens it again (`focus_link_row`), the planner says
//! what's blocked out already, and Undo takes the blocks away again.
//!
//! The time grid shows a second time zone's hours beside this computer's
//! (`zone_ruler`, chosen with the toolbar's globe: `zone_chooser`), kept
//! as the `calendar_second_zone` preference; Insert Available Times in the
//! composer offers the same zone.
use super::calendar_views::{
    AppView, CalAction, CalendarView, HOUR_HEIGHT, day_start, snapped, time_at,
};
use super::*;
use crate::manage::backend::calendar::tasks::Due;
use crate::manage::backend::scheduling::{self as sched, FocusItem, FocusLink};
use chrono::{Duration as Days, NaiveDate};

/// The preference keeping the planner open beside the grids ("1").
pub(super) const PLAN_OPEN: &str = "calendar_plan_open";
/// The most emails, and the most tasks, the planner lists.
const PLANNER_ROWS: usize = 25;
/// The planner's width beside the grid.
const PLANNER_WIDTH: f32 = 290.;
/// The window's width from which the planner sits beside the grid rather
/// than under it.
const PLANNER_BESIDE: f32 = 1180.;
/// On a tablet, the room across (it has no sidebar) the planner goes
/// beside the grid from.
const PLANNER_BESIDE_TABLET: f32 = 940.;
/// How far ahead the next free time is looked for, in days.
const AHEAD_DAYS: i64 = 14;
/// How many zones the second zone's chooser suggests as it's typed.
const ZONE_SUGGESTIONS: usize = 6;

/// An email (by its id in the cache) or a task (by its UID, with its
/// focus time's length: `sched::task_length`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum BlockItem {
    Mail(String),
    Task(String, i64),
}

impl BlockItem {
    /// How long its focus time is at first.
    fn length(&self) -> i64 {
        match self {
            Self::Mail(_) => sched::MAIL_LENGTH,
            Self::Task(_, length) => *length,
        }
    }
}

/// Where focus time is blocked out: from a time, the first free time on
/// a day, or the next free time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BlockAt {
    Time(i64),
    Day(NaiveDate),
    Next,
}

/// Emails or tasks dragged to block out time for them (the planner's
/// rows, the Tasks view's).
#[derive(Clone)]
pub(super) struct BlockDrag {
    pub(super) items: Vec<BlockItem>,
    pub(super) label: String,
}

impl BlockDrag {
    /// Messages dragged from the list, as blocks: one each, at most
    /// `MOST_BLOCKS`.
    fn of_mail(d: &organize::MailDrag) -> Self {
        Self {
            items: d
                .ids
                .iter()
                .take(sched::MOST_BLOCKS)
                .map(|id| BlockItem::Mail(id.clone()))
                .collect(),
            label: d.label.clone(),
        }
    }
    fn length(&self) -> i64 {
        self.items
            .iter()
            .map(BlockItem::length)
            .sum::<i64>()
            .max(sched::STEP)
    }
}

/// What follows the pointer while an email or task is dragged.
pub(super) struct BlockDragPreview {
    label: SharedString,
    icon: &'static str,
    c: Colors,
    offset: Point<Pixels>,
}
impl Render for BlockDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.c;
        div()
            .pl(px((f32::from(self.offset.x) - 12.).max(0.)))
            .pt(px((f32::from(self.offset.y) - 10.).max(0.)))
            .child(
                div()
                    .h(px(28.))
                    .max_w(px(260.))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.raised))
                    .border_1()
                    .border_color(rgb(c.accent))
                    .shadow_md()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.text))
                    .child(icon_el(self.icon, 14., c.accent))
                    .child(div().min_w_0().truncate().child(self.label.clone())),
            )
    }
}

/// Where what's dragged over the time grid would be blocked out: the
/// column (its key) and the times.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BlockGhost {
    pub(super) column: String,
    label: String,
    start: i64,
    end: i64,
}

/// The planner's mail, read off the window's thread, and what it draws
/// from the calendar (`PlannerLists`).
#[derive(Default)]
pub(super) struct Planner {
    pub(super) mail: Vec<Mail>,
    /// Which reading is the latest, so an older one's answer is dropped.
    reading: u64,
    pub(super) loaded: bool,
    /// The lists as last read, with what they were read for (a hash of the
    /// preferences' revision, the workspace and the minute): read again
    /// only once one of those changes, not each time the window is drawn.
    lists: std::cell::RefCell<Option<(u64, Rc<PlannerLists>)>>,
}

/// What the planner lists from the calendar: the workspace's open tasks
/// (soonest due first, subtasks left out), and the focus blocks coming up.
#[derive(Default)]
struct PlannerLists {
    tasks: Vec<crate::sync::caldav::Stored>,
    blocked: HashMap<FocusLink, i64>,
}

/// The preview a planner row or task drags with.
pub(super) fn drag_preview(
    c: Colors,
    icon: &'static str,
) -> impl Fn(&BlockDrag, Point<Pixels>, &mut Window, &mut App) -> Entity<BlockDragPreview> {
    move |d: &BlockDrag, offset, _, cx| {
        cx.new(|_| BlockDragPreview {
            label: d.label.clone().into(),
            icon,
            c,
            offset,
        })
    }
}

/// The focus blocks (by what they link to) starting from `now` on, and
/// when the first of each starts.
fn blocked(events: &[crate::sync::ical::Event]) -> HashMap<FocusLink, i64> {
    let mut out: HashMap<FocusLink, i64> = HashMap::new();
    for e in events {
        if let Some(link) = sched::focus_link(e) {
            let first = out.entry(link).or_insert(e.start);
            *first = (*first).min(e.start);
        }
    }
    out
}

impl MailApp {
    // Blocking out time.

    /// Whether focus time can be blocked out: a calendar takes new events.
    /// Read again only once the preferences (which keep the calendars)
    /// change, as it's asked for each task drawn.
    pub(super) fn can_block_time(&self) -> bool {
        let revision = self.backend.store.preference_revision();
        if let Some((seen, can)) = self.cal.can_block.get()
            && seen == revision
        {
            return can;
        }
        let can = self.backend.default_calendar().is_some();
        self.cal.can_block.set(Some((revision, can)));
        can
    }

    /// Blocks out focus time for `items`, one after another, `at` a time,
    /// day or the next free time; shown at once where dropped at a time.
    /// Either every block is saved or none is.
    pub(super) fn block_time(
        &mut self,
        items: Vec<BlockItem>,
        at: BlockAt,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        self.cal.block_ghost = None;
        if !self.can_block_time() {
            self.notice(t!("calendar-views-no-calendar-for-focus"), true, cx);
            return;
        }
        let mut seen = HashSet::new();
        let items: Vec<BlockItem> = items
            .into_iter()
            .filter(|i| seen.insert(i.clone()))
            .take(sched::MOST_BLOCKS)
            .collect();
        if items.is_empty() {
            return;
        }
        // Where it was dropped at a time: shown there while it's saved.
        static PENDING: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let mut pending = Vec::new();
        if let BlockAt::Time(start) = at {
            let mut from = start;
            for item in &items {
                let uid = format!(
                    "picacho-adding-{}",
                    PENDING.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                );
                self.cal.adding.push(crate::sync::ical::Event {
                    uid: uid.clone(),
                    summary: self.block_label(item),
                    start: from,
                    end: from + item.length(),
                    ..Default::default()
                });
                from += item.length();
                pending.push(uid);
            }
        }
        let now = chrono::Utc::now().timestamp();
        self.task(
            cx,
            move |b| {
                let mut tasks: Option<Vec<crate::sync::caldav::Stored>> = None;
                let found: Vec<FocusItem> = items
                    .iter()
                    .filter_map(|item| match item {
                        BlockItem::Mail(id) => b
                            .store
                            .message(id)
                            .ok()
                            .flatten()
                            .map(|m| FocusItem::from_mail(&m)),
                        BlockItem::Task(uid, _) => tasks
                            .get_or_insert_with(|| b.calendar_tasks())
                            .iter()
                            .find(|t| t.event.uid == *uid && !t.event.completed)
                            .map(|t| FocusItem::from_task(&t.event)),
                    })
                    .collect();
                anyhow::ensure!(!found.is_empty(), t!("calendar-views-focus-gone"));
                let total: i64 = found.iter().map(FocusItem::length).sum();
                // Free time as the calendars say it now, not as last read.
                if !matches!(at, BlockAt::Time(_)) {
                    b.refresh_stale_calendars(sched::STALE);
                }
                let start = match at {
                    BlockAt::Time(t) => t,
                    BlockAt::Day(day) => {
                        let (from, to) = (day_start(day).max(now), day_start(day + Days::days(1)));
                        b.next_free_slot(from, to, total).unwrap_or_else(|| {
                            // A full day: at the start of its working hours;
                            // today, once they've begun, from now (to the
                            // quarter hour).
                            let morning = sched::at_minutes(day, b.work_hours().from, None);
                            if day == sched::date_of(now, None) && morning < now {
                                (now + sched::STEP - 1).div_euclid(sched::STEP) * sched::STEP
                            } else {
                                morning
                            }
                        })
                    }
                    BlockAt::Next => b
                        .next_free_slot(now, now + AHEAD_DAYS * 86_400, total)
                        .ok_or_else(|| anyhow::anyhow!(t!("calendar-views-no-free-time")))?,
                };
                let mut added: Vec<String> = Vec::new();
                let mut from = start;
                for item in &found {
                    match b.add_focus_block(item, from, from + item.length()) {
                        Ok(saved) => added.push(saved.event.uid),
                        Err(e) => {
                            // None rather than some: the ones saved go again.
                            for uid in &added {
                                let _ = b.delete_event(uid);
                            }
                            return Err(e);
                        }
                    }
                    from += item.length();
                }
                Ok((added, start))
            },
            move |this, result, cx| {
                this.cal.adding.retain(|e| !pending.contains(&e.uid));
                match result {
                    Ok((added, start)) => {
                        let when = format!(
                            "{}, {}",
                            sched::written(start, None, t!("dates-weekday-month-day")),
                            sched::clock(start, None)
                        );
                        this.notice_undo(
                            t!(
                                "calendar-views-focus-added",
                                count = added.len(),
                                when = when
                            ),
                            Undo::FocusAdded(added),
                            cx,
                        );
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// What an email or task is called, as shown while its block is saved.
    fn block_label(&self, item: &BlockItem) -> String {
        let title = match item {
            BlockItem::Mail(id) => self
                .messages
                .find(id)
                .map(|m| &**m)
                .or_else(|| self.cal.planner.mail.iter().find(|m| m.id == *id))
                .map(|m| m.subject.clone()),
            BlockItem::Task(uid, _) => self
                .backend
                .calendar_tasks()
                .into_iter()
                .find(|t| t.event.uid == *uid)
                .map(|t| t.event.summary),
        };
        t!(
            "calendar-views-focus-on",
            title = title.unwrap_or_else(|| t!("manage-tasks-no-subject").to_owned())
        )
    }

    /// Undo of blocks just added: deleted again.
    pub(super) fn remove_focus_blocks(&mut self, uids: Vec<String>, cx: &mut Context<Self>) {
        self.task(
            cx,
            move |b| {
                for uid in &uids {
                    b.delete_event(uid)?;
                }
                Ok(())
            },
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
                cx.notify();
            },
        );
    }

    /// Opens what a focus block links to (the event editor's button):
    /// its email in the mail, or its task in Tasks.
    pub(super) fn open_linked(&mut self, link: FocusLink, w: &mut Window, cx: &mut Context<Self>) {
        match link {
            FocusLink::Mail(url) => {
                self.handle(Action::CancelEventEdit, w, cx);
                self.app_view = None;
                self.open_email_link(url, cx);
            }
            FocusLink::Task(uid) => {
                let open = self
                    .backend
                    .calendar_tasks()
                    .iter()
                    .any(|t| t.event.uid == uid && !t.event.completed);
                if !open {
                    self.notice(t!("calendar-views-task-gone"), true, cx);
                    return;
                }
                self.handle(Action::CancelEventEdit, w, cx);
                self.handle(Action::Calendar(CalAction::Open(AppView::Tasks)), w, cx);
                self.handle(Action::Tasks(super::tasks::TaskAction::Edit(uid)), w, cx);
            }
        }
    }

    // Dropping on the grids.

    /// A column of the time grid takes emails and tasks dragged onto it:
    /// where they would go is shown as the pointer moves (`block_ghost`),
    /// and they're blocked out there when dropped.
    pub(super) fn block_time_target(
        &self,
        col: Stateful<Div>,
        day: NaiveDate,
        key: String,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (k1, k2, k3, k4) = (key.clone(), key.clone(), key.clone(), key);
        col.on_drag_move(
            cx.listener(move |this, e: &DragMoveEvent<BlockDrag>, _, cx| {
                if e.bounds.contains(&e.event.position) {
                    let d = e.drag(cx).clone();
                    let y = f32::from(e.event.position.y - e.bounds.top());
                    let length = d.length();
                    this.block_ghost_at(&k1, day, y, d.label, length, cx);
                }
            }),
        )
        .on_drag_move(
            cx.listener(move |this, e: &DragMoveEvent<organize::MailDrag>, _, cx| {
                if e.bounds.contains(&e.event.position) {
                    let d = BlockDrag::of_mail(e.drag(cx));
                    let y = f32::from(e.event.position.y - e.bounds.top());
                    this.block_ghost_at(&k2, day, y, d.label.clone(), d.length(), cx);
                }
            }),
        )
        .on_drop(cx.listener(move |this, d: &BlockDrag, _, cx| {
            let at = this.dropped_at(&k3, day);
            this.block_time(d.items.clone(), at, cx);
        }))
        .on_drop(cx.listener(move |this, d: &organize::MailDrag, _, cx| {
            let at = this.dropped_at(&k4, day);
            this.block_time(BlockDrag::of_mail(d).items, at, cx);
        }))
    }

    /// A day's cell (the Month and Multi-week grids, the all-day strip)
    /// takes emails and tasks: blocked out at the first free time that day.
    pub(super) fn block_day_target(
        &self,
        cell: Stateful<Div>,
        day: NaiveDate,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        cell.drag_over::<BlockDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
            .drag_over::<organize::MailDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
            .on_drop(cx.listener(move |this, d: &BlockDrag, _, cx| {
                this.block_time(d.items.clone(), BlockAt::Day(day), cx)
            }))
            .on_drop(cx.listener(move |this, d: &organize::MailDrag, _, cx| {
                this.block_time(BlockDrag::of_mail(d).items, BlockAt::Day(day), cx)
            }))
    }

    /// Where something dropped on column `key` (of `day`) goes: where its
    /// ghost was, else the first free time that day.
    fn dropped_at(&mut self, key: &str, day: NaiveDate) -> BlockAt {
        match self.cal.block_ghost.take() {
            Some(g) if g.column == key => BlockAt::Time(g.start),
            _ => BlockAt::Day(day),
        }
    }

    /// Moves the ghost of what's dragged to `y` pixels down column `key`.
    fn block_ghost_at(
        &mut self,
        key: &str,
        day: NaiveDate,
        y: f32,
        label: String,
        length: i64,
        cx: &mut Context<Self>,
    ) {
        let start = snapped(time_at(day, y));
        let next = BlockGhost {
            column: key.to_owned(),
            label,
            start,
            end: start + length,
        };
        if self.cal.block_ghost.as_ref() != Some(&next) {
            self.cal.block_ghost = Some(next);
            cx.notify();
        }
    }

    /// The ghost on the time grid of `day`'s column, ending at `column_end`.
    pub(super) fn block_ghost_view(&self, g: &BlockGhost, day: NaiveDate, column_end: i64) -> Div {
        let c = self.colors();
        let from = day_start(day);
        let span = (column_end - from).max(1) as f32;
        let day_px = 24. * HOUR_HEIGHT;
        let top = ((g.start.max(from) - from) as f32 / span * day_px).max(0.);
        let bottom = ((g.end.min(column_end) - from) as f32 / span * day_px).min(day_px);
        div()
            .debug_selector(|| "block-ghost".into())
            .absolute()
            .top(px(top + 1.))
            .h(px((bottom - top - 2.).max(22.)))
            .left(px(2.))
            .right(px(2.))
            .px(px(6.))
            .py(px(2.))
            .rounded(px(radius_xs()))
            .bg(rgb(c.soft))
            .border_2()
            .border_color(rgb(c.accent))
            .shadow_md()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(icon_el("calendar-plus", 11., c.accent))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(g.label.clone()),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(10.))
                    .text_color(rgb(c.accent))
                    .child(format!(
                        "{} – {}",
                        sched::clock(g.start, None),
                        sched::clock(g.end, None)
                    )),
            )
    }

    /// While mail or a task is dragged over the sidebar's Calendar: the
    /// calendar opens, on a grid that takes it (Week, from the agenda or
    /// the year), to drop it on.
    pub(super) fn spring_to_calendar(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.app_view != Some(AppView::Calendar) {
            self.handle(Action::Calendar(CalAction::Open(AppView::Calendar)), w, cx);
        }
        if self.cal.manage {
            self.cal.manage = false;
        }
        if matches!(self.cal.view, CalendarView::Agenda | CalendarView::Year) {
            self.handle(Action::Calendar(CalAction::View(CalendarView::Week)), w, cx);
        }
    }

    /// The sidebar's Calendar entry, taking mail and tasks dragged onto it.
    pub(super) fn calendar_spring(&self, item: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        if self.mobile.on {
            return item;
        }
        let c = self.colors();
        item.drag_over::<organize::MailDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
            .drag_over::<BlockDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
            .on_drag_move(
                cx.listener(|this, e: &DragMoveEvent<organize::MailDrag>, w, cx| {
                    if e.bounds.contains(&e.event.position) {
                        this.spring_to_calendar(w, cx);
                    }
                }),
            )
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<BlockDrag>, w, cx| {
                if e.bounds.contains(&e.event.position) {
                    this.spring_to_calendar(w, cx);
                }
            }))
            .on_drop(cx.listener(|this, d: &organize::MailDrag, _, cx| {
                this.block_time(BlockDrag::of_mail(d).items, BlockAt::Next, cx)
            }))
            .on_drop(cx.listener(|this, d: &BlockDrag, _, cx| {
                this.block_time(d.items.clone(), BlockAt::Next, cx)
            }))
    }

    // The planner.

    pub(super) fn set_plan(&mut self, on: bool, cx: &mut Context<Self>) {
        self.cal.plan = on;
        self.backend
            .store
            .set_preference_soon(PLAN_OPEN, if on { "1" } else { "" });
        if on {
            self.load_planner(cx);
        }
    }

    /// Reads the planner's mail again, off the window's thread.
    pub(super) fn load_planner(&mut self, cx: &mut Context<Self>) {
        self.cal.planner.reading += 1;
        let reading = self.cal.planner.reading;
        self.task(
            cx,
            |b| b.schedulable_mail(PLANNER_ROWS),
            move |this, result, cx| {
                if this.cal.planner.reading != reading {
                    return;
                }
                match result {
                    Ok(mail) => {
                        // Only the workspace's accounts' mail.
                        let shown = this.workspace_accounts();
                        this.cal.planner.mail = mail
                            .into_iter()
                            .filter(|m| shown.iter().any(|a| a.id == m.account))
                            .collect();
                        this.cal.planner.loaded = true;
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// The grid with the planner beside it (or under it, on a narrow
    /// window, a phone or a tablet upright) while it's open on a grid of
    /// days.
    pub(super) fn with_planner(&self, grid: AnyElement, cx: &Context<Self>) -> AnyElement {
        if !self.cal.plan || matches!(self.cal.view, CalendarView::Agenda | CalendarView::Year) {
            return grid;
        }
        let beside = if self.mobile.on {
            self.mobile.pane_room >= PLANNER_BESIDE_TABLET
        } else {
            self.window_width.get() >= PLANNER_BESIDE
        };
        let planner = self.planner_panel(beside, cx);
        if beside {
            div()
                .flex()
                .items_start()
                .gap_4()
                .child(div().flex_1().min_w_0().child(grid))
                .child(planner)
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(grid)
                .child(planner)
                .into_any_element()
        }
    }

    /// The planner's lists from the calendar, read again only when the
    /// calendar's lists (kept among the preferences), the workspace or the
    /// minute changed.
    fn planner_lists(&self) -> Rc<PlannerLists> {
        use std::hash::{Hash, Hasher};
        let now = chrono::Utc::now().timestamp();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.backend.store.preference_revision().hash(&mut hasher);
        self.workspace()
            .map(|w| (w.id.clone(), w.calendars.clone()))
            .hash(&mut hasher);
        (now / 60).hash(&mut hasher);
        let fingerprint = hasher.finish();
        if let Some((seen, lists)) = self.cal.planner.lists.borrow().as_ref()
            && *seen == fingerprint
        {
            return lists.clone();
        }
        let tasks = crate::manage::backend::calendar::tasks::ordered(
            crate::manage::backend::calendar::tasks::listed_once(
                self.backend
                    .calendar_tasks()
                    .into_iter()
                    .filter(|t| !t.event.completed && self.shows_calendar(&t.calendar)),
            ),
        )
        .into_iter()
        .filter(|(_, depth)| *depth == 0)
        .map(|(t, _)| t)
        .take(PLANNER_ROWS)
        .collect();
        let lists = Rc::new(PlannerLists {
            tasks,
            blocked: blocked(&self.backend.agenda(now, now + AHEAD_DAYS * 86_400)),
        });
        *self.cal.planner.lists.borrow_mut() = Some((fingerprint, lists.clone()));
        lists
    }

    /// The planner: your open tasks and your flagged and unread mail, each
    /// dragged onto the calendar (with a mouse) or blocked out at the next
    /// free time by its button, with what's blocked out already said.
    fn planner_panel(&self, beside: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let phone = self.mobile.on;
        let today = chrono::Local::now().date_naive();
        let lists = self.planner_lists();
        let blocked = &lists.blocked;
        let blocked_note = |link: &FocusLink| {
            blocked.get(link).map(|start| {
                t!(
                    "calendar-views-blocked",
                    when = format!(
                        "{} {}",
                        sched::written(*start, None, t!("dates-weekday-month-day")),
                        sched::clock(*start, None)
                    )
                )
            })
        };
        let tasks = &lists.tasks;
        let row = |id: String,
                   icon: &'static str,
                   title: String,
                   detail: String,
                   note: Option<String>,
                   item: BlockItem,
                   cx: &Context<Self>| {
            let spoken = match &note {
                Some(n) => format!("{title}, {detail}, {n}"),
                None => format!("{title}, {detail}"),
            };
            let drag = BlockDrag {
                items: vec![item.clone()],
                label: title.clone(),
            };
            let button_id = format!("{id}-block");
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .role(Role::ListItem)
                .aria_label(spoken)
                .px_2()
                .py(px(6.))
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .hover(move |s| s.bg(rgb(c.surface)))
                .when(!phone, |d| {
                    d.cursor_grab().on_drag(drag, drag_preview(c, icon))
                })
                .child(icon_el(icon, 14., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_size(c.ts(12.5)).truncate().child(title.clone()))
                        .when(!detail.is_empty(), |d| {
                            d.child(
                                div()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(detail),
                            )
                        })
                        .children(note.map(|n| {
                            div()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.accent))
                                .truncate()
                                .child(n)
                        })),
                )
                .child(self.icon_action(
                    button_id,
                    &t!("calendar-views-block-time-for", title = title),
                    "calendar-plus",
                    Action::Calendar(CalAction::Block(vec![item], BlockAt::Next)),
                    cx,
                ))
        };
        let heading = |text: &str| {
            div()
                .px_2()
                .pt_2()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let mut task_list = div()
            .id("planner-tasks")
            .role(Role::List)
            .aria_label(t!("calendar-views-tasks"))
            .flex()
            .flex_col();
        for (i, t) in tasks.iter().enumerate() {
            let e = &t.event;
            let due = super::tasks::due_text(e);
            let detail = if due.is_empty() {
                String::new()
            } else if Due::of(e, today) == Due::Overdue {
                t!("calendar-overdue", due = due)
            } else {
                due
            };
            task_list = task_list.child(row(
                format!("planner-task-{i}"),
                "tasks",
                e.summary.clone(),
                detail,
                blocked_note(&FocusLink::Task(e.uid.clone())),
                BlockItem::Task(e.uid.clone(), sched::task_length(e)),
                cx,
            ));
        }
        let mut mail_list = div()
            .id("planner-mail")
            .role(Role::List)
            .aria_label(t!("calendar-views-plan-mail"))
            .flex()
            .flex_col();
        for (i, m) in self.cal.planner.mail.iter().enumerate() {
            let subject = if m.subject.trim().is_empty() {
                t!("manage-tasks-no-subject").to_owned()
            } else {
                m.subject.clone()
            };
            let link = crate::manage::backend::calendar::tasks::mail_link(&m.message_id);
            mail_list = mail_list.child(row(
                format!("planner-mail-{i}"),
                if m.starred { "star" } else { "mail" },
                subject,
                sender_name(&m.from),
                (!link.is_empty())
                    .then(|| blocked_note(&FocusLink::Mail(link)))
                    .flatten(),
                BlockItem::Mail(m.id.clone()),
                cx,
            ));
        }
        let empty = tasks.is_empty() && self.cal.planner.mail.is_empty();
        div()
            .id("calendar-planner")
            .debug_selector(|| "calendar-planner".into())
            .role(Role::Region)
            .aria_label(t!("calendar-views-to-schedule"))
            .when(beside, |d| d.w(px(PLANNER_WIDTH)).flex_shrink_0())
            .when(!beside, |d| d.w_full())
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(
                div()
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("panel-right", 14., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("calendar-views-to-schedule")),
                    )
                    .child(self.icon_action(
                        "planner-refresh",
                        t!("calendar-views-refresh-planner"),
                        "refresh",
                        Action::Calendar(CalAction::Plan(true)),
                        cx,
                    ))
                    .child(self.icon_action(
                        "planner-close",
                        t!("calendar-views-hide-planner"),
                        "close",
                        Action::Calendar(CalAction::Plan(false)),
                        cx,
                    )),
            )
            .child(
                div()
                    .px_2()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(if phone {
                        t!("calendar-views-plan-hint-touch")
                    } else {
                        t!("calendar-views-plan-hint")
                    }),
            )
            .when(empty && self.cal.planner.loaded, |d| {
                d.child(
                    div()
                        .px_2()
                        .py_3()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("calendar-views-plan-empty")),
                )
            })
            .when(!tasks.is_empty(), |d| {
                d.child(heading(t!("calendar-views-tasks")))
                    .child(task_list)
            })
            .when(!self.cal.planner.mail.is_empty(), |d| {
                d.child(heading(t!("calendar-views-plan-mail")))
                    .child(mail_list)
            })
            .into_any_element()
    }

    /// The event editor's link to what a focus block is for: its email or
    /// its task.
    pub(super) fn focus_link_row(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        if uid.is_empty() {
            return None;
        }
        let link = sched::focus_link(&self.backend.stored_event(uid)?.event)?;
        let (label, icon) = match &link {
            FocusLink::Mail(_) => (t!("tasks-open-email"), "mail"),
            FocusLink::Task(_) => (t!("calendar-views-open-task"), "tasks"),
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(self.button(
                    "event-focus-link",
                    label,
                    icon,
                    Action::Calendar(CalAction::OpenLinked(link)),
                    false,
                    cx,
                ))
                .into_any_element(),
        )
    }

    // The second time zone.

    /// Shows `zone` (an IANA name or a city) beside the time grid's hours;
    /// the one typed for `None`; none for an empty name.
    pub(super) fn set_second_zone(
        &mut self,
        zone: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typed = zone.unwrap_or_else(|| self.cal.zone_input.read(cx).value().to_string());
        let found = if typed.trim().is_empty() {
            None
        } else {
            match sched::find_zone(&typed) {
                Some(z) => Some(z),
                None => {
                    self.notice(t!("calendar-views-second-zone-unknown"), true, cx);
                    return;
                }
            }
        };
        self.cal.second_zone = found;
        self.backend
            .store
            .set_preference_soon(sched::SECOND_ZONE, found.map_or("", |z| z.name()));
        Self::set(&self.cal.zone_input, "", w, cx);
        self.cal.zones_open = false;
        cx.notify();
    }

    /// The second time zone's chooser, under the toolbar while it's open:
    /// a city or zone typed, the zones it may be, and the one shown.
    pub(super) fn zone_chooser(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.cal.zones_open {
            return None;
        }
        let c = self.colors();
        let typed = self.cal.zone_input.read(cx).value().to_string();
        let now = chrono::Utc::now().timestamp();
        let mut suggestions = div().flex().flex_wrap().gap_2();
        for (i, z) in sched::zones_like(&typed, ZONE_SUGGESTIONS)
            .into_iter()
            .enumerate()
        {
            let zone = Some(z);
            suggestions = suggestions.child(self.choice_chip(
                format!("zone-suggestion-{i}"),
                format!(
                    "{} ({})",
                    sched::zone_city(zone),
                    sched::abbreviation(now, zone)
                ),
                format!(
                    "{}, {}",
                    z.name(),
                    sched::utc_offset(sched::offset_at(now, zone))
                ),
                None,
                true,
                Action::Calendar(CalAction::SecondZone(Some(z.name().to_owned()))),
                cx,
            ));
        }
        let shown = self.cal.second_zone.map(|z| {
            let zone = Some(z);
            t!(
                "calendar-views-second-zone-shown",
                zone = format!(
                    "{} ({}, {})",
                    sched::zone_city(zone),
                    sched::abbreviation(now, zone),
                    sched::utc_offset(sched::offset_at(now, zone))
                )
            )
        });
        Some(
            div()
                .id("calendar-zones")
                .debug_selector(|| "calendar-zones".into())
                .role(Role::Group)
                .aria_label(t!("calendar-views-second-zone"))
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon_el("globe", 14., c.accent))
                        .child(
                            div()
                                .flex_1()
                                .text_size(c.ts(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("calendar-views-second-zone")),
                        )
                        .child(self.icon_action(
                            "calendar-zones-close",
                            t!("calendar-views-done"),
                            "close",
                            Action::Calendar(CalAction::Zones(false)),
                            cx,
                        )),
                )
                .children(
                    shown.map(|s| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(s)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("calendar-zone-input")
                                .debug_selector(|| "calendar-zone-input".into())
                                .w(px(260.))
                                .child(field(Input::new(&self.cal.zone_input), c, false)),
                        )
                        .child(self.button(
                            "calendar-zone-show",
                            t!("calendar-views-show-zone"),
                            "check",
                            Action::Calendar(CalAction::SecondZone(None)),
                            true,
                            cx,
                        ))
                        .when(self.cal.second_zone.is_some(), |d| {
                            d.child(self.button(
                                "calendar-zone-remove",
                                t!("calendar-views-remove-zone"),
                                "close",
                                Action::Calendar(CalAction::SecondZone(Some(String::new()))),
                                false,
                                cx,
                            ))
                        }),
                )
                .child(suggestions)
                .into_any_element(),
        )
    }

    /// Above the time grid's hours: their zones' short names (the second
    /// zone's, then this computer's), each with its name and offset on
    /// hover; an empty corner without a second zone. Where the difference
    /// between them changes within the `days` from `first` (daylight saving
    /// starts or ends in one), the second zone's is marked, and says on
    /// which day and that the hours beside are `day`'s.
    pub(super) fn zone_heads(
        &self,
        ruler: Option<(chrono_tz::Tz, NaiveDate)>,
        first: NaiveDate,
        days: usize,
        width: f32,
        _cx: &Context<Self>,
    ) -> AnyElement {
        let Some((zone, day)) = ruler else {
            return div().w(px(width)).flex_shrink_0().into_any_element();
        };
        let c = self.colors();
        let at = time_at(day, 12. * HOUR_HEIGHT);
        let changes = zone_change(zone, None, day, first, days);
        let head = |id: &'static str, short: String, tip: String| {
            let tip: SharedString = tip.into();
            div()
                .id(id)
                .debug_selector(move || id.into())
                .aria_label(tip.to_string())
                .w(px(width))
                .flex_shrink_0()
                .py(px(6.))
                .px_1()
                .flex()
                .items_center()
                .justify_end()
                .text_size(c.ts(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .truncate()
                .child(short)
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
        };
        let named = |zone: sched::Zone| {
            format!(
                "{}, {}",
                sched::zone_city(zone),
                sched::utc_offset(sched::offset_at(at, zone))
            )
        };
        let (short, tip) = match changes {
            Some(on) => {
                use crate::i18n::dates::Local as _;
                (
                    format!("{}*", sched::abbreviation(at, Some(zone))),
                    format!(
                        "{}. {}",
                        named(Some(zone)),
                        t!(
                            "calendar-views-zone-changes",
                            day = on.local(t!("dates-weekday-month-day")),
                            shown = day.local(t!("dates-weekday-month-day"))
                        )
                    ),
                )
            }
            None => (sched::abbreviation(at, Some(zone)), named(Some(zone))),
        };
        div()
            .flex()
            .flex_shrink_0()
            .child(head("zone-head-second", short, tip))
            .child(head(
                "zone-head-here",
                sched::abbreviation(at, None),
                named(None),
            ))
            .into_any_element()
    }

    /// The second zone's hours beside the time grid's, each at the row of
    /// the hour here it falls in (with `+1` or `−1` where it's another day
    /// there), read on `day`.
    pub(super) fn zone_ruler(
        &self,
        zone: chrono_tz::Tz,
        day: NaiveDate,
        width: f32,
        height: f32,
    ) -> Div {
        let c = self.colors();
        let mut ruler = div()
            .debug_selector(|| "zone-ruler".into())
            .w(px(width))
            .flex_shrink_0()
            .h(px(height))
            .relative()
            .bg(rgb(c.bg))
            .border_r_1()
            .border_color(rgb(c.border));
        for hour in 0..24u32 {
            let at = time_at(day, hour as f32 * HOUR_HEIGHT);
            let there = sched::date_of(at, Some(zone));
            let shift = match (there - day).num_days() {
                0 => String::new(),
                d if d > 0 => format!(" +{d}"),
                d => format!(" −{}", d.abs()),
            };
            ruler = ruler.child(
                div()
                    .absolute()
                    .top(px(hour as f32 * HOUR_HEIGHT + 2.))
                    .left_0()
                    .right(px(6.))
                    .text_size(c.ts(10.))
                    .text_color(rgb(c.muted))
                    .flex()
                    .justify_end()
                    .child(format!("{}{shift}", sched::clock(at, Some(zone)))),
            );
        }
        ruler
    }
}

/// The first of the `days` from `first` on which the second zone `zone` is
/// another distance from `here`'s time (this computer's: `None`) than on
/// `day` (at noon), if any: there the ruler's hours are off by the change.
fn zone_change(
    zone: chrono_tz::Tz,
    here: sched::Zone,
    day: NaiveDate,
    first: NaiveDate,
    days: usize,
) -> Option<NaiveDate> {
    let gap = |d: NaiveDate| {
        let noon = sched::at_minutes(d, 12 * 60, here);
        sched::offset_at(noon, Some(zone)) - sched::offset_at(noon, here)
    };
    let shown = gap(day);
    (0..days.min(42))
        .map(|i| first + Days::days(i as i64))
        .find(|d| gap(*d) != shown)
}

/// A sender's name as the planner shows it: the name before the address,
/// else the address.
fn sender_name(from: &str) -> String {
    let from = from.trim();
    match from.split_once('<') {
        Some((name, _)) if !name.trim().is_empty() => name.trim().trim_matches('"').to_owned(),
        Some((_, address)) => address.trim_end_matches('>').trim().to_owned(),
        None => from.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn the_ruler_says_where_daylight_saving_changes_the_difference() {
        let utc = Some(chrono_tz::UTC);
        let berlin = chrono_tz::Europe::Berlin;
        // Berlin's summer time starts on Sunday 2027-03-28.
        let monday = NaiveDate::from_ymd_opt(2027, 3, 22).unwrap();
        assert_eq!(
            zone_change(berlin, utc, monday, monday, 7),
            NaiveDate::from_ymd_opt(2027, 3, 28)
        );
        // Read on the Sunday, the days before are the ones that differ.
        let sunday = NaiveDate::from_ymd_opt(2027, 3, 28).unwrap();
        assert_eq!(zone_change(berlin, utc, sunday, monday, 7), Some(monday));
        // A week without a change, and a zone without daylight saving.
        let later = NaiveDate::from_ymd_opt(2027, 4, 5).unwrap();
        assert_eq!(zone_change(berlin, utc, later, later, 7), None);
        assert_eq!(
            zone_change(chrono_tz::Asia::Tokyo, utc, monday, monday, 7),
            None
        );
    }

    #[test]
    fn senders_are_named_by_their_name_else_address() {
        assert_eq!(sender_name("\"Bo Ek\" <bo@example.org>"), "Bo Ek");
        assert_eq!(sender_name("<bo@example.org>"), "bo@example.org");
        assert_eq!(sender_name("bo@example.org"), "bo@example.org");
    }

    #[test]
    fn mail_dragged_from_the_list_is_a_block_each() {
        let d = organize::MailDrag {
            ids: (0..20).map(|i| i.to_string()).collect(),
            label: "20 messages".into(),
        };
        let b = BlockDrag::of_mail(&d);
        assert_eq!(b.items.len(), sched::MOST_BLOCKS);
        assert_eq!(b.length(), sched::MOST_BLOCKS as i64 * sched::MAIL_LENGTH);
    }

    #[test]
    fn the_planner_knows_whats_blocked_out_already() {
        let mail = sched::focus_event(
            &FocusItem::Mail {
                subject: "Budget".into(),
                from: "bo@example.org".into(),
                date: 0,
                message_id: "<m@x>".into(),
            },
            7200,
            9000,
        );
        let earlier = crate::sync::ical::Event {
            start: 3600,
            end: 5400,
            ..mail.clone()
        };
        let found = blocked(&[mail, earlier, crate::sync::ical::Event::default()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found.get(&FocusLink::Mail("mid:m@x".into())), Some(&3600));
    }
}
