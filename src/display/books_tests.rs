//! Several calendars and address books: the Calendar view's calendars in
//! their colours, each shown or hidden; the event editor's choice of
//! calendar; Contacts' address books, each listed alone; and the contact
//! editor's choice of book.
use super::calendar_views::{AppView, CalAction};
use super::item_editors::ItemAction;
use super::tests::{act, frame, open, store};
use super::*;
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::carddav::{BookLimits, Card};
use crate::sync::ical::Event;
use std::prelude::v1::test;

const HOME: &str = "http://127.0.0.1:9/cal/home/";
const WORK: &str = "http://127.0.0.1:9/cal/work/";
const PERSONAL: &str = "http://127.0.0.1:9/card/personal/";
const TEAM: &str = "http://127.0.0.1:9/card/team/";

/// An account, two calendars (Work in red) with an event each tomorrow,
/// and two address books with a person each (servers out of reach:
/// nothing is read).
fn several() -> Arc<Store> {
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
    let cal = |href: &str, name: &str, color: &str| Calendar {
        href: href.into(),
        name: name.into(),
        writable: true,
        color: color.into(),
        ..Default::default()
    };
    set(
        "calendars",
        serde_json::to_string(&[cal(HOME, "Home", ""), cal(WORK, "Work", "#ff0000")]).unwrap(),
    );
    let tomorrow = chrono::Utc::now().timestamp() + 86_400;
    let event = |uid: &str, calendar: &str| Stored {
        event: Event {
            uid: uid.into(),
            summary: uid.into(),
            start: tomorrow,
            end: tomorrow + 3600,
            utc: true,
            ..Default::default()
        },
        calendar: calendar.into(),
        href: format!("{calendar}{uid}.ics"),
        ..Default::default()
    };
    set(
        "calendar_events",
        serde_json::to_string(&[event("Dentist", HOME), event("Standup", WORK)]).unwrap(),
    );
    let book = |name: &str| BookLimits {
        name: name.into(),
        writable: true,
        ..Default::default()
    };
    set(
        "contacts_server",
        serde_json::to_string(&crate::sync::carddav::Server {
            url: "http://127.0.0.1:9".into(),
            user: "ana".into(),
            book: PERSONAL.into(),
            books: [
                (PERSONAL.into(), book("Personal")),
                (TEAM.into(), book("Team")),
            ]
            .into(),
            ..Default::default()
        })
        .unwrap(),
    );
    let card = |uid: &str, book: &str| Card {
        uid: uid.into(),
        name: uid.into(),
        href: format!("{book}{uid}.vcf"),
        ..Default::default()
    };
    set(
        "contacts",
        serde_json::to_string(&[card("Bo", PERSONAL), card("Cy", TEAM)]).unwrap(),
    );
    store
}

fn agenda(view: &Entity<MailApp>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |this, _| {
        let now = chrono::Utc::now().timestamp();
        this.workspace_agenda(now, now + 7 * 86_400)
            .into_iter()
            .map(|e| e.summary)
            .collect()
    })
}

#[gpui::test]
fn calendars_are_told_apart_by_colour_and_each_shown_or_hidden(cx: &mut TestAppContext) {
    let (view, cx) = open(several(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("calendar-filter").is_some());
    // Work in its own red; Home, keeping none and listed first, in blue.
    view.read_with(cx, |this, _| {
        let colors = this.event_colors();
        assert_eq!(colors.get("Standup"), Some(&0xff0000));
        assert_eq!(
            colors.get("Dentist"),
            Some(&calendar_views::first_calendar_color(this.colors()))
        );
    });
    assert_eq!(agenda(&view, cx), ["Dentist", "Standup"]);
    // Work, hidden: its events go, and stay gone next time.
    let work = cx.debug_bounds("calendar-filter-1").unwrap().center();
    cx.simulate_click(work, Modifiers::none());
    frame(cx);
    assert_eq!(agenda(&view, cx), ["Dentist"]);
    view.read_with(cx, |this, _| {
        let kept = this
            .backend
            .store
            .preference(super::calendar_views::HIDDEN_CALENDARS)
            .unwrap();
        assert_eq!(kept, format!("[\"{WORK}\"]"));
    });
    act(
        &view,
        Action::Calendar(CalAction::ToggleCalendar(WORK.into())),
        cx,
    );
    assert_eq!(agenda(&view, cx), ["Dentist", "Standup"]);
}

#[gpui::test]
fn an_event_is_saved_in_the_calendar_chosen(cx: &mut TestAppContext) {
    let (view, cx) = open(several(), cx);
    // New: where new events go, the first that takes them.
    act(&view, Action::NewEvent, cx);
    frame(cx);
    assert!(cx.debug_bounds("event-calendar").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(this.item_editors.event_calendar, HOME)
    });
    let work = cx.debug_bounds("event-calendar-1").unwrap().center();
    cx.simulate_click(work, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.item_editors.event_calendar, WORK)
    });
    act(&view, Action::CancelEventEdit, cx);
    // Edited: in the calendar it's in.
    act(&view, Action::EditEvent("Standup".into(), None), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.item_editors.event_calendar, WORK)
    });
    act(
        &view,
        Action::Items(ItemAction::EventCalendar(HOME.into())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.item_editors.event_calendar, HOME)
    });
}

