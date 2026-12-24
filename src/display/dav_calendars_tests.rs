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

/// A JMAP server's invitations are listed where CalDAV's are, with a
/// comment field for one at a time, and the answers to one's own; a server
/// without them shows none of it.
#[gpui::test]
fn jmap_invitations_and_answers_show_in_settings(cx: &mut gpui::TestAppContext) {
    use dav_calendars::DavCalendarAction as A;
    let store = store();
    let mut a = Account::new(crate::manage::model::Provider::Jmap);
    a.email = "ana@example.se".into();
    store.save_account(&a).unwrap();
    let server = Server {
        url: "https://jmap.example".into(),
        user: a.email.clone(),
        jmap_account: a.id.clone(),
        ..Default::default()
    };
    let contacts = crate::sync::carddav::Server {
        url: server.url.clone(),
        user: a.email.clone(),
        jmap_account: a.id.clone(),
        ..Default::default()
    };
    let item = |id: &str, shared: &str| {
        serde_json::json!({ "id": id, "created": 1_766_000_000, "shared": shared, "name": "Work",
            "from": "Bo", "address": "bo@example.se", "access": "ReadWrite", "comment": "Hi",
            "accepted": true })
    };
    let kept = |offered: bool| {
        let now = chrono::Utc::now().timestamp();
        serde_json::json!({ "read": now, "offered": offered, "site": "", "sign_in": [],
            "comment_length": 1000,
            "invitations": { "state": "1", "list": [
                item("I1", "Calendar"), item("I2", "TaskList"), item("I3", "AddressBook")] },
            "answers": { "state": "1", "list": [item("R1", "Untyped"), item("R2", "AddressBook")] } })
        .to_string()
    };
    let key = format!("jmap_state:{}:#share-invitations", a.id);
    for (key, value) in [
        ("calendar_server", serde_json::to_string(&server).unwrap()),
        ("contacts_server", serde_json::to_string(&contacts).unwrap()),
        (key.as_str(), kept(true)),
    ] {
        store.set_preference(key, &value).unwrap();
    }
    let (view, cx) = open(store, cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Calendar), cx);
    frame(cx);
    for shown in ["jmap-accept-0", "jmap-decline-1", "share-answer-dismiss-0"] {
        assert!(cx.debug_bounds(shown).is_some(), "{shown}");
    }
    for hidden in ["jmap-accept-2", "share-answer-dismiss-1", "dav-delegates"] {
        assert!(cx.debug_bounds(hidden).is_none(), "{hidden}");
    }
    assert!(cx.debug_bounds("jmap-invitation-comment").is_none());
    let comment = |id: &str| Action::DavCalendar(A::CommentJmap(a.id.clone(), id.into()));
    act(&view, comment("I1"), cx);
    frame(cx);
    assert!(cx.debug_bounds("jmap-invitation-comment").is_some());
    let field = view.read_with(cx, |this, _| this.dav_calendars.comment.made().cloned());
    let field = field.expect("the field was made");
    cx.update(|w, cx| field.update(cx, |i, cx| i.set_value("For Bo", w, cx)));
    // Another invitation's field doesn't start with what was meant for it.
    act(&view, comment("I2"), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.dav_calendars.comment.text(cx), "");
        assert_eq!(
            this.dav_calendars
                .commenting
                .as_ref()
                .map(|(_, i)| i.as_str()),
            Some("I2")
        );
    });
    act(&view, comment("I2"), cx);
    frame(cx);
    assert!(cx.debug_bounds("jmap-invitation-comment").is_none());

    act(&view, Action::SettingsPage(Page::Contacts), cx);
    frame(cx);
    assert!(cx.debug_bounds("jmap-accept-0").is_some());
    assert!(cx.debug_bounds("jmap-accept-1").is_none());
    assert!(cx.debug_bounds("share-answer-dismiss-0").is_some());
}
