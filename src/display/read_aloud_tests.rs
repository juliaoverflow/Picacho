//! Reading aloud in the window: from the reader's toolbar, a message's
//! menu, the shortcut and the digest page, with its player. Tests' players
//! make no sound (`Player::silent`): each utterance starts, says its first
//! word, and waits for the test to move on.
use super::read_aloud::{ReadAloudAction, Source};
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::speech::{self, Rate, State};
use crate::manage::toolbar::{Bar, Tool};
use std::prelude::v1::test;

/// A store with one account and a message in its inbox.
fn mailbox() -> (Arc<Store>, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let m = Mail {
        id: format!("{}:INBOX:1:1", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: 1,
        from: "thomas@example.com".into(),
        sender: "Thomas".into(),
        to: "work@example.com".into(),
        subject: "Thursday".into(),
        snippet: "See you Thursday.".into(),
        body: "See you Thursday at three. Bring the slides.\n\nTom".into(),
        date: chrono::Utc::now().timestamp() - 60,
        message_id: "<1@example.com>".into(),
        ..Mail::default()
    };
    let id = m.id.clone();
    store.save_messages(&[m]).unwrap();
    (store, id)
}

/// Waits (on the player's thread) until `until` holds of the window's
/// read-aloud status, taking each status it sends as the window would.
fn status_until(
    view: &Entity<MailApp>,
    cx: &mut VisualTestContext,
    until: impl Fn(&speech::Status) -> bool,
) -> speech::Status {
    let started = web_time::Instant::now();
    loop {
        cx.run_until_parked();
        let status = view.update(cx, |this, cx| {
            this.read_aloud_changed(cx);
            this.read_aloud.status.clone()
        });
        if until(&status) {
            frame(cx);
            return status;
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "the status stayed {status:?}"
        );
        crate::sys::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[gpui::test]
fn a_message_is_read_aloud_with_a_player_to_pause_skip_and_close(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let (view, cx) = open(store, cx);
    act(&view, Action::Select(id.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("read-aloud-bar").is_none());

    act(
        &view,
        Action::ReadAloud(ReadAloudAction::Message(id.clone())),
        cx,
    );
    let status = status_until(&view, cx, |s| s.state == State::Playing && s.word.is_some());
    assert_eq!(status.index, 0);
    assert!(status.text.starts_with("From Thomas"), "{status:?}");
    view.read_with(cx, |this, _| {
        assert_eq!(this.read_aloud.source, Some(Source::Message(id.clone())));
        assert_eq!(this.read_aloud.title, "Thursday");
    });
    for selector in [
        "read-aloud-bar",
        "read-aloud-previous",
        "read-aloud-play",
        "read-aloud-next",
        "read-aloud-text",
        "read-aloud-progress",
        "read-aloud-speed",
        "read-aloud-close",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }

    // On a sentence, and on to the text.
    act(&view, Action::ReadAloud(ReadAloudAction::Skip(2)), cx);
    let status = status_until(&view, cx, |s| s.index == 2 && s.state == State::Playing);
    assert!(status.text.starts_with("Received"), "{status:?}");
    act(&view, Action::ReadAloud(ReadAloudAction::Skip(1)), cx);
    let status = status_until(&view, cx, |s| s.index == 3);
    assert_eq!(status.text, "See you Thursday at three.");

    // The toolbar's button (asking again) pauses, and goes on.
    act(
        &view,
        Action::ReadAloud(ReadAloudAction::Message(id.clone())),
        cx,
    );
    status_until(&view, cx, |s| s.state == State::Paused);
    view.read_with(cx, |this, _| {
        assert_eq!(this.read_aloud_tool(&id).1, "play");
    });
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    status_until(&view, cx, |s| s.state == State::Playing);

    // Closing stops reading.
    act(&view, Action::ReadAloud(ReadAloudAction::Stop), cx);
    frame(cx);
    assert!(cx.debug_bounds("read-aloud-bar").is_none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.read_aloud.source, None);
        assert_eq!(this.read_aloud_tool(&id).1, "volume-2");
        assert_eq!(
            this.read_aloud.player_status().map(|s| s.state),
            Some(State::Idle)
        );
    });
}

#[gpui::test]
fn the_shortcut_reads_the_open_message_then_pauses_and_goes_on(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let (view, cx) = open(store, cx);
    // Nothing open: nothing to read.
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    frame(cx);
    view.read_with(cx, |this, _| assert_eq!(this.read_aloud.source, None));

    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    status_until(&view, cx, |s| s.state == State::Playing);
    view.read_with(cx, |this, _| {
        assert_eq!(this.read_aloud.source, Some(Source::Message(id.clone())));
    });
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    status_until(&view, cx, |s| s.state == State::Paused);
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    status_until(&view, cx, |s| s.state == State::Playing);
}

#[gpui::test]
fn the_speed_is_kept_and_given_to_the_player(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::ReadAloud(ReadAloudAction::Message(id)), cx);
    status_until(&view, cx, |s| s.state == State::Playing);
    act(
        &view,
        Action::ReadAloud(ReadAloudAction::SetSpeed(Rate::new(150))),
        cx,
    );
    let status = status_until(&view, cx, |s| s.rate == Rate::new(150));
    assert_eq!(status.state, State::Playing);
    act(&view, Action::ReadAloud(ReadAloudAction::Faster), cx);
    status_until(&view, cx, |s| s.rate == Rate::new(175));
    act(&view, Action::ReadAloud(ReadAloudAction::Slower), cx);
    act(&view, Action::ReadAloud(ReadAloudAction::Slower), cx);
    status_until(&view, cx, |s| s.rate == Rate::new(125));
    store.flush();
    assert_eq!(speech::Settings::load(&store).rate, Rate::new(125));
}

#[gpui::test]
fn the_app_lock_stops_reading(cx: &mut TestAppContext) {
    use crate::manage::applock::PasscodeHash;
    let (store, id) = mailbox();
    let (view, cx) = open(store, cx);
    act(&view, Action::Select(id.clone()), cx);
    act(&view, Action::ReadAloud(ReadAloudAction::Message(id)), cx);
    status_until(&view, cx, |s| s.state == State::Playing);
    view.update_in(cx, |this, w, cx| {
        this.lock.settings.passcode = Some(PasscodeHash::new("2468").unwrap());
        this.lock_now(w, cx);
    });
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.lock.locked);
        assert_eq!(this.read_aloud.source, None);
    });
    status_until(&view, cx, |s| s.state == State::Idle);
}

