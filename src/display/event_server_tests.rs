//! The event editor's dealings with the event's server (`event_server.rs`):
//! its lock said, its other calendars offered, both followed as editors
//! open and close; and Show Whole Conversation (`later.rs`).
use super::tests::{act, frame, open, two_accounts};
use super::*;
use crate::manage::backend::calendar_edits::{EditLock, EditSession};
use crate::sync::caldav::{Calendar, Server, Stored};
use crate::sync::ical::Event;
use std::prelude::v1::test;

const HOME: &str = "http://127.0.0.1:9/cal/home/";
const WORK: &str = "http://127.0.0.1:9/cal/work/";

/// A CalDAV server (out of reach: nothing is read or saved) with the
/// calendars Home and Work, and "Dentist" in Home.
fn with_event() -> Arc<Store> {
    let store = super::tests::store();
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
    let calendar = |href: &str, name: &str| Calendar {
        href: href.into(),
        name: name.into(),
        writable: true,
        ..Default::default()
    };
    set(
        "calendars",
        serde_json::to_string(&[calendar(HOME, "Home"), calendar(WORK, "Work")]).unwrap(),
    );
    let start = chrono::Utc::now().timestamp() + 86_400;
    set(
        "calendar_events",
        serde_json::to_string(&[Stored {
            event: Event {
                uid: "dentist".into(),
                summary: "Dentist".into(),
                start,
                end: start + 3600,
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

fn answered(view: &Entity<MailApp>, session: EditSession, cx: &mut VisualTestContext) {
    view.update(cx, |this, _| {
        this.event_server.session = Some(session);
        this.event_server.choices = if session.binds {
            this.backend.event_bind_choices("dentist")
        } else {
            Vec::new()
        };
    });
    frame(cx);
}

#[gpui::test]
fn the_editor_says_the_events_lock_and_offers_its_servers_other_calendars(cx: &mut TestAppContext) {
    let (view, cx) = open(with_event(), cx);
    act(&view, Action::EditEvent("dentist".into(), None), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.event_server.uid(), Some("dentist"));
    });
    // Its server locks and binds: the lock said, Work offered.
    answered(
        &view,
        EditSession {
            lock: EditLock::Held { seconds: 300 },
            binds: true,
            copies: true,
        },
        cx,
    );
    assert!(cx.debug_bounds("event-lock").is_some());
    assert!(cx.debug_bounds("event-also-in").is_some());
    assert!(cx.debug_bounds("event-also-in-0").is_some());
    assert!(cx.debug_bounds("event-copy-to-0").is_some());
    assert!(
        cx.debug_bounds("event-also-in-1").is_none(),
        "Home, where it is, isn't offered"
    );
    // Someone else holds it; a server that doesn't bind offers nothing.
    answered(
        &view,
        EditSession {
            lock: EditLock::Taken,
            binds: false,
            copies: false,
        },
        cx,
    );
    assert!(cx.debug_bounds("event-lock").is_some());
    assert!(cx.debug_bounds("event-also-in").is_none());
    // Neither: nothing said.
    answered(
        &view,
        EditSession {
            lock: EditLock::Unsupported,
            binds: false,
            copies: false,
        },
        cx,
    );
    assert!(cx.debug_bounds("event-lock").is_none());
    // Closed: let go of, and what its server said forgotten.
    act(&view, Action::CancelEventEdit, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.event_server.uid().is_none());
        assert!(this.event_server.session.is_none());
        assert!(this.event_server.choices.is_empty());
    });
    // A new event has nothing on a server yet.
    act(&view, Action::NewEvent, cx);
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.event_server.uid().is_none()));
}

