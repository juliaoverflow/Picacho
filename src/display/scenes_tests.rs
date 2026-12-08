//! Windows as scenes of their own (an iPad's): a scene the system restored
//! gets its message back, in a window of its own that remembers the scene
//! and how to show the message again; a scene asking for what isn't there
//! gets nothing. Run with the desktop's windows, which open the same way.
use super::message_window::SceneWindow;
use super::tests::{open, store};
use super::*;
use crate::display::scenes::{self, SceneLink};
use std::prelude::v1::test;

/// A store with one POP3 account and one message, read, in its inbox.
/// Scenes are remembered process-wide by window id (`scenes::WINDOWS`),
/// and each test's app numbers its windows from the start: run in
/// parallel, one test's windows were taken for another's. These tests
/// take turns.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn take_turn() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn store_with_message() -> (Arc<Store>, Mail) {
    let store = store();
    let mut a = Account::new(Provider::Pop3);
    a.name = "Home".into();
    a.email = "home@example.com".into();
    store.save_account(&a).unwrap();
    let mail = Mail {
        id: format!("{}:pop:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "ana@example.com".into(),
        subject: "Lunch".into(),
        date: chrono::Utc::now().timestamp(),
        message_id: "<lunch@x>".into(),
        body: "Noon?".into(),
        ..Mail::default()
    };
    store.save_messages(std::slice::from_ref(&mail)).unwrap();
    (store, mail)
}

fn message_link(account: &str, id: &str) -> String {
    SceneLink::Message {
        account: account.into(),
        id: id.into(),
    }
    .to_link()
}

fn windows(cx: &mut VisualTestContext) -> Vec<AnyWindowHandle> {
    cx.update(|_, cx| cx.windows())
}

#[gpui::test]
fn restored_scenes_get_their_messages_back(cx: &mut TestAppContext) {
    let _turn = take_turn();
    let (store, mail) = store_with_message();
    let (view, cx) = open(store, cx);
    let before = windows(cx);
    let link = message_link(&mail.account, &mail.id);
    let requests = vec![
        scenes::Request {
            token: 7,
            link: link.clone(),
        },
        // An account that isn't here, and a message that isn't.
        scenes::Request {
            token: 8,
            link: message_link("elsewhere", &mail.id),
        },
        scenes::Request {
            token: 9,
            link: message_link(&mail.account, "gone"),
        },
        // Not a window's link.
        scenes::Request {
            token: 10,
            link: "picacho://widget/compose".into(),
        },
    ];
    view.update_in(cx, |this, w, cx| this.open_restored_scenes(requests, w, cx));
    cx.run_until_parked();
    let opened: Vec<_> = windows(cx)
        .into_iter()
        .filter(|w| !before.contains(w))
        .collect();
    assert_eq!(opened.len(), 1, "one window, for the message that is here");
    let id = opened[0].window_id();
    assert_eq!(scenes::token_of(id), 7);
    assert_eq!(scenes::link_of(id).as_deref(), Some(link.as_str()));
    scenes::forget(id);
}

#[gpui::test]
fn a_window_of_its_own_is_remembered_only_for_a_scene(cx: &mut TestAppContext) {
    let _turn = take_turn();
    let (store, mail) = store_with_message();
    let (view, cx) = open(store, cx);
    // On a computer a message window is no scene: nothing is kept.
    let before = windows(cx);
    view.update_in(cx, |this, w, cx| {
        assert!(this.show_mail_window_in(mail.clone(), None, w, cx));
    });
    cx.run_until_parked();
    let plain = windows(cx)
        .into_iter()
        .find(|w| !before.contains(w))
        .expect("a message window");
    assert_eq!(scenes::token_of(plain.window_id()), 0);
    assert_eq!(scenes::link_of(plain.window_id()), None);
    // For a scene (opened from the list, not restored), the link is kept,
    // and no restored scene.
    let before = windows(cx);
    view.update_in(cx, |this, w, cx| {
        assert!(this.show_mail_window_in(mail.clone(), Some(SceneWindow::default()), w, cx));
    });
    cx.run_until_parked();
    let scene = windows(cx)
        .into_iter()
        .find(|w| !before.contains(w))
        .expect("a message window for a scene");
    assert_eq!(scenes::token_of(scene.window_id()), 0);
    assert_eq!(
        scenes::link_of(scene.window_id()),
        Some(message_link(&mail.account, &mail.id))
    );
    scenes::forget(scene.window_id());
}

#[gpui::test]
fn phones_have_no_windows_of_their_own(cx: &mut TestAppContext) {
    let _turn = take_turn();
    let (store, mail) = store_with_message();
    let (view, cx) = open(store, cx);
    view.update(cx, |this, _| {
        assert!(this.has_windows(), "a computer's");
        this.mobile.on = true;
        // No iPad here: a phone's.
        assert!(!this.has_windows());
    });
    let before = windows(cx);
    view.update_in(cx, |this, w, cx| {
        this.open_message_window(mail.id.clone(), w, cx)
    });
    cx.run_until_parked();
    assert_eq!(windows(cx), before, "the message opens in the reader");
    view.read_with(cx, |this, _| {
        assert_eq!(this.selected.as_deref(), Some(mail.id.as_str()));
        // Nor does the row's menu offer one.
        let entries = this.mail_entries(&mail.id);
        assert!(!entries.iter().any(|e| matches!(
            e,
            Entry::Item {
                action: Action::OpenWindow(_),
                ..
            }
        )));
    });
}

#[gpui::test]
fn restored_scenes_get_their_drafts_back(cx: &mut TestAppContext) {
    let _turn = take_turn();
    let (store, mail) = store_with_message();
    let draft = Draft {
        id: "draft-1".into(),
        account: mail.account.to_string(),
        to: "ana@example.com".into(),
        subject: "Plans".into(),
        body: "Half written".into(),
        ..Draft::default()
    };
    store.save_draft(&draft).unwrap();
    let (view, cx) = open(store, cx);
    let before = windows(cx);
    let draft_link = |id: &str| {
        SceneLink::Draft {
            account: mail.account.to_string(),
            id: id.into(),
        }
        .to_link()
    };
    let requests = vec![
        scenes::Request {
            token: 21,
            link: draft_link(&draft.id),
        },
        // A draft that isn't here.
        scenes::Request {
            token: 22,
            link: draft_link("gone"),
        },
    ];
    view.update_in(cx, |this, w, cx| this.open_restored_scenes(requests, w, cx));
    cx.run_until_parked();
    let opened: Vec<_> = windows(cx)
        .into_iter()
        .filter(|w| !before.contains(w))
        .collect();
    assert_eq!(opened.len(), 1, "a composer of its own, for the draft here");
    let id = opened[0].window_id();
    assert_eq!(scenes::token_of(id), 21);
    view.read_with(cx, |this, cx| {
        let composer = this
            .composers
            .iter()
            .find(|c| c.read(cx).window.is_some_and(|w| w.window_id() == id))
            .expect("the draft's composer");
        assert_eq!(composer.read(cx).draft.subject, "Plans");
        assert_eq!(composer.read(cx).placement, Placement::Window);
    });
    // Asked again (the scene restored twice): the draft is open already.
    let before = windows(cx);
    view.update_in(cx, |this, w, cx| {
        this.open_restored_scenes(
            vec![scenes::Request {
                token: 23,
                link: draft_link(&draft.id),
            }],
            w,
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(windows(cx), before);
    scenes::forget(id);
}
