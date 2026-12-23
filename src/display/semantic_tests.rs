//! Searching by meaning in the app: Settings → Local AI → Search by
//! meaning (under Local AI's switch, its model deleted and every vector
//! forgotten when turned off), and mail found by meaning listed with what
//! the words find, noted under the search field. A stand-in model file is
//! placed where installing puts it (tests don't download), so no model
//! runs: what it would find is handed to the list.
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::{local_ai, semantic};
use std::prelude::v1::test;

/// A store with one account whose inbox has an airline's booking, an
/// invoice and a lunch.
fn mailbox() -> (Arc<Store>, Vec<Mail>) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "ana@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |n: u32, subject: &str, body: &str| Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "news@example.net".into(),
        subject: subject.into(),
        snippet: body.into(),
        body: body.into(),
        date: chrono::Utc::now().timestamp() - i64::from(n) * 3600,
        message_id: format!("<{n}@example.net>"),
        ..Mail::default()
    };
    let mails = vec![
        mail(
            1,
            "Your booking is confirmed",
            "LH 1172 departs 07:25, gate B12.",
        ),
        mail(2, "Invoice October", "Payment due within 30 days."),
        mail(3, "Lunch", "Ramen on Friday?"),
    ];
    store.save_messages(&mails).unwrap();
    (store, mails)
}

/// A stand-in for the search model, where installing puts it.
fn place_model(store: &Store) {
    let dir = local_ai::models_dir(store);
    crate::sys::fs::create_dir_all(&dir).unwrap();
    crate::sys::fs::write(dir.join(local_ai::SEARCH.file), b"not the model").unwrap();
}

#[gpui::test]
fn search_by_meaning_is_a_local_ai_feature_and_forgets_everything_when_off(
    cx: &mut TestAppContext,
) {
    if !semantic::AVAILABLE {
        return;
    }
    let (store, mails) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-ai-semantic").is_some());
    // It needs Local AI on first.
    act(&view, Action::SetSemanticSearch(true), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.semantic.on && !this.semantic.busy)
    });
    act(&view, Action::SetLocalAi(true), cx);
    // The model here already: nothing is downloaded, and the vectors are
    // made in the background (this stand-in doesn't load, which it says).
    place_model(&store);
    act(&view, Action::SetSemanticSearch(true), cx);
    view.read_with(cx, |this, _| {
        assert!(this.semantic.on && !this.semantic.busy);
        assert!(this.semantic_ready());
    });
    assert_eq!(
        store.preference(local_ai::SEMANTIC_PREFERENCE).as_deref(),
        Some("true")
    );
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        let error = this.semantic.error.clone().unwrap_or_default();
        assert!(error.contains("search model"), "{error}");
    });
    assert!(cx.debug_bounds("local-ai-semantic-status").is_some());
    // Vectors made before: turned off, they go with the model.
    store
        .save_vectors(semantic::MODEL, &[(mails[0].id.clone(), vec![0; 8])])
        .unwrap();
    assert_eq!(store.vector_counts(semantic::MODEL).unwrap().0, 1);
    act(&view, Action::SetSemanticSearch(false), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(!this.semantic.on && !this.semantic_ready())
    });
    assert!(!local_ai::SEARCH.is_installed(&store));
    assert_eq!(store.vector_counts(semantic::MODEL).unwrap().0, 0);
    assert_eq!(
        store.preference(local_ai::SEMANTIC_PREFERENCE).as_deref(),
        Some("false")
    );
    // Turning Local AI off turns it off too.
    place_model(&store);
    act(&view, Action::SetSemanticSearch(true), cx);
    act(&view, Action::SetLocalAi(false), cx);
    view.read_with(cx, |this, _| assert!(!this.semantic.on));
    assert!(!local_ai::SEARCH.is_installed(&store));
}

#[gpui::test]
fn mail_found_by_meaning_is_listed_with_what_the_words_find(cx: &mut TestAppContext) {
    let (store, mails) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    act(&view, Action::SearchFor("flight confirmation".into()), cx);
    cx.run_until_parked();
    let booking = mails[0].id.clone();
    view.update(cx, |this, cx| {
        // Off: nothing is asked by meaning, and the words find nothing.
        let search = crate::manage::search::Search::parse("flight confirmation");
        assert!(this.semantic_ask(&search).is_none());
        assert!(this.visible.is_empty());
        // What the model would find, with what the words found.
        let (query, hits) = this.body_matches.clone().unwrap();
        let mut hits = hits.as_deref().cloned().unwrap_or_default();
        hits.add_similar([booking.clone()]);
        this.body_matches = Some((query, Some(Arc::new(hits))));
        this.filter(cx);
        let listed: Vec<&str> = this
            .visible
            .iter()
            .map(|&i| this.messages[i].id.as_str())
            .collect();
        assert_eq!(listed, [booking.as_str()]);
    });
    frame(cx);
    assert!(cx.debug_bounds("search-by-meaning").is_some());
    // An operator the booking doesn't match still leaves it out.
    view.update(cx, |this, cx| {
        let search = crate::manage::search::Search::parse("flight confirmation is:starred");
        let hits = this.body_matches.clone().unwrap().1.unwrap();
        assert!(!search.matches_with_text(&this.messages[0], Some(&hits)));
        // On, with its model: the search's words are asked about among
        // the mail listed.
        if semantic::AVAILABLE {
            this.local_ai = true;
            this.semantic.on = true;
            place_model(&this.backend.store);
            let ask = this.semantic_ask(&crate::manage::search::Search::parse("flight from:news"));
            assert!(ask.is_some());
            // Only operators, or too few letters: nothing to ask.
            assert!(
                this.semantic_ask(&crate::manage::search::Search::parse("from:news"))
                    .is_none()
            );
            assert!(
                this.semantic_ask(&crate::manage::search::Search::parse("ab"))
                    .is_none()
            );
        }
        cx.notify();
    });
}
