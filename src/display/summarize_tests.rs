//! Summaries in the reader, and Settings → Local AI → Summaries. No model
//! runs here: Picacho's own is a placeholder file where installing puts it
//! (`plan` only looks for it), and summaries come from the cache, as kept
//! ones do.
use super::summarize::{Shown, State, SummaryAction};
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::local_ai;
use crate::manage::summarize::sources::keep_in_memory;
use crate::manage::summarize::{self as summaries, Kind, Service, ahead, cache, text};
use crate::manage::translate;
use std::prelude::v1::test;

/// Mail long enough to summarize (well over `text::MIN_WORDS`).
fn long_body() -> String {
    let sentences = [
        "Hi team, I'd like to settle the plans for our offsite before the end of the month.",
        "The venue in the hills can take all of us from the twelfth to the fourteenth of March.",
        "It has meeting rooms, a kitchen we can use ourselves, and trails for the afternoons.",
        "The cost per person is lower than last year's, as the venue offered a winter rate.",
        "We still need someone to look after transport from the station to the venue.",
        "Please tell me by Friday whether you can come, and whether you have dietary needs.",
        "I also want two volunteers to plan the Thursday workshop on next year's roadmap.",
        "If the dates don't work for you, say so soon, so we can look at the week after.",
    ];
    let mut body = String::new();
    for round in 0..3 {
        for s in sentences {
            body.push_str(s);
            body.push(' ');
        }
        if round < 2 {
            body.push_str("\n\n");
        }
    }
    body.push_str("\n\nThanks,\nAna");
    body
}

/// A store with one account: a long message and a short reply to it (one
/// conversation), and a short message on its own.
fn mailbox() -> (Arc<Store>, String, String, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let now = chrono::Utc::now().timestamp();
    let mail = |n: u32, subject: &str, body: &str, age: i64| Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.clone(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "ana@example.com".into(),
        sender: "Ana".into(),
        to: "work@example.com".into(),
        subject: subject.into(),
        snippet: body.chars().take(80).collect(),
        body: Some(body.into()),
        date: now - age,
        message_id: format!("<{n}@example.com>"),
        ..Mail::default()
    };
    let long = mail(1, "Plans for the offsite", &long_body(), 3600);
    let reply = mail(
        2,
        "Re: Plans for the offsite",
        "Sounds good, I'll be there.",
        600,
    );
    let short = mail(3, "Lunch?", "Lunch at noon?", 60);
    let ids = (long.id.clone(), reply.id.clone(), short.id.clone());
    store.save_messages(&[long, reply, short]).unwrap();
    (store, ids.0, ids.1, ids.2)
}

/// Turns Local AI and summaries on, in English, as Settings leaves them.
fn turn_on(store: &Store) {
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(summaries::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(translate::TARGET_PREFERENCE, "en")
        .unwrap();
}

/// Puts a file where Picacho's own model is kept, as installing leaves it.
/// It isn't the model: asking it fails.
fn place_model(store: &Store) -> std::path::PathBuf {
    let path = local_ai::models_dir(store).join(local_ai::SUMMARIES.file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"GGUF").unwrap();
    path
}

/// Whether Picacho's own model is the only service here: the build has it,
/// and the system has none the tests can't control (none on Linux or
/// Windows, or outside a Mac app's bundle).
fn only_local(store: &Store) -> bool {
    summaries::services(store) == [Service::Local]
}

/// Keeps `text` as the summary of message `id`, as writing one would.
fn keep(store: &Store, id: &str, text: &str) {
    let m = store.message(id).unwrap().unwrap();
    let subject = cache::Subject::message(&m);
    let prepared = text::message(&m).unwrap();
    let key = cache::Key::new(
        &subject,
        Service::Local,
        &summaries::model_version(Service::Local),
        "en",
    );
    cache::put(
        store,
        &subject,
        &key,
        &cache::fingerprint(&prepared),
        Service::Local,
        text,
        false,
    )
    .unwrap();
}

fn shown(view: &Entity<MailApp>, id: &str, cx: &mut VisualTestContext) -> Option<Shown> {
    view.read_with(cx, |this, _| this.summarizing.messages.get(id).cloned())
}

/// Opens message `id` and lets the reader find out about its summary.
fn select(view: &Entity<MailApp>, id: &str, cx: &mut VisualTestContext) {
    act(view, Action::Select(id.to_owned()), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
}

fn labels(entries: Vec<Entry>) -> Vec<String> {
    entries
        .into_iter()
        .filter_map(|e| match e {
            Entry::Item { label, .. } => Some(label.to_string()),
            Entry::Separator => None,
        })
        .collect()
}

#[gpui::test]
fn summaries_are_off_by_default(cx: &mut TestAppContext) {
    let (store, long, _, _) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(!this.summarizing.on));
    select(&view, &long, cx);
    assert!(cx.debug_bounds("summary-banner").is_none());
    assert!(shown(&view, &long, cx).is_none());
    view.read_with(cx, |this, _| {
        let m = this.messages.iter().find(|m| m.id == long).unwrap();
        assert!(this.summary_entries(m).is_empty());
    });
    // Summaries need Local AI on first.
    act(&view, Action::Summary(SummaryAction::SetOn(true)), cx);
    view.read_with(cx, |this, _| assert!(!this.summarizing.on));
    assert!(!summaries::enabled(&store));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("summarize").is_some());
    // The rest shows once they're on.
    assert!(cx.debug_bounds("summarize-who").is_none());
    assert!(cx.debug_bounds("summarize-digest").is_none());
}

