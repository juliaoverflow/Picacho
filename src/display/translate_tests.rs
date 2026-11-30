//! Translating mail in the reader. Services elsewhere aren't reached in
//! tests; Picacho's own German → English model is used where it has been
//! packed here (models/translation/tool), copied in as installing would.
use super::tests::{act, frame, open, store};
use super::translate::Translation;
use super::*;
use crate::manage::translate;
use std::prelude::v1::test;

const GERMAN: &str = "Hallo Julia,\n\nvielen Dank für deine schnelle Antwort. Ich wollte nur kurz \
bestätigen, dass wir uns am Donnerstag um 15 Uhr im Büro treffen.\n\nLiebe Grüße\nThomas";

/// A store with one account whose inbox has a German and an English message.
fn mailbox() -> (Arc<Store>, String, String) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.name = "Work".into();
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let mail = |n: u32, subject: &str, body: &str| Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.clone(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "thomas@example.de".into(),
        sender: "Thomas".into(),
        to: "work@example.com".into(),
        subject: subject.into(),
        snippet: body.replace('\n', " "),
        body: Some(body.into()),
        date: chrono::Utc::now().timestamp() - i64::from(n) * 60,
        message_id: format!("<{n}@example.de>"),
        ..Mail::default()
    };
    let german = mail(1, "Unser Termin am Donnerstag", GERMAN);
    let english = mail(
        2,
        "Our meeting on Thursday",
        "Hi Julia,\n\nthanks for the quick answer. I just wanted to confirm that we're meeting \
         at the office on Thursday at 3 pm.\n\nBest,\nTom",
    );
    let ids = (german.id.clone(), english.id.clone());
    store.save_messages(&[german, english]).unwrap();
    (store, ids.0, ids.1)
}

fn state(view: &Entity<MailApp>, id: &str, cx: &mut VisualTestContext) -> Option<Translation> {
    view.read_with(cx, |this, _| this.translating.messages.get(id).cloned())
}

#[gpui::test]
fn translation_is_off_by_default(cx: &mut TestAppContext) {
    let (store, german, _) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(!this.translating.on));
    act(&view, Action::Select(german.clone()), cx);
    frame(cx);
    assert!(cx.debug_bounds("translation-banner").is_none());
    assert!(state(&view, &german, cx).is_none());
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Translation), cx);
    frame(cx);
    assert!(cx.debug_bounds("translate").is_some());
    // The rest shows once it's on.
    assert!(cx.debug_bounds("translate-own-models").is_none());
}

#[gpui::test]
fn a_message_in_another_language_is_offered_and_translated(cx: &mut TestAppContext) {
    let (store, german, english) = mailbox();
    store
        .set_preference(translate::TARGET_PREFERENCE, "en")
        .unwrap();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::SetTranslation(true), cx);
    assert_eq!(
        store.preference(translate::ENABLED_PREFERENCE).as_deref(),
        Some("true")
    );

    // English is read as it is.
    act(&view, Action::Select(english.clone()), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    assert!(matches!(
        state(&view, &english, cx),
        Some(Translation::Read)
    ));
    assert!(cx.debug_bounds("translation-banner").is_none());

    // German is offered.
    act(&view, Action::Select(german.clone()), cx);
    frame(cx);
    cx.run_until_parked();
    frame(cx);
    assert!(
        matches!(state(&view, &german, cx), Some(Translation::Offered { ref language }) if language == "de"),
        "{:?}",
        state(&view, &german, cx)
    );
    assert!(cx.debug_bounds("translation-banner").is_some());
    assert!(cx.debug_bounds("translate-message").is_some());

    // Picacho's own model, where packed here, copied in as installing does.
    #[cfg(feature = "envoy")]
    let installed = {
        use crate::manage::local_ai;
        local_ai::marian::route("de", "en").is_some_and(|route| {
            let model = route[0].model;
            let packed = local_ai::local_dir(model).join(model.file);
            packed.exists() && {
                let received = std::sync::atomic::AtomicU64::new(0);
                model.install(&store, &received).is_ok()
            }
        })
    };
    #[cfg(not(feature = "envoy"))]
    let installed = false;
    if installed {
        store
            .set_preference(translate::OWN_MODELS_PREFERENCE, "true")
            .unwrap();
    }

    act(&view, Action::Translate(german.clone()), cx);
    cx.run_until_parked();
    frame(cx);
    match state(&view, &german, cx) {
        Some(Translation::Done {
            service,
            subject,
            body,
            ..
        }) => {
            assert!(installed);
            assert_eq!(service, translate::Service::Envoy);
            assert!(subject.to_lowercase().contains("thursday"), "{subject}");
            let body = body.unwrap();
            assert!(body.contains("Thank you for your quick answer"), "{body}");
            view.read_with(cx, |this, _| {
                let m = this.messages.iter().find(|m| m.id == german).unwrap();
                assert_eq!(this.translated_subject(m).as_deref(), Some(&*subject));
                assert!(
                    this.plain_body(m)
                        .0
                        .contains("Thank you for your quick answer")
                );
            });
            // The original, and back.
            act(
                &view,
                Action::ShowTranslationOriginal(german.clone(), true),
                cx,
            );
            view.read_with(cx, |this, _| {
                let m = this.messages.iter().find(|m| m.id == german).unwrap();
                assert!(this.translated_subject(m).is_none());
                assert!(this.plain_body(m).0.contains("vielen Dank"));
            });
            act(
                &view,
                Action::ShowTranslationOriginal(german.clone(), false),
                cx,
            );
            view.read_with(cx, |this, _| {
                let m = this.messages.iter().find(|m| m.id == german).unwrap();
                assert!(this.translated_subject(m).is_some());
            });
        }
        // Without the model: offered for download (or, with a service's
        // key in this environment, asking to send it there), never sent.
        Some(
            Translation::Download { .. }
            | Translation::Consent { .. }
            | Translation::Unavailable { .. },
        ) => {
            assert!(!installed);
            assert!(cx.debug_bounds("translation-banner").is_some());
        }
        other => panic!("{other:?}"),
    }

    // Never translating German forgets the offer.
    act(&view, Action::TranslateNever("de".into(), true), cx);
    assert_eq!(translate::never(&store), ["de"]);
    // Turning Translation off forgets every translation and deletes the models.
    act(&view, Action::SetTranslation(false), cx);
    view.read_with(cx, |this, _| assert!(this.translating.messages.is_empty()));
    assert!(!crate::manage::local_ai::translation_dir(&store).exists());
}

