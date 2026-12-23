//! Summaries written as mail arrives. No model runs: `drain` is given a
//! stand-in that says what it was asked to summarize.
use super::*;
use crate::manage::local_ai;
use crate::manage::model::Provider;
use crate::manage::summarize::{self as summaries, Kind, Service, Stopped};
use crate::manage::translate;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

fn backend() -> (Arc<Backend>, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-summary-ahead-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    (Arc::new(Backend::new(store)), p)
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

fn account(store: &Store, provider: Provider) -> Account {
    let mut a = Account::new(provider);
    a.email = format!("{}@example.com", provider_name(provider));
    store.save_account(&a).unwrap();
    a
}

fn provider_name(provider: Provider) -> &'static str {
    match provider {
        Provider::Proton => "proton",
        _ => "work",
    }
}

/// Text long enough to summarize (well over `text::MIN_WORDS`), about
/// `topic`.
fn long(topic: &str) -> String {
    (0..40)
        .map(|n| format!("Point {n} about the {topic} needs an answer from the team this week."))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Message `n` of account `a`, `age` seconds old.
fn mail(
    a: &Account,
    n: u32,
    subject: &str,
    references: &str,
    body: Option<&str>,
    age: i64,
) -> Mail {
    let mut m = Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "Ana <ana@example.org>".into(),
        sender: "Ana".into(),
        subject: subject.into(),
        body: body.map(String::from).into(),
        unread: true,
        date: chrono::Utc::now().timestamp() - age,
        message_id: format!("<{n}@example.org>"),
        ..Default::default()
    };
    m.set_references(references);
    m
}

/// What the stand-in was asked: each summary's kind, whether it stays in
/// memory, and its id.
type Asked = Vec<(Kind, bool, String)>;

/// A stand-in for the model that writes "- Summary." for everything.
fn stand_in(
    asked: &mut Asked,
) -> impl FnMut(&Subject, &Prepared, bool, &AtomicBool) -> Result<Summary> + '_ {
    move |subject, _, memory_only, _| {
        asked.push((subject.kind(), memory_only, format!("{subject:?}")));
        Ok(Summary {
            text: "- Summary.".into(),
            service: Service::Local,
            kept: false,
        })
    }
}

fn queued(store: &Store) -> Vec<QueuedSummary> {
    store.queued_summaries().unwrap()
}