#[gpui::test]
fn long_mail_offers_summarize_and_conversations_catch_me_up(cx: &mut TestAppContext) {
    let (store, long, reply, short) = mailbox();
    turn_on(&store);
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(this.summarizing.on));

    // Long, and in a conversation: both.
    select(&view, &long, cx);
    let entry = shown(&view, &long, cx).unwrap();
    assert!(entry.long, "{entry:?}");
    assert!(matches!(entry.state, State::Offered), "{entry:?}");
    assert!(cx.debug_bounds("summary-banner").is_some());
    assert!(cx.debug_bounds("summarize-message").is_some());
    assert!(cx.debug_bounds("summarize-thread").is_some());

    // A short reply in it: Catch Me Up alone.
    select(&view, &reply, cx);
    let entry = shown(&view, &reply, cx).unwrap();
    assert!(!entry.long);
    assert!(cx.debug_bounds("summary-banner").is_some());
    assert!(cx.debug_bounds("summarize-message").is_none());
    assert!(cx.debug_bounds("summarize-thread").is_some());

    // Short, and alone: nothing to offer.
    select(&view, &short, cx);
    assert!(!shown(&view, &short, cx).unwrap().long);
    assert!(cx.debug_bounds("summary-banner").is_none());

    // A message's menu offers them too.
    view.read_with(cx, |this, _| {
        let entries = |id: &str| {
            let m = this.messages.iter().find(|m| m.id == id).unwrap();
            labels(this.summary_entries(m))
        };
        assert_eq!(
            entries(&long),
            [t!("summarize-summarize"), t!("summarize-catch-me-up")]
        );
        assert_eq!(entries(&short), [t!("summarize-summarize")]);
    });
}

