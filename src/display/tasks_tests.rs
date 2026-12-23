//! The Tasks view: its sidebar entry, Today, Upcoming, Overdue and All,
//! lists and tags, the editor, and "Add to Tasks" on a message.
use super::tests::{act, frame, open, store};
use super::*;
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::Event;
use std::prelude::v1::test;

/// A CalDAV server (out of reach: nothing is read) with one calendar and
/// its tasks: one overdue, two today (one a subtask), one coming up, one
/// without a due date.
fn with_tasks() -> Arc<Store> {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let home = "http://127.0.0.1:9/cal/".to_owned();
    store
        .set_preference(
            "calendar_server",
            &serde_json::to_string(&Server {
                url: "http://127.0.0.1:9".into(),
                user: "ana".into(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    store
        .set_preference(
            "calendars",
            &serde_json::to_string(&[Calendar {
                href: home.clone(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            }])
            .unwrap(),
        )
        .unwrap();
    let today = chrono::Local::now().date_naive();
    let day = |offset: i64| {
        (today + chrono::Duration::days(offset))
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc()
            .timestamp()
    };
    let task = |uid: &str, start: i64, tags: &[&str], parent: &str, url: &str| Stored {
        event: Event {
            uid: uid.into(),
            summary: uid.into(),
            start,
            end: start,
            all_day: start != 0,
            task: true,
            categories: tags.iter().map(|t| t.to_string()).collect(),
            parent: parent.into(),
            url: url.into(),
            ..Default::default()
        },
        calendar: home.clone(),
        href: format!("{home}{uid}.ics"),
        ..Default::default()
    };
    let tasks = vec![
        task("Rent", day(-2), &["home"], "", "mid:rent@example.org"),
        task("Taxes", day(0), &[], "", ""),
        task("Forms", day(0), &[], "Taxes", ""),
        task("Dentist", day(3), &["health"], "", ""),
        task("Someday", 0, &[], "", ""),
    ];
    store
        .set_preference("calendar_tasks", &serde_json::to_string(&tasks).unwrap())
        .unwrap();
    store
}

fn rows(cx: &mut VisualTestContext) -> usize {
    frame(cx);
    (0..20)
        .take_while(|i| {
            cx.debug_bounds(Box::leak(format!("task-row-{i}").into_boxed_str()))
                .is_some()
        })
        .count()
}

#[gpui::test]
fn the_tasks_view_lists_tasks_by_when_theyre_due(cx: &mut TestAppContext) {
    let (view, cx) = open(with_tasks(), cx);
    frame(cx);
    assert!(cx.debug_bounds("open-tasks").is_some(), "in the sidebar");
    view.read_with(cx, |this, _| {
        assert_eq!(this.tasks_due_now(), 3, "overdue and today")
    });
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(calendar_views::AppView::Tasks))
    });
    frame(cx);
    assert!(cx.debug_bounds("app-view").is_some());
    // Today: what's overdue, and today's with its subtask.
    assert_eq!(rows(cx), 3);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::Upcoming)),
        cx,
    );
    assert_eq!(rows(cx), 1);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::Overdue)),
        cx,
    );
    assert_eq!(rows(cx), 1);
    assert!(
        cx.debug_bounds("task-link-0").is_some(),
        "made from an email: it opens it"
    );
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::All)),
        cx,
    );
    assert_eq!(rows(cx), 5);
    // By tag.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Tag(Some("health".into()))),
        cx,
    );
    assert_eq!(rows(cx), 1);
    act(&view, Action::Tasks(tasks::TaskAction::Tag(None)), cx);
    // Nothing done here yet.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::Completed)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-empty").is_some());
    view.update_in(cx, |this, w, cx| {
        this.handle(Action::Calendar(calendar_views::CalAction::Close), w, cx)
    });
    view.read_with(cx, |this, _| assert!(this.app_view.is_none()));
}