#[test]
fn nothing_is_noted_while_summaries_or_arrivals_are_off() {
    let (b, p) = backend();
    let a = account(&b.store, Provider::Imap);
    let m = mail(&a, 1, "Plans", "", Some(&long("offsite")), 60);
    let listed = [m];
    assert_eq!(
        note(
            &b.store,
            &a,
            &[&listed[0]],
            &crate::manage::model::refs(&listed)
        ),
        0
    );
    turn_on(&b.store);
    assert!(enabled(&b.store));
    set_enabled(&b.store, false).unwrap();
    assert!(!enabled(&b.store));
    assert_eq!(
        note(
            &b.store,
            &a,
            &[&listed[0]],
            &crate::manage::model::refs(&listed)
        ),
        0
    );
    assert!(queued(&b.store).is_empty());
    // On with summaries unless turned off.
    set_enabled(&b.store, true).unwrap();
    assert_eq!(
        note(
            &b.store,
            &a,
            &[&listed[0]],
            &crate::manage::model::refs(&listed)
        ),
        1
    );
    // Turned off, what waited goes.
    set_enabled(&b.store, false).unwrap();
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn arrivals_are_noted_by_thread_newest_first() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let first = mail(&a, 1, "Plans", "", Some(&long("offsite")), 3600);
    let reply = mail(&a, 2, "Re: Plans", "<1@example.org>", Some("Sure."), 600);
    let lone = mail(&a, 3, "Invoice", "", Some(&long("invoice")), 60);
    let listed = vec![lone.clone(), reply.clone(), first.clone()];
    // Both messages of one thread arrived: one thread.
    let arrived: Vec<&Mail> = listed.iter().collect();
    assert_eq!(
        note(&b.store, &a, &arrived, &crate::manage::model::refs(&listed)),
        2
    );
    let waiting = queued(&b.store);
    assert_eq!(waiting.len(), 2);
    // The newest thread is taken first.
    assert_eq!(waiting[0].ids, std::slice::from_ref(&lone.id));
    assert_eq!(waiting[1].ids, [first.id.clone(), reply.id.clone()]);
    assert!(waiting.iter().all(|q| q.account == a.id && q.tries == 0));
    assert_eq!(
        waiting[1].key,
        thread_key(&[&first, &reply]).unwrap(),
        "named by its first message"
    );
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn a_thread_with_a_new_message_waits_as_it_is_now() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let first = mail(&a, 1, "Plans", "", Some(&long("offsite")), 3600);
    let listed = vec![first.clone()];
    note(
        &b.store,
        &a,
        &[&listed[0]],
        &crate::manage::model::refs(&listed),
    );
    let before = queued(&b.store).remove(0);
    assert!(
        b.store
            .summary_failed(&before.key, before.noted, MAX_TRIES)
            .unwrap()
    );
    assert_eq!(queued(&b.store)[0].tries, 1);
    let reply = mail(
        &a,
        2,
        "Re: Plans",
        "<1@example.org>",
        Some(&long("reply")),
        60,
    );
    let listed = vec![reply.clone(), first.clone()];
    note(
        &b.store,
        &a,
        &[&listed[0]],
        &crate::manage::model::refs(&listed),
    );
    let waiting = queued(&b.store);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].key, before.key);
    assert_eq!(waiting[0].ids, [first.id, reply.id]);
    // Its failures are forgotten, and settling the old note leaves it.
    assert_eq!(waiting[0].tries, 0);
    b.store.unqueue_summary(&before.key, before.noted).unwrap();
    assert_eq!(queued(&b.store).len(), 1);
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn server_thread_ids_name_a_thread() {
    let a = Account::new(Provider::Imap);
    let mut x = mail(&a, 1, "Plans", "", None, 60);
    let y = mail(&a, 2, "Re: Plans", "", None, 30);
    assert!(
        thread_key(&[&x, &y])
            .unwrap()
            .ends_with("\nm:<1@example.org>")
    );
    x.set_thread_id("T9");
    assert!(thread_key(&[&y, &x]).unwrap().ends_with("\nt:T9"));
    assert!(thread_key(&[]).is_none());
}

