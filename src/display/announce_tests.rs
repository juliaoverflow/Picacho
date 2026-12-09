//! Announcements for screen readers: notices, sync progress and errors are
//! live regions in the window in front, said once, and gone after a while.
use super::announce::{
    Announcer, MAX_CHARS, PROGRESS_EVERY, Politeness, QUIET, SHOWN, Say, Work, clean,
};
use super::tests::{frame, two_accounts};
use super::*;
use std::prelude::v1::test;
use std::time::Instant;

/// The window's accessibility tree, as the last frame gave it.
fn tree(cx: &mut VisualTestContext) -> serde_json::Value {
    let json = cx
        .update(|w, _| w.debug_a11y_tree_json())
        .unwrap_or_default();
    serde_json::from_str(&json).unwrap_or_default()
}

/// The live regions in the tree: (value, politeness, atomic), in no order.
pub(super) fn live_regions(cx: &mut VisualTestContext) -> Vec<(String, String, bool)> {
    frame(cx);
    cx.run_until_parked();
    let tree = tree(cx);
    let Some(nodes) = tree["nodes"].as_object() else {
        return vec![];
    };
    let mut out: Vec<_> = nodes
        .values()
        .filter_map(|node| {
            let aria = &node["aria"];
            let live = aria["live"].as_str()?;
            Some((
                aria["value"].as_str().unwrap_or_default().to_owned(),
                live.to_owned(),
                aria["atomic"].as_bool().unwrap_or(false),
            ))
        })
        .collect();
    out.sort();
    out
}

/// A window in front with a screen reader listening.
fn listening(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.update(|w, _| w.activate_window());
    cx.simulate_accessibility_activation();
    (view, cx)
}

fn polite(text: &str) -> (String, String, bool) {
    (text.to_owned(), "Polite".to_owned(), true)
}

fn assertive(text: &str) -> (String, String, bool) {
    (text.to_owned(), "Assertive".to_owned(), true)
}

#[test]
fn text_is_cleaned_for_speech_and_kept_short() {
    assert_eq!(
        clean("  Moved\n\tto   Archive \r\n").as_deref(),
        Some("Moved to Archive")
    );
    assert_eq!(clean("a\u{0}b\u{7}c").as_deref(), Some("a b c"));
    assert_eq!(clean(""), None);
    assert_eq!(clean(" \n\t\u{1b} "), None);
    // Fluent's isolation marks stay: screen readers skip them.
    assert_eq!(
        clean("\u{2068}Work\u{2069} failed").as_deref(),
        Some("\u{2068}Work\u{2069} failed")
    );

    // Long text: cut at a word, with an ellipsis, never past the limit.
    let words = "word ".repeat(200);
    let cut = clean(&words).unwrap();
    assert!(cut.chars().count() <= MAX_CHARS, "{}", cut.chars().count());
    assert!(cut.ends_with("word…"), "{cut}");
    // One long word: cut inside it, on a character boundary.
    let wide = "é".repeat(MAX_CHARS * 2);
    let cut = clean(&wide).unwrap();
    assert_eq!(cut.chars().count(), MAX_CHARS);
    assert!(cut.ends_with('…'));
    // Exactly at the limit: kept whole.
    let exact = "x".repeat(MAX_CHARS);
    assert_eq!(clean(&exact).as_deref(), Some(exact.as_str()));
    // Huge input stays bounded.
    let huge = "x".repeat(10 * 1024 * 1024);
    assert_eq!(clean(&huge).unwrap().chars().count(), MAX_CHARS);
}