#[gpui::test]
fn the_task_editor_opens_on_a_task_and_for_subtasks(cx: &mut TestAppContext) {
    let (view, cx) = open(with_tasks(), cx);
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Edit("Rent".into())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-editor").is_some());
    view.read_with(cx, |this, cx| {
        assert_eq!(this.tasks.title.read(cx).value().as_ref(), "Rent");
        assert_eq!(this.tasks.tags.values(cx), ["home"]);
        assert_eq!(this.tasks.url, "mid:rent@example.org");
        assert_eq!(
            this.tasks.editing,
            Some(tasks::Editing::Task("Rent".into()))
        );
    });
    act(&view, Action::Tasks(tasks::TaskAction::Cancel), cx);
    frame(cx);
    assert!(cx.debug_bounds("tasks-editor").is_none());
    // A subtask: in its parent's list, with nothing filled in.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::New(Some("Taxes".into()))),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert_eq!(this.tasks.parent, "Taxes");
        assert_eq!(this.tasks.target, "http://127.0.0.1:9/cal/");
        assert!(this.tasks.title.read(cx).value().is_empty());
    });
    // Saved without a name: asked for one.
    act(&view, Action::Tasks(tasks::TaskAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert!(this.tasks.error.is_some() && this.tasks.editing.is_some())
    });
}

#[gpui::test]
fn messages_offer_add_to_tasks(cx: &mut TestAppContext) {
    let store = with_tasks();
    let a = store.accounts().unwrap().remove(0);
    let m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 1,
        from: "bo@example.se".into(),
        subject: "Invoice".into(),
        message_id: "<inv@example.se>".into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        let offered = this.mail_entries_all(&m.id).iter().any(|e| {
            matches!(e, Entry::Item { action: Action::Tasks(tasks::TaskAction::FromMail(id, None)), .. } if *id == m.id)
        });
        assert!(offered, "Add to Tasks is in the message's menu");
    });
}

#[gpui::test]
fn messages_offer_their_action_items_as_tasks(cx: &mut TestAppContext) {
    let store = with_tasks();
    let a = store.accounts().unwrap().remove(0);
    let mail = |n: u32, subject: &str, body: &str| Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "bo@example.se".into(),
        subject: subject.into(),
        body: body.into(),
        message_id: format!("<{n}@example.se>"),
        date: chrono::Utc::now().timestamp() - i64::from(n),
        ..Mail::default()
    };
    let chatty = mail(1, "Hello", "Lovely weather today. See you soon.");
    let asking = mail(
        2,
        "Contract",
        "Could you send the signed contract by Friday?",
    );
    store
        .save_messages(&[chatty.clone(), asking.clone()])
        .unwrap();
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        let offered = this.mail_entries_all(&asking.id).iter().any(|e| {
            matches!(e, Entry::Item { action: Action::Tasks(tasks::TaskAction::Extract(id)), .. } if *id == asking.id)
        });
        assert!(offered, "Extract Action Items is in the message's menu");
    });
    // Nothing to do in it: said so, nothing added.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Extract(chatty.id.clone())),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(!this.error, "{}", this.status);
        assert_eq!(this.status, t!("tasks-no-action-items-found"));
        assert!(this.undo.is_none());
    });
    // Found, but the server (out of reach here) takes nothing: the error
    // says why, and there is nothing to undo.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Extract(asking.id.clone())),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.error, "{}", this.status);
        assert!(this.undo.is_none());
    });
}

#[gpui::test]
fn extracting_action_items_needs_somewhere_to_keep_tasks(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 1,
        subject: "Contract".into(),
        body: "Please send the contract.".into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Extract(m.id.clone())),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.error);
        assert_eq!(this.status, t!("tasks-set-up-a-task-list-first"));
    });
}

/// Gives task `uid` these notes.
fn with_notes(store: &Store, uid: &str, notes: &str) {
    let mut tasks: Vec<Stored> =
        serde_json::from_str(&store.preference("calendar_tasks").unwrap()).unwrap();
    for t in tasks.iter_mut().filter(|t| t.event.uid == uid) {
        t.event.description = notes.into();
    }
    store
        .set_preference("calendar_tasks", &serde_json::to_string(&tasks).unwrap())
        .unwrap();
}