/// The contact editor, as the event's: its lock said, and its server's
/// other address book offered to show it in and to copy it to; closed, it's
/// let go of.
#[gpui::test]
fn the_contact_editor_says_its_lock_and_offers_other_address_books(cx: &mut TestAppContext) {
    use crate::sync::carddav::{BookLimits, Card};
    let store = super::tests::store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.org".into();
    store.save_account(&a).unwrap();
    let book = |name: &str| {
        (
            format!("http://127.0.0.1:9/ab/{name}/"),
            BookLimits {
                name: name.into(),
                writable: true,
                ..Default::default()
            },
        )
    };
    store
        .set_preference(
            "contacts_server",
            &serde_json::to_string(&crate::sync::carddav::Server {
                url: "http://127.0.0.1:9".into(),
                user: "ana".into(),
                books: [book("home"), book("work")].into_iter().collect(),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
    store
        .set_preference(
            "contacts",
            &serde_json::to_string(&[Card {
                uid: "bo".into(),
                name: "Bo Ek".into(),
                href: "http://127.0.0.1:9/ab/home/bo.vcf".into(),
                ..Default::default()
            }])
            .unwrap(),
        )
        .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::EditContact("bo".into()), cx);
    frame(cx);
    view.update(cx, |this, _| {
        assert_eq!(this.contact_server.uid(), Some("bo"));
        let item = this.contact_server.item.clone().unwrap();
        this.contact_server.session = Some(EditSession {
            lock: EditLock::Held { seconds: 300 },
            binds: true,
            copies: true,
        });
        this.contact_server.choices = this.backend.item_bind_choices(&item);
    });
    frame(cx);
    assert!(cx.debug_bounds("contact-lock").is_some());
    assert!(cx.debug_bounds("contact-also-in-0").is_some());
    assert!(cx.debug_bounds("contact-copy-to-0").is_some());
    assert!(
        cx.debug_bounds("contact-also-in-1").is_none(),
        "Home, where it is, isn't offered"
    );
    // A server that only copies: no Also In.
    view.update(cx, |this, _| {
        this.contact_server.session = Some(EditSession {
            lock: EditLock::Unsupported,
            binds: false,
            copies: true,
        });
    });
    frame(cx);
    assert!(cx.debug_bounds("contact-lock").is_none());
    assert!(cx.debug_bounds("contact-also-in").is_none());
    assert!(cx.debug_bounds("contact-copy-to").is_some());
    act(&view, Action::CancelContactEdit, cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.contact_server.item.is_none());
        assert!(this.contact_server.session.is_none());
    });
}

#[gpui::test]
fn saving_takes_the_events_lock_off_the_editor(cx: &mut TestAppContext) {
    let (view, cx) = open(with_event(), cx);
    act(&view, Action::EditEvent("dentist".into(), None), cx);
    frame(cx);
    view.update(cx, |this, _| {
        assert_eq!(this.hand_over_event_lock().as_deref(), Some("dentist"));
        // No longer followed: the editor's closing doesn't race the save.
        assert!(this.event_server.uid().is_none());
        assert!(this.hand_over_event_lock().is_none());
    });
}

#[gpui::test]
fn a_conversation_is_shown_whole_from_its_server(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let (id, account) = view.update(cx, |this, _| {
        let at = this
            .messages
            .entries()
            .iter()
            .position(|e| !e.pending())
            .unwrap();
        let mut m = this.messages.edit(at);
        m.set_thread_id("oid:T64b478a75b7ea9");
        (m.id.clone(), m.account.clone())
    });
    let mut kept = store.message(&id).unwrap().unwrap();
    kept.set_thread_id("oid:T64b478a75b7ea9");
    store.save_messages(&[kept]).unwrap();
    let offered = view.read_with(cx, |this, _| {
        this.mail_entries_all(&id).iter().find_map(|e| match e {
            Entry::Item { label, action, .. } if label.as_ref() == "Show Whole Conversation" => {
                Some(action.clone())
            }
            _ => None,
        })
    });
    let action = offered.expect("the menu offers the whole conversation");
    assert!(matches!(&action, Action::SearchConversation(m) if *m == id));
    act(&view, action, cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.account.as_deref(), Some(account.as_str()));
        assert_eq!(this.mailbox(), Mailbox::from(Folder::All));
        assert_eq!(
            MailApp::value(&this.search, cx).to_string(),
            "thread:oid:T64b478a75b7ea9"
        );
        let asked = this.server_search.as_ref().expect("its server is asked");
        assert_eq!(asked.query, "thread:oid:T64b478a75b7ea9");
        assert_eq!(asked.account, account);
    });
    // A conversation only this computer knows (IMAP THREAD's) isn't offered.
    view.update(cx, |this, _| {
        if let Some(mut m) = this.messages.find_mut(&id) {
            m.set_thread_id("t:INBOX:7:1");
        }
    });
    view.read_with(cx, |this, _| {
        assert!(!this.mail_entries_all(&id).iter().any(|e| matches!(
            e,
            Entry::Item {
                action: Action::SearchConversation(_),
                ..
            }
        )));
    });
}