#[test]
fn announcements_belong_to_their_window_and_repeat_only_after_a_pause() {
    let window = WindowId::from(1);
    let other = WindowId::from(2);
    let mut a = Announcer::default();
    let t0 = Instant::now();
    let first = a
        .push("Archived", Politeness::Polite, Some(window), t0)
        .unwrap();
    // The same words straight after: one announcement.
    assert_eq!(
        a.push("Archived", Politeness::Polite, Some(window), t0),
        None
    );
    // Assertive is a slot of its own.
    let error = a
        .push("Couldn't archive", Politeness::Assertive, Some(window), t0)
        .unwrap();
    let said: Vec<_> = a.for_window(window, t0).collect();
    assert_eq!(said.len(), 2);
    assert_eq!(said[0].0, first);
    assert_eq!(said[0].1.as_ref(), "Archived");
    assert_eq!(
        said[1],
        (error, "Couldn't archive".into(), Politeness::Assertive)
    );
    // Another window says nothing of them.
    assert_eq!(a.for_window(other, t0).count(), 0);
    // After a pause, the same words are a new announcement (a new node).
    let later = t0 + Duration::from_secs(3);
    let again = a
        .push("Archived", Politeness::Polite, Some(window), later)
        .unwrap();
    assert!(again > first);
    // Shown its time: no longer drawn, then removed.
    assert_eq!(a.for_window(window, later + SHOWN).count(), 0);
    assert!(a.expire(again));
    assert!(!a.expire(again), "expired once");
    assert!(!a.expire(first), "replaced before");
    assert!(a.expire(error));
    assert!(a.is_empty());
    // Nothing to say: nothing kept.
    assert_eq!(
        a.push(" \n ", Politeness::Polite, Some(window), later),
        None
    );
    assert!(a.is_empty());
}

#[test]
fn progress_is_quiet_at_first_then_sparse_and_ends_only_where_it_began() {
    let mut a = Announcer::default();
    let t0 = Instant::now();
    // Work over within the quiet time says nothing, start or end.
    assert_eq!(a.progress(Work::Download, 1, 10, t0), Say::Nothing);
    assert_eq!(
        a.progress(Work::Download, 5, 10, t0 + QUIET / 2),
        Say::Nothing
    );
    assert_eq!(
        a.progress(Work::Download, 10, 10, t0 + QUIET / 2),
        Say::Nothing
    );
    assert_eq!(a.followed(), 0);

    // Longer work: said once past the quiet time, then at most every
    // PROGRESS_EVERY, then its end.
    assert_eq!(a.progress(Work::Download, 1, 100, t0), Say::Nothing);
    let first = t0 + QUIET;
    assert_eq!(a.progress(Work::Download, 10, 100, first), Say::Progress);
    assert_eq!(
        a.progress(Work::Download, 20, 100, first + PROGRESS_EVERY / 2),
        Say::Nothing
    );
    assert_eq!(
        a.progress(Work::Download, 50, 100, first + PROGRESS_EVERY),
        Say::Progress
    );
    assert_eq!(
        a.progress(Work::Download, 100, 100, first + PROGRESS_EVERY),
        Say::Done
    );
    assert_eq!(a.followed(), 0);

    // Stopped (paused) after it was said: its end is said once.
    assert_eq!(a.progress(Work::Download, 1, 100, t0), Say::Nothing);
    assert_eq!(
        a.progress(Work::Download, 2, 100, t0 + QUIET),
        Say::Progress
    );
    assert_eq!(a.finish(&Work::Download), Say::Done);
    assert_eq!(a.finish(&Work::Download), Say::Nothing);

    // Forgotten: nothing said of it.
    let listing = Work::Catalog("a".into(), "inbox".into());
    assert_eq!(a.progress(listing.clone(), 1, 100, t0), Say::Nothing);
    assert_eq!(
        a.progress(listing.clone(), 2, 100, t0 + QUIET),
        Say::Progress
    );
    a.forget(&listing);
    assert_eq!(a.finish(&listing), Say::Nothing);
    // Nothing to do (no total) isn't progress.
    assert_eq!(a.progress(listing, 0, 0, t0), Say::Nothing);
}

#[test]
fn followed_work_is_bounded() {
    let mut a = Announcer::default();
    let t0 = Instant::now();
    for i in 0..100 {
        let at = t0 + Duration::from_millis(i);
        a.progress(Work::Catalog("a".into(), format!("box{i}")), 1, 10, at);
    }
    assert!(a.followed() <= 16, "{}", a.followed());
    // The newest is still followed.
    assert_eq!(
        a.progress(
            Work::Catalog("a".into(), "box99".into()),
            2,
            10,
            t0 + QUIET * 2
        ),
        Say::Progress
    );
}

