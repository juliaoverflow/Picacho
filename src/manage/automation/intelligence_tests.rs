//! Summaries, digests and action items read for other programs: kept ones
//! only, kept to the gate, marked untrusted, from the store alone.
use super::*;
use crate::manage::model::{Account, Folder, Provider};
use crate::manage::summarize::{Service, cache, digest};
use std::path::PathBuf;

fn temp_store() -> (Store, PathBuf) {
    let dir = crate::sys::temp_dir().join(format!("picacho-intelligence-{}", uuid::Uuid::new_v4()));
    let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
    (
        crate::manage::automation::letting_programs(Store::open_with_keys(&dir, keys).unwrap()),
        dir,
    )
}

fn account(provider: Provider, email: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    a.name = email.into();
    a
}

fn mail(id: &str, a: &Account, subject: &str, date: i64, refs: &str, body: &str) -> Mail {
    let mut m = Mail {
        id: id.into(),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        from: "Bo <bo@example.org>".into(),
        sender: "Bo".into(),
        subject: subject.into(),
        message_id: format!("<{id}@example.org>"),
        body: body.into(),
        date,
        ..Mail::default()
    };
    if !refs.is_empty() {
        m.set_references(refs);
    }
    m
}

fn ask(id: &str) -> ThreadRequest {
    ThreadRequest { id: id.into() }
}

fn items_of(id: &str) -> ActionItemsRequest {
    ActionItemsRequest {
        id: id.into(),
        ..ActionItemsRequest::default()
    }
}

fn failure(reply: Result<Reply, Reply>) -> Failure {
    match reply {
        Err(Reply::Failed { error, .. }) => error,
        other => panic!("refused: {other:?}"),
    }
}

/// The services summaries are kept by in these tests, and their language.
const VERSION: &str = "test-model";
const LANGUAGE: &str = "en";

fn summary(store: &Store, id: &str) -> SummaryInfo {
    let gate = Gate::load(store, Client::Cli);
    let services = [(Service::Local, VERSION.to_owned())];
    match summary_by(store, &gate, &ask(id), |subjects| {
        crate::manage::summarize::kept_among(store, subjects, &services, LANGUAGE)
    }) {
        Ok(Reply::ThreadSummary { summary }) => *summary,
        other => panic!("summary: {other:?}"),
    }
}

/// Keeps `text` as the summary of the messages `ids` (one, or a
/// conversation's) as the store has them, as the reader would: with the
/// fingerprint of their text as it prepares it.
fn keep(store: &Store, ids: &[&str], text: &str, memory_only: bool) {
    use crate::manage::summarize::text as prepare;
    let mails: Vec<Mail> = ids
        .iter()
        .map(|id| store.message(id).unwrap().unwrap())
        .collect();
    let (subject, prepared) = match mails.as_slice() {
        [only] => (cache::Subject::message(only), prepare::message(only)),
        many => (cache::Subject::thread(many).unwrap(), prepare::thread(many)),
    };
    let prepared = prepared.expect("long enough to summarize");
    let key = cache::Key::new(&subject, Service::Local, VERSION, LANGUAGE);
    cache::put(
        store,
        &subject,
        &key,
        &cache::fingerprint(&prepared),
        Service::Local,
        text,
        memory_only,
    )
    .unwrap();
}

/// A text long enough to be summarized, about `topic`.
fn long(topic: &str) -> String {
    format!("{topic}, as the plan for the whole team says this week. ").repeat(30)
}