#[gpui::test]
fn contacts_list_each_address_book_alone_and_new_ones_choose_theirs(cx: &mut TestAppContext) {
    let (view, cx) = open(several(), cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Contacts)),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("contacts-books").is_some());
    assert!(cx.debug_bounds("contact-0").is_some());
    assert!(cx.debug_bounds("contact-1").is_some());
    // Team alone: only Cy.
    let team = cx.debug_bounds("contacts-books-1").unwrap().center();
    cx.simulate_click(team, Modifiers::none());
    frame(cx);
    assert!(cx.debug_bounds("contact-0").is_some());
    assert!(cx.debug_bounds("contact-1").is_none());
    act(&view, Action::Calendar(CalAction::ContactsBook(None)), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-1").is_some());
    // A new one: Personal unless another is chosen.
    act(&view, Action::NewContact, cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-book-1").is_some());
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.item_editors.contact_book,
            (String::new(), PERSONAL.to_owned())
        )
    });
    let team = cx.debug_bounds("contact-book-1").unwrap().center();
    cx.simulate_click(team, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.item_editors.contact_book,
            (String::new(), TEAM.to_owned())
        )
    });
    act(&view, Action::CancelContactEdit, cx);
    // One already kept: where it is, not a choice.
    act(&view, Action::EditContact("Cy".into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("contact-book").is_some());
    assert!(cx.debug_bounds("contact-book-0").is_none());
}

#[gpui::test]
fn a_reminder_tapped_opens_its_event_on_its_day_and_a_task_in_tasks(cx: &mut TestAppContext) {
    use crate::display::notify::{Reminded, Target};
    let store = several();
    let tomorrow = chrono::Utc::now().timestamp() + 86_400;
    store
        .set_preference(
            "calendar_tasks",
            &serde_json::to_string(&[Stored {
                event: Event {
                    uid: "Taxes".into(),
                    summary: "Taxes".into(),
                    start: tomorrow,
                    end: tomorrow,
                    task: true,
                    utc: true,
                    ..Default::default()
                },
                calendar: HOME.into(),
                href: format!("{HOME}Taxes.ics"),
                ..Default::default()
            }])
            .unwrap(),
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    let tapped = |reminded: Reminded| Target {
        account: String::new(),
        mailbox: Folder::Inbox.into(),
        message: None,
        messages: Vec::new(),
        action: Some(reminded.action()),
        join: None,
        link: None,
        reminder: None,
    };
    let day = chrono::DateTime::from_timestamp(tomorrow, 0)
        .unwrap()
        .with_timezone(&chrono::Local)
        .date_naive();
    // Over Settings, as a tap may find the window.
    view.update(cx, |this, _| this.modal = Some(Modal::Settings));
    let event = tapped(Reminded::Event {
        uid: "Standup".into(),
        day,
        occurrence: None,
    });
    view.update_in(cx, |this, w, cx| this.open_notified(event, w, cx));
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert_eq!(this.app_view, Some(AppView::Calendar));
        assert_eq!(this.cal.view, super::calendar_views::CalendarView::Day);
        assert_eq!(this.cal.anchor, day);
        assert_eq!(this.event_editing.as_deref(), Some("Standup"));
        assert_eq!(this.item_editors.event_calendar, WORK);
    });
    act(&view, Action::CancelEventEdit, cx);
    // An event since deleted: its day, nothing open.
    let gone = tapped(Reminded::Event {
        uid: "Gone".into(),
        day,
        occurrence: None,
    });
    view.update_in(cx, |this, w, cx| this.open_notified(gone, w, cx));
    view.read_with(cx, |this, _| {
        assert_eq!(this.cal.anchor, day);
        assert_eq!(this.event_editing, None);
    });
    // A task's: Tasks, the task open.
    let task = tapped(Reminded::Task {
        uid: "Taxes".into(),
    });
    view.update_in(cx, |this, w, cx| this.open_notified(task, w, cx));
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(AppView::Tasks));
        assert_eq!(this.task_editing.as_deref(), Some("Taxes"));
    });
    // A target naming no account and no reminder opens nothing.
    let nothing = Target {
        action: Some("event:not-a-day||Standup".into()),
        ..tapped(Reminded::Task { uid: "x".into() })
    };
    view.update_in(cx, |this, w, cx| this.open_notified(nothing, w, cx));
    view.read_with(cx, |this, _| {
        assert_eq!(this.app_view, Some(AppView::Tasks))
    });
}

#[gpui::test]
fn an_events_video_meeting_is_joined_in_one_click(cx: &mut TestAppContext) {
    let store = several();
    // Standup's notes name its Zoom meeting.
    let mut events: Vec<Stored> =
        serde_json::from_str(&store.preference("calendar_events").unwrap()).unwrap();
    let zoom = "https://us02web.zoom.us/j/81234567890?pwd=abc";
    events[1].event.description = format!("Join Zoom Meeting\n{zoom}\nMeeting ID: 812");
    store
        .set_preference("calendar_events", &serde_json::to_string(&events).unwrap())
        .unwrap();
    let (view, cx) = open(store, cx);
    act(
        &view,
        Action::Calendar(CalAction::Open(AppView::Calendar)),
        cx,
    );
    frame(cx);
    // The agenda: Join on Standup's row (the second), not Dentist's.
    assert!(cx.debug_bounds("event-join-0").is_none());
    let join = cx
        .debug_bounds("event-join-1")
        .expect("Join on Standup")
        .center();
    cx.simulate_click(join, Modifiers::none());
    frame(cx);
    assert_eq!(cx.opened_url().as_deref(), Some(zoom));
    // It joined only: the event didn't open as the row's click does.
    view.read_with(cx, |this, _| assert_eq!(this.event_editing, None));
    // Its details: Join Zoom, beside where it is.
    act(&view, Action::EditEvent("Standup".into(), None), cx);
    frame(cx);
    assert!(cx.debug_bounds("event-join").is_some());
    act(&view, Action::CancelEventEdit, cx);
    act(&view, Action::EditEvent("Dentist".into(), None), cx);
    frame(cx);
    assert!(cx.debug_bounds("event-join").is_none());
}