#[gpui::test]
fn the_settings_page_lists_who_translates(cx: &mut TestAppContext) {
    let (store, _, _) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::SetTranslation(true), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Translation), cx);
    frame(cx);
    #[cfg(feature = "envoy")]
    {
        assert!(cx.debug_bounds("translate-own-models").is_some());
        assert!(cx.debug_bounds("translate-service-envoy").is_some());
    }
    assert!(cx.debug_bounds("translate-always-add").is_some());
    assert!(cx.debug_bounds("translate-never-add").is_some());
    // Choosing the language translated into, and back to the system's.
    act(&view, Action::SetTranslationTarget("de".into()), cx);
    assert_eq!(translate::target(&store), "de");
    act(&view, Action::SetTranslationTarget(String::new()), cx);
    assert_eq!(
        store.preference(translate::TARGET_PREFERENCE).as_deref(),
        Some("")
    );
    // Local AI points to it.
    act(&view, Action::SettingsPage(Page::LocalAi), cx);
    frame(cx);
    assert!(cx.debug_bounds("local-ai-translation").is_some());
    act(&view, Action::SetTranslationOwnModels(true), cx);
    assert_eq!(
        store
            .preference(translate::OWN_MODELS_PREFERENCE)
            .as_deref(),
        Some("true")
    );
}

/// Settings → Translation lists each language Picacho's own models
/// translate into the person's, to download or delete one by one.
#[cfg(feature = "envoy")]
#[gpui::test]
fn languages_are_downloaded_and_deleted_one_by_one(cx: &mut TestAppContext) {
    use crate::manage::local_ai::{self, marian};
    let (store, _, _) = mailbox();
    store
        .set_preference(translate::TARGET_PREFERENCE, "en")
        .unwrap();
    let (view, cx) = open(store.clone(), cx);
    act(&view, Action::SetTranslation(true), cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Translation), cx);
    frame(cx);
    // Nothing downloaded: Download a Language offers them all.
    assert!(cx.debug_bounds("translate-download-language").is_some());
    assert!(cx.debug_bounds("translate-language-de").is_none());
    assert!(cx.debug_bounds("translate-target").is_some());
    let model = marian::route("de", "en").unwrap()[0].model;
    if !local_ai::local_dir(model).join(model.file).exists() {
        return;
    }
    act(&view, Action::DownloadTranslationLanguage("de".into()), cx);
    view.read_with(cx, |this, _| {
        assert!(this.translating.downloading.is_none());
        assert_eq!(this.translating.error, None);
    });
    assert!(model.is_installed(&store));
    frame(cx);
    assert!(cx.debug_bounds("translate-language-de").is_some());
    assert!(cx.debug_bounds("translate-delete-de").is_some());
    act(&view, Action::DeleteTranslationLanguage("de".into()), cx);
    assert!(!model.is_installed(&store));
}
