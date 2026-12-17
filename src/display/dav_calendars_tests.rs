//! Settings → Calendar and Contacts for CalDAV and CardDAV servers:
//! invitations to others' calendars and address books, delegates, and
//! the all-day default reminders a server keeps.
use super::tests::{act, frame, open, store};
use super::*;
use crate::sync::caldav::{Calendar, Server};
use crate::sync::dav::sharing::Invitation;
use std::prelude::v1::test;

fn invitation(id: &str, name: &str, address_book: bool) -> Invitation {
    Invitation {
        id: id.into(),
        calendar_server: true,
        uid: "u".into(),
        sharee: "mailto:ana@example.se".into(),
        host: "/cal/bo/work/".into(),
        name: name.into(),
        from: "Bo".into(),
        address: "bo@example.se".into(),
        access: crate::sync::dav::Access::ReadWrite,
        address_book,
    }
}

#[gpui::test]
fn caldav_invitations_and_delegates_show_in_settings(cx: &mut gpui::TestAppContext) {
    let store = store();
    let mut a = Account::new(crate::manage::model::Provider::Imap);
    a.email = "ana@example.se".into();
    store.save_account(&a).unwrap();
    for (key, value) in [
        (
            "calendar_server",
            serde_json::to_string(&Server {
                url: "https://dav.example".into(),
                user: "ana".into(),
                ..Default::default()
            })
            .unwrap(),
        ),
        (
            "calendars",
            serde_json::to_string(&[Calendar {
                href: "https://dav.example/cal/ana/home/".into(),
                name: "Home".into(),
                writable: true,
                keeps_default_alarms: true,
                default_all_day_alarms: vec![54_000],
                ..Default::default()
            }])
            .unwrap(),
        ),
        (
            "calendar_dav_invitations",
            serde_json::to_string(&[invitation("https://dav.example/n/1.xml", "Work", false)])
                .unwrap(),
        ),
    ] {
        store.set_preference(key, &value).unwrap();
    }
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("dav-accept-0").is_some());
    assert!(cx.debug_bounds("dav-decline-0").is_some());
    assert!(cx.debug_bounds("dav-check-invitations").is_some());
    assert!(cx.debug_bounds("dav-delegates").is_some());
    assert!(cx.debug_bounds("dav-all-day-alarm-0-1").is_some());
    assert!(cx.debug_bounds("dav-delegates-panel").is_none());
    view.update(cx, |this, cx| {
        // As read: the panel shows them without asking the server.
        this.dav_calendars.open = Some(String::new());
        this.dav_calendars.delegates = Some(vec![crate::sync::caldav::proxy::Delegate {
            principal: "/p/bo/".into(),
            name: "Bo".into(),
            addresses: vec!["bo@example.se".into()],
            writes: true,
        }]);
        this.dav_calendars.delegators = Some(vec![crate::sync::caldav::proxy::Delegate {
            principal: "/p/dee/".into(),
            name: "Dee".into(),
            addresses: Vec::new(),
            writes: false,
        }]);
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("dav-delegate-remove-0").is_some());
    assert!(cx.debug_bounds("dav-delegator-0").is_some());
    act(
        &view,
        Action::DavCalendar(dav_calendars::DavCalendarAction::NewWrites(true)),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.dav_calendars.writes));
}

/// A second CalDAV source has its own delegates and its panel opens for
/// it alone.
#[gpui::test]
fn each_caldav_source_has_its_delegates(cx: &mut gpui::TestAppContext) {
    let store = store();
    let mut a = Account::new(crate::manage::model::Provider::Imap);
    a.email = "ana@example.se".into();
    store.save_account(&a).unwrap();
    for (key, server) in [
        ("calendar_server", "https://one.example"),
        ("calendar_server@s2", "https://two.example"),
    ] {
        store
            .set_preference(
                key,
                &serde_json::to_string(&Server {
                    url: server.into(),
                    user: "ana".into(),
                    ..Default::default()
                })
                .unwrap(),
            )
            .unwrap();
    }
    store
        .set_preference("calendar_sources", "[\"s2\"]")
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    assert!(cx.debug_bounds("dav-delegates").is_some());
    assert!(cx.debug_bounds("dav-delegates-s2").is_some());
    view.update(cx, |this, cx| {
        this.dav_calendars.open = Some("s2".into());
        this.dav_calendars.delegates = Some(Vec::new());
        this.dav_calendars.delegators = Some(Vec::new());
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("dav-delegate-find").is_some());
    // Closing it is the same button again.
    act(
        &view,
        Action::DavCalendar(dav_calendars::DavCalendarAction::Delegates("s2".into())),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.dav_calendars.open.is_none()));
}
