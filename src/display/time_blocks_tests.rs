//! Time-blocking from the inbox and tasks, the time grid's second time
//! zone, and Insert Available Times in the composer.
use super::calendar_views::{AppView, CalAction, CalendarView, HOUR_HEIGHT};
use super::tests::{act, frame, open, store, two_accounts};
use super::time_blocks::{BlockAt, BlockItem};
use super::*;
use crate::manage::backend::scheduling::{self as sched, FocusLink};
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::Event;
use chrono::{Duration as Days, Local, NaiveDate, TimeZone};
use std::prelude::v1::test;

const HOME: &str = "http://127.0.0.1:9/cal/home/";

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn tomorrow() -> NaiveDate {
    Local::now().date_naive() + Days::days(1)
}

/// `day` at `hour`:00, local time.
fn at(day: NaiveDate, hour: u32) -> i64 {
    Local
        .from_local_datetime(&day.and_hms_opt(hour, 0, 0).unwrap())
        .earliest()
        .unwrap()
        .timestamp()
}

/// A calendar (its server out of reach: nothing is read or saved) with a
/// task, "Write report", a flagged email, "Budget", and a focus block
/// for that email tomorrow from 10:00 to 10:30.
fn with_calendar() -> Arc<Store> {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let set = |key: &str, value: String| store.set_preference(key, &value).unwrap();
    set(
        "calendar_server",
        serde_json::to_string(&Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    set(
        "calendars",
        serde_json::to_string(&[Calendar {
            href: HOME.into(),
            name: "Home".into(),
            writable: true,
            ..Default::default()
        }])
        .unwrap(),
    );
    set(
        "calendar_tasks",
        serde_json::to_string(&[Stored {
            event: Event {
                uid: "report".into(),
                summary: "Write report".into(),
                task: true,
                ..Default::default()
            },
            calendar: HOME.into(),
            href: format!("{HOME}report.ics"),
            ..Default::default()
        }])
        .unwrap(),
    );
    let day = tomorrow();
    let mut block = sched::focus_event(
        &sched::FocusItem::Mail {
            subject: "Budget".into(),
            from: "Bo <bo@example.org>".into(),
            date: chrono::Utc::now().timestamp(),
            message_id: "<budget@example.org>".into(),
        },
        at(day, 10),
        at(day, 10) + 1800,
    );
    block.uid = "focus-budget".into();
    set(
        "calendar_events",
        serde_json::to_string(&[Stored {
            event: block,
            calendar: HOME.into(),
            href: format!("{HOME}focus-budget.ics"),
            ..Default::default()
        }])
        .unwrap(),
    );
    store
        .save_messages(&[Mail {
            id: format!("{}:INBOX:1:1", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: 1,
            from: "Bo <bo@example.org>".into(),
            subject: "Budget".into(),
            message_id: "<budget@example.org>".into(),
            date: chrono::Utc::now().timestamp(),
            starred: true,
            ..Mail::default()
        }])
        .unwrap();
    store
}

#[gpui::test]
fn a_task_dragged_from_the_planner_is_blocked_out_where_its_dropped(cx: &mut TestAppContext) {
    let (view, cx) = open(with_calendar(), cx);
    cx.simulate_resize(size(px(1600.), px(1000.)));
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    let day = tomorrow();
    act(&view, Action::Calendar(CalAction::OpenDay(day)), cx);
    act(&view, Action::Calendar(CalAction::Plan(true)), cx);
    frame(cx);
    frame(cx);
    // The planner lists the task and the flagged email, which is said to
    // be blocked out already; kept open for next time.
    assert!(cx.debug_bounds("calendar-planner").is_some());
    let row = cx.debug_bounds("planner-task-0").expect("the task listed");
    assert!(cx.debug_bounds("planner-mail-0").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.planner.mail.len(), 1);
        assert_eq!(
            this.backend
                .store
                .preference(super::time_blocks::PLAN_OPEN)
                .as_deref(),
            Some("1")
        );
    });
    let col = cx
        .debug_bounds(leak(format!("time-col-{day}")))
        .expect("the day's column");
    let start = row.center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    let first = start + point(px(-3.), px(0.));
    cx.simulate_mouse_move(first, Some(MouseButton::Left), Modifiers::none());
    // To 14:05 tomorrow, in steps.
    let target = point(
        col.center().x,
        col.top() + px(14. * HOUR_HEIGHT + 5. / 60. * HOUR_HEIGHT),
    );
    for step in 1..=6 {
        let f = step as f32 / 6.;
        let p = first + (target - first) * f;
        cx.simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::none());
    }
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let ghost = this.cal.block_ghost.as_ref().expect("where it would go");
        assert_eq!(ghost.column, day.to_string());
    });
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    assert!(cx.debug_bounds("block-ghost").is_some());
    view.update(cx, |this, _| {
        this.error = false;
        this.status.clear();
    });
    cx.simulate_mouse_up(target, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    // Dropped: saving was tried, but the server is out of reach, which is
    // said; nothing is left half made.
    view.read_with(cx, |this, _| {
        assert!(this.error && !this.status.is_empty(), "{}", this.status);
        assert!(this.cal.block_ghost.is_none());
        assert!(this.cal.adding.is_empty());
        assert!(
            !this
                .backend
                .agenda(at(day, 0), at(day, 23))
                .iter()
                .any(|e| e.summary.contains("Write report"))
        );
    });
}