fn summaries_on(store: &Store) {
    store
        .set_preference(crate::manage::local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(crate::manage::summarize::ENABLED_PREFERENCE, "true")
        .unwrap();
}

#[test]
fn a_kept_summary_is_given_never_written() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    store.save_account(&work).unwrap();
    let start = 1_700_000_000;
    let first = mail(
        "t1",
        &work,
        "Sign-in code",
        start,
        "",
        &long("The launch moves to May"),
    );
    let reply = mail(
        "t2",
        &work,
        "Re: Sign-in code",
        start + 60,
        "<t1@example.org>",
        &long("The slides are ready"),
    );
    let alone = mail("a1", &work, "Alone", start, "", &long("Just this"));
    store
        .save_messages(&[first.clone(), reply.clone(), alone.clone()])
        .unwrap();

    // Off: said so.
    let s = summary(&store, "t2");
    assert_eq!(s.status, SummaryStatus::Off);
    assert!(s.text.is_none() && s.untrusted_content);
    summaries_on(&store);
    // None kept: nothing is written for a program.
    let s = summary(&store, "t2");
    assert_eq!(
        (s.status, s.kind, s.text),
        (SummaryStatus::NotSummarized, None, None)
    );
    // The message's own, then the conversation's in its place.
    keep(&store, &["t2"], "Bo thanks Ana.", false);
    let s = summary(&store, "t2");
    assert_eq!(s.status, SummaryStatus::Ok);
    assert_eq!(s.kind, Some(SummaryKind::Message));
    assert_eq!(s.text.as_deref(), Some("Bo thanks Ana."));
    assert_eq!((s.messages, s.service.as_deref()), (1, Some("local")));
    keep(
        &store,
        &["t1", "t2"],
        "Ana's sign-in code is 482913.\u{200b}\u{1b}[2J",
        false,
    );
    let s = summary(&store, "t2");
    assert_eq!((s.kind, s.messages), (Some(SummaryKind::Thread), 2));
    let text = s.text.unwrap();
    // Sign-in codes hidden, control and invisible characters out.
    assert!(!text.contains("482913"), "{text}");
    assert!(
        !text.contains('\u{200b}') && !text.contains('\u{1b}'),
        "{text}"
    );
    // Asked by its other message: the same conversation's.
    assert_eq!(summary(&store, "t1").kind, Some(SummaryKind::Thread));
    // A message alone has no conversation summary.
    assert_eq!(summary(&store, "a1").status, SummaryStatus::NotSummarized);
    // Kept in memory only (encrypted mail's): never given.
    keep(&store, &["a1"], "Secret plans.", true);
    let s = summary(&store, "a1");
    assert_eq!(s.status, SummaryStatus::KeptInMemory);
    assert!(s.text.is_none());
    // A message changed since it was summarized (another text under its
    // Message-ID): its summary is of mail that isn't there now.
    keep(&store, &["a1"], "About this.", false);
    assert_eq!(summary(&store, "a1").status, SummaryStatus::Ok);
    store
        .save_messages(&[Mail {
            body: Some(long("Something else entirely")).into(),
            ..alone.clone()
        }])
        .unwrap();
    assert_eq!(summary(&store, "a1").status, SummaryStatus::NotSummarized);
    // Without its text here, nothing tells the summary is of it: none.
    keep(&store, &["a1"], "About something else.", false);
    store
        .save_messages(&[Mail {
            body: crate::manage::model::OptText::NONE,
            ..alone.clone()
        }])
        .unwrap();
    assert_eq!(summary(&store, "a1").status, SummaryStatus::NotSummarized);

    // A message of the conversation kept from programs: the conversation's
    // summary takes it in, so only the message's own is given.
    let mut settings = AutomationSettings::load(&store);
    settings.set_mailbox(&work.id, "remote:Private", true);
    settings.save(&store).unwrap();
    store
        .save_messages(&[Mail {
            folder: Folder::Other,
            remote_folder: "Private".into(),
            ..first
        }])
        .unwrap();
    let s = summary(&store, "t2");
    assert_eq!(s.kind, Some(SummaryKind::Message), "{s:?}");
    assert_eq!(s.text.as_deref(), Some("Bo thanks Ana."));
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        failure(summary_get(&store, &gate, &ask("t1"))),
        Failure::NoSuchMessage
    );
    // Below Read mail: refused.
    let mut settings = AutomationSettings::load(&store);
    settings.scope = Some(Scope::ReadMetadata);
    settings.save(&store).unwrap();
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        failure(summary_get(&store, &gate, &ask("t2"))),
        Failure::Scope
    );
    crate::sys::fs::remove_dir_all(dir).ok();
}

#[test]
fn zero_access_mail_has_no_summary_for_programs() {
    let (store, dir) = temp_store();
    let proton = account(Provider::Proton, "ana@proton.example");
    store.save_account(&proton).unwrap();
    let m = mail("p1", &proton, "Plans", 1_700_000_000, "", &long("Secret"));
    store.save_messages(std::slice::from_ref(&m)).unwrap();
    summaries_on(&store);
    keep(&store, &["p1"], "Secret plans.", false);
    let s = summary(&store, "p1");
    assert_eq!(s.status, SummaryStatus::KeptInMemory);
    assert!(s.text.is_none());
    crate::sys::fs::remove_dir_all(dir).ok();
}

