use super::*;
use std::sync::atomic::AtomicBool;

fn store() -> (Store, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-summarize-{}", uuid::Uuid::new_v4()));
    (Store::open(&p).unwrap(), p)
}

/// Puts a file where the summary model is kept, as an install leaves it
/// (`plan` only looks for it).
fn place_model(store: &Store) -> std::path::PathBuf {
    let path = local_ai::models_dir(store).join(local_ai::SUMMARIES.file);
    crate::sys::fs::create_dir_all(path.parent().unwrap()).unwrap();
    crate::sys::fs::write(&path, b"GGUF").unwrap();
    path
}

/// Whether this device has a system model the tests can't control (none
/// on Linux, Windows, or a test run outside a Mac app's bundle).
fn system_model() -> bool {
    system::service().is_some()
}

#[test]
fn summaries_are_off_until_local_ai_and_summaries_are_on() {
    let (store, p) = store();
    assert!(!enabled(&store) && !digest_enabled(&store) && !local_first(&store));
    store.set_preference(ENABLED_PREFERENCE, "true").unwrap();
    // Local AI's own switch is still off.
    assert!(!enabled(&store));
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    assert!(enabled(&store));
    // The digest needs its own switch, and summaries.
    assert!(!digest_enabled(&store));
    set_digest(&store, true).unwrap();
    assert!(digest_enabled(&store));
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "false")
        .unwrap();
    assert!(!enabled(&store) && !digest_enabled(&store));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_digest_cant_be_turned_on_without_summaries() {
    let (store, p) = store();
    assert!(set_digest(&store, true).is_err());
    assert_eq!(store.preference(DIGEST_PREFERENCE), None);
    // Turning it off always works.
    set_digest(&store, false).unwrap();
    assert_eq!(
        store.preference(DIGEST_PREFERENCE).as_deref(),
        Some("false")
    );
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_digest_time_is_settings_or_seven() {
    let (store, p) = store();
    assert_eq!(
        digest_time(&store),
        NaiveTime::from_hms_opt(7, 0, 0).unwrap()
    );
    set_digest_time(&store, NaiveTime::from_hms_opt(18, 30, 59).unwrap()).unwrap();
    // Kept to the minute.
    assert_eq!(
        store.preference(DIGEST_TIME_PREFERENCE).as_deref(),
        Some("18:30")
    );
    assert_eq!(
        digest_time(&store),
        NaiveTime::from_hms_opt(18, 30, 0).unwrap()
    );
    // Anything else falls back to the default.
    for bad in [
        "", "7", "25:00", "07:60", "7:5", "07:00:00", "ab:cd", "-1:00", "+7:00",
    ] {
        store.set_preference(DIGEST_TIME_PREFERENCE, bad).unwrap();
        assert_eq!(digest_time(&store), DIGEST_TIME, "{bad:?}");
    }
    store
        .set_preference(DIGEST_TIME_PREFERENCE, " 9:05 ")
        .unwrap();
    assert_eq!(
        digest_time(&store),
        NaiveTime::from_hms_opt(9, 5, 0).unwrap()
    );
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn summaries_are_in_the_readers_language() {
    let (store, p) = store();
    store
        .set_preference(translate::TARGET_PREFERENCE, "pt-BR")
        .unwrap();
    assert_eq!(language(&store), "pt");
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn picachos_own_model_is_last_unless_settings_put_it_first() {
    let (store, p) = store();
    let all = services(&store);
    let local = usize::from(cfg!(feature = "qwen3"));
    assert_eq!(all.len(), usize::from(system_model()) + local);
    if local == 0 {
        assert!(!all.contains(&Service::Local));
        return;
    }
    assert_eq!(all.last(), Some(&Service::Local));
    store
        .set_preference(LOCAL_FIRST_PREFERENCE, "true")
        .unwrap();
    assert_eq!(services(&store).first(), Some(&Service::Local));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_plan_downloads_the_model_then_uses_it() {
    if system_model() || !cfg!(feature = "qwen3") {
        return;
    }
    let (store, p) = store();
    assert_eq!(plan(&store, "en"), Plan::Download(local_ai::SUMMARIES.id));
    assert_eq!(
        local_ai::model(local_ai::SUMMARIES.id).map(|m| m.id),
        Some("summaries")
    );
    place_model(&store);
    assert_eq!(plan(&store, "en"), Plan::Ready(Service::Local));
    // A tag's base language counts.
    assert_eq!(plan(&store, "pt_BR.UTF-8"), Plan::Ready(Service::Local));
    assert_eq!(plan(&store, "zh-Hant-TW"), Plan::Ready(Service::Local));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn languages_nothing_writes_are_unavailable() {
    let (store, p) = store();
    place_model(&store);
    for language in ["", "x", "english", "12", "e\u{301}n", "en'; drop", "../.."] {
        assert_eq!(plan(&store, language), Plan::Unavailable, "{language:?}");
    }
    assert!(!local_supports("xh") && !local_supports("yo"));
    if !system_model() {
        // Qwen3 at this size doesn't write isiXhosa readably.
        assert_eq!(plan(&store, "xh"), Plan::Unavailable);
    }
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn turning_summaries_off_deletes_picachos_model() {
    let (store, p) = store();
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    set_enabled(&store, true).unwrap();
    let model = place_model(&store);
    assert!(local_ai::SUMMARIES.is_installed(&store));
    set_enabled(&store, false).unwrap();
    assert!(!enabled(&store));
    assert!(!model.exists());
    // Already gone: nothing to do.
    turn_off(&store).unwrap();
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn encrypted_mail_is_summarized_in_memory_only() {
    assert!(memory_only(Protection::Pinal, false));
    assert!(memory_only(Protection::Foreign, false));
    assert!(memory_only(Protection::None, true));
    assert!(!memory_only(Protection::None, false));
}

#[test]
fn services_have_stable_ids_and_credit_qwen() {
    for service in [Service::Apple, Service::Nano, Service::Local] {
        assert_eq!(Service::from_id(service.id()), Some(service));
    }
    assert_eq!(Service::from_id("deepl"), None);
    let credit = Service::Local.credit().unwrap();
    assert!(credit.starts_with(Service::Local.label()));
    assert!(credit.ends_with("(Alibaba, Apache 2.0)"));
    assert_eq!(Service::Apple.credit(), None);
}

/// A store with summaries on, in English.
fn enabled_store() -> (Store, std::path::PathBuf) {
    let (store, p) = store();
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    set_enabled(&store, true).unwrap();
    store
        .set_preference(translate::TARGET_PREFERENCE, "en")
        .unwrap();
    (store, p)
}

fn prepared() -> Prepared {
    Prepared {
        chunks: vec!["[Message 1 of 1]\nFrom: Ana\nDate: unknown\n\nThe invoice is paid.".into()],
        words: 200,
        left_out: 0,
    }
}

#[test]
fn nothing_is_summarized_while_summaries_are_off() {
    let (store, p) = store();
    let subject = cache::Subject::message(&cache::tests::mail("acct-1", "<off@x>", 1));
    let error = summarize(
        &store,
        &subject,
        &prepared(),
        false,
        &AtomicBool::new(false),
    );
    assert!(error.is_err() && !stopped(&error.unwrap_err()));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn without_the_model_it_asks_for_the_download() {
    if system_model() || !cfg!(feature = "qwen3") {
        return;
    }
    let (store, p) = enabled_store();
    let subject = cache::Subject::message(&cache::tests::mail("acct-1", "<dl@x>", 1));
    assert!(ready(&store, "en").is_empty());
    let error = summarize(
        &store,
        &subject,
        &prepared(),
        false,
        &AtomicBool::new(false),
    )
    .unwrap_err()
    .to_string();
    assert_eq!(error, t!("manage-summarize-download-first"));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_kept_summary_is_shown_without_asking_the_model() {
    if system_model() || !cfg!(feature = "qwen3") {
        return;
    }
    let _serial = cache::tests::serial();
    let (store, p) = enabled_store();
    // A file that isn't the model: asking it would fail.
    place_model(&store);
    assert_eq!(ready(&store, "en"), vec![Service::Local]);
    let mail = cache::tests::mail("acct-1", "<kept@x>", 1);
    let subject = cache::Subject::message(&mail);
    let prepared = prepared();
    assert_eq!(kept(&store, &subject, &prepared, false), None);
    let failed = summarize(&store, &subject, &prepared, false, &AtomicBool::new(false));
    assert!(failed.is_err());
    let key = cache::Key::new(
        &subject,
        Service::Local,
        &model_version(&store, Service::Local),
        "en",
    );
    let fingerprint = cache::fingerprint(&prepared);
    cache::put(
        &store,
        &subject,
        &key,
        &fingerprint,
        Service::Local,
        "- Paid.",
        false,
    )
    .unwrap();
    let summary = summarize(&store, &subject, &prepared, false, &AtomicBool::new(false)).unwrap();
    assert_eq!(
        summary,
        Summary {
            text: "- Paid.".into(),
            service: Service::Local,
            kept: true,
        }
    );
    assert_eq!(kept(&store, &subject, &prepared, false), Some(summary));
    // Kept on disk: encrypted mail doesn't read it.
    assert_eq!(kept(&store, &subject, &prepared, true), None);
    // Another language is another summary.
    store
        .set_preference(translate::TARGET_PREFERENCE, "de")
        .unwrap();
    assert_eq!(kept(&store, &subject, &prepared, false), None);
    // Turning summaries off forgets them all.
    turn_off(&store).unwrap();
    assert_eq!(store.summaries_kept().unwrap(), 0);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn stopping_ends_a_summary() {
    if system_model() || !cfg!(feature = "qwen3") {
        return;
    }
    let (store, p) = enabled_store();
    place_model(&store);
    let subject = cache::Subject::message(&cache::tests::mail("acct-1", "<stop@x>", 1));
    let cancel = AtomicBool::new(true);
    let error = summarize(&store, &subject, &prepared(), false, &cancel).unwrap_err();
    assert!(stopped(&error));
    assert_eq!(error.to_string(), t!("manage-summarize-stopped"));
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_model_version_names_qwens_file() {
    let (store, p) = enabled_store();
    let version = model_version(&store, Service::Local);
    assert!(version.starts_with(local_ai::SUMMARIES.file));
    assert_eq!(version.len(), local_ai::SUMMARIES.file.len() + 17);
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn gemini_nano_leaves_what_it_cant_do_to_the_next_service() {
    // Its own style, one to three bullets: the digest is Picacho's.
    assert!(Service::Nano.handles(Kind::Message, Some("en"), "en"));
    assert!(Service::Nano.handles(Kind::Thread, Some("ja"), "ja"));
    assert!(!Service::Nano.handles(Kind::Digest, Some("en"), "en"));
    // It reads and writes one language, and only three.
    assert!(!Service::Nano.handles(Kind::Message, Some("de"), "en"));
    assert!(!Service::Nano.handles(Kind::Message, None, "en"));
    assert!(!Service::Nano.handles(Kind::Message, Some("de"), "de"));
    // Apple's model and Qwen3 follow Picacho's instructions.
    for service in [Service::Apple, Service::Local] {
        for kind in [Kind::Message, Kind::Thread, Kind::Digest] {
            assert!(service.handles(kind, None, "de"));
            assert!(service.handles(kind, Some("fr"), "de"));
        }
    }
}

#[test]
fn a_summary_in_another_language_fails() {
    let english = "- The invoice for March has not arrived yet.\n- Anna is asked to check \
        whether it was sent, by Friday, for the accounts.";
    let german = "- Die Rechnung für März ist noch nicht angekommen.\n- Anna soll bis Freitag \
        nachsehen, ob sie verschickt wurde.";
    assert!(written_in(english, "en"));
    assert!(!written_in(german, "en"));
    assert!(written_in(german, "de"));
    // Too short to tell counts as written in it.
    assert!(written_in("- OK.", "ja"));
}

/// A thread in three chunks, as `text::thread` leaves a long one.
fn three_chunks() -> Prepared {
    Prepared {
        chunks: (1..=3)
            .map(|n| {
                format!("[Message {n} of 3]\nFrom: Ana\nDate: unknown\n\nPart {n} of the plan.")
            })
            .collect(),
        words: 900,
        left_out: 0,
    }
}

/// What a stand-in model was asked: "chunk 2", "combine", "whole".
fn asked_for(request: &Request) -> String {
    match request {
        Request::Whole(_) => "whole".into(),
        Request::Chunk { part, .. } => format!("chunk {part}"),
        Request::Combine(_) => "combine".into(),
    }
}

#[test]
fn a_thread_stopped_part_way_goes_on_from_the_next_chunk() {
    let _serial = cache::tests::serial();
    for memory_only in [false, true] {
        cache::forget_memory();
        let (store, p) = enabled_store();
        let mail = cache::tests::mail("acct-1", "<resume@x>", 1);
        let subject = cache::Subject::thread(std::slice::from_ref(&mail)).unwrap();
        let resume = Resume {
            store: &store,
            subject: &subject,
            service: Service::Local,
            version: "v1",
            language: "en",
            memory_only,
        };
        let prepared = three_chunks();
        let cancel = AtomicBool::new(false);
        // The system's time runs out during the second chunk.
        let mut asked = Vec::new();
        let first = resumable(&resume, &prepared, &cancel, |request| {
            asked.push(asked_for(&request));
            match request {
                Request::Chunk { part: 2, .. } => Err(Stopped.into()),
                _ => Ok("- Done <b>so far</b>, see https://example.org".into()),
            }
        });
        assert!(stopped(&first.unwrap_err()));
        assert_eq!(asked, ["chunk 1", "chunk 2"]);
        // On disk only where the mail may be.
        assert_eq!(store.summaries_kept().unwrap(), u64::from(!memory_only));
        // The next pass asks for what's left only, the first chunk's kept
        // summary (display text already) standing in for it.
        let mut asked = Vec::new();
        let mut combined = String::new();
        let summary = resumable(&resume, &prepared, &cancel, |request| {
            asked.push(asked_for(&request));
            if let Request::Combine(parts) = request {
                combined = parts.to_owned();
            }
            Ok("- The plan, in three parts.".into())
        })
        .unwrap();
        assert_eq!(asked, ["chunk 2", "chunk 3", "combine"]);
        assert!(combined.contains("- Done so far, see"), "{combined}");
        assert!(!combined.contains("example.org") && !combined.contains("<b>"));
        assert_eq!(summary, "- The plan, in three parts.");
        // Written: the chunks' summaries are forgotten.
        assert_eq!(store.summaries_kept().unwrap(), 0);
        assert_eq!(cache::remembered(), 0);
        let mut asked = Vec::new();
        resumable(&resume, &prepared, &cancel, |request| {
            asked.push(asked_for(&request));
            Ok("- Again.".into())
        })
        .unwrap();
        assert_eq!(asked, ["chunk 1", "chunk 2", "chunk 3", "combine"]);
        drop(store);
        crate::sys::fs::remove_dir_all(p).unwrap();
    }
    cache::forget_memory();
}

#[test]
fn a_failure_other_than_stopping_forgets_the_chunks() {
    let _serial = cache::tests::serial();
    let (store, p) = enabled_store();
    let mail = cache::tests::mail("acct-1", "<fail@x>", 1);
    let subject = cache::Subject::thread(std::slice::from_ref(&mail)).unwrap();
    let resume = Resume {
        store: &store,
        subject: &subject,
        service: Service::Local,
        version: "v1",
        language: "en",
        memory_only: false,
    };
    let failed = resumable(
        &resume,
        &three_chunks(),
        &AtomicBool::new(false),
        |request| match request {
            Request::Chunk { part: 3, .. } => Err(anyhow::anyhow!("refused")),
            _ => Ok("- Part.".into()),
        },
    );
    assert!(!stopped(&failed.unwrap_err()));
    assert_eq!(store.summaries_kept().unwrap(), 0);
    // An empty answer is a failure too.
    let empty = resumable(&resume, &prepared(), &AtomicBool::new(false), |_| {
        Ok("<p></p>".into())
    });
    assert!(empty.is_err());
    drop(store);
    crate::sys::fs::remove_dir_all(p).unwrap();
}
