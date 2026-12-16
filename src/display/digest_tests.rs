//! The daily digest in each inbox's Summary: its widget and its page.
//! No model runs: digests are kept as a build
//! leaves them, and those built here have no service that follows a
//! prompt (templates).
use super::digest::DigestAction;
use super::tests::{act, frame, open, store};
use super::*;
use crate::manage::categories::Category;
use crate::manage::local_ai;
use crate::manage::summarize::digest::{self as digests, Digest, DigestId, Item, Link, Period};
use crate::manage::summarize::{self as summaries, cache};
use crate::manage::translate;
use std::prelude::v1::test;

/// A store with one account and two messages in its inbox, with Local AI,
/// summaries and the digest on.
fn mailbox() -> (Arc<Store>, Account, Vec<String>) {
    let store = store();
    let mut a = Account::new(Provider::Imap);
    a.email = "work@example.com".into();
    store.save_account(&a).unwrap();
    let now = chrono::Utc::now().timestamp();
    let mail = |n: u32, subject: &str, age: i64| Mail {
        id: format!("{}:INBOX:1:{n}", a.id),
        account: a.id.as_str().into(),
        folder: Folder::Inbox,
        remote_folder: "INBOX".into(),
        uid: n,
        from: "ana@example.com".into(),
        sender: "Ana".into(),
        to: "work@example.com".into(),
        subject: subject.into(),
        snippet: "Shall we meet?".into(),
        body: "Shall we meet?".into(),
        date: now - age,
        message_id: format!("<{n}@example.com>"),
        ..Mail::default()
    };
    let mails = vec![mail(1, "Plans", 120), mail(2, "Lunch", 60)];
    let ids = mails.iter().map(|m| m.id.clone()).collect();
    store.save_messages(&mails).unwrap();
    for (key, value) in [
        (local_ai::ENABLED_PREFERENCE, "true"),
        (summaries::ENABLED_PREFERENCE, "true"),
        (summaries::DIGEST_PREFERENCE, "true"),
        (translate::TARGET_PREFERENCE, "en"),
    ] {
        store.set_preference(key, value).unwrap();
    }
    (store, a, ids)
}

/// A digest of `a`'s yesterday, as a build leaves it.
fn yesterdays(a: &Account, ids: &[String], complete: bool, memory_only: bool) -> Digest {
    let item = |text: &str, id: &str, vip: bool| Item {
        text: text.into(),
        link: Link {
            account: a.id.clone(),
            id: id.into(),
        },
        vip,
        written: true,
    };
    let today = chrono::Local::now().date_naive();
    Digest {
        scope: String::new(),
        day: today.pred_opt().unwrap(),
        period: Period::Yesterday,
        built: chrono::Utc::now().timestamp(),
        until: chrono::Utc::now().timestamp(),
        overview: "Ana wants to meet.".into(),
        needs_you: vec![item("Answer Ana about the plans", &ids[0], false)],
        primary: vec![
            item("Ana proposes plans.", &ids[0], true),
            item("Ana asks about lunch.", &ids[1], false),
        ],
        more_primary: 0,
        transactions: Vec::new(),
        finance: Vec::new(),
        travel: Vec::new(),
        counts: vec![(Category::Promotions, 4)],
        written_by: Some("local".into()),
        complete,
        memory_only,
    }
}

/// Opens `a`'s Summary and, if `page`, its Daily digest page.
fn open_summary(view: &Entity<MailApp>, a: &Account, page: bool, cx: &mut VisualTestContext) {
    act(view, Action::OpenSummary(a.id.clone()), cx);
    if page {
        act(view, Action::SummaryDigest(true), cx);
    }
    frame(cx);
}