#[gpui::test]
fn a_kept_summary_shows_at_once_labelled_as_one(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, long, _, _) = mailbox();
    turn_on(&store);
    if !only_local(&store) {
        return;
    }
    place_model(&store);
    keep(
        &store,
        &long,
        "- Ana proposes the offsite on 12–14 March.\n- She asks for answers by Friday.",
    );
    let (view, cx) = open(store.clone(), cx);
    select(&view, &long, cx);
    match shown(&view, &long, cx).map(|e| e.state) {
        Some(State::Done {
            kind,
            text,
            service,
        }) => {
            assert_eq!((kind, service), (Kind::Message, Service::Local));
            assert!(text.starts_with("- Ana proposes"), "{text}");
        }
        other => panic!("{other:?}"),
    }
    assert!(cx.debug_bounds("summary-banner").is_some());
    assert!(cx.debug_bounds("summary-label").is_some());
    assert!(cx.debug_bounds("summary-text").is_some());
    // The conversation's is a link away.
    assert!(cx.debug_bounds("summarize-thread").is_some());

    // Hidden, then asked for again: the kept one, without the model.
    act(
        &view,
        Action::Summary(SummaryAction::Hide(long.clone())),
        cx,
    );
    assert!(matches!(
        shown(&view, &long, cx).unwrap().state,
        State::Offered
    ));
    frame(cx);
    assert!(cx.debug_bounds("summary-text").is_none());
    act(
        &view,
        Action::Summary(SummaryAction::Message(long.clone())),
        cx,
    );
    assert!(matches!(
        shown(&view, &long, cx).unwrap().state,
        State::Done { .. }
    ));

    // The conversation's isn't kept, and the placeholder can't write it:
    // the failure is shown, with Try Again.
    act(
        &view,
        Action::Summary(SummaryAction::Thread(long.clone())),
        cx,
    );
    frame(cx);
    match shown(&view, &long, cx).unwrap().state {
        State::Failed { kind, error } => {
            assert_eq!(kind, Kind::Thread);
            assert!(!error.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert!(cx.debug_bounds("summarize-retry").is_some());
    act(&view, Action::Summary(SummaryAction::SetOn(false)), cx);
}

#[gpui::test]
fn without_the_model_the_banner_offers_its_download(cx: &mut TestAppContext) {
    let (store, long, _, _) = mailbox();
    turn_on(&store);
    if !only_local(&store) {
        return;
    }
    let (view, cx) = open(store.clone(), cx);
    select(&view, &long, cx);
    act(
        &view,
        Action::Summary(SummaryAction::Message(long.clone())),
        cx,
    );
    frame(cx);
    match shown(&view, &long, cx).unwrap().state {
        State::Download { kind, language } => {
            assert_eq!((kind, language.as_str()), (Kind::Message, "en"));
        }
        other => panic!("{other:?}"),
    }
    assert!(cx.debug_bounds("summarize-download").is_some());
    // Settings offers it too, with its credit.
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("summarize-local").is_some());
    assert!(cx.debug_bounds("summarize-local-download").is_some());
    assert!(cx.debug_bounds("summarize-local-delete").is_none());
    view.read_with(cx, |this, _| {
        let planned = this.summarizing.planned.as_ref().unwrap();
        assert_eq!(planned.services, [Service::Local]);
        assert_eq!(
            planned.plan,
            summaries::Plan::Download(local_ai::SUMMARIES.id)
        );
    });
}

#[gpui::test]
fn a_summary_being_written_can_be_stopped(cx: &mut TestAppContext) {
    let (store, long, _, _) = mailbox();
    turn_on(&store);
    let (view, cx) = open(store.clone(), cx);
    select(&view, &long, cx);
    // Started and stopped before the job gets to run.
    let cancel = view.update_in(cx, |this, w, cx| {
        this.summary_action(SummaryAction::Message(long.clone()), w, cx);
        let cancel = match &this.summarizing.messages[&long].state {
            State::Working { kind, cancel } => {
                assert_eq!(*kind, Kind::Message);
                cancel.clone()
            }
            other => panic!("{other:?}"),
        };
        this.summary_action(SummaryAction::Stop(long.clone()), w, cx);
        cancel
    });
    assert!(cancel.load(Ordering::Relaxed));
    cx.run_until_parked();
    // What the job came to is let go.
    assert!(matches!(
        shown(&view, &long, cx).unwrap().state,
        State::Offered
    ));

    // Starting another stops the one being written.
    let first = view.update_in(cx, |this, w, cx| {
        this.summary_action(SummaryAction::Message(long.clone()), w, cx);
        let State::Working { cancel, .. } = &this.summarizing.messages[&long].state else {
            panic!()
        };
        let first = cancel.clone();
        this.summary_action(SummaryAction::Thread(long.clone()), w, cx);
        assert!(matches!(
            this.summarizing.messages[&long].state,
            State::Working {
                kind: Kind::Thread,
                ..
            }
        ));
        first
    });
    assert!(first.load(Ordering::Relaxed));
    cx.run_until_parked();
}

#[gpui::test]
fn settings_keep_the_order_and_send_the_digest_to_the_summary(cx: &mut TestAppContext) {
    let (store, _, _, _) = mailbox();
    turn_on(&store);
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("summarize-who").is_some());
    // The digest is set up in each inbox's Summary, not here.
    assert!(cx.debug_bounds("summarize-digest-where").is_some());
    assert!(cx.debug_bounds("summarize-digest").is_none());
    assert!(cx.debug_bounds("summarize-digest-schedule-0").is_none());
    assert_eq!(
        cfg!(feature = "qwen3"),
        cx.debug_bounds("summarize-local-first").is_some()
    );

    act(
        &view,
        Action::Summary(SummaryAction::SetLocalFirst(true)),
        cx,
    );
    assert!(summaries::local_first(&store));
    if cfg!(feature = "qwen3") {
        assert_eq!(summaries::services(&store).first(), Some(&Service::Local));
    }
    // Who summarizes was asked again, off the window's thread.
    view.read_with(cx, |this, _| {
        let planned = this.summarizing.planned.as_ref().unwrap();
        assert_eq!(planned.services, summaries::services(&store));
        assert_eq!(planned.language, "en");
    });
}