/// Notes are several lines: opened with their line breaks (a one-line
/// field dropped them, joining the lines when saved), Enter starts another
/// line, Tab moves on rather than indenting, and Ctrl+Enter saves.
#[gpui::test]
fn task_notes_are_several_lines(cx: &mut TestAppContext) {
    let store = with_tasks();
    with_notes(&store, "Rent", "Transfer by the 1st\nIBAN in the lease");
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Edit("Rent".into())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("task-notes").is_some());
    let notes = |cx: &mut VisualTestContext| {
        view.read_with(cx, |this, cx| this.tasks.notes.read(cx).value().to_string())
    };
    assert_eq!(notes(cx), "Transfer by the 1st\nIBAN in the lease");
    // Grown to show both lines, taller than a one-line field.
    let one_line = cx.debug_bounds("task-title").unwrap().size.height;
    assert!(cx.debug_bounds("task-notes").unwrap().size.height > one_line);
    view.update_in(cx, |this, w, cx| {
        this.tasks.notes.update(cx, |n, cx| {
            // Line 1 (0-based), past its end.
            n.set_cursor_position(gpui_component::input::Position::new(1, 99), w, cx);
        })
    });
    frame(cx);
    cx.simulate_keystrokes("enter");
    cx.simulate_input("Ask about\tparking");
    frame(cx);
    assert_eq!(
        notes(cx),
        "Transfer by the 1st\nIBAN in the lease\nAsk about\tparking"
    );
    // Tab moves on, leaving the notes as they were.
    cx.simulate_keystrokes("tab");
    frame(cx);
    assert_eq!(
        notes(cx),
        "Transfer by the 1st\nIBAN in the lease\nAsk about\tparking"
    );
    let focused = cx.update(|w, cx| {
        view.read(cx)
            .tasks
            .notes
            .read(cx)
            .focus_handle(cx)
            .is_focused(w)
    });
    assert!(!focused, "Tab left the notes");
    // Saved as cleaned: carriage returns and control characters gone.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.tasks.notes, "a\r\nb\u{7}\r", w, cx)
    });
    assert_eq!(
        view.read_with(cx, |this, cx| MailApp::notes_value(&this.tasks.notes, cx)),
        Some("a\nb".to_owned())
    );
    view.update_in(cx, |this, w, cx| {
        this.tasks.notes.update(cx, |n, cx| n.focus(w, cx))
    });
    frame(cx);
    cx.simulate_keystrokes("secondary-enter");
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.tasks.editing.is_none(), "Ctrl+Enter saved");
        assert_eq!(this.tasks.notes.read(cx).value().as_ref(), "a\r\nb\u{7}\r");
    });
}

/// Notes past the limit aren't sent: the editor stays open and says so.
#[gpui::test]
fn task_notes_too_long_are_refused(cx: &mut TestAppContext) {
    let (view, cx) = open(with_tasks(), cx);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Edit("Rent".into())),
        cx,
    );
    let long = "x".repeat(notes_field::MOST_NOTES + 1);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.tasks.notes, long, w, cx)
    });
    act(&view, Action::Tasks(tasks::TaskAction::Save), cx);
    view.read_with(cx, |this, _| {
        assert!(this.tasks.editing.is_some());
        assert!(!this.tasks.busy);
        assert_eq!(
            this.tasks.error.as_deref(),
            Some(t!("calendar-notes-too-long"))
        );
    });
}

