//! The calendar's Multi-week and Year views, and events dragged on its
//! time grid and between days.
use super::calendar_views::{AppView, CalAction, CalendarView, HOUR_HEIGHT};
use super::tests::{act, frame, open, store};
use super::*;
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::Event;
use chrono::{Datelike, Duration as Days, Local, NaiveDate, TimeZone};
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

/// A calendar with "Dentist" tomorrow from 10:00 to 11:00 (its server out
/// of reach: nothing is read or saved).
fn with_event() -> Arc<Store> {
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
    let day = tomorrow();
    set(
        "calendar_events",
        serde_json::to_string(&[Stored {
            event: Event {
                uid: "dentist".into(),
                summary: "Dentist".into(),
                start: at(day, 10),
                end: at(day, 11),
                ..Default::default()
            },
            calendar: HOME.into(),
            href: format!("{HOME}dentist.ics"),
            ..Default::default()
        }])
        .unwrap(),
    );
    store
}

#[gpui::test]
fn several_weeks_and_a_year_are_shown_and_lead_to_a_day(cx: &mut TestAppContext) {
    let (view, cx) = open(with_event(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::MultiWeek)),
        cx,
    );
    frame(cx);
    let day = tomorrow();
    assert!(cx.debug_bounds(leak(format!("month-{day}"))).is_some());
    // Four weeks from this one; Next goes a week on.
    let last = view.read_with(cx, |this, _| {
        super::calendar_views::period(CalendarView::MultiWeek, this.cal.anchor)
    });
    assert_eq!(last.1, 28);
    act(&view, Action::Calendar(CalAction::Next), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.anchor, Local::now().date_naive() + Days::days(7))
    });
    act(&view, Action::Calendar(CalAction::Today), cx);

    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Year)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("calendar-year").is_some());
    for m in 1..=12 {
        assert!(cx.debug_bounds(leak(format!("year-month-{m}"))).is_some());
    }
    // A day of the year opens it.
    let today = Local::now().date_naive();
    let cell = cx
        .debug_bounds(leak(format!("year-{today}")))
        .expect("today in the year");
    cx.simulate_click(cell.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.view, CalendarView::Day);
        assert_eq!(this.cal.anchor, today);
    });
    // A month's name opens the month.
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Year)),
        cx,
    );
    frame(cx);
    let march = cx.debug_bounds("year-month-3").unwrap();
    cx.simulate_click(march.center(), Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.view, CalendarView::Month);
        assert_eq!(this.cal.anchor.month(), 3);
    });
}

#[gpui::test]
fn an_event_dragged_on_the_time_grid_shows_where_it_goes(cx: &mut TestAppContext) {
    let (view, cx) = open(with_event(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    let day = tomorrow();
    act(&view, Action::Calendar(CalAction::OpenDay(day)), cx);
    frame(cx);
    let block = cx
        .debug_bounds(leak(format!("grid-event-{day}-0")))
        .expect("the event on the grid");
    let start = point(block.center().x, block.top() + px(10.));
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    // Past the drag threshold, then two hours down.
    let first = start + point(px(0.), px(3.));
    cx.simulate_mouse_move(first, Some(MouseButton::Left), Modifiers::none());
    let end = first + point(px(0.), px(2. * HOUR_HEIGHT));
    for step in 1..=4 {
        let p = first + point(px(0.), px(2. * HOUR_HEIGHT * step as f32 / 4.));
        cx.simulate_mouse_move(p, Some(MouseButton::Left), Modifiers::none());
    }
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let drag = this.cal.drag.as_ref().expect("a place to go");
        assert_eq!(
            (drag.start, drag.end),
            (at(day, 12), at(day, 13)),
            "moved two hours, snapped to a quarter"
        );
    });
    cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    let ghost = cx
        .debug_bounds("grid-drag-ghost")
        .expect("where it would go");
    assert!(
        (f32::from(ghost.top() - block.top()) - 2. * HOUR_HEIGHT).abs() < 2.,
        "{ghost:?} two hours below {block:?}"
    );
    view.update(cx, |this, _| {
        this.error = false;
        this.status.clear();
    });
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    // Dropped: saving it was tried, but the server is out of reach, which
    // is said, and it stays where it was.
    view.read_with(cx, |this, _| {
        assert!(this.error && !this.status.is_empty(), "{}", this.status);
        assert!(this.cal.drag.is_none());
        assert!(this.cal.moving.is_none());
        assert_eq!(
            this.backend.stored_event("dentist").unwrap().event.start,
            at(day, 10)
        );
    });
}