#[gpui::test]
fn turning_summaries_off_forgets_them_and_deletes_the_model(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, long, _, _) = mailbox();
    turn_on(&store);
    let model = place_model(&store);
    keep(&store, &long, "- Ana proposes the offsite in March.");
    assert_eq!(store.summaries_kept().unwrap(), 1);
    let (view, cx) = open(store.clone(), cx);
    select(&view, &long, cx);
    act(
        &view,
        Action::Summary(SummaryAction::AddDigestTime(String::new())),
        cx,
    );
    assert!(summaries::digest_enabled(&store));
    act(&view, Action::Summary(SummaryAction::SetOn(false)), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summarizing.on && !this.summarizing.digest);
        assert!(this.summarizing.messages.is_empty());
    });
    assert!(!summaries::enabled(&store) && !summaries::digest_enabled(&store));
    assert_eq!(store.summaries_kept().unwrap(), 0);
    assert!(!model.exists());
    frame(cx);
    assert!(cx.debug_bounds("summary-banner").is_none());

    // Turning Local AI off turns them off too.
    act(&view, Action::Summary(SummaryAction::SetOn(true)), cx);
    view.read_with(cx, |this, _| assert!(this.summarizing.on));
    act(&view, Action::SetLocalAi(false), cx);
    view.read_with(cx, |this, _| assert!(!this.summarizing.on));
    assert!(!summaries::enabled(&store));
}

#[gpui::test]
fn deleting_the_model_leaves_summaries_on(cx: &mut TestAppContext) {
    let (store, _, _, _) = mailbox();
    turn_on(&store);
    let model = place_model(&store);
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    if cfg!(feature = "qwen3") {
        assert!(cx.debug_bounds("summarize-local-delete").is_some());
    }
    act(&view, Action::Summary(SummaryAction::Delete), cx);
    assert!(!model.exists());
    view.read_with(cx, |this, _| {
        assert!(this.summarizing.on && this.summarizing.error.is_none())
    });
    assert!(summaries::enabled(&store));
    // From Local AI's list of models, too.
    let model = place_model(&store);
    act(
        &view,
        Action::DeleteModel(local_ai::SUMMARIES.id.into()),
        cx,
    );
    assert!(!model.exists());
    assert!(summaries::enabled(&store));
}

#[gpui::test]
fn encrypted_mail_is_summarized_in_memory_only(cx: &mut TestAppContext) {
    let (store, long, _, _) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| {
        let b = &this.backend;
        let plain = store.message(&long).unwrap().unwrap();
        assert!(!keep_in_memory(b, &plain, false));
        // Kept encrypted by its mailbox (Pinal's, Proton's).
        assert!(keep_in_memory(b, &plain, true));
        // Encrypted end to end, as an OpenPGP message shows before it's
        // decrypted.
        let armored = Mail {
            body: Some("-----BEGIN PGP MESSAGE-----\n\nhQEMA…\n-----END PGP MESSAGE-----".into()),
            ..plain.clone()
        };
        assert!(keep_in_memory(b, &armored, false));
    });
}

/// Keeps `text` as the summary of the conversation of messages `ids`, as
/// writing one ahead of time would.
fn keep_thread(store: &Store, ids: &[&str], text: &str) {
    let mails: Vec<Mail> = ids
        .iter()
        .map(|id| store.message(id).unwrap().unwrap())
        .collect();
    let subject = cache::Subject::thread(&mails).unwrap();
    let prepared = text::thread(&mails).unwrap();
    let key = cache::Key::new(
        &subject,
        Service::Local,
        &summaries::model_version(Service::Local),
        "en",
    );
    cache::put(
        store,
        &subject,
        &key,
        &cache::fingerprint(&prepared),
        Service::Local,
        text,
        false,
    )
    .unwrap();
}