#[gpui::test]
fn the_reader_toolbar_and_the_menu_offer_reading_aloud(cx: &mut TestAppContext) {
    let (store, id) = mailbox();
    let (view, cx) = open(store, cx);
    act(&view, Action::Select(id.clone()), cx);
    frame(cx);
    // Not on the toolbar unless put there; always in the message's menu.
    assert!(cx.debug_bounds("read-aloud").is_none());
    view.read_with(cx, |this, _| {
        let offered = this.mail_entries_all(&id).into_iter().any(|e| {
            matches!(e, Entry::Item { action: Action::ReadAloud(ReadAloudAction::Message(ref m)), .. } if *m == id)
        });
        assert!(offered);
    });
    act(
        &view,
        Action::Toolbar(super::toolbar::ToolbarAction::Add(
            Bar::Reader,
            Tool::ReadAloud,
        )),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("read-aloud").is_some());
}

#[gpui::test]
fn settings_choose_the_speed_and_whether_quotes_are_read(cx: &mut TestAppContext) {
    let (store, _) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Reading), cx);
    frame(cx);
    assert!(cx.debug_bounds("read-aloud-quoted").is_some());
    assert!(cx.debug_bounds("read-aloud-speed-choice-2").is_some());
    act(
        &view,
        Action::ReadAloud(ReadAloudAction::SetQuoted(true)),
        cx,
    );
    act(
        &view,
        Action::ReadAloud(ReadAloudAction::SetSpeed(Rate::new(200))),
        cx,
    );
    store.flush();
    let saved = speech::Settings::load(&store);
    assert!(saved.quoted);
    assert_eq!(saved.rate, Rate::new(200));
}

#[gpui::test]
fn the_digest_shown_is_read_aloud(cx: &mut TestAppContext) {
    use crate::manage::categories::Category;
    use crate::manage::summarize::digest::{self as digests, Digest, Item, Link, Period};
    use crate::manage::summarize::{self as summaries, cache};
    let _serial = cache::tests::serial();
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    for (key, value) in [
        (crate::manage::local_ai::ENABLED_PREFERENCE, "true"),
        (summaries::ENABLED_PREFERENCE, "true"),
        (summaries::DIGEST_PREFERENCE, "true"),
    ] {
        store.set_preference(key, value).unwrap();
    }
    let item = |text: &str| Item {
        text: text.into(),
        link: Link {
            account: a.id.clone(),
            id: "x".into(),
        },
        vip: false,
        written: true,
    };
    let today = chrono::Local::now().date_naive();
    digests::keep(
        &store,
        &Digest {
            scope: String::new(),
            day: today.pred_opt().unwrap(),
            period: Period::Yesterday,
            built: chrono::Utc::now().timestamp(),
            until: chrono::Utc::now().timestamp(),
            overview: "A quiet day with one question.".into(),
            needs_you: vec![item("Answer Ana about the plans.")],
            primary: vec![item("Ana proposes plans.")],
            more_primary: 2,
            transactions: Vec::new(),
            finance: Vec::new(),
            travel: Vec::new(),
            counts: vec![(Category::Promotions, 4)],
            written_by: None,
            complete: true,
            memory_only: false,
        },
    )
    .unwrap();
    let (view, cx) = open(store, cx);
    act(&view, Action::OpenSummary(a.id.clone()), cx);
    act(&view, Action::SummaryDigest(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("digest-read-aloud").is_some());
    let texts = view.read_with(cx, |this, _| {
        let (_, script) = this.digest_script().expect("a digest is shown");
        script
            .utterances
            .into_iter()
            .map(|u| u.text)
            .collect::<Vec<_>>()
    });
    assert!(texts[0].starts_with("Daily digest, "), "{texts:?}");
    for line in [
        "A quiet day with one question.",
        "Needs you",
        "Answer Ana about the plans.",
        "Ana proposes plans.",
    ] {
        assert!(texts.iter().any(|t| t == line), "{line}: {texts:?}");
    }
    assert!(texts.iter().any(|t| t.contains('4')), "{texts:?}");

    // The shortcut reads the digest page shown.
    act(&view, Action::ReadAloud(ReadAloudAction::Toggle), cx);
    status_until(&view, cx, |s| s.state == State::Playing);
    view.read_with(cx, |this, _| {
        assert!(matches!(this.read_aloud.source, Some(Source::Digest(_))));
    });
}