#[gpui::test]
fn blocks_dropped_at_a_time_show_there_while_theyre_saved(cx: &mut TestAppContext) {
    let (view, cx) = open(with_calendar(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    let day = tomorrow();
    act(&view, Action::Calendar(CalAction::OpenDay(day)), cx);
    view.update_in(cx, |this, w, cx| {
        this.handle(
            Action::Calendar(CalAction::Block(
                vec![
                    BlockItem::Task("report".into(), sched::TASK_LENGTH),
                    BlockItem::Task("report".into(), sched::TASK_LENGTH),
                ],
                BlockAt::Time(at(day, 14)),
            )),
            w,
            cx,
        )
    });
    view.read_with(cx, |this, _| {
        // Once, though dropped twice; an hour, as tasks' blocks are.
        assert_eq!(this.cal.adding.len(), 1);
        let e = &this.cal.adding[0];
        assert_eq!((e.start, e.end), (at(day, 14), at(day, 15)));
        assert_eq!(e.summary, "Focus: Write report");
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.cal.adding.is_empty());
        assert!(this.error);
    });
}

#[gpui::test]
fn messages_and_tasks_offer_blocking_out_time(cx: &mut TestAppContext) {
    let store = with_calendar();
    let a = store.accounts().unwrap().remove(0);
    let id = format!("{}:INBOX:1:1", a.id);
    let (view, cx) = open(store, cx);
    view.read_with(cx, |this, _| {
        let offered = this.mail_entries_all(&id).iter().any(|e| {
            matches!(e, Entry::Item { action: Action::Calendar(CalAction::Block(items, BlockAt::Next)), .. }
                if *items == [BlockItem::Mail(id.clone())])
        });
        assert!(offered, "Block Out Time is in the message's menu");
    });
    act(&view, Action::Calendar(CalAction::Open(AppView::Tasks)), cx);
    act(
        &view,
        Action::Tasks(super::tasks::TaskAction::Filter(
            super::tasks::TaskFilter::All,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("task-block-0").is_some());
}

#[gpui::test]
fn mail_dragged_over_the_sidebars_calendar_opens_a_grid_to_drop_it_on(cx: &mut TestAppContext) {
    let (view, cx) = open(with_calendar(), cx);
    view.update_in(cx, |this, w, cx| this.spring_to_calendar(w, cx));
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(AppView::Calendar));
        assert_eq!(this.cal.view, CalendarView::Week);
    });
    // On a grid already, it stays there.
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Month)),
        cx,
    );
    view.update_in(cx, |this, w, cx| this.spring_to_calendar(w, cx));
    view.read_with(cx, |this, _| assert_eq!(this.cal.view, CalendarView::Month));
}

#[gpui::test]
fn a_focus_block_opens_its_email(cx: &mut TestAppContext) {
    let (view, cx) = open(with_calendar(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    act(&view, Action::EditEvent("focus-budget".into(), None), cx);
    frame(cx);
    assert!(cx.debug_bounds("event-focus-link").is_some());
    act(
        &view,
        Action::Calendar(CalAction::OpenLinked(FocusLink::Mail(
            "mid:budget@example.org".into(),
        ))),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, None);
        assert!(this.event_editing.is_none());
    });
    // A task that's gone is said to be.
    act(
        &view,
        Action::Calendar(CalAction::OpenLinked(FocusLink::Task("gone".into()))),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.error));
    act(
        &view,
        Action::Calendar(CalAction::OpenLinked(FocusLink::Task("report".into()))),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(AppView::Tasks));
    });
}