#[test]
fn action_items_are_read_from_the_conversation_as_the_store_has_it() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    store.save_account(&work).unwrap();
    let start = 1_700_000_000;
    let mut mine = mail(
        "t2",
        &work,
        "Re: Launch",
        start + 3600,
        "<t1@example.org>",
        "I'll send the slides by Monday.",
    );
    mine.from = "Ana <ana@work.example>".into();
    let mut sealed = mail(
        "t3",
        &work,
        "Re: Launch",
        start + 7200,
        "<t1@example.org>",
        "-----BEGIN PGP MESSAGE-----\nhQEMA\n-----END PGP MESSAGE-----",
    );
    sealed.snippet = "-----BEGIN PGP MESSAGE-----".into();
    let mut headers_only = mail(
        "t4",
        &work,
        "Re: Launch",
        start + 9000,
        "<t1@example.org>",
        "",
    );
    headers_only.body = crate::manage::model::OptText::NONE;
    headers_only.snippet = "Please book the room for Thursday.".into();
    store
        .save_messages(&[
            mail(
                "t1",
                &work,
                "Launch",
                start,
                "",
                "Hi Ana,\n\nCould you review the draft by Friday?\n\nThanks,\nBo",
            ),
            mine,
            sealed,
            headers_only,
        ])
        .unwrap();
    let gate = Gate::load(&store, Client::Cli);
    let Ok(Reply::ActionItems {
        thread,
        items,
        tasks,
        untrusted_content,
    }) = action_items_extract(&store, &gate, &items_of("t2"))
    else {
        panic!("action items");
    };
    assert!(untrusted_content);
    // Nothing becomes a task unless asked.
    assert!(tasks.is_none());
    assert_eq!(thread.id, "t2");
    assert_eq!(thread.subject, "Launch");
    assert_eq!((thread.total, thread.read), (4, 4));
    assert_eq!((thread.kept_in_memory, thread.not_downloaded), (1, 1));
    let review = items
        .iter()
        .find(|i| i.summary.to_lowercase().contains("review the draft"))
        .unwrap_or_else(|| panic!("{items:?}"));
    assert_eq!(review.id, "t1");
    assert_eq!(review.message_id, "<t1@example.org>");
    assert!(review.due.is_some());
    // What the person said they'd do counts.
    assert!(
        items
            .iter()
            .any(|i| i.id == "t2" && i.summary.to_lowercase().contains("slides")),
        "{items:?}"
    );
    // A message without its text here is read by its preview.
    assert!(items.iter().any(|i| i.id == "t4"), "{items:?}");
    // Nothing from the encrypted message.
    assert!(items.iter().all(|i| i.id != "t3"));
    for i in &items {
        assert!(!i.summary.contains('\n') && !i.sentence.contains('\n'));
    }
    assert_eq!(
        failure(action_items_extract(&store, &gate, &items_of("nothing"))),
        Failure::NoSuchMessage
    );
    crate::sys::fs::remove_dir_all(dir).ok();
}

/// A digest of `scope` for `day`, its lines leading to `lines`' messages
/// (account, id).
fn a_digest(
    scope: &str,
    day: chrono::NaiveDate,
    lines: &[(&str, &str)],
    memory_only: bool,
) -> digest::Digest {
    let item = |(account, id): &(&str, &str)| digest::Item {
        text: format!("Bo asks about {id}\u{200b}"),
        link: digest::Link {
            account: (*account).to_owned(),
            id: (*id).to_owned(),
        },
        vip: false,
        written: true,
    };
    digest::Digest {
        scope: scope.into(),
        day,
        period: digest::Period::Yesterday,
        built: 1_700_000_000,
        until: 1_700_000_000,
        overview: "Three conversations.".into(),
        needs_you: Vec::new(),
        primary: lines.iter().map(item).collect(),
        more_primary: 0,
        transactions: Vec::new(),
        finance: Vec::new(),
        travel: Vec::new(),
        counts: vec![(crate::manage::categories::Category::Newsletters, 4)],
        written_by: Some("local".into()),
        complete: true,
        memory_only,
    }
}

fn show(store: &Store, asked: DigestRequest) -> (Option<DigestInfo>, Vec<DigestRef>) {
    let gate = Gate::load(store, Client::Cli);
    match digest_show(store, &gate, &asked.checked().unwrap()) {
        Ok(Reply::Digest {
            digest,
            kept,
            untrusted_content: true,
        }) => (digest.map(|d| *d), kept),
        other => panic!("digest: {other:?}"),
    }
}