/// The app on `store`, its calendar server's password known: saved tasks
/// go to the server (out of reach: kept to send when it's back).
fn open_with_password(
    store: Arc<Store>,
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext) {
    let mut backend = Backend::new(store);
    backend.set_test_secret(crate::manage::model::Secret {
        password: "secret".into(),
        ..Default::default()
    });
    let backend = Arc::new(backend);
    cx.executor().allow_parking();
    cx.update(gpui_component::init);
    let mut app = None;
    let window = cx.add_window(|w, cx| {
        let view = cx.new(|cx| MailApp::with_backend(backend, w, cx));
        app = Some(view.clone());
        Root::new(view, w, cx)
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    (app.unwrap(), cx)
}

/// Gives task `uid` this status and priority.
fn with_status(store: &Store, uid: &str, status: &str, priority: u8) {
    let mut tasks: Vec<Stored> =
        serde_json::from_str(&store.preference("calendar_tasks").unwrap()).unwrap();
    for t in tasks.iter_mut().filter(|t| t.event.uid == uid) {
        t.event.status = status.into();
        t.event.priority = priority;
    }
    store
        .set_preference("calendar_tasks", &serde_json::to_string(&tasks).unwrap())
        .unwrap();
}

/// How many cards column `column` of the Board shows.
fn cards(column: usize, cx: &mut VisualTestContext) -> usize {
    frame(cx);
    (0..20)
        .take_while(|n| {
            cx.debug_bounds(Box::leak(
                format!("task-card-{column}-{n}").into_boxed_str(),
            ))
            .is_some()
        })
        .count()
}

/// Task `uid` as it is now, if still to do.
fn open_task(view: &Entity<MailApp>, uid: &str, cx: &mut VisualTestContext) -> Option<Stored> {
    view.read_with(cx, |this, _| {
        this.backend
            .calendar_tasks()
            .into_iter()
            .find(|t| t.event.uid == uid)
    })
}

fn open_board(view: &Entity<MailApp>, cx: &mut VisualTestContext) {
    act(
        view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    act(
        view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::All)),
        cx,
    );
    act(
        view,
        Action::Tasks(tasks::TaskAction::Layout(tasks::TaskLayout::Board)),
        cx,
    );
}

/// The Board: tasks in columns by status; a card dragged onto another
/// column moves its task there (Undo puts it back); done into Completed,
/// and out of it open again, under way.
#[gpui::test]
fn the_board_moves_a_task_dropped_on_another_column(cx: &mut TestAppContext) {
    use crate::manage::backend::calendar::tasks::{BoardColumn, TaskStatus};
    let store = with_tasks();
    with_status(&store, "Taxes", "IN-PROCESS", 0);
    let (view, cx) = open_with_password(store.clone(), cx);
    cx.simulate_resize(size(px(1800.), px(1100.)));
    open_board(&view, cx);
    view.read_with(cx, |this, _| assert!(this.tasks.board_shown()));
    assert_eq!(
        store.preference(tasks::TASKS_LAYOUT).as_deref(),
        Some("board"),
        "remembered"
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-board").is_some());
    assert!(cx.debug_bounds("task-row-0").is_none(), "not the list");
    // Not started: Rent, Forms (its task is in another column), Dentist,
    // Someday; Taxes under way; nothing waiting, failed or done yet.
    assert_eq!(
        [cards(0, cx), cards(1, cx), cards(2, cx), cards(3, cx)],
        [4, 1, 0, 0]
    );
    // Rent, the first card, dragged onto Waiting.
    let from = cx.debug_bounds("task-card-0-0").unwrap().center();
    let to = cx.debug_bounds("tasks-column-2").unwrap().center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let at = point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let rent = open_task(&view, "Rent", cx).unwrap();
    assert_eq!(TaskStatus::of(&rent.event), TaskStatus::Waiting);
    view.read_with(cx, |this, _| {
        assert!(!this.tasks.busy && this.tasks.moving.is_none());
        assert!(this.tasks.error.is_none(), "{:?}", this.tasks.error);
        assert!(this.tasks.editing.is_none(), "dragged, not clicked");
    });
    assert_eq!([cards(0, cx), cards(2, cx)], [3, 1]);
    // Undo: back where it was.
    view.update(cx, |this, cx| this.undo(cx));
    cx.run_until_parked();
    let rent = open_task(&view, "Rent", cx).unwrap();
    assert_eq!(TaskStatus::of(&rent.event), TaskStatus::NotStarted);
    // Done (its Move menu's Completed), into the history's column.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::MoveTo(
            "Dentist".into(),
            BoardColumn::Status(TaskStatus::Completed),
        )),
        cx,
    );
    assert!(open_task(&view, "Dentist", cx).is_none());
    assert_eq!(cards(4, cx), 1);
    // Out of Completed, under way.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::MoveTo(
            "Dentist".into(),
            BoardColumn::Status(TaskStatus::InProgress),
        )),
        cx,
    );
    let dentist = open_task(&view, "Dentist", cx).unwrap();
    assert_eq!(TaskStatus::of(&dentist.event), TaskStatus::InProgress);
    assert_eq!([cards(1, cx), cards(4, cx)], [2, 0]);
    // The list says so too.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Layout(tasks::TaskLayout::List)),
        cx,
    );
    assert!(rows(cx) > 0);
    assert!(cx.debug_bounds("tasks-board").is_none());
    assert_eq!(
        store.preference(tasks::TASKS_LAYOUT).as_deref(),
        Some("list")
    );
}

