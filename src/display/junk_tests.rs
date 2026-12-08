//! The junk filter in the window: Settings → Rules & Layout's cards,
//! turning it on (saved), learning from the mail here, the trust rules for
//! a server's spam headers, forgetting (asked first), and the reader's
//! banner for mail a server's spam filter called spam.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::junk::{Engine, JunkSettings, PREFERENCE, ServerVerdict};
use junk::JunkAction;
use std::prelude::v1::test;

/// A store with one account: a dozen messages in Spam and a dozen read
/// ones in its inbox.
fn taught_store() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mut mails = Vec::new();
    for i in 0..12 {
        mails.push(Mail {
            id: format!("{}:spam:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Junk,
            from: format!("offer{i}@cheap-pills.example").into(),
            sender: "Deals".into(),
            subject: format!("Cheap pills discount {i}"),
            body: "Buy cheap pills now, click https://cheap-pills.example".into(),
            message_id: format!("<spam{i}@x>"),
            date: 1_700_000_000 + i,
            ..Mail::default()
        });
        mails.push(Mail {
            id: format!("{}:good:{i}", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            from: format!("person{i}@work.example").into(),
            sender: "Colleague".into(),
            subject: format!("Meeting notes {i}"),
            body: "Notes from the meeting, and the review's schedule.".into(),
            message_id: format!("<good{i}@x>"),
            date: 1_700_000_000 + i,
            unread: false,
            ..Mail::default()
        });
    }
    store.save_messages(&mails).unwrap();
    (store, a.id)
}

fn saved(store: &Store) -> JunkSettings {
    store.flush();
    serde_json::from_str(&store.preference(PREFERENCE).unwrap()).unwrap()
}

#[gpui::test]
fn settings_turn_it_on_teach_it_and_set_trust(cx: &mut TestAppContext) {
    let (store, id) = taught_store();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(1400.)));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Organizing), cx);
    frame(cx);
    frame(cx);
    for s in ["junk-enabled", "junk-status", "junk-train", "junk-reset"] {
        assert!(cx.debug_bounds(s).is_some(), "{s}");
    }
    // Nothing judges this account's mail yet: no Check Inboxes Now.
    assert!(cx.debug_bounds("junk-sweep").is_none());
    // The switch turns it on, saved.
    act(&view, Action::Junk(JunkAction::ToggleEnabled), cx);
    frame(cx);
    view.read_with(cx, |this, _| assert!(this.junk.settings.enabled));
    assert!(saved(&store).enabled);
    assert!(cx.debug_bounds("junk-sweep").is_some());

    // Learning from the mail here takes Spam as junk and read inbox mail
    // as good.
    act(&view, Action::Junk(JunkAction::Train), cx);
    let totals = store.junk_totals().unwrap();
    assert_eq!((totals.spam, totals.ham), (12, 12));
    view.read_with(cx, |this, _| {
        assert_eq!(this.junk.stats.map(|s| s.totals), Some(totals));
    });

    // Trusting the server's headers shows its rule; one filter left out
    // and a score of the person's own are saved.
    act(&view, Action::Junk(JunkAction::ToggleTrust(id.clone())), cx);
    frame(cx);
    let engine = format!("junk-engine-{id}-rspamd");
    assert!(
        cx.debug_bounds(Box::leak(engine.into_boxed_str()))
            .is_some()
    );
    act(
        &view,
        Action::Junk(JunkAction::ToggleEngine(id.clone(), Engine::Rspamd)),
        cx,
    );
    act(
        &view,
        Action::Junk(JunkAction::SetScore(id.clone(), Some(5.0))),
        cx,
    );
    let rule = saved(&store).trust.remove(&id).unwrap();
    assert!(!rule.engines.contains(&Engine::Rspamd));
    assert_eq!(rule.score_at_least, Some(5.0));

    // Forgetting asks first.
    act(&view, Action::Junk(JunkAction::Reset), cx);
    frame(cx);
    assert!(cx.debug_bounds("junk-reset-confirm").is_some());
    assert_eq!(store.junk_totals().unwrap().spam, 12);
    act(&view, Action::Junk(JunkAction::Reset), cx);
    assert_eq!(store.junk_totals().unwrap().spam, 0);
}

#[gpui::test]
fn the_reader_says_what_the_servers_filter_made_of_it(cx: &mut TestAppContext) {
    let (store, id) = taught_store();
    let mut m = Mail {
        id: format!("{id}:flagged"),
        account: id.as_str().into(),
        folder: Folder::Inbox,
        from: "x@y.example".into(),
        sender: "X".into(),
        subject: "Flagged".into(),
        body: "Text".into(),
        message_id: "<flagged@x>".into(),
        date: 1_800_000_000,
        ..Mail::default()
    };
    m.set_spam_report(Some(ServerVerdict {
        engine: Engine::SpamAssassin,
        spam: Some(true),
        score: Some(7.5),
        required: Some(5.0),
    }));
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(
        &view,
        Action::OpenMailbox(id.clone(), Folder::Inbox.into()),
        cx,
    );
    act(&view, Action::Select(m.id.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("server-spam-banner").is_some());
    // A message its server called fine has none.
    act(&view, Action::Select(format!("{id}:good:3")), cx);
    frame(cx);
    assert!(cx.debug_bounds("server-spam-banner").is_none());
}