#[gpui::test]
fn a_second_time_zone_is_shown_beside_the_hours(cx: &mut TestAppContext) {
    let (view, cx) = open(with_calendar(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Week)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("zone-ruler").is_none());
    act(&view, Action::Calendar(CalAction::Zones(true)), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.cal.zone_input, "tokyo", w, cx)
    });
    frame(cx);
    assert!(cx.debug_bounds("calendar-zones").is_some());
    assert!(cx.debug_bounds("zone-suggestion-0").is_some());
    act(&view, Action::Calendar(CalAction::SecondZone(None)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.second_zone, Some(chrono_tz::Asia::Tokyo));
        assert!(!this.cal.zones_open);
        assert_eq!(
            this.backend.store.preference(sched::SECOND_ZONE).as_deref(),
            Some("Asia/Tokyo")
        );
    });
    frame(cx);
    let ruler = cx.debug_bounds("zone-ruler").expect("Tokyo's hours");
    assert!(cx.debug_bounds("zone-head-second").is_some());
    let monday = super::calendar_views::period(CalendarView::Week, Local::now().date_naive()).0;
    let first = cx.debug_bounds(leak(format!("time-col-{monday}"))).unwrap();
    assert!(ruler.right() <= first.left());
    // A zone that isn't one is said not to be, and the one shown stays.
    act(&view, Action::Calendar(CalAction::Zones(true)), cx);
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.cal.zone_input, "Atlantis", w, cx)
    });
    act(&view, Action::Calendar(CalAction::SecondZone(None)), cx);
    view.read_with(cx, |this, _| {
        assert!(this.error);
        assert_eq!(this.cal.second_zone, Some(chrono_tz::Asia::Tokyo));
    });
    // Removed.
    act(
        &view,
        Action::Calendar(CalAction::SecondZone(Some(String::new()))),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("zone-ruler").is_none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.second_zone, None);
        assert_eq!(
            this.backend.store.preference(sched::SECOND_ZONE).as_deref(),
            Some("")
        );
    });
}

#[gpui::test]
fn available_times_are_inserted_where_the_cursor_is(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    store
        .set_preference(sched::SECOND_ZONE, "Asia/Tokyo")
        .unwrap();
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| c.toggle_available(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("available-panel").is_some());
    // No calendar here: said so, and nothing to insert.
    assert!(cx.debug_bounds("available-error").is_some());
    let day = tomorrow();
    composer.update_in(cx, |c, w, cx| {
        c.available_found(vec![(at(day, 9), at(day, 10)), (at(day, 14), at(day, 15))]);
        c.insert_available_now(w, cx);
    });
    cx.run_until_parked();
    let written = composer.read_with(cx, |c, cx| {
        assert!(!c.available_open());
        if c.draft.formatted {
            c.rich.read(cx).html()
        } else {
            c.body.read(cx).value().to_string()
        }
    });
    assert!(
        written.contains("Here are some times that work for me"),
        "{written}"
    );
    assert!(written.contains("JST"), "{written}");
    assert!(written.contains("09:00 – 10:00"), "{written}");
}

#[gpui::test]
fn booking_links_are_offered_and_inserted_beside_available_times(cx: &mut TestAppContext) {
    use crate::manage::backend::booking_links::{BookingLink, BookingService, PREFERENCE};
    let (view, cx, store) = two_accounts(cx);
    let services = vec![BookingService {
        id: "kept".into(),
        links: vec![
            BookingLink {
                id: "1".into(),
                title: "Office hours".into(),
                url: "https://book.example.org/rae".into(),
                minutes: 30,
                hidden: false,
                ..Default::default()
            },
            // Hidden from visitors: not offered.
            BookingLink {
                id: "2".into(),
                title: "Old".into(),
                url: "https://book.example.org/old".into(),
                minutes: 30,
                hidden: true,
                ..Default::default()
            },
        ],
        ..Default::default()
    }];
    store
        .set_preference(PREFERENCE, &serde_json::to_string(&services).unwrap())
        .unwrap();
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| c.toggle_available(w, cx));
    cx.run_until_parked();
    frame(cx);
    assert!(cx.debug_bounds("available-booking-0").is_some());
    assert!(cx.debug_bounds("available-booking-1").is_none());
    let at = super::tests::center(cx, "available-booking-0");
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    let written = composer.read_with(cx, |c, cx| {
        assert!(!c.available_open());
        if c.draft.formatted {
            c.rich.read(cx).html()
        } else {
            c.body.read(cx).value().to_string()
        }
    });
    assert!(written.contains("Office hours"), "{written}");
    assert!(
        written.contains("https://book.example.org/rae"),
        "{written}"
    );
}