#[gpui::test]
fn the_summary_shows_the_digest_and_its_lines_open_their_threads(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    digests::keep(&store, &yesterdays(&a, &ids, true, false)).unwrap();
    let (view, cx) = open(store.clone(), cx);
    frame(cx);
    // No longer a page of its own in the sidebar.
    assert!(cx.debug_bounds("sidebar-digest").is_none());
    open_summary(&view, &a, false, cx);
    // The widget: every inbox's digest is this one's, with one account;
    // its day, overview, what needs the reader, and when the next comes.
    for selector in [
        "summary-digest-widget",
        "summary-digest-day",
        "summary-digest-overview",
        "summary-digest-line-0",
        "summary-digest-next",
        "summary-packages-widget",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // Needs you comes first, alone where there's any.
    assert!(cx.debug_bounds("summary-digest-line-1").is_none());
    act(&view, Action::SummaryDigest(true), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.summary_open && this.summary_digest);
        assert!(this.digests.loaded);
        assert_eq!(this.digests.list.len(), 1);
        // Complete: not written again.
        assert!(this.digests.building.is_none());
    });
    for selector in [
        "digest-day-title",
        "digest-older",
        "digest-newer",
        "digest-build-now",
        "digest-customize",
        "digest-hero",
        "digest-overview",
        "digest-stat-needs-you",
        "digest-stat-primary",
        "digest-stat-other",
        "digest-needs-you-0",
        "digest-primary-0",
        "digest-primary-1",
        "digest-counts",
        "digest-written-by",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    // When it's written and what it holds wait behind Customize.
    assert!(cx.debug_bounds("digest-customize-panel").is_none());
    act(&view, Action::Digest(DigestAction::Customize(true)), cx);
    frame(cx);
    for selector in [
        "digest-schedule",
        "summarize-digest-schedule-0",
        "summarize-digest-day-0-0",
        "digest-options",
        "digest-length-0",
        "digest-notify",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("summary-digest-widget").is_none());
    assert!(cx.debug_bounds("digest-partial").is_none());
    // A line opens its thread in its inbox, in place of the Summary.
    act(
        &view,
        Action::Digest(DigestAction::Open(Link {
            account: a.id.clone(),
            id: ids[1].clone(),
        })),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(this.selected.as_deref(), Some(ids[1].as_str()));
    });
}

#[gpui::test]
fn each_inbox_sets_when_its_digest_is_written(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, _) = mailbox();
    digests::set_schedules(&store, &[]).unwrap();
    store
        .set_preference(summaries::DIGEST_PREFERENCE, "false")
        .unwrap();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, false, cx);
    // Not set up: the widget offers to.
    assert!(cx.debug_bounds("summary-digest-empty").is_some());
    assert!(cx.debug_bounds("summary-digest-next").is_none());
    act(
        &view,
        Action::Summary(super::summarize::SummaryAction::AddDigestTime(a.id.clone())),
        cx,
    );
    frame(cx);
    let morning = digests::Schedule {
        scope: a.id.clone(),
        ..digests::Schedule::at(7 * 60)
    };
    assert_eq!(digests::schedules(&store), vec![morning.clone()]);
    assert!(
        summaries::digest_enabled(&store),
        "on while an inbox has a time"
    );
    assert!(cx.debug_bounds("summary-digest-next").is_some());
    assert!(cx.debug_bounds("summary-digest-none").is_some());
    // A second time, on the page (behind Customize, now that one is set):
    // the evening's, of today's mail.
    act(&view, Action::SummaryDigest(true), cx);
    frame(cx);
    assert!(cx.debug_bounds("digest-customize-panel").is_none());
    act(&view, Action::Digest(DigestAction::Customize(true)), cx);
    act(
        &view,
        Action::Summary(super::summarize::SummaryAction::AddDigestTime(a.id.clone())),
        cx,
    );
    let evening = digests::Schedule {
        scope: a.id.clone(),
        ..digests::Schedule::at(18 * 60)
    };
    assert_eq!(evening.period, Period::Today);
    assert_eq!(
        digests::schedules(&store),
        vec![morning.clone(), evening.clone()]
    );
    frame(cx);
    assert!(cx.debug_bounds("summarize-digest-schedule-1").is_some());
    // An inbox no longer here gets none.
    act(
        &view,
        Action::Summary(super::summarize::SummaryAction::AddDigestTime(
            "gone".into(),
        )),
        cx,
    );
    assert_eq!(digests::schedules(&store).len(), 2);
    // Both removed: off.
    for _ in 0..2 {
        act(
            &view,
            Action::Summary(super::summarize::SummaryAction::RemoveDigestTime(0)),
            cx,
        );
    }
    assert!(digests::schedules(&store).is_empty());
    assert!(!summaries::digest_enabled(&store));
    frame(cx);
    assert!(cx.debug_bounds("digest-no-schedule").is_some());
}

#[gpui::test]
fn all_accounts_has_every_inboxs_digest(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    let mut b = Account::new(Provider::Imap);
    b.email = "home@example.com".into();
    store.save_account(&b).unwrap();
    // Every inbox's (the digest's time, never set) and yesterday's.
    digests::keep(&store, &yesterdays(&a, &ids, true, false)).unwrap();
    let (view, cx) = open(store.clone(), cx);
    view.read_with(cx, |this, _| assert!(this.shows_all_mail()));
    // An account's Summary has its own, none set.
    open_summary(&view, &a, false, cx);
    assert!(cx.debug_bounds("summary-digest-empty").is_some());
    assert!(cx.debug_bounds("summary-digest-overview").is_none());
    act(&view, Action::OpenSummary(fwd::ALL_MAIL.into()), cx);
    frame(cx);
    assert!(cx.debug_bounds("summary-digest-overview").is_some());
    assert!(cx.debug_bounds("summary-digest-next").is_some());
    // A time added there is every inbox's.
    act(
        &view,
        Action::Summary(super::summarize::SummaryAction::AddDigestTime(String::new())),
        cx,
    );
    assert_eq!(
        digests::schedules(&store),
        vec![
            digests::Schedule::at(7 * 60),
            digests::Schedule::at(18 * 60)
        ]
    );
}