/// By priority: a card moved to a band takes its priority (Undo gives
/// back the one it had); its Move menu opens without editing it, and a
/// click on it edits it.
#[gpui::test]
fn the_board_by_priority_and_its_move_menu(cx: &mut TestAppContext) {
    use crate::manage::backend::calendar::tasks::{BoardColumn, BoardGrouping, PriorityBand};
    let store = with_tasks();
    with_status(&store, "Taxes", "", 3);
    let (view, cx) = open_with_password(store.clone(), cx);
    cx.simulate_resize(size(px(1800.), px(1100.)));
    open_board(&view, cx);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Group(BoardGrouping::Priority)),
        cx,
    );
    assert_eq!(
        store.preference(tasks::TASKS_BOARD_GROUP).as_deref(),
        Some("priority")
    );
    // High: Taxes (3); none: the rest.
    assert_eq!(
        [cards(0, cx), cards(1, cx), cards(2, cx), cards(3, cx)],
        [1, 0, 0, 4]
    );
    act(
        &view,
        Action::Tasks(tasks::TaskAction::MoveTo(
            "Taxes".into(),
            BoardColumn::Priority(PriorityBand::Low),
        )),
        cx,
    );
    assert_eq!(open_task(&view, "Taxes", cx).unwrap().event.priority, 9);
    view.update(cx, |this, cx| this.undo(cx));
    cx.run_until_parked();
    assert_eq!(
        open_task(&view, "Taxes", cx).unwrap().event.priority,
        3,
        "the priority it had, not the band's"
    );
    // Its Move menu: open, the card not edited.
    frame(cx);
    let menu = cx.debug_bounds("task-card-move-0-0").unwrap().center();
    cx.simulate_click(menu, Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let owner = this.menu.as_ref().and_then(|m| m.owner.clone());
        assert_eq!(owner.as_deref(), Some("task-card-move-0-0"));
        assert!(this.tasks.editing.is_none());
    });
    view.update(cx, |this, _| this.menu = None);
    // A click on the card edits it.
    frame(cx);
    let card = cx.debug_bounds("task-card-0-0").unwrap();
    cx.simulate_click(
        point(card.center().x, card.bottom() - px(4.)),
        Modifiers::none(),
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.tasks.editing,
            Some(tasks::Editing::Task("Taxes".into()))
        )
    });
}

/// The Board is shown as it was last (and grouped so); the Completed
/// history stays a list; the editor sets where a task stands.
#[gpui::test]
fn the_board_is_remembered_and_the_editor_sets_status(cx: &mut TestAppContext) {
    use crate::manage::backend::calendar::tasks::{BoardGrouping, TaskStatus};
    let store = with_tasks();
    store.set_preference(tasks::TASKS_LAYOUT, "board").unwrap();
    store
        .set_preference(tasks::TASKS_BOARD_GROUP, "priority")
        .unwrap();
    let (view, cx) = open_with_password(store, cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.tasks.layout, tasks::TaskLayout::Board);
        assert_eq!(this.tasks.grouping, BoardGrouping::Priority);
    });
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-board").is_some());
    assert!(cx.debug_bounds("tasks-board-grouping").is_some());
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Filter(tasks::TaskFilter::Completed)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-board").is_none());
    assert!(cx.debug_bounds("tasks-layout").is_none());
    assert!(cx.debug_bounds("tasks-empty").is_some());
    // Chosen again from Completed: every task, on the Board.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Layout(tasks::TaskLayout::Board)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.tasks.filter, tasks::TaskFilter::All)
    });
    // The editor: its status, saved where chosen.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Edit("Rent".into())),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("task-status-2").is_some());
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Status(TaskStatus::Waiting)),
        cx,
    );
    // Done isn't the editor's.
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Status(TaskStatus::Completed)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.tasks.status, TaskStatus::Waiting)
    });
    // How long it should take (RFC 10051), its list a CalDAV one.
    assert!(cx.debug_bounds("task-estimate-0").is_some());
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Estimate(Some(30 * 60))),
        cx,
    );
    act(&view, Action::Tasks(tasks::TaskAction::Save), cx);
    let rent = open_task(&view, "Rent", cx).unwrap();
    assert_eq!(TaskStatus::of(&rent.event), TaskStatus::Waiting);
    assert_eq!(rent.event.estimated_duration(), Some(30 * 60));
}