#[gpui::test]
fn notices_are_live_regions_in_the_window_in_front(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    assert!(live_regions(cx).is_empty(), "nothing to say yet");

    view.update(cx, |this, cx| {
        this.notice("Moved 3 messages to Archive", false, cx)
    });
    assert_eq!(
        live_regions(cx),
        vec![polite("Moved 3 messages to Archive")]
    );
    // The toast itself is a status to find, not a second live region.
    let toast = tree(cx)["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|n| n["aria"]["role"] == "Status")
        .cloned()
        .expect("the toast's status");
    assert_eq!(toast["aria"]["label"], "Moved 3 messages to Archive");
    assert!(toast["aria"]["live"].is_null());

    // An error interrupts.
    view.update(cx, |this, cx| {
        this.notice("Couldn't move the messages", true, cx)
    });
    assert_eq!(
        live_regions(cx),
        vec![
            assertive("Couldn't move the messages"),
            polite("Moved 3 messages to Archive"),
        ]
    );

    // Gone once shown their time: a screen reader starting later doesn't
    // hear them.
    cx.executor().advance_clock(SHOWN + Duration::from_secs(1));
    cx.run_until_parked();
    assert!(live_regions(cx).is_empty());
}

#[gpui::test]
fn the_same_notice_again_is_a_new_announcement(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    let window = cx.update(|w, _| w.window_handle().window_id());
    let seq = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            cx.global::<Announcer>()
                .for_window(window, Instant::now())
                .map(|(seq, ..)| seq)
                .collect::<Vec<_>>()
        })
    };
    view.update(cx, |this, cx| this.notice("Saved", false, cx));
    let first = seq(cx);
    // Set twice by one action: said once.
    view.update(cx, |this, cx| this.notice("Saved", false, cx));
    assert_eq!(seq(cx), first);
    // Expired, then the same words: a node of its own, so it is said.
    cx.executor().advance_clock(SHOWN + Duration::from_secs(1));
    cx.run_until_parked();
    assert!(seq(cx).is_empty());
    view.update(cx, |this, cx| this.notice("Saved", false, cx));
    let again = seq(cx);
    assert_eq!(again.len(), 1);
    assert!(again[0] > first[0]);
    assert_eq!(live_regions(cx), vec![polite("Saved")]);
}

#[gpui::test]
fn nothing_is_announced_without_a_window_in_front(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    cx.simulate_accessibility_activation();
    view.update(cx, |this, cx| this.notice("Moved to Trash", false, cx));
    assert!(live_regions(cx).is_empty());
    assert!(
        cx.update(|_, cx| cx.try_global::<Announcer>().is_none_or(Announcer::is_empty)),
        "nothing kept to say later"
    );
}

#[gpui::test]
fn account_problems_are_said_once_and_sign_in_problems_at_once(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let label = view.read_with(cx, |this, _| this.accounts[0].label().to_owned());
    let dropped: anyhow::Result<()> = Err(anyhow::anyhow!("Connection reset"));
    view.update(cx, |this, cx| {
        this.account_result(&id, IssueSource::Sync("inbox".into()), &dropped, cx)
    });
    let said = live_regions(cx);
    assert_eq!(said.len(), 1);
    let (text, politeness, _) = &said[0];
    assert_eq!(politeness, "Polite");
    assert!(
        text.contains(&label) && text.contains("Connection reset"),
        "{text}"
    );
    assert!(
        text.contains(IssueSource::Sync("inbox".into()).label()),
        "{text}"
    );

    // The same failure at the next check: not said again.
    cx.executor().advance_clock(SHOWN + Duration::from_secs(1));
    cx.run_until_parked();
    view.update(cx, |this, cx| {
        this.account_result(&id, IssueSource::Sync("inbox".into()), &dropped, cx)
    });
    assert!(live_regions(cx).is_empty());

    // A refused sign-in stops the account: assertive.
    let refused: anyhow::Result<()> = Err(anyhow::anyhow!("Invalid credentials")
        .context(crate::manage::status::AccessFailure::Authentication));
    view.update(cx, |this, cx| {
        this.account_result(&id, IssueSource::Sync("inbox".into()), &refused, cx)
    });
    let said = live_regions(cx);
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].1, "Assertive");

    // Fixed: nothing said; failing again later is news again.
    view.update(cx, |this, cx| {
        this.account_result(&id, IssueSource::Sync("inbox".into()), &Ok(()), cx)
    });
    cx.executor().advance_clock(SHOWN + Duration::from_secs(1));
    cx.run_until_parked();
    // (The other account, without saved credentials in tests, fails its
    // own checks meanwhile, and says so.)
    let about = |cx: &mut VisualTestContext| {
        live_regions(cx)
            .into_iter()
            .filter(|(text, ..)| text.starts_with(&format!("{label}:")))
            .count()
    };
    assert_eq!(about(cx), 0);
    view.update(cx, |this, cx| {
        this.account_result(&id, IssueSource::Sync("inbox".into()), &dropped, cx)
    });
    assert_eq!(about(cx), 1);
}