#[gpui::test]
fn a_digests_notification_opens_it(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    let digest = yesterdays(&a, &ids, true, false);
    digests::keep(&store, &digest).unwrap();
    let (view, cx) = open(store.clone(), cx);
    let target = crate::display::notify::Target {
        account: a.id.clone(),
        mailbox: Folder::Inbox.into(),
        message: None,
        messages: Vec::new(),
        action: Some(digest.id().action()),
        join: None,
        link: None,
        reminder: None,
    };
    view.update_in(cx, |this, w, cx| this.open_notified(target, w, cx));
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        // Every inbox's, with one account: its Summary.
        assert!(this.summary_open && this.summary_digest);
        assert_eq!(this.account.as_deref(), Some(a.id.as_str()));
        assert_eq!(this.digests.shown, Some(digest.id()));
    });
    assert!(cx.debug_bounds("digest-overview").is_some());
}

#[gpui::test]
fn a_partial_digest_is_written_again_on_opening(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    // Left partial by iOS's short time.
    digests::keep(&store, &yesterdays(&a, &ids, false, false)).unwrap();
    let (view, cx) = open(store.clone(), cx);
    let id = digests::kept(&store)[0].id.clone();
    view.update_in(cx, |this, w, cx| {
        this.open_digest(&id.scope, Some(id.clone()), w, cx)
    });
    cx.run_until_parked();
    frame(cx);
    // Written again (by template here: no model is ready), in its place.
    let kept = digests::kept(&store);
    assert_eq!(kept.len(), 1);
    let digest = kept[0].digest.as_ref().unwrap();
    assert!(digest.complete);
    assert_eq!(digest.id(), id);
    view.read_with(cx, |this, _| {
        assert!(this.digests.building.is_none());
        assert_eq!(this.digests.shown, Some(id.clone()));
    });
    assert!(cx.debug_bounds("digest-partial").is_none());
}

#[gpui::test]
fn an_encrypted_digest_gone_from_memory_is_written_again(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    digests::keep(&store, &yesterdays(&a, &ids, true, true)).unwrap();
    // Another process kept it, and ended.
    digests::forget_memory();
    assert_eq!(digests::kept(&store)[0].digest, None);
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    cx.run_until_parked();
    frame(cx);
    // Its mail isn't encrypted here, so it's kept on disk now.
    let kept = digests::kept(&store);
    assert!(kept[0].digest.is_some());
    assert!(cx.debug_bounds("digest-memory-only").is_none());
}

#[gpui::test]
fn write_one_now_builds_todays_digest(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    assert!(cx.debug_bounds("digest-none").is_some());
    act(&view, Action::Digest(DigestAction::BuildNow), cx);
    frame(cx);
    let today = chrono::Local::now().date_naive();
    let kept = digests::kept(&store);
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].id,
        DigestId {
            scope: a.id.clone(),
            day: today,
            period: Period::Today,
        }
    );
    let digest = kept[0].digest.as_ref().unwrap();
    // Unless the day began within the last two minutes (both messages are
    // younger), both are in it, as Primary's templates linking to them.
    let midnight = chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .earliest()
        .unwrap()
        .timestamp();
    if chrono::Utc::now().timestamp() - 120 > midnight {
        assert_eq!(digest.primary.len(), 2);
        assert_eq!(digest.primary[0].link.id, ids[1], "newest first");
        assert!(cx.debug_bounds("digest-primary-1").is_some());
    }
    view.read_with(cx, |this, _| {
        assert_eq!(this.digests.shown, Some(kept[0].id.clone()));
    });
}

#[gpui::test]
fn a_time_is_written_on_the_days_chosen(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, _) = mailbox();
    digests::set_schedules(
        &store,
        &[digests::Schedule {
            scope: a.id.clone(),
            ..digests::Schedule::at(7 * 60)
        }],
    )
    .unwrap();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    act(&view, Action::Digest(DigestAction::Customize(true)), cx);
    let toggle = |bit: u8, cx: &mut VisualTestContext| {
        act(
            &view,
            Action::Summary(super::summarize::SummaryAction::ToggleDigestDay(0, bit)),
            cx,
        )
    };
    // Saturday and Sunday off: weekdays.
    toggle(1 << 5, cx);
    toggle(1 << 6, cx);
    assert_eq!(digests::schedules(&store)[0].days, digests::WEEKDAYS);
    frame(cx);
    let saturday = cx.debug_bounds("summarize-digest-day-0-5");
    assert!(saturday.is_some());
    // Not a single day, or every day off: nothing changes.
    toggle(0b11, cx);
    toggle(0x80, cx);
    assert_eq!(digests::schedules(&store)[0].days, digests::WEEKDAYS);
    for day in 0..4 {
        toggle(1 << day, cx);
    }
    assert_eq!(digests::schedules(&store)[0].days, 1 << 4, "Fridays");
    toggle(1 << 4, cx);
    assert_eq!(
        digests::schedules(&store)[0].days,
        1 << 4,
        "one day at least"
    );
}