#[test]
fn a_pass_writes_the_newest_threads_up_to_its_limit() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let listed: Vec<Mail> = (1..=3)
        .map(|n| {
            mail(
                &a,
                n,
                &format!("Topic {n}"),
                "",
                Some(&long(&format!("topic {n}"))),
                600 - i64::from(n),
            )
        })
        .collect();
    b.store.save_messages(&listed).unwrap();
    let arrived: Vec<&Mail> = listed.iter().collect();
    note(&b.store, &a, &arrived, &crate::manage::model::refs(&listed));
    let mut asked = Asked::new();
    let limit = Limit {
        summaries: 2,
        fetch: false,
        memory: true,
    };
    let worked = drain(&b, limit, &AtomicBool::new(false), stand_in(&mut asked));
    assert_eq!(worked.written, 2);
    assert!(worked.more && !worked.stopped);
    // A lone message is summarized as a message, the newest first.
    assert!(
        asked
            .iter()
            .all(|(kind, memory, _)| *kind == Kind::Message && !memory)
    );
    assert!(asked[0].2.contains("<3@example.org>"), "{asked:?}");
    assert!(asked[1].2.contains("<2@example.org>"), "{asked:?}");
    let waiting = queued(&b.store);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].ids, [listed[0].id.clone()]);
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn a_conversation_is_summarized_as_a_thread() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let first = mail(&a, 1, "Plans", "", Some(&long("offsite")), 3600);
    let reply = mail(
        &a,
        2,
        "Re: Plans",
        "<1@example.org>",
        Some("Sure, see you there."),
        60,
    );
    let listed = vec![reply.clone(), first.clone()];
    b.store.save_messages(&listed).unwrap();
    note(
        &b.store,
        &a,
        &[&listed[0]],
        &crate::manage::model::refs(&listed),
    );
    let mut asked = Asked::new();
    let worked = drain(
        &b,
        Limit::STEADY,
        &AtomicBool::new(false),
        stand_in(&mut asked),
    );
    assert_eq!((worked.written, worked.settled), (1, 1));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].0, Kind::Thread);
    // Named by its first message and its latest, as Catch Me Up names it.
    let expected = Subject::thread(&[first, reply]).unwrap();
    assert_eq!(asked[0].2, format!("{expected:?}"));
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn short_gone_and_spam_threads_are_settled_without_the_model() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let short = mail(&a, 1, "Lunch?", "", Some("Lunch at noon?"), 300);
    let mut spam = mail(&a, 2, "You won", "", Some(&long("prize")), 200);
    // Never saved: gone since it was noted.
    let gone = mail(&a, 3, "Gone", "", Some(&long("gone")), 100);
    let listed = vec![short.clone(), spam.clone(), gone.clone()];
    spam.folder = Folder::Junk;
    b.store.save_messages(&[short, spam]).unwrap();
    let arrived: Vec<&Mail> = listed.iter().collect();
    assert_eq!(
        note(&b.store, &a, &arrived, &crate::manage::model::refs(&listed)),
        3
    );
    let mut asked = Asked::new();
    let worked = drain(
        &b,
        Limit::STEADY,
        &AtomicBool::new(false),
        stand_in(&mut asked),
    );
    assert!(asked.is_empty(), "{asked:?}");
    assert_eq!((worked.written, worked.settled), (0, 3));
    assert!(queued(&b.store).is_empty());
    // A removed account's threads go with it.
    let other = mail(&a, 4, "Plans", "", Some(&long("offsite")), 60);
    b.store.save_messages(std::slice::from_ref(&other)).unwrap();
    note(
        &b.store,
        &a,
        &[&other],
        &crate::manage::model::refs(std::slice::from_ref(&other)),
    );
    b.store.remove_account(&a.id).unwrap();
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn mail_without_its_text_is_tried_again_then_left_to_the_reader() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    // Listed, its text not downloaded, and not to be.
    let headers = mail(&a, 1, "Plans", "", None, 60);
    b.store
        .save_messages(std::slice::from_ref(&headers))
        .unwrap();
    note(
        &b.store,
        &a,
        &[&headers],
        &crate::manage::model::refs(std::slice::from_ref(&headers)),
    );
    let limit = Limit {
        summaries: 8,
        fetch: false,
        memory: true,
    };
    for tries in 1..=MAX_TRIES {
        let mut asked = Asked::new();
        let worked = drain(&b, limit, &AtomicBool::new(false), stand_in(&mut asked));
        assert!(asked.is_empty());
        assert_eq!(worked.settled, 0);
        assert_eq!(queued(&b.store)[0].tries, tries);
    }
    let mut asked = Asked::new();
    drain(&b, limit, &AtomicBool::new(false), stand_in(&mut asked));
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn a_pass_cut_short_leaves_the_thread_waiting() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let m = mail(&a, 1, "Plans", "", Some(&long("offsite")), 60);
    b.store.save_messages(std::slice::from_ref(&m)).unwrap();
    note(
        &b.store,
        &a,
        &[&m],
        &crate::manage::model::refs(std::slice::from_ref(&m)),
    );
    // Stopped before it starts: nothing asked.
    let mut asked = Asked::new();
    let worked = drain(
        &b,
        Limit::BRIEF,
        &AtomicBool::new(true),
        stand_in(&mut asked),
    );
    assert!(worked.stopped && asked.is_empty());
    // Stopped part way by the system: it waits, untried.
    let worked = drain(&b, Limit::BRIEF, &AtomicBool::new(false), |_, _, _, _| {
        Err(Stopped.into())
    });
    assert!(worked.stopped);
    let waiting = queued(&b.store);
    assert_eq!((waiting.len(), waiting[0].tries), (1, 0));
    // A failure counts.
    let worked = drain(&b, Limit::BRIEF, &AtomicBool::new(false), |_, _, _, _| {
        Err(anyhow::anyhow!("refused"))
    });
    assert!(!worked.stopped);
    assert_eq!(queued(&b.store)[0].tries, 1);
    // A summary found kept settles it without counting as written.
    let worked = drain(&b, Limit::BRIEF, &AtomicBool::new(false), |_, _, _, _| {
        Ok(Summary {
            text: "- Kept.".into(),
            service: Service::Local,
            kept: true,
        })
    });
    assert_eq!((worked.written, worked.settled), (0, 1));
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn encrypted_mailboxes_are_summarized_in_memory_only() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Proton);
    let m = mail(&a, 1, "Plans", "", Some(&long("offsite")), 60);
    b.store.save_messages(std::slice::from_ref(&m)).unwrap();
    note(
        &b.store,
        &a,
        &[&m],
        &crate::manage::model::refs(std::slice::from_ref(&m)),
    );
    // A desktop's background process quits before it would be read: left
    // to the reader.
    let desktop = Limit {
        memory: false,
        ..Limit::STEADY
    };
    let mut asked = Asked::new();
    let worked = drain(&b, desktop, &AtomicBool::new(false), stand_in(&mut asked));
    assert!(asked.is_empty());
    assert_eq!(worked.settled, 1);
    note(
        &b.store,
        &a,
        &[&m],
        &crate::manage::model::refs(std::slice::from_ref(&m)),
    );
    let mut asked = Asked::new();
    let brief = Limit::BRIEF;
    drain(&b, brief, &AtomicBool::new(false), stand_in(&mut asked));
    assert_eq!(asked.len(), 1);
    assert!(asked[0].1, "kept in memory");
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn work_waits_for_a_ready_service_and_forgets_when_off() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let m = mail(&a, 1, "Plans", "", Some(&long("offsite")), 60);
    b.store.save_messages(std::slice::from_ref(&m)).unwrap();
    note(
        &b.store,
        &a,
        &[&m],
        &crate::manage::model::refs(std::slice::from_ref(&m)),
    );
    assert!(waiting(&b.store));
    if summaries::ready(&b.store, "en").is_empty() {
        // Nothing is downloaded for it: the thread waits.
        assert_eq!(
            work(&b, Limit::BRIEF, &AtomicBool::new(false)),
            Worked::default()
        );
        assert_eq!(queued(&b.store).len(), 1);
    }
    // Local AI turned off: what waited goes at the next pass.
    b.store
        .set_preference(local_ai::ENABLED_PREFERENCE, "false")
        .unwrap();
    assert!(!waiting(&b.store));
    work(&b, Limit::BRIEF, &AtomicBool::new(false));
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn turning_summaries_off_forgets_what_waits() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let m = mail(&a, 1, "Plans", "", Some(&long("offsite")), 60);
    note(
        &b.store,
        &a,
        &[&m],
        &crate::manage::model::refs(std::slice::from_ref(&m)),
    );
    assert_eq!(queued(&b.store).len(), 1);
    summaries::turn_off(&b.store).unwrap();
    assert!(queued(&b.store).is_empty());
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}

#[test]
fn one_check_notes_its_newest_threads_only() {
    let (b, p) = backend();
    turn_on(&b.store);
    let a = account(&b.store, Provider::Imap);
    let listed: Vec<Mail> = (1..=40)
        .map(|n| mail(&a, n, &format!("Topic {n}"), "", None, 4000 - i64::from(n)))
        .collect();
    let arrived: Vec<&Mail> = listed.iter().collect();
    assert_eq!(
        note(&b.store, &a, &arrived, &crate::manage::model::refs(&listed)),
        NOTED
    );
    let waiting = queued(&b.store);
    assert_eq!(waiting.len(), NOTED);
    assert_eq!(waiting[0].ids, [listed[39].id.clone()]);
    drop(b);
    let _ = crate::sys::fs::remove_dir_all(p);
}