/// Cards moved while a save is under way wait their turn (a card moved
/// twice only to where it went last), shown where they're going, and are
/// moved once it's done.
#[gpui::test]
fn cards_moved_during_a_save_wait_their_turn(cx: &mut TestAppContext) {
    use crate::manage::backend::calendar::tasks::{BoardColumn, TaskStatus};
    let (view, cx) = open_with_password(with_tasks(), cx);
    cx.simulate_resize(size(px(1800.), px(1100.)));
    open_board(&view, cx);
    view.update(cx, |this, _| this.tasks.busy = true);
    for (uid, to) in [
        ("Rent", TaskStatus::Waiting),
        ("Someday", TaskStatus::Waiting),
        ("Rent", TaskStatus::InProgress),
    ] {
        act(
            &view,
            Action::Tasks(tasks::TaskAction::MoveTo(
                uid.into(),
                BoardColumn::Status(to),
            )),
            cx,
        );
    }
    view.read_with(cx, |this, _| {
        let queued: Vec<(&str, BoardColumn)> = this
            .tasks
            .queued_moves
            .iter()
            .map(|(u, c, _)| (u.as_str(), *c))
            .collect();
        assert_eq!(
            queued,
            [
                ("Someday", BoardColumn::Status(TaskStatus::Waiting)),
                ("Rent", BoardColumn::Status(TaskStatus::InProgress)),
            ]
        );
    });
    // Shown where they're going, not yet saved.
    assert_eq!([cards(0, cx), cards(1, cx), cards(2, cx)], [3, 1, 1]);
    assert_eq!(
        TaskStatus::of(&open_task(&view, "Rent", cx).unwrap().event),
        TaskStatus::NotStarted
    );
    view.update(cx, |this, cx| {
        this.tasks.busy = false;
        this.next_task_move(cx);
    });
    cx.run_until_parked();
    assert_eq!(
        TaskStatus::of(&open_task(&view, "Rent", cx).unwrap().event),
        TaskStatus::InProgress
    );
    assert_eq!(
        TaskStatus::of(&open_task(&view, "Someday", cx).unwrap().event),
        TaskStatus::Waiting
    );
    view.read_with(cx, |this, _| {
        assert!(this.tasks.queued_moves.is_empty() && !this.tasks.busy)
    });
}

/// Where the summary model is downloaded it reads the conversation too;
/// where it can't (this stand-in doesn't load), the rules still answer.
#[gpui::test]
fn action_items_fall_back_to_the_rules_when_the_model_cant_read(cx: &mut TestAppContext) {
    use crate::manage::local_ai;
    let store = with_tasks();
    let a = store.accounts().unwrap().remove(0);
    let m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 1,
        from: "bo@example.se".into(),
        subject: "Hello".into(),
        body: "Lovely weather today. See you soon.".into(),
        message_id: "<1@example.se>".into(),
        date: chrono::Utc::now().timestamp(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    let dir = local_ai::models_dir(&store);
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::write(dir.join(local_ai::SUMMARIES.file), b"not the model").unwrap();
    assert!(crate::manage::action_items::model::available(&store));
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Tasks(tasks::TaskAction::Extract(m.id.clone())),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(!this.error, "{}", this.status);
        assert_eq!(this.status, t!("tasks-no-action-items-found"));
        assert!(this.tasks.extracting.is_none());
    });
}

/// A JMAP task list shown is offered for sharing (its `shareWith`): Share
/// opens who it's shared with under the list's tools.
#[gpui::test]
fn a_jmap_task_list_is_offered_for_sharing(cx: &mut TestAppContext) {
    let store = store();
    let mut a = Account::new(Provider::Jmap);
    a.email = "ana@example.org".into();
    a.incoming_host = "127.0.0.1".into();
    a.incoming_port = 9;
    store.save_account(&a).unwrap();
    store
        .set_preference(
            "calendar_server",
            &serde_json::to_string(&Server {
                url: "http://127.0.0.1:9".into(),
                jmap_account: a.id.clone(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    store
        .set_preference(
            "calendar_task_lists",
            &serde_json::to_string(&[Calendar {
                href: "jmap:l1".into(),
                name: "Chores".into(),
                writable: true,
                components: vec!["VTODO".into()],
                ..Default::default()
            }])
            .unwrap(),
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Calendar(calendar_views::CalAction::Open(
            calendar_views::AppView::Tasks,
        )),
        cx,
    );
    act(
        &view,
        Action::Tasks(tasks::TaskAction::List(Some("jmap:l1".into()))),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("tasks-share-list").is_some());
    act(
        &view,
        Action::OpenSharing(
            sharing::ShareKind::TaskList,
            "jmap:l1".into(),
            "Chores".into(),
        ),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("sharing-close").is_some());
    view.read_with(cx, |this, _| {
        let s = this.sharing.as_ref().unwrap();
        use crate::sync::dav::Access;
        assert_eq!(s.choices, [Access::Read, Access::ReadWrite]);
    });
    act(&view, Action::CloseSharing, cx);
    frame(cx);
    assert!(cx.debug_bounds("sharing-close").is_none());
}
