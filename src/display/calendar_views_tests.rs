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

/// `with_event`, and a second calendar, "Work", with "Standup" tomorrow
/// from 9:00 to 9:30.
fn with_two_calendars() -> Arc<Store> {
    let store = with_event();
    let work = "http://127.0.0.1:9/cal/work/";
    let set = |key: &str, value: String| store.set_preference(key, &value).unwrap();
    set(
        "calendars",
        serde_json::to_string(&[
            Calendar {
                href: HOME.into(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            },
            Calendar {
                href: work.into(),
                name: "Work".into(),
                writable: true,
                ..Default::default()
            },
        ])
        .unwrap(),
    );
    let mut events: Vec<Stored> =
        serde_json::from_str(&store.preference("calendar_events").unwrap()).unwrap();
    let day = tomorrow();
    events.push(Stored {
        event: Event {
            uid: "standup".into(),
            summary: "Standup".into(),
            start: at(day, 9),
            end: at(day, 9) + 1800,
            ..Default::default()
        },
        calendar: work.into(),
        href: format!("{work}standup.ics"),
        ..Default::default()
    });
    set("calendar_events", serde_json::to_string(&events).unwrap());
    store
}

#[gpui::test]
fn a_day_is_shown_a_column_for_each_calendar(cx: &mut TestAppContext) {
    let (view, cx) = open(with_two_calendars(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    let day = tomorrow();
    act(&view, Action::Calendar(CalAction::OpenDay(day)), cx);
    frame(cx);
    // One column, both events in it.
    assert!(cx.debug_bounds(leak(format!("time-col-{day}"))).is_some());
    assert!(
        cx.debug_bounds(leak(format!("grid-event-{day}-1")))
            .is_some()
    );
    assert!(cx.debug_bounds("calendar-day-split").is_some());
    act(&view, Action::Calendar(CalAction::Split(true)), cx);
    frame(cx);
    // A column for Home and one for Work, side by side, each event in its own.
    let home = cx
        .debug_bounds(leak(format!("time-col-{day}-0")))
        .expect("Home's column");
    let work = cx
        .debug_bounds(leak(format!("time-col-{day}-1")))
        .expect("Work's column");
    assert!(work.left() >= home.right() - px(1.));
    let dentist = cx
        .debug_bounds(leak(format!("grid-event-{day}-0-0")))
        .unwrap();
    let standup = cx
        .debug_bounds(leak(format!("grid-event-{day}-1-0")))
        .unwrap();
    assert!(home.contains(&dentist.center()) && work.contains(&standup.center()));
    assert!(
        cx.debug_bounds(leak(format!("grid-event-{day}-0-1")))
            .is_none()
    );
    // Kept for next time; the week isn't split.
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.backend
                .store
                .preference(super::calendar_views::DAY_SPLIT)
                .as_deref(),
            Some("1")
        );
    });
    act(
        &view,
        Action::Calendar(CalAction::View(CalendarView::Week)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds(leak(format!("time-col-{day}"))).is_some());
    assert!(cx.debug_bounds("calendar-day-split").is_none());
}

#[gpui::test]
fn find_a_time_shows_whos_busy_and_moves_the_event(cx: &mut TestAppContext) {
    use super::find_time::FindTimeAction;
    use crate::sync::ical::FreeBusy;
    let (view, cx) = open(with_event(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    act(&view, Action::EditEvent("dentist".into(), None), cx);
    view.update_in(cx, |this, w, cx| {
        this.event_guests
            .set_values(vec!["bo@example.org".into()], w, cx)
    });
    act(&view, Action::FindTime(FindTimeAction::Open), cx);
    cx.run_until_parked();
    frame(cx);
    let day = tomorrow();
    // The dentist being moved isn't counted against Ana at its own time.
    view.read_with(cx, |this, _| {
        let (own, others) = this.own_time(at(day, 0), at(day + Days::days(1), 0));
        assert_eq!(own, [(at(day, 10), at(day, 11))]);
        assert!(others.is_empty());
    });
    // The event's day, a row for the organizer and one for the guest; the
    // server out of reach is said.
    view.read_with(cx, |this, _| {
        let f = this.free_busy.as_ref().expect("the grid open");
        assert_eq!(f.day, day);
        assert_eq!(f.people, ["ana@example.org", "bo@example.org"]);
        assert!(f.error.is_some());
    });
    assert!(cx.debug_bounds("event-find-time").is_some());
    assert!(cx.debug_bounds("find-time-row-1").is_some());
    assert!(cx.debug_bounds("find-time-error").is_some());
    // As a server would answer: Ana at the dentist; Bo busy from 8:00 to
    // 9:00, and at work from 9:30 until 17:00.
    view.update(cx, |this, cx| {
        let f = this.free_busy.as_mut().unwrap();
        f.error = None;
        f.found = Some(vec![
            FreeBusy {
                attendee: "ana@example.org".into(),
                busy: vec![(at(day, 10), at(day, 11))],
                ..Default::default()
            },
            FreeBusy {
                attendee: "bo@example.org".into(),
                busy: vec![(at(day, 8), at(day, 9))],
                away: vec![
                    (at(day, 0), at(day, 9) + 1800),
                    (at(day, 17), at(day + Days::days(1), 0)),
                ],
            },
        ]);
        cx.notify();
    });
    frame(cx);
    frame(cx);
    // Bo's time away is shaded in his row.
    assert!(cx.debug_bounds("find-time-away-1-0").is_some());
    // Opened below the editor's fold, it was scrolled into view.
    let editor = cx.debug_bounds("event-editor").unwrap();
    let first = cx
        .debug_bounds("find-time-suggestion-0")
        .expect("times free for everyone");
    assert!(editor.contains(&first.center()), "{first:?} in {editor:?}");
    // The first hour both are free and Bo is at work: 11:00.
    cx.simulate_click(first.center(), Modifiers::none());
    cx.run_until_parked();
    let fields = |cx: &mut gpui::VisualTestContext| {
        view.read_with(cx, |this, cx| {
            (
                this.event_start.read(cx).value().to_string(),
                this.event_end.read(cx).value().to_string(),
            )
        })
    };
    let ymd = day.format("%Y-%m-%d");
    assert_eq!(fields(cx), (format!("{ymd} 11:00"), format!("{ymd} 12:00")));
    // A slot of the grid pressed: 14:00 (slots of half an hour from 6:00).
    let slot = cx
        .debug_bounds(leak(format!(
            "find-time-slot-1-{}",
            (14 - super::find_time::FROM_HOUR) * 2
        )))
        .unwrap();
    cx.simulate_click(slot.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(fields(cx), (format!("{ymd} 14:00"), format!("{ymd} 15:00")));
    act(&view, Action::FindTime(FindTimeAction::Day(1)), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.free_busy.as_ref().unwrap().day, day + Days::days(1))
    });
    act(&view, Action::FindTime(FindTimeAction::Close), cx);
    frame(cx);
    assert!(cx.debug_bounds("event-find-time").is_none());
}

/// Calendar's and Contacts' gears open their settings as a page of their
/// own, laid out alike: the way back above the title, which goes back to
/// the view; and Notes' New Notebook sits with the page's other actions
/// (as Tasks' New List does).
#[gpui::test]
fn views_settings_and_new_buttons_are_laid_out_alike(cx: &mut TestAppContext) {
    let (view, cx) = open(with_event(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let click = |id: &'static str, cx: &mut VisualTestContext| {
        frame(cx);
        let at = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("{id} shown"))
            .center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        frame(cx);
    };
    for (opened, gear, back, heading, page) in [
        (
            AppView::Calendar,
            "calendar-manage",
            "calendar-manage-done",
            "calendar-heading",
            "event-new",
        ),
        (
            AppView::Contacts,
            "contacts-manage",
            "contacts-manage-done",
            "contacts-heading",
            "contact-new",
        ),
    ] {
        act(&view, Action::Calendar(CalAction::Open(opened)), cx);
        click(gear, cx);
        let (back_at, heading_at) = (
            cx.debug_bounds(back).expect("the way back"),
            cx.debug_bounds(heading).expect("the title"),
        );
        assert!(
            back_at.bottom() <= heading_at.top(),
            "{back} above the title"
        );
        assert!(cx.debug_bounds(page).is_none(), "the settings in its place");
        click(back, cx);
        assert!(cx.debug_bounds(back).is_none());
        assert!(cx.debug_bounds(page).is_some(), "{opened:?} again");
    }
    // (Tasks' New List is shown only where a service keeps lists, which
    // a test's accounts don't: drawn as Notes' is.)
    act(&view, Action::Calendar(CalAction::Open(AppView::Notes)), cx);
    frame(cx);
    let (at, next) = (
        cx.debug_bounds("notes-new-notebook").expect("the button"),
        cx.debug_bounds("notes-new").expect("the page's New"),
    );
    assert!(
        (at.center().y - next.center().y).abs() < px(4.),
        "in the header"
    );
    click("notes-new-notebook", cx);
    assert!(cx.debug_bounds("notes-notebook-naming").is_some());
}