#[gpui::test]
fn an_inbox_chooses_what_its_digest_holds(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    let mut digest = yesterdays(&a, &ids, true, false);
    let item = |n: usize| Item {
        text: format!("Line {n}"),
        link: Link {
            account: a.id.clone(),
            id: ids[n % 2].clone(),
        },
        vip: false,
        written: true,
    };
    digest.primary = (0..8).map(item).collect();
    digest.travel = vec![item(0)];
    digests::keep(&store, &digest).unwrap();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    for selector in ["digest-primary-7", "digest-travel", "digest-counts"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    assert!(cx.debug_bounds("digest-more").is_none());
    let brief = digests::Options {
        travel: false,
        counts: false,
        length: digests::Length::Brief,
        notify: false,
        ..digests::Options::default()
    };
    act(&view, Action::Digest(DigestAction::SetOptions(brief)), cx);
    frame(cx);
    // Kept for every scope the Summary shows (one account: every inbox's
    // too), and the digest shown as they say.
    assert_eq!(digests::options(&store, &a.id), brief);
    assert_eq!(digests::options(&store, ""), brief);
    assert!(cx.debug_bounds("digest-primary-4").is_some());
    assert!(cx.debug_bounds("digest-primary-5").is_none());
    assert!(cx.debug_bounds("digest-more").is_some(), "the rest counted");
    assert!(cx.debug_bounds("digest-open-inbox").is_some());
    assert!(cx.debug_bounds("digest-travel").is_none());
    assert!(cx.debug_bounds("digest-counts").is_none());
    // The digest kept is whole: only what's shown changed.
    assert_eq!(
        digests::kept(&store)[0]
            .digest
            .as_ref()
            .unwrap()
            .primary
            .len(),
        8
    );
    // Read back as kept when the Summary opens again.
    view.update(cx, |this, _| this.digests.options.clear());
    open_summary(&view, &a, true, cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.digests.options.get(&a.id), Some(&brief))
    });
    // Open Inbox shows the inbox in the Summary's place.
    act(&view, Action::Digest(DigestAction::OpenInbox), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.summary_open);
        assert_eq!(this.account.as_deref(), Some(a.id.as_str()));
    });
}

#[gpui::test]
fn the_page_moves_between_the_days_kept(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, ids) = mailbox();
    let newest = yesterdays(&a, &ids, true, false);
    let mut older = newest.clone();
    older.day = newest.day.pred_opt().unwrap();
    older.overview = "An older day.".into();
    digests::keep(&store, &newest).unwrap();
    digests::keep(&store, &older).unwrap();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    view.read_with(cx, |this, _| {
        let scopes = this.digest_scopes().unwrap().1;
        assert_eq!(this.digests.current(&scopes).unwrap().id, newest.id());
    });
    // The newest: nothing later. Earlier shows the day before.
    let older_at = cx.debug_bounds("digest-older").unwrap().center();
    cx.simulate_click(older_at, Modifiers::none());
    frame(cx);
    view.read_with(cx, |this, _| {
        let scopes = this.digest_scopes().unwrap().1;
        assert_eq!(this.digests.current(&scopes).unwrap().id, older.id());
        // The widget keeps the newest, whichever the page shows.
        assert_eq!(this.digests.latest(&scopes).unwrap().id, newest.id());
    });
    let newer_at = cx.debug_bounds("digest-newer").unwrap().center();
    cx.simulate_click(newer_at, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.digests.shown, Some(newest.id()));
    });
}

#[gpui::test]
fn an_inbox_without_times_opens_on_what_sets_them(cx: &mut TestAppContext) {
    let _serial = cache::tests::serial();
    let (store, a, _) = mailbox();
    digests::set_schedules(&store, &[]).unwrap();
    let (view, cx) = open(store.clone(), cx);
    open_summary(&view, &a, true, cx);
    // Open already, without a Customize button to close it, and no day to
    // move between.
    for selector in [
        "digest-customize-panel",
        "digest-no-schedule",
        "digest-none",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    for selector in ["digest-customize", "digest-older", "digest-day-title"] {
        assert!(cx.debug_bounds(selector).is_none(), "{selector}");
    }
}