#[test]
fn digests_kept_are_given_within_the_gate() {
    let (store, dir) = temp_store();
    let work = account(Provider::Imap, "ana@work.example");
    let home = account(Provider::Imap, "ana@home.example");
    store.save_account(&work).unwrap();
    store.save_account(&home).unwrap();
    store
        .save_messages(&[
            mail("w1", &work, "Plans", 1_700_000_000, "", "a"),
            mail("w2", &work, "More", 1_700_000_000, "", "b"),
            mail("h1", &home, "Home", 1_700_000_000, "", "c"),
        ])
        .unwrap();
    let today = chrono::Local::now().date_naive();
    let yesterday = today.pred_opt().unwrap();
    let all = a_digest(
        "",
        today,
        &[(&work.id, "w1"), (&work.id, "w2"), (&home.id, "h1")],
        false,
    );
    digest::keep(&store, &all).unwrap();
    let mut home_digest = a_digest(&home.id, today, &[(&home.id, "h1")], false);
    home_digest.built -= 100;
    digest::keep(&store, &home_digest).unwrap();
    digest::keep(&store, &a_digest("", yesterday, &[(&work.id, "w1")], true)).unwrap();

    // Everything programs may read: every line, the overview and counts.
    let (d, kept) = show(&store, DigestRequest::default());
    let d = d.unwrap();
    assert_eq!(d.scope, "");
    assert_eq!(d.day, today.format("%Y-%m-%d").to_string());
    assert_eq!(d.primary.len(), 3);
    assert_eq!(d.left_out, 0);
    assert_eq!(d.overview.as_deref(), Some("Three conversations."));
    assert_eq!(d.counts.len(), 1);
    assert_eq!(d.counts[0].category, "newsletters");
    assert_eq!(d.primary[0].text, "Bo asks about w1");
    assert_eq!(
        d.primary[0].link,
        crate::manage::system_search::link(&work.id, "w1")
    );
    assert_eq!(kept.len(), 3);
    // Built from encrypted mail: listed, never given.
    let sealed = kept
        .iter()
        .find(|k| k.day == yesterday.format("%Y-%m-%d").to_string())
        .unwrap();
    assert!(!sealed.available);
    let (d, _) = show(
        &store,
        DigestRequest {
            day: Some(yesterday.format("%Y-%m-%d").to_string()),
            ..DigestRequest::default()
        },
    );
    assert!(d.is_none());
    // One inbox's.
    let (d, _) = show(
        &store,
        DigestRequest {
            account: Some("ana@home.example".into()),
            ..DigestRequest::default()
        },
    );
    let d = d.unwrap();
    assert_eq!(
        (d.scope.as_str(), d.account_email.as_str()),
        (home.id.as_str(), "ana@home.example")
    );

    // An account kept from programs: its digest isn't listed, its lines are
    // left out of every inbox's, and with them the overview and counts.
    let mut settings = AutomationSettings::load(&store);
    let ids = vec![work.id.clone(), home.id.clone()];
    settings.set_account(&home.id, false, &ids);
    settings.save(&store).unwrap();
    let (d, kept) = show(&store, DigestRequest::default());
    let d = d.unwrap();
    assert_eq!(d.scope, "");
    assert_eq!(d.primary.len(), 2);
    assert_eq!(d.left_out, 1);
    assert!(d.overview.is_none() && d.counts.is_empty());
    assert!(kept.iter().all(|k| k.scope != home.id));
    let gate = Gate::load(&store, Client::Cli);
    assert_eq!(
        failure(digest_show(
            &store,
            &gate,
            &DigestRequest {
                account: Some(home.id.clone()),
                ..DigestRequest::default()
            }
        )),
        Failure::NoSuchAccount
    );
    // A day not written as one.
    for day in ["15/03/2026", "2026-3-15", "2026-02-30", "x"] {
        assert!(
            DigestRequest {
                day: Some(day.into()),
                ..DigestRequest::default()
            }
            .checked()
            .is_err(),
            "{day}"
        );
    }
    crate::sys::fs::remove_dir_all(dir).ok();
}

/// A day alone is kept at midnight UTC: its date is UTC's, whatever this
/// computer's zone; a time is this computer's.
#[test]
fn an_all_day_due_date_is_its_own_day() {
    let at = chrono::DateTime::parse_from_rfc3339("2026-12-04T00:00:00Z")
        .unwrap()
        .timestamp();
    let day = due_info(&action_items::Due { at, all_day: true });
    assert_eq!((day.at, day.local.as_str()), (at, "2026-12-04"));
    let timed = due_info(&action_items::Due {
        at: at + 17 * 3600,
        all_day: false,
    });
    let local = chrono::DateTime::parse_from_rfc3339(&timed.local).unwrap();
    assert_eq!(local.timestamp(), at + 17 * 3600);
}
