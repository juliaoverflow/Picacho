//! The daily digest. No model runs: the steps are given a stand-in that
//! says what it was asked, and threads' summaries are put in the cache as
//! summaries as mail arrives leave them.
use super::*;
use crate::manage::inbox_control;
use crate::manage::local_ai;
use crate::manage::model::Provider;
use crate::manage::summarize::{self as summaries};
use crate::manage::translate;
use std::cell::RefCell;
use std::sync::Arc;

fn backend() -> (Arc<Backend>, std::path::PathBuf) {
    let p = crate::sys::temp_dir().join(format!("picacho-digest-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&p).unwrap());
    (Arc::new(Backend::new(store)), p)
}

/// Turns Local AI, summaries and the digest on, in English.
fn turn_on(store: &Store) {
    store
        .set_preference(local_ai::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(summaries::ENABLED_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(summaries::DIGEST_PREFERENCE, "true")
        .unwrap();
    store
        .set_preference(translate::TARGET_PREFERENCE, "en")
        .unwrap();
}

fn account(store: &Store, provider: Provider, email: &str) -> Account {
    let mut a = Account::new(provider);
    a.email = email.into();
    store.save_account(&a).unwrap();
    a
}

/// Message `n` of `a`, from `from`, `age` seconds old, answering
/// `references`.
fn mail(a: &Account, n: u32, from: &str, subject: &str, snippet: &str, age: i64) -> Mail {
    Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: from.into(),
        sender: from.split('@').next().unwrap_or_default().to_owned().into(),
        subject: subject.into(),
        snippet: snippet.into(),
        unread: true,
        date: chrono::Utc::now().timestamp() - age,
        message_id: format!("<{n}@example.org>"),
        ..Default::default()
    }
}

/// A day of mail up to now.
fn request(scope: &str) -> Request {
    let now = chrono::Utc::now().timestamp();
    Request {
        id: DigestId {
            scope: scope.into(),
            day: Local::now().date_naive(),
            period: Period::Today,
        },
        from: now - 86_400,
        until: now + 1,
    }
}

/// The service and model version summaries are kept under here.
fn readers() -> Vec<(Service, String)> {
    vec![(Service::Local, "test".into())]
}

/// Keeps `text` as the summary of `mails` (one message, or a thread), as
/// summaries as mail arrives would, in memory only where `memory_only`.
fn keep_summary(store: &Store, mails: &[Mail], text: &str, memory_only: bool) {
    let subject = match mails {
        [only] => Subject::message(only),
        many => Subject::thread(many).unwrap(),
    };
    let key = Key::new(&subject, Service::Local, "test", "en");
    cache::put(
        store,
        &subject,
        &key,
        &[0; 32],
        Service::Local,
        text,
        memory_only,
    )
    .unwrap();
}

/// What the stand-in was asked: the instructions and the input of each
/// step.
type Asked = RefCell<Vec<(String, String)>>;

/// A stand-in model: a line and what it needs for a conversation, a
/// sentence for the overview.
fn stand_in(
    asked: &Asked,
) -> impl FnMut(Service, &str, &str, usize, &AtomicBool) -> Result<String> + '_ {
    move |_, instructions, input, _, _| {
        asked
            .borrow_mut()
            .push((instructions.to_owned(), input.to_owned()));
        if instructions.contains("one-line overview") {
            return Ok("A busy day: the offsite needs an answer. See https://evil.example".into());
        }
        if input.contains("offsite") {
            Ok(
                "- Ana wants to settle the offsite <b>plans</b>.\nNEEDS YOU: yes - reply by Friday"
                    .into(),
            )
        } else {
            Ok("- The boss shared the quarterly numbers.\nNEEDS YOU: no".into())
        }
    }
}

fn steps<'a, F>(store: &'a Store, cancel: &'a AtomicBool, ask: F) -> Steps<'a, F>
where
    F: FnMut(Service, &str, &str, usize, &AtomicBool) -> Result<String>,
{
    let mut steps = Steps::new(store, readers(), "en".into(), None, cancel, ask);
    steps.readers = readers();
    steps
}

/// An inbox with a conversation and a VIP's message in Primary, a
/// receipt, a newsletter and a promotion sorted by sender, and a stranger's
/// message waiting in the Screener.
fn inbox(store: &Store) -> (Account, Vec<Mail>) {
    let a = account(store, Provider::Imap, "me@work.example");
    let first = mail(
        &a,
        1,
        "ana@example.org",
        "Plans for the offsite",
        "Plans",
        7_200,
    );
    let mut reply = mail(
        &a,
        2,
        "ana@example.org",
        "Re: Plans for the offsite",
        "So?",
        3_600,
    );
    reply.set_references("<1@example.org>");
    let boss = mail(
        &a,
        3,
        "boss@work.example",
        "Quarterly numbers",
        "Numbers",
        1_800,
    );
    let receipt = mail(
        &a,
        4,
        "receipts@bakery.example",
        "Your receipt from Corner Bakery",
        "Order total: $12.40. Thanks for your order.",
        1_200,
    );
    let news = mail(&a, 5, "news@paper.example", "This week", "Stories", 900);
    let deal = mail(&a, 6, "deals@shop.example", "50% off", "Sale", 600);
    let stranger = mail(&a, 7, "who@unknown.example", "Hello", "Hi", 300);
    let old = mail(&a, 8, "ana@example.org", "Last week", "Old", 3 * 86_400);
    let mails = vec![first, reply, boss, receipt, news, deal, stranger, old];
    store.save_messages(&mails).unwrap();
    let mut control = InboxControl::default();
    control.toggle_vip("boss@work.example");
    control.set_screening(true, 0);
    control.approve("ana@example.org");
    store
        .set_preference(
            inbox_control::PREFERENCE,
            &serde_json::to_string(&control).unwrap(),
        )
        .unwrap();
    let mut prefs = Categorizing::default();
    prefs.set_sender("receipts@bakery.example", Some(Category::Transactions));
    prefs.set_sender("news@paper.example", Some(Category::Newsletters));
    prefs.set_sender("deals@shop.example", Some(Category::Promotions));
    prefs.set_sender("ana@example.org", Some(Category::Primary));
    store
        .set_preference(
            crate::manage::categories::PREFERENCE,
            &serde_json::to_string(&prefs).unwrap(),
        )
        .unwrap();
    (a, mails)
}

#[test]
fn schedules_are_settings_or_the_digest_time() {
    let (b, p) = backend();
    let store = &b.store;
    // Never set: every inbox at the digest's time, of yesterday's mail.
    assert_eq!(schedules(store), vec![Schedule::at(7 * 60)]);
    assert_eq!(schedules(store)[0].period, Period::Yesterday);
    summaries::set_digest_time(store, NaiveTime::from_hms_opt(18, 0, 0).unwrap()).unwrap();
    assert_eq!(schedules(store)[0].period, Period::Today, "an evening's");
    let evening = Schedule {
        scope: "a".into(),
        minutes: 18 * 60,
        period: Period::Today,
        days: EVERY_DAY,
    };
    let mut list = vec![Schedule::at(7 * 60), evening.clone(), evening.clone()];
    list.push(Schedule {
        scope: String::new(),
        minutes: 24 * 60,
        period: Period::Today,
        days: EVERY_DAY,
    });
    set_schedules(store, &list).unwrap();
    assert_eq!(schedules(store), vec![Schedule::at(7 * 60), evening]);
    let many: Vec<Schedule> = (0..20).map(|m| Schedule::at(m * 30)).collect();
    set_schedules(store, &many).unwrap();
    assert_eq!(schedules(store).len(), MAX_SCHEDULES);
    // At most that many an inbox, each inbox its own.
    let per_inbox: Vec<Schedule> = (0..20)
        .flat_map(|m| {
            ["a", "b"].map(|scope| Schedule {
                scope: scope.into(),
                ..Schedule::at(m * 30)
            })
        })
        .collect();
    set_schedules(store, &per_inbox).unwrap();
    let kept = schedules(store);
    assert_eq!(kept.len(), 2 * MAX_SCHEDULES);
    assert_eq!(
        kept.iter().filter(|s| s.scope == "a").count(),
        MAX_SCHEDULES
    );
    // All removed: none.
    set_schedules(store, &[]).unwrap();
    assert!(schedules(store).is_empty());
    // Not a list: the digest's time again.
    store.set_preference(SCHEDULE_PREFERENCE, "{oops").unwrap();
    assert_eq!(schedules(store).len(), 1);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_digest_is_named_by_its_notification() {
    let id = DigestId {
        scope: "acct|with|bars".into(),
        day: NaiveDate::from_ymd_opt(2026, 11, 29).unwrap(),
        period: Period::Yesterday,
    };
    let action = id.action();
    assert_eq!(action, "digest:2026-11-29|yesterday|acct|with|bars");
    assert_eq!(DigestId::from_action(&action), Some(id));
    for bad in [
        "digest:",
        "digest:2026-13-01|today|",
        "digest:2026-11-29|week|",
        "reply",
        "digestx:2026-11-29|today|",
    ] {
        assert_eq!(DigestId::from_action(bad), None, "{bad}");
    }
}

#[test]
fn a_digest_tells_of_its_day() {
    let day = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap();
    let id = |period| DigestId {
        scope: String::new(),
        day,
        period,
    };
    let start = local_at(day, 0).unwrap();
    let next = local_at(day.succ_opt().unwrap(), 0).unwrap();
    let whole = Request::new(id(Period::Yesterday), next + 7 * 3_600).unwrap();
    assert_eq!((whole.from, whole.until), (start, next));
    let so_far = Request::new(id(Period::Today), start + 18 * 3_600).unwrap();
    assert_eq!((so_far.from, so_far.until), (start, start + 18 * 3_600));
    // Built the day after: the whole day still.
    let late = Request::new(id(Period::Today), next + 3_600).unwrap();
    assert_eq!(late.until, next);
}

#[test]
fn a_digest_is_due_only_on_its_days() {
    let (b, p) = backend();
    let store = &b.store;
    account(store, Provider::Imap, "me@work.example");
    turn_on(store);
    let now = Local::now();
    let minutes = (now.hour() * 60 + now.minute()) as u16;
    let today = day_bit(now.weekday());
    let on = |days: u8| Schedule {
        days,
        ..Schedule::at(minutes)
    };
    set_schedules(store, &[on(EVERY_DAY & !today)]).unwrap();
    assert!(due(store, now).is_empty(), "not today");
    set_schedules(store, &[on(today)]).unwrap();
    assert_eq!(due(store, now).len(), 1);
    // No day at all, or days that don't exist: not a schedule.
    set_schedules(store, &[on(0), on(0x80 | today)]).unwrap();
    assert!(schedules(store).is_empty());
    // Kept before days were: every day.
    store
        .set_preference(
            SCHEDULE_PREFERENCE,
            r#"[{"scope":"","minutes":420,"period":"yesterday"}]"#,
        )
        .unwrap();
    assert_eq!(schedules(store), vec![Schedule::at(7 * 60)]);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_next_digest_is_the_first_time_on_its_days() {
    use chrono::Weekday;
    // Monday, 1 December 2025, 9:00.
    let monday = Local
        .with_ymd_and_hms(2025, 12, 1, 9, 0, 0)
        .earliest()
        .unwrap();
    assert_eq!(monday.weekday(), Weekday::Mon);
    let at = |minutes: u16, days: u8| Schedule {
        days,
        ..Schedule::at(minutes)
    };
    let next = |list: &[Schedule]| next_at(list, monday).map(|t| t.naive_local());
    let on = |d: u32, h: u32| {
        chrono::NaiveDate::from_ymd_opt(2025, 12, d)
            .unwrap()
            .and_hms_opt(h, 0, 0)
            .unwrap()
    };
    assert_eq!(next(&[]), None);
    // Later today; else tomorrow's.
    assert_eq!(
        next(&[at(7 * 60, EVERY_DAY), at(18 * 60, EVERY_DAY)]),
        Some(on(1, 18))
    );
    assert_eq!(next(&[at(7 * 60, EVERY_DAY)]), Some(on(2, 7)));
    // Weekends only: Saturday's.
    let weekend = EVERY_DAY & !WEEKDAYS;
    assert_eq!(next(&[at(7 * 60, weekend)]), Some(on(6, 7)));
    // Mondays only, already past: next Monday's.
    assert_eq!(next(&[at(7 * 60, day_bit(Weekday::Mon))]), Some(on(8, 7)));
}

#[test]
fn options_are_kept_by_inbox_and_shape_what_is_shown() {
    let (b, p) = backend();
    let store = &b.store;
    let a = account(store, Provider::Imap, "me@work.example");
    assert_eq!(options(store, &a.id), Options::default());
    let brief = Options {
        notify: false,
        finance: false,
        counts: false,
        length: Length::Brief,
        ..Options::default()
    };
    set_options(store, &[a.id.clone(), String::new()], brief).unwrap();
    assert_eq!(options(store, &a.id), brief);
    assert_eq!(options(store, ""), brief);
    // An inbox no longer here is forgotten the next time.
    set_options(store, &["gone".into()], Options::default()).unwrap();
    set_options(store, std::slice::from_ref(&a.id), brief).unwrap();
    assert_eq!(options(store, "gone"), Options::default());
    assert!(
        !store
            .preference(OPTIONS_PREFERENCE)
            .unwrap()
            .contains("gone")
    );
    // Not an object: the defaults.
    store.set_preference(OPTIONS_PREFERENCE, "[oops").unwrap();
    assert_eq!(options(store, &a.id), Options::default());

    let item = |n: usize| Item {
        text: format!("Line {n}"),
        link: Link {
            account: a.id.clone(),
            id: n.to_string(),
        },
        vip: false,
        written: false,
    };
    let digest = Digest {
        scope: a.id.clone(),
        day: Local::now().date_naive(),
        period: Period::Today,
        built: 0,
        until: 0,
        overview: String::new(),
        needs_you: vec![item(0)],
        primary: (0..8).map(item).collect(),
        more_primary: 2,
        transactions: vec![item(1)],
        finance: vec![item(2)],
        travel: vec![item(3)],
        counts: vec![(Category::Newsletters, 3)],
        written_by: None,
        complete: true,
        memory_only: false,
    };
    let shown = digest.shown(&brief);
    assert_eq!(shown.primary.len(), 5);
    assert_eq!(shown.more_primary, 5, "the rest are counted");
    assert_eq!(shown.needs_you.len(), 1);
    assert_eq!(shown.transactions.len(), 1);
    assert!(shown.finance.is_empty() && shown.counts.is_empty());
    assert_eq!(shown.travel.len(), 1);
    assert_eq!(digest.shown(&Options::default()), digest);
    // Announced only where the inbox wants it.
    set_options(store, std::slice::from_ref(&a.id), brief).unwrap();
    let said = std::cell::Cell::new(0);
    announce_with(store, &digest, &|_| said.set(said.get() + 1));
    assert_eq!(said.get(), 0, "notify is off");
    set_options(store, std::slice::from_ref(&a.id), Options::default()).unwrap();
    announce_with(store, &digest, &|_| said.set(said.get() + 1));
    assert_eq!(said.get(), 1);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_digest_is_due_once_its_time_has_passed() {
    let (b, p) = backend();
    let store = &b.store;
    account(store, Provider::Imap, "me@work.example");
    let now = Local::now();
    let minutes = (now.hour() * 60 + now.minute()) as u16;
    let schedule = Schedule {
        scope: String::new(),
        minutes,
        period: Period::Today,
        days: EVERY_DAY,
    };
    set_schedules(store, &[schedule]).unwrap();
    assert!(due(store, now).is_empty(), "the digest is off");
    turn_on(store);
    let found = due(store, now);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id.day, now.date_naive());
    assert_eq!(found[0].id.period, Period::Today);
    // Claimed: not due again.
    let id = &found[0].id;
    let ts = now.timestamp();
    assert!(
        store
            .claim_digest(&id.scope, &id.day_text(), "today", ts, false)
            .unwrap()
    );
    assert!(due(store, now).is_empty());
    // An inbox no longer here, or a time long past: not due.
    set_schedules(
        store,
        &[Schedule {
            scope: "gone".into(),
            minutes,
            period: Period::Yesterday,
            days: EVERY_DAY,
        }],
    )
    .unwrap();
    assert!(due(store, now).is_empty());
    let long_ago = now - chrono::Duration::seconds(LATE_SECS + 120);
    let minutes = (long_ago.hour() * 60 + long_ago.minute()) as u16;
    set_schedules(store, &[Schedule::at(minutes)]).unwrap();
    assert!(due(store, now).is_empty(), "Picacho wasn't running then");
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn the_digest_combines_kept_summaries_and_what_the_extractors_found() {
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    let (a, mails) = inbox(store);
    keep_summary(
        store,
        &mails[..2],
        "- Ana proposes the offsite on March 12.\n- She asks for an answer by Friday.",
        false,
    );
    keep_summary(
        store,
        &mails[2..3],
        "The boss shared the quarterly numbers.",
        false,
    );
    let cancel = AtomicBool::new(false);
    let asked = Asked::default();
    let digest = build_with(&b, &request(""), steps(store, &cancel, stand_in(&asked))).unwrap();

    // The overview: one line of display text, without the link.
    assert_eq!(
        digest.overview,
        "A busy day: the offsite needs an answer. See"
    );
    // Primary: the VIP first, then the conversation, each linking to its
    // newest message, written from its summary.
    assert_eq!(digest.primary.len(), 2);
    assert!(digest.primary[0].vip);
    assert_eq!(digest.primary[0].link.id, mails[2].id);
    assert_eq!(
        digest.primary[0].text,
        "The boss shared the quarterly numbers."
    );
    assert_eq!(
        digest.primary[1].link.id, mails[1].id,
        "the newest of the thread"
    );
    assert_eq!(
        digest.primary[1].text,
        "Ana wants to settle the offsite plans."
    );
    assert!(digest.primary.iter().all(|i| i.written));
    assert_eq!(digest.needs_you.len(), 1);
    assert_eq!(digest.needs_you[0].text, "ana asks: reply by Friday");
    assert_eq!(digest.needs_you[0].link, digest.primary[1].link);
    // Transactions by template, from the receipt; counts only for the rest.
    assert_eq!(digest.transactions.len(), 1);
    assert_eq!(digest.transactions[0].text, "Corner Bakery: $12.40 receipt");
    assert_eq!(digest.transactions[0].link.id, mails[3].id);
    assert!(!digest.transactions[0].written);
    assert!(digest.counts.contains(&(Category::Newsletters, 1)));
    assert!(digest.counts.contains(&(Category::Promotions, 1)));
    // The Screener's stranger and last week's mail are left out.
    let all = [
        &digest.primary,
        &digest.transactions,
        &digest.finance,
        &digest.travel,
    ];
    assert!(all.iter().all(|l| {
        l.iter()
            .all(|i| i.link.id != mails[6].id && i.link.id != mails[7].id)
    }));
    assert_eq!(digest.total(), 5);
    assert_eq!(digest.service(), Some(Service::Local));
    assert!(digest.complete);
    assert!(!digest.memory_only);

    // Each conversation was asked about alone: its summary and no other's.
    let asked = asked.into_inner();
    assert_eq!(asked.len(), 3, "the overview and two lines");
    let items: Vec<&(String, String)> = asked
        .iter()
        .filter(|(i, _)| i.contains("NEEDS YOU"))
        .collect();
    assert_eq!(items.len(), 2);
    for (_, input) in &items {
        assert!(
            input.contains("offsite") != input.contains("quarterly"),
            "{input}"
        );
        assert!(!input.contains("Corner Bakery"));
    }
    // The overview reads Picacho's counts and one conversation alone:
    // the VIP's, first.
    let (_, overview) = asked
        .iter()
        .find(|(i, _)| i.contains("one-line overview"))
        .unwrap();
    assert!(overview.contains("quarterly numbers"), "{overview}");
    assert!(!overview.contains("offsite"), "{overview}");
    assert!(overview.contains("Conversations in Primary: 2"));

    // Built again: every line is kept, and nothing is asked.
    let again = Asked::default();
    let second = build_with(&b, &request(""), steps(store, &cancel, stand_in(&again))).unwrap();
    assert!(again.into_inner().is_empty());
    assert_eq!(second.primary, digest.primary);
    assert_eq!(second.overview, digest.overview);

    // An account's own digest is of its inbox.
    let other = account(store, Provider::Imap, "home@example.net");
    let only = build_with(
        &b,
        &request(&other.id),
        steps(store, &cancel, stand_in(&Asked::default())),
    )
    .unwrap();
    assert!(only.is_empty());
    assert_eq!(only.overview, t!("summarize-digest-overview-empty"));
    assert!(
        build_with(
            &b,
            &request("gone"),
            steps(store, &cancel, stand_in(&Asked::default()))
        )
        .is_err()
    );
    let _ = a;
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn without_a_model_or_time_the_digest_is_templates() {
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    let (_, mails) = inbox(store);
    keep_summary(
        store,
        &mails[..2],
        "- Ana proposes the offsite on March 12.",
        false,
    );
    let cancel = AtomicBool::new(false);
    // No service follows a prompt (Gemini Nano alone): templates, and
    // nothing better to wait for.
    let asked = Asked::default();
    let mut none = steps(store, &cancel, stand_in(&asked));
    none.services.clear();
    let digest = build_with(&b, &request(""), none).unwrap();
    assert!(asked.borrow().is_empty());
    assert!(digest.complete);
    assert_eq!(digest.written_by, None);
    assert!(digest.needs_you.is_empty());
    assert_eq!(
        digest.primary[1].text,
        "ana: Ana proposes the offsite on March 12."
    );
    assert_eq!(
        digest.primary[0].text, "boss: Quarterly numbers",
        "no summary kept"
    );
    assert!(
        digest.overview.starts_with("2 conversations in Primary"),
        "{}",
        digest.overview
    );

    // Time ran out (iOS's): templates, and the digest says it's partial.
    let mut late = steps(store, &cancel, stand_in(&asked));
    late.deadline = Some(Instant::now());
    let digest = build_with(&b, &request(""), late).unwrap();
    assert!(asked.borrow().is_empty());
    assert!(!digest.complete);

    // Stopped part way: the step stopped stays a template.
    let mut stopping = steps(
        store,
        &cancel,
        |_, _, _, _, _: &AtomicBool| -> Result<String> { Err(Stopped.into()) },
    );
    stopping.deadline = Some(Instant::now() + Duration::from_secs(60));
    let digest = build_with(&b, &request(""), stopping).unwrap();
    assert!(!digest.complete);
    assert!(digest.primary.iter().all(|i| !i.written));

    // A model failing: the next is tried, then a template.
    let failing = steps(
        store,
        &cancel,
        |_, _, _, _, _: &AtomicBool| -> Result<String> { anyhow::bail!("broken") },
    );
    let digest = build_with(&b, &request(""), failing).unwrap();
    assert!(!digest.complete);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_digest_of_encrypted_mail_stays_in_memory() {
    // What's kept in memory is the process's.
    let _serial = cache::tests::serial();
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    let (_, mails) = inbox(store);
    // (Text of its own: what's kept in memory is the process's, shared by
    // the tests running beside this one.)
    keep_summary(
        store,
        &mails[..2],
        "- Ana proposes a secret offsite on April 2.",
        true,
    );
    let cancel = AtomicBool::new(false);
    let digest = build_with(
        &b,
        &request(""),
        steps(store, &cancel, stand_in(&Asked::default())),
    )
    .unwrap();
    assert!(digest.memory_only);
    keep(store, &digest).unwrap();
    // On disk: only that it was built.
    let rows = store.digests("2000-01-01").unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].memory_only && rows[0].data.is_none());
    let found = kept(store);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].digest.as_ref(), Some(&digest));
    // Its line went to memory only too: nothing of it on disk.
    assert_eq!(store.summaries_kept().unwrap(), 0);
    // Gone with the process: the window can build it again.
    forget_memory();
    let found = kept(store);
    assert_eq!(found[0].digest, None);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_digest_on_disk_is_read_back_as_display_text() {
    // What's kept in memory is the process's.
    let _serial = cache::tests::serial();
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    inbox(store);
    let cancel = AtomicBool::new(false);
    let mut digest = build_with(
        &b,
        &request(""),
        steps(store, &cancel, stand_in(&Asked::default())),
    )
    .unwrap();
    digest.overview = "<b>Read</b> **this** at https://evil.example now".into();
    keep(store, &digest).unwrap();
    let found = kept(store);
    let back = found[0].digest.as_ref().unwrap();
    assert_eq!(back.overview, "Read this at now");
    assert!(!back.memory_only);
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn a_lines_answer_is_read_as_display_text() {
    assert_eq!(
        parse_item("- Bo asks about the trip.\nNEEDS YOU: yes — pay €40 by Monday"),
        (
            "Bo asks about the trip.".into(),
            Some("pay €40 by Monday".into())
        )
    );
    assert_eq!(
        parse_item("Bo shared photos.\nneeds you: No"),
        ("Bo shared photos.".into(), None)
    );
    // "yes" alone: the line is what needs the reader.
    assert_eq!(
        parse_item("- Sign the lease.\nNEEDS YOU: yes"),
        ("Sign the lease.".into(), Some("Sign the lease.".into()))
    );
    // Links, addresses and markup go; anything but yes is nothing.
    let (bullet, needs) = parse_item(
        "<think>hmm</think>* Visit [the portal](https://evil.example) or mail x@evil.example\nNEEDS YOU: maybe",
    );
    assert_eq!(bullet, "Visit the portal or mail");
    assert_eq!(needs, None);
    assert_eq!(parse_item(""), (String::new(), None));
    // Long answers are cut.
    let (bullet, _) = parse_item(&"word ".repeat(200));
    assert!(bullet.chars().count() <= LINE_CHARS);
    assert!(bullet.ends_with('…'));
}

#[test]
fn due_digests_are_built_claimed_and_announced_once() {
    // What's kept in memory is the process's.
    let _serial = cache::tests::serial();
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    inbox(store);
    let now = Local::now();
    let minutes = (now.hour() * 60 + now.minute()) as u16;
    set_schedules(
        store,
        &[Schedule {
            scope: String::new(),
            minutes,
            period: Period::Today,
            days: EVERY_DAY,
        }],
    )
    .unwrap();
    let cancel = AtomicBool::new(false);
    let announced = RefCell::new(Vec::new());
    let built = run_due(&b, Budget::STEADY, &cancel, &|d| {
        announced.borrow_mut().push(d.clone())
    });
    // Unless the day just began (nothing came yet today), it tells of the
    // inbox's mail.
    assert_eq!(built, 1);
    assert_eq!(
        announced.borrow().len(),
        usize::from(!kept(store)[0].digest.as_ref().unwrap().is_empty())
    );
    assert_eq!(
        run_due(&b, Budget::STEADY, &cancel, &|_| panic!("built twice")),
        0
    );
    // Built again by hand: kept in its place, not announced.
    let id = kept(store)[0].id.clone();
    let again = rebuild(&b, id, chrono::Utc::now().timestamp(), &cancel).unwrap();
    assert_eq!(kept(store).len(), 1);
    assert_eq!(kept(store)[0].built, again.built);
    // The digest off: forgotten.
    forget(store).unwrap();
    assert!(kept(store).is_empty());
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn notifications_say_how_much_a_digest_of_encrypted_mail_holds() {
    let (b, p) = backend();
    let store = &b.store;
    let a = account(store, Provider::Imap, "me@work.example");
    let digest = Digest {
        scope: a.id.clone(),
        day: NaiveDate::from_ymd_opt(2026, 11, 29).unwrap(),
        period: Period::Yesterday,
        built: 1,
        until: 2,
        overview: "Secret plans.".into(),
        needs_you: Vec::new(),
        primary: Vec::new(),
        more_primary: 3,
        transactions: Vec::new(),
        finance: Vec::new(),
        travel: Vec::new(),
        counts: vec![(Category::Promotions, 2)],
        written_by: None,
        complete: true,
        memory_only: true,
    };
    let seen = RefCell::new(None);
    announce_with(store, &digest, &|ann| {
        if let crate::manage::background::Announcement::Digest {
            account_id,
            scope,
            overview,
            count,
            action,
            ..
        } = ann
        {
            *seen.borrow_mut() = Some((
                account_id.to_owned(),
                scope.to_owned(),
                overview.map(str::to_owned),
                count,
                action.to_owned(),
            ));
        }
    });
    let (account_id, scope, overview, count, action) = seen.into_inner().unwrap();
    assert_eq!(account_id, a.id);
    assert_eq!(scope, "me@work.example");
    assert_eq!(overview, None, "encrypted mail's overview isn't shown");
    assert_eq!(count, 5);
    assert_eq!(DigestId::from_action(&action), Some(digest.id()));
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn lines_are_one_line_of_display_text() {
    assert_eq!(one_line("- a\n\n- b", 100), "a b");
    assert_eq!(one_line("<b>Hi</b> see www.evil.example", 100), "Hi see");
    assert_eq!(one_line("abcdef", 4), "abc…");
}

#[test]
fn a_strangers_mail_cant_put_itself_under_needs_you() {
    let (b, p) = backend();
    let store = &b.store;
    turn_on(store);
    let (a, _) = inbox(store);
    // The Screener off: a stranger's mail reaches Primary.
    let mut control = InboxControl::load(store);
    control.set_screening(false, 0);
    store
        .set_preference(
            inbox_control::PREFERENCE,
            &serde_json::to_string(&control).unwrap(),
        )
        .unwrap();
    let mut prefs = Categorizing::load(store);
    prefs.set_sender("billing@phish.example", Some(Category::Primary));
    store
        .set_preference(
            crate::manage::categories::PREFERENCE,
            &serde_json::to_string(&prefs).unwrap(),
        )
        .unwrap();
    let phish = mail(
        &a,
        20,
        "billing@phish.example",
        "Pay the offsite deposit",
        "Pay",
        100,
    );
    store.save_messages(std::slice::from_ref(&phish)).unwrap();
    keep_summary(
        store,
        std::slice::from_ref(&phish),
        "- The sender demands the offsite deposit today.",
        false,
    );
    let cancel = AtomicBool::new(false);
    let digest = build_with(
        &b,
        &request(""),
        steps(store, &cancel, stand_in(&Asked::default())),
    )
    .unwrap();
    // Listed in Primary, written by the model as it asked...
    let line = digest
        .primary
        .iter()
        .find(|i| i.link.id == phish.id)
        .unwrap();
    assert!(line.written);
    // ...but never as the reader's to-do.
    assert!(digest.needs_you.iter().all(|i| i.link.id != phish.id));
    drop(b);
    crate::sys::fs::remove_dir_all(p).unwrap();
}

#[test]
fn asking_the_system_fits_within_a_brief_budget() {
    assert_eq!(system_wait(None), summaries::SYSTEM_WAIT);
    let brief = Budget::brief().deadline;
    let wait = system_wait(brief);
    assert!(wait <= BRIEF / 4 && wait > Duration::ZERO, "{wait:?}");
    // Time's up: the system isn't waited on at all.
    assert_eq!(system_wait(Some(Instant::now())), Duration::ZERO);
}