#[gpui::test]
fn refresh_says_it_started_and_how_it_ended(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    let (first, second, second_label) = view.read_with(cx, |this, _| {
        (
            this.accounts[0].id.clone(),
            this.accounts[1].id.clone(),
            this.accounts[1].label().to_owned(),
        )
    });
    // Both accounts answer.
    view.update(cx, |this, cx| {
        this.manual_refresh.insert((first.clone(), "inbox".into()));
        this.announce_refresh_started(cx);
    });
    assert_eq!(
        live_regions(cx),
        vec![polite(t!("ui-checking-the-server-for-mail"))]
    );
    view.update(cx, |this, cx| {
        this.manual_refresh.clear();
        this.announce_refresh_finished(cx);
        // Said once.
        this.announce_refresh_finished(cx);
        assert!(this.refresh_failures.is_none());
    });
    assert_eq!(
        live_regions(cx),
        vec![polite(t!("announce-checked-for-mail"))]
    );

    // One can't be reached: said at once, by name, once both are done.
    view.update(cx, |this, cx| {
        this.manual_refresh.insert((first.clone(), "inbox".into()));
        this.manual_refresh.insert((second.clone(), "inbox".into()));
        this.announce_refresh_started(cx);
        this.manual_refresh
            .remove(&(second.clone(), "inbox".into()));
        this.note_refresh_failure(&second);
        this.note_refresh_failure(&second);
        this.announce_refresh_finished(cx);
        assert_eq!(
            this.refresh_failures.as_deref(),
            Some(&[second_label.clone()][..])
        );
        this.manual_refresh.clear();
        this.announce_refresh_finished(cx);
    });
    let expected = t!(
        "ui-couldnt-be-reached-refresh-to-try",
        accounts = second_label
    );
    let said = live_regions(cx);
    assert!(said.contains(&assertive(&expected)), "{said:?}");

    // A sync that wasn't Refresh's says nothing of it.
    view.update(cx, |this, cx| {
        this.note_refresh_failure(&first);
        this.announce_refresh_finished(cx);
        assert!(this.refresh_failures.is_none());
    });
}

#[gpui::test]
fn long_downloads_say_how_far_and_when_done(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    // A short download: nothing at all.
    view.update(cx, |this, cx| {
        this.download.total = 100;
        this.download.missing = 90;
        this.download.active = true;
        this.announce_download(cx);
        this.download.missing = 0;
        this.download.active = false;
        this.announce_download(cx);
    });
    assert!(live_regions(cx).is_empty());

    // One running past the quiet time.
    let started = Instant::now()
        .checked_sub(QUIET * 2)
        .expect("a clock this far along");
    cx.update(|_, cx| {
        cx.default_global::<Announcer>()
            .progress(Work::Download, 1, 2000, started)
    });
    view.update(cx, |this, cx| {
        this.download.total = 2000;
        this.download.missing = 1500;
        this.download.active = true;
        this.announce_download(cx);
    });
    let progress = t!(
        "announce-downloading",
        done = fmt_count(500),
        total = fmt_count(2000)
    );
    assert_eq!(live_regions(cx), vec![polite(&progress)]);
    view.update(cx, |this, cx| {
        this.download.missing = 0;
        this.download.active = false;
        this.announce_download(cx);
    });
    let done = t!(
        "ui-all-messages-downloaded",
        shown = fmt_count(2000),
        count = 2000
    );
    assert_eq!(live_regions(cx), vec![polite(&done)]);
}