#[gpui::test]
fn a_conversation_summarized_as_it_arrived_shows_at_once(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, long, reply, _) = mailbox();
    turn_on(&store);
    if !only_local(&store) {
        return;
    }
    place_model(&store);
    keep_thread(
        &store,
        &[&long, &reply],
        "- Ana proposes the offsite.\n- Bo will come.",
    );
    let (view, cx) = open(store.clone(), cx);
    // The short reply has no summary of its own: its conversation's shows.
    select(&view, &reply, cx);
    match shown(&view, &reply, cx).map(|e| e.state) {
        Some(State::Done { kind, text, .. }) => {
            assert_eq!(kind, Kind::Thread);
            assert!(text.starts_with("- Ana proposes"), "{text}");
        }
        other => panic!("{other:?}"),
    }
    assert!(cx.debug_bounds("summary-label").is_some());
    act(&view, Action::Summary(SummaryAction::SetOn(false)), cx);
}

#[gpui::test]
fn arriving_mail_is_noted_and_waits_for_the_persons_summary(cx: &mut TestAppContext) {
    let (store, long, reply, _) = mailbox();
    turn_on(&store);
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(this.summarizing.arrivals));
    let listed: Vec<Mail> = [&long, &reply]
        .iter()
        .map(|id| store.message(id).unwrap().unwrap())
        .collect();
    // The first check after launch notes nothing.
    view.update(cx, |this, cx| {
        let account = listed[0].account.clone();
        this.summarize_arrivals(&account, true, &listed[1..], listed.clone(), cx);
    });
    cx.run_until_parked();
    assert!(store.queued_summaries().unwrap().is_empty());
    view.update(cx, |this, cx| {
        let account = listed[0].account.clone();
        this.summarize_arrivals(&account, false, &listed[1..], listed.clone(), cx);
    });
    cx.run_until_parked();
    if summaries::ready(&store, "en").is_empty() {
        // Nothing ready to write it (nothing is downloaded for it): it waits.
        let queue = store.queued_summaries().unwrap();
        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].ids, [long.clone(), reply.clone()]);
    }
    // A summary the person asks for stops the pass writing them.
    select(&view, &long, cx);
    let pass = Arc::new(AtomicBool::new(false));
    view.update_in(cx, |this, w, cx| {
        this.summarizing.ahead = Some(pass.clone());
        this.summary_action(SummaryAction::Message(long.clone()), w, cx);
        assert!(this.summarizing.ahead.is_none());
    });
    assert!(pass.load(Ordering::Relaxed));
    cx.run_until_parked();
    // Turned off in Settings: what waited goes.
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("summarize-arrivals").is_some());
    act(
        &view,
        Action::Summary(SummaryAction::SetArrivals(false)),
        cx,
    );
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert!(!this.summarizing.arrivals));
    assert!(!ahead::enabled(&store));
    assert!(store.queued_summaries().unwrap().is_empty());
}

/// A Summary of an inbox with a long address keeps the address, and its
/// Daily digest, inside the page.
#[gpui::test]
fn a_long_address_stays_inside_the_summary(cx: &mut TestAppContext) {
    let (store, _, _, _) = mailbox();
    turn_on(&store);
    let mut account = store.accounts().unwrap()[0].clone();
    account.email = format!("{}@{}.example.com", "a".repeat(70), "b".repeat(40));
    // Named by its address, as the Summary's heading shows.
    account.name = account.email.clone();
    store.save_account(&account).unwrap();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::OpenSummary(account.id.clone()), cx);
    act(
        &view,
        Action::Summary(SummaryAction::AddDigestTime(account.id.clone())),
        cx,
    );
    for width in [1440., 700.] {
        cx.simulate_resize(size(px(width), px(1200.)));
        frame(cx);
        let page = cx.debug_bounds("summary-page").expect("the page");
        for s in [
            "summary-account",
            "summary-digest-widget",
            "summary-digest-next",
        ] {
            let b = cx.debug_bounds(s).unwrap_or_else(|| panic!("{s}"));
            assert!(
                b.left() >= page.left() && b.right() <= page.right(),
                "{width}: {s} {b:?} in {page:?}"
            );
        }
    }
}