#[gpui::test]
fn paused_downloads_say_so_where_their_progress_was_said(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    let started = Instant::now().checked_sub(QUIET * 2).unwrap();
    cx.update(|_, cx| {
        let a = cx.default_global::<Announcer>();
        a.progress(Work::Download, 1, 10, started);
        assert_eq!(
            a.progress(Work::Download, 2, 10, Instant::now()),
            Say::Progress
        );
    });
    view.update(cx, |this, cx| {
        this.download.total = 10;
        this.download.missing = 5;
        this.download.active = false;
        this.download.paused = true;
        this.announce_download(cx);
    });
    assert_eq!(live_regions(cx), vec![polite(t!("ui-download-paused"))]);
}

#[gpui::test]
fn only_the_open_mailboxs_listing_is_announced(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    let key = ("acct".to_owned(), "inbox".to_owned());
    let work = Work::Catalog(key.0.clone(), key.1.clone());
    let started = Instant::now().checked_sub(QUIET * 2).unwrap();
    cx.update(|_, cx| {
        cx.default_global::<Announcer>()
            .progress(work.clone(), 1, 5000, started)
    });
    // Not the open mailbox: forgotten, nothing said.
    view.update(cx, |this, cx| {
        let progress = super::catalog::Progress {
            cataloged: 200,
            total: 5000,
        };
        this.announce_catalog(&key, progress, false, cx);
    });
    assert!(live_regions(cx).is_empty());
    assert_eq!(
        cx.update(|_, cx| cx.default_global::<Announcer>().finish(&work)),
        Say::Nothing
    );

    // The open one, listed for a while: how far, then done.
    cx.update(|_, cx| {
        cx.default_global::<Announcer>()
            .progress(work.clone(), 1, 5000, started)
    });
    view.update(cx, |this, cx| {
        let progress = super::catalog::Progress {
            cataloged: 1200,
            total: 5000,
        };
        this.announce_catalog(&key, progress, true, cx);
    });
    let listing = t!(
        "announce-listing-mail",
        listed = fmt_count(1200),
        total = fmt_count(5000)
    );
    assert_eq!(live_regions(cx), vec![polite(&listing)]);
    view.update(cx, |this, cx| {
        let progress = super::catalog::Progress {
            cataloged: 5000,
            total: 5000,
        };
        this.announce_catalog(&key, progress, true, cx);
    });
    let listed = t!(
        "announce-listed-mail",
        shown = fmt_count(5000),
        count = 5000
    );
    assert_eq!(live_regions(cx), vec![polite(&listed)]);
}

#[gpui::test]
fn a_composers_error_is_said_at_once(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    // No recipient: it says why it didn't send, where focus is.
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    let error = composer
        .read_with(cx, |c, _| c.error.clone())
        .expect("a reason it didn't send");
    assert_eq!(live_regions(cx), vec![assertive(&error)]);
}

#[gpui::test]
fn sending_is_announced_as_the_composer_leaves(cx: &mut TestAppContext) {
    let (view, cx) = listening(cx);
    view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
    let composer = view.read_with(cx, |this, _| this.composers[0].clone());
    composer.update_in(cx, |c, w, cx| c.fill("ana@example.com", "Plans", w, cx));
    cx.run_until_parked();
    composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
    cx.run_until_parked();
    assert!(
        live_regions(cx).contains(&polite(t!("compose-sending"))),
        "{:?}",
        live_regions(cx)
    );
}

#[test]
fn errors_are_assertive_and_the_rest_polite() {
    assert_eq!(Politeness::of_error(true), Politeness::Assertive);
    assert_eq!(Politeness::of_error(false), Politeness::Polite);
}
