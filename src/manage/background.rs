//! Checking for new mail while Picacho has no window: on a desktop once the
//! last window closes (when Picacho keeps running in the background), and on
//! Android once the activity is gone while the mail service keeps the app's
//! process alive. iOS doesn't let apps run on: it wakes Picacho now and then
//! for a moment (background app refresh), which does one pass of the same
//! work (`check_once`).
//!
//! The window does this itself while it is open (`MailApp`); the monitor is
//! the same work without any interface: it keeps an IDLE (or Proton events)
//! watch on each inbox, checks inboxes on their schedule, and announces new
//! unread mail. It also sends scheduled mail (Send Later) once due,
//! brings snoozed messages back to the inbox, and reminds about sent mail
//! nobody replied to (follow-up reminders), announcing each. It runs on a
//! thread of its own, so it needs no GPUI, and shares the app's `Backend`
//! (its account locks, connections and sessions).
//!
//! Where summaries as mail arrives are on (`summarize::ahead`), each check
//! notes its new threads and threads with a new message, beside hiding
//! sign-in codes from announcements; the monitor writes their summaries on
//! a thread of its own (`summaries`), so a model taking minutes never holds
//! up a check, and stops it at once when dropped. On a desktop, where it
//! runs in a process of its own that quits when a window opens, it leaves
//! encrypted mail (summarized in memory only) to the reader
//! (`ahead::Limit::MONITOR`). `check_once` writes a
//! couple after its checks (`ahead::Limit::BRIEF`), resumably: what it
//! doesn't get to waits in the store for the next pass.
//!
//! The daily digest (`summarize::digest`) is built where it's due: the
//! monitor looks each tick and builds it on its summaries' thread (then
//! writes digest lines ahead of time, `digest::warm`); `check_once` builds
//! it right after its checks, within `digest::Budget::brief` (iOS's time
//! is short), before any summary. Each is announced
//! (`Announcement::Digest`).
//!
//! Only one of the window and the monitor watches at a time: starting either
//! ends the other's watches (`Backend::stop_all_watching`). Dropping the
//! monitor ends its watches at once and lets its thread finish what it was
//! doing (one check or send at most) without waiting for it, so opening the
//! window never stalls on the network. A scheduled message the window finds
//! due while the monitor still sends it isn't sent twice
//! (`Backend::send_scheduled`). The thread then ends, dropping its
//! share of the backend.
use super::{
    automation::{AccountSync, Cancel, OnAccount, SkipReason, SyncOutcome},
    backend::{Backend, outbox},
    local_ai::{self, otp},
    model::*,
    status::AccessFailure,
    summarize::{ahead, digest},
};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use web_time::Instant;

/// The preference that keeps Picacho running in the background once its
/// windows close (on Android: the mail service). On unless turned off.
pub const PREFERENCE: &str = "background";
/// The preference that shows the tray icon while a window is open too. While
/// Picacho runs in the background the icon always shows.
pub const TRAY_PREFERENCE: &str = "tray_icon";
/// The preference that starts Picacho in the background (no window) when
/// the person signs in to their computer (desktop). Off unless turned on.
pub const STARTUP_PREFERENCE: &str = "start_in_background";

pub fn enabled(store: &super::store::Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

pub fn tray_while_open(store: &super::store::Store) -> bool {
    store.preference(TRAY_PREFERENCE).as_deref() == Some("true")
}

/// Whether Picacho starts in the background at sign-in. Only while it may
/// run in the background at all: the background process quits at once
/// otherwise.
pub fn starts_at_login(store: &super::store::Store) -> bool {
    enabled(store) && store.preference(STARTUP_PREFERENCE).as_deref() == Some("true")
}

/// How often the monitor looks for checks that are due, as the window does.
const TICK: Duration = Duration::from_secs(20);
/// How many of the newest inbox messages each check lists, as the window's.
const CHECK_LIMIT: usize = 100;
/// How many a pushed check lists (`check_pushed`, in iOS's Notification
/// Service Extension, which is ended past 24 MB): a push announces what
/// just came, the newest few.
const PUSHED_CHECK_LIMIT: usize = 25;
/// New mail older than this isn't announced: it arrived long before, while
/// nothing was checking, and was likely read elsewhere.
const RECENT_SECONDS: i64 = 2 * 86400;

/// After a send or a wake that failed in a way that may pass (offline, the
/// server away), the next try waits this long, as the window's does.
const RETRY: Duration = Duration::from_secs(5 * 60);
/// How often a check asked for looks whether it was cancelled while it
/// waits for the monitor (`Checker::check_reporting`).
#[cfg_attr(target_os = "android", allow(dead_code))]
const CANCEL_EVERY: Duration = Duration::from_millis(100);
/// Threads waiting to be summarized are looked at again this often even
/// when nothing new arrived (a pass may have stopped, or a model come).
const SUMMARIES_AGAIN: Duration = Duration::from_secs(5 * 60);

/// What the monitor tells the person, by system notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Announcement<'a> {
    /// New unread mail: the latest message's sender and subject (as it may
    /// be shown), and how many arrived.
    /// `account_id` and `message` (the latest's id) say where tapping the
    /// notification goes.
    NewMail {
        account: &'a str,
        account_id: &'a str,
        message: &'a str,
        /// Every new message's id, for the notification's buttons.
        messages: &'a [&'a str],
        sender: &'a str,
        subject: &'a str,
        count: usize,
    },
    /// Snoozed messages came back to the inbox: the latest's sender,
    /// subject and Message-ID, and how many.
    BackFromSnooze {
        account: &'a str,
        account_id: &'a str,
        message_id: &'a str,
        sender: &'a str,
        subject: &'a str,
        count: usize,
    },
    /// Sent messages waited on got no reply by their reminder's time: the
    /// latest's recipients, subject and Message-ID, and how many.
    NoReply {
        account: &'a str,
        account_id: &'a str,
        message_id: &'a str,
        to: &'a str,
        subject: &'a str,
        count: usize,
    },
    /// People kept in touch with are due: the most overdue's name (or
    /// address), and how many.
    KeepInTouch { name: &'a str, count: usize },
    /// A scheduled message went, or one waiting in the Outbox (`outbox`).
    ScheduledSent {
        account: &'a str,
        account_id: &'a str,
        to: &'a str,
        subject: &'a str,
        outbox: bool,
    },
    /// The daily digest was built: `scope` ("All inboxes", or an
    /// account's address) and `day` as they read, its overview (`None`
    /// where it holds encrypted mail: then only how much it holds), how
    /// many conversations and messages it tells of and how many need the
    /// reader. Tapping it opens the digest: `action` (`DigestId::action`)
    /// on `account_id`.
    Digest {
        account_id: &'a str,
        scope: &'a str,
        day: &'a str,
        overview: Option<&'a str>,
        count: usize,
        needs_you: usize,
        action: &'a str,
    },
    /// A scheduled message couldn't be sent; it stays in Drafts, saying why
    /// (or in the Outbox, for one that waited there: `outbox`).
    /// `account_id` is `None` when its account was removed.
    ScheduledFailed {
        account: &'a str,
        account_id: Option<&'a str>,
        draft: &'a str,
        subject: &'a str,
        error: &'a str,
        outbox: bool,
    },
}

/// Shows an announcement (`display::notify::announce`).
pub type Announce = Box<dyn Fn(Announcement<'_>) + Send>;

/// Announces `digest` with `announce`.
fn announce_digest(store: &super::store::Store, announce: &Announce, digest: &digest::Digest) {
    digest::announce_with(store, digest, &|a| announce(a));
}

/// The running monitor; dropping it stops it.
pub struct Monitor {
    shared: Arc<Shared>,
    wake: mpsc::Sender<Wake>,
    /// Disconnects once the thread has ended (its sender drops with it).
    done: Option<mpsc::Receiver<()>>,
}

/// The longest `stop_and_wait` waits for a scheduled message to finish
/// sending.
const SEND_WAIT: Duration = Duration::from_secs(180);

struct Shared {
    backend: Arc<Backend>,
    /// Set once the monitor is dropped. Held while the thread starts
    /// watches, so none starts after `Drop` ended them.
    stopped: Mutex<bool>,
    /// Set when the system ends a single pass's time (`check_once`), and
    /// once the monitor is dropped (so a summary being written stops).
    cancel: Arc<AtomicBool>,
    /// Loads no model (a push's check in iOS's Notification Service
    /// Extension, whose memory is small): codes are hidden by their shape,
    /// and new mail isn't sorted into categories by the model.
    light: bool,
}

#[cfg_attr(target_os = "android", allow(dead_code))]
enum Wake {
    /// A watch heard of a change in this account's inbox.
    Pushed(String),
    /// The command line asks for these accounts (all of them for `None`)
    /// to be checked now, and what came of each (`Checker`), told of each
    /// as it is done too where asked.
    Check(CheckAsked),
    /// A program wrote, changed or deleted one of this account's drafts
    /// (`Checker::upload_drafts`): taken to its server with the next pass.
    Drafts(String),
    Stop,
}

/// A check the command line asked for.
struct CheckAsked {
    /// Its accounts (all for `None`).
    ids: Option<Vec<String>>,
    /// Where to say what came of each.
    done: mpsc::Sender<Vec<AccountSync>>,
    /// Who hears of each as it's done.
    each: Option<OnAccount>,
    /// Once cancelled, its accounts aren't checked for it (those the
    /// schedule has due still are), nor is it told or answered.
    cancel: Cancel,
}

impl CheckAsked {
    /// Whether it names account `id` and still waits for it.
    fn wants(&self, id: &str) -> bool {
        !self.cancel.is_cancelled()
            && self
                .ids
                .as_ref()
                .is_none_or(|ids| ids.iter().any(|i| i == id))
    }
}

/// Asks the monitor to check accounts now (`picacho sync`, answered by the
/// background process): their checks are the monitor's own, in turn with
/// its others, so nothing is checked twice at once nor announced twice.
#[derive(Clone)]
#[cfg_attr(target_os = "android", allow(dead_code))]
pub struct Checker(mpsc::Sender<Wake>);

#[cfg_attr(target_os = "android", allow(dead_code))]
impl Checker {
    /// Checks the accounts `ids` (every account for `None`) with the
    /// monitor's next pass, waiting up to `wait` for what came of each,
    /// and telling `each` (it must not block: it's called on the
    /// monitor's thread) of every account as the pass checks it. `None`
    /// when the monitor stopped first, took longer, or `cancel` said so
    /// first (its accounts not yet checked then aren't, for it).
    pub fn check_reporting(
        &self,
        ids: Option<Vec<String>>,
        wait: Duration,
        each: Option<OnAccount>,
        cancel: Cancel,
    ) -> Option<Vec<AccountSync>> {
        let (done, outcome) = mpsc::channel();
        let asked = CheckAsked {
            ids,
            done,
            each,
            cancel: cancel.clone(),
        };
        self.0.send(Wake::Check(asked)).ok()?;
        let deadline = Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match outcome.recv_timeout(left.min(CANCEL_EVERY)) {
                Ok(accounts) => return Some(accounts),
                Err(mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {
                    if cancel.is_cancelled() {
                        return None;
                    }
                }
                Err(_) => return None,
            }
        }
    }
}

#[cfg_attr(target_os = "android", allow(dead_code))]
impl Checker {
    /// Takes `account`'s drafts to its server's Drafts folder with the
    /// monitor's next pass (now, unless it's checking), as the window would
    /// after a program wrote one: once, never for an account that can't
    /// sign in or whose server asked to wait. False once the monitor
    /// stopped.
    pub fn upload_drafts(&self, account: &str) -> bool {
        self.0.send(Wake::Drafts(account.to_owned())).is_ok()
    }
}

/// Takes `account`'s drafts to its server's Drafts folder now
/// (`Backend::sync_drafts`, by the account's own network), where no
/// monitor runs: after the command line, answering itself, wrote one.
/// `None` when not tried: a POP3 account (no Drafts on the server), one
/// whose server asked to wait, or one that's gone.
pub fn upload_drafts(backend: &Backend, account: &str) -> Option<anyhow::Result<usize>> {
    let a = backend
        .store
        .accounts()
        .ok()?
        .into_iter()
        .find(|a| a.id == account)?;
    if a.provider == Provider::Pop3 || backend.throttled_until(&a.id).is_some() {
        return None;
    }
    let _route = crate::sync::proxy::scope(&a.id);
    Some(backend.sync_drafts(&a))
}

impl Monitor {
    /// Starts watching and checking every account's inbox, announcing new
    /// mail with `announce`. Watches someone else started end first.
    pub fn start(backend: Arc<Backend>, announce: Announce) -> std::io::Result<Self> {
        backend.stop_all_watching();
        let (wake, woken) = mpsc::channel();
        let shared = Arc::new(Shared {
            backend,
            stopped: Mutex::new(false),
            cancel: Arc::default(),
            light: false,
        });
        let thread_shared = shared.clone();
        let thread_wake = wake.clone();
        let (finished, done) = mpsc::channel::<()>();
        let (summarize, summarizing) = mpsc::channel::<()>();
        let summaries_shared = shared.clone();
        // Both threads announce: the checks' new mail, the summaries'
        // thread its digests.
        let announce = Arc::new(Mutex::new(announce));
        let digests_announce = announce.clone();
        crate::sys::thread::Builder::new()
            .name("picacho-summaries".into())
            .spawn(move || {
                let announce: Announce = Box::new(move |a| {
                    (digests_announce.lock().unwrap_or_else(|e| e.into_inner()))(a)
                });
                summaries(&summaries_shared, summarizing, &announce)
            })?;
        crate::sys::thread::Builder::new()
            .name("picacho-background".into())
            .spawn(move || {
                let _finished = finished;
                let announce: Announce =
                    Box::new(move |a| (announce.lock().unwrap_or_else(|e| e.into_inner()))(a));
                run(&thread_shared, thread_wake, woken, announce, summarize)
            })?;
        Ok(Self {
            shared,
            wake,
            done: Some(done),
        })
    }

    /// What asks it to check accounts now.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    pub fn checker(&self) -> Checker {
        Checker(self.wake.clone())
    }

    /// Stops the monitor and waits for its thread to finish what it was
    /// doing: up to `limit` for a check, and for as long as a scheduled
    /// message takes to send (up to `SEND_WAIT`), so a process handing over
    /// to another never cuts a send short and has it sent twice.
    pub fn stop_and_wait(mut self, limit: Duration) {
        let done = self.done.take();
        let backend = self.shared.backend.clone();
        drop(self);
        let Some(done) = done else {
            return;
        };
        let start = Instant::now();
        loop {
            if !matches!(
                done.recv_timeout(Duration::from_millis(50)),
                Err(mpsc::RecvTimeoutError::Timeout)
            ) {
                return;
            }
            let waited = start.elapsed();
            let sending = backend.sending_any_scheduled();
            if waited >= limit && (!sending || waited >= SEND_WAIT) {
                return;
            }
        }
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        let mut stopped = self
            .shared
            .stopped
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *stopped = true;
        // A summary being written stops at its next step.
        self.shared.cancel.store(true, Ordering::Relaxed);
        // Their callbacks hold the thread's channel; ending them drops those.
        self.shared.backend.stop_all_watching();
        drop(stopped);
        let _ = self.wake.send(Wake::Stop);
    }
}

impl Shared {
    fn stopped(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
            || *self.stopped.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// One pass of the monitor's work, for a system that wakes Picacho for a
/// moment rather than letting it run (iOS's background app refresh): sends
/// scheduled mail that's due, brings back snoozed mail, checks each inbox
/// that's checked on a schedule once, and announces mail that arrived since
/// Picacho last looked. Watches nothing. Then, with whatever time is left,
/// writes a couple of summaries of arriving mail (`ahead::Limit::BRIEF`;
/// the rest, and a thread cut short, wait in the store for the next pass).
/// Stops between steps once `cancel` is set (the system's time is up), and
/// a summary at its model's next step. Returns whether every check went.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn check_once(backend: Arc<Backend>, announce: &Announce, cancel: Arc<AtomicBool>) -> bool {
    let shared = Shared {
        backend,
        stopped: Mutex::new(false),
        cancel,
        light: false,
    };
    let backend = &shared.backend;
    let store = &backend.store;
    // Hide mail outside Picacho, as set now: this process (a phone's
    // background check) may have shown no window that loaded it.
    super::applock::load_hiding(store);
    super::sounds::load(store);
    // Connections through the proxy as set now, with the certificates
    // trusted now.
    crate::sync::proxy::load(store);
    crate::sync::trust::load(store);
    crate::sync::app_config::load(store);
    let accounts = store.accounts().unwrap_or_default();
    // Unread inbox mail already in the cache was seen in the window (or
    // announced) before; only what arrives now is new.
    let mut known: HashMap<String, HashSet<String>> = accounts
        .iter()
        .map(|a| {
            let unread = store.unread_ids(&a.id, Folder::Inbox).unwrap_or_default();
            (a.id.clone(), unread.into_iter().collect())
        })
        .collect();
    let mut refused = HashSet::new();
    let mut later = Later::default();
    let mut codes = Codes::default();
    if send_due(&shared, &accounts, &refused, &mut later, announce).is_err()
        || wake_snoozed(
            &shared,
            &accounts,
            &mut refused,
            &mut later,
            &mut codes,
            announce,
        )
        .is_err()
    {
        return false;
    }
    remind_follow_ups(&shared, &accounts, &mut later, &mut codes, announce);
    nudge_keep_in_touch(&shared, &mut later, announce);
    upkeep(&shared);
    // Mail a delivery surfaced while Picacho slept, before the checks.
    deliver(&shared, &mut codes, announce);
    let mut all = later.sends.is_empty() && later.wakes.is_empty();
    let mut checked = false;
    for a in &accounts {
        let returning = later.returning.remove(&a.id);
        if refused.contains(&a.id)
            || backend.throttled_until(&a.id).is_some()
            || (a.sync.refresh_minutes == 0 && returning.is_none())
        {
            continue;
        }
        if shared.stopped() {
            return false;
        }
        checked = true;
        match backend.sync(a, Folder::Inbox, CHECK_LIMIT) {
            Ok(messages) => {
                let mut fresh = fresh_mail(known.entry(a.id.clone()).or_default(), &messages);
                without_returning(&mut fresh, returning);
                // Nothing keeps Proton's pushes coming while iOS holds
                // Picacho: what they'd announce is announced here.
                arrived(&shared, a, &messages, fresh, false, &mut codes, announce);
            }
            Err(_) => all = false,
        }
    }
    if checked {
        super::widgets::publish(store);
        super::memory::release_unused();
    }
    let went = all && !shared.stopped();
    // A digest that's due comes next, within a budget of its own (what
    // time doesn't allow stays a template), then summaries: mail and its
    // announcements first, and a pass cut short here loses no check.
    if !shared.stopped() {
        digest::run_due(backend, digest::Budget::brief(), &shared.cancel, &|d| {
            announce_digest(store, announce, d)
        });
    }
    if !shared.stopped() {
        ahead::work(backend, ahead::Limit::BRIEF, &shared.cancel);
    }
    // The pass read whole mailboxes into the connections' page caches;
    // the process may now be idle a long while (Android's service), so
    // they go back before it waits.
    store.shrink_memory();
    super::memory::release_unused();
    went
}

/// One account's inbox, checked because its server pushed a change (iOS's
/// Notification Service Extension, `apns_push`): its new mail filtered and
/// announced as a check of `check_once` would, without the rest of the
/// pass (sends, snoozes, digests, summaries), and with no model loaded.
/// Stops once `cancel` is set. Returns whether the check went.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn check_pushed(
    backend: Arc<Backend>,
    account: &Account,
    announce: &Announce,
    cancel: Arc<AtomicBool>,
) -> bool {
    let shared = Shared {
        backend,
        stopped: Mutex::new(false),
        cancel,
        light: true,
    };
    let backend = &shared.backend;
    let store = &backend.store;
    super::applock::load_hiding(store);
    crate::sync::proxy::load(store);
    crate::sync::trust::load(store);
    crate::sync::app_config::load(store);
    if backend.throttled_until(&account.id).is_some() || shared.stopped() {
        return false;
    }
    // What was unread in the inbox before was seen (or announced) already.
    let mut known: HashSet<String> = store
        .unread_ids(&account.id, Folder::Inbox)
        .unwrap_or_default()
        .into_iter()
        .collect();
    match backend.sync(account, Folder::Inbox, PUSHED_CHECK_LIMIT) {
        Ok(messages) => {
            let fresh = fresh_mail(&mut known, &messages);
            let mut codes = Codes::shapes_only();
            arrived(
                &shared, account, &messages, fresh, false, &mut codes, announce,
            );
            // The widgets aren't brought up to date here: their snapshot
            // looks through every account's mail, more than the
            // extension's memory and time allow. The app's next check does.
            true
        }
        Err(e) => {
            eprintln!("Picacho: a pushed check of {} failed: {e:#}", account.email);
            false
        }
    }
}

/// Applies blocked senders, muted conversations and rules to the new mail
/// of a check of `a`'s inbox (`listed`, the check's mail, holds it), as the
/// window does; notes the threads of what they leave to be summarized
/// (`ahead::note`, where summaries as mail arrives are on); and announces
/// it (`pushed`: unless Proton's pushes announce the account's mail).
/// Returns how many threads were noted.
fn arrived(
    shared: &Shared,
    a: &Account,
    listed: &[Mail],
    mut fresh: Vec<&Mail>,
    pushed: bool,
    codes: &mut Codes,
    announce: &Announce,
) -> usize {
    let backend = &shared.backend;
    let store = &backend.store;
    if shared.stopped() {
        return 0;
    }
    // What the junk filter moves to Spam, and what the rules file away or
    // mark read, isn't announced.
    let org = super::organize::Organizing::load(store);
    let filtering = super::junk::JunkSettings::load(store).applies(&a.id);
    if !fresh.is_empty() && (org.applies_to_arrivals() || filtering) {
        let arrived: Vec<Mail> = fresh.iter().map(|m| (*m).clone()).collect();
        let junk = if filtering {
            super::junk::verdicts(backend, a, &arrived)
        } else {
            Default::default()
        };
        if let Err(e) = super::organize::apply_to_arrivals(backend, a, &arrived, &junk) {
            eprintln!("Picacho: a rule couldn't be applied to {}: {e:#}", a.email);
        }
        fresh.retain(|m| !junk.contains(&m.id));
        if org.applies_to_arrivals() {
            let facts = super::organize::BackendFacts::new(backend, &org, std::slice::from_ref(a));
            facts.with(|facts| fresh.retain(|m| !org.silenced_with(m, facts)));
        }
    }
    // What's left is summarized ahead of time, announced or not; the
    // codes in what's announced are hidden below (`Codes`).
    let noted = ahead::note(store, a, &fresh, &refs(listed));
    // Mail held for the next delivery is announced once delivered
    // (`deliver`), whoever announces the account's mail meanwhile.
    hold_for_delivery(backend, &mut fresh);
    if !a.sync.notify || (pushed && a.pushes_new_mail()) || shared.stopped() || fresh.is_empty() {
        return noted;
    }
    // First-time senders wait in the Screener; VIPs, categories kept
    // silent and quiet hours decide the rest (`inbox_control`), sorted as
    // the window sorts: with the inbox category model where it's on.
    let gate = super::inbox_control::Gate::load(backend, std::slice::from_ref(a));
    let ai = (!shared.light
        && gate.control.wants_category()
        && gate.categories.sorting()
        && super::local_ai::categories_enabled(store))
    .then(|| super::local_ai::category_ai(store).ok())
    .flatten();
    // Watched conversations' mail is announced as a VIP's is.
    fresh.retain(|m| {
        gate.announces_with(m, org.forces(m), || {
            super::categories::Content::of_with(m, ai.as_ref())
        })
    });
    if let Some(latest) = fresh.iter().max_by_key(|m| m.date) {
        // The preview gives the model the message's context, as the window
        // has; only the subject is shown.
        let subject = codes.hide(store, &latest.subject, &latest.snippet);
        let ids: Vec<&str> = fresh.iter().map(|m| m.id.as_str()).collect();
        announce(Announcement::NewMail {
            account: &a.email,
            account_id: &a.id,
            message: &latest.id,
            messages: &ids,
            sender: &latest.sender,
            subject: &subject,
            count: fresh.len(),
        });
    }
    noted
}

/// Takes the mail held for the next delivery (`delivery`) out of `fresh`,
/// noting it to be announced when it's delivered (and, on iOS,
/// scheduling that announcement: `delivery::reschedule`).
fn hold_for_delivery(backend: &Backend, fresh: &mut Vec<&Mail>) {
    if fresh.is_empty() {
        return;
    }
    let store = &backend.store;
    let control = super::inbox_control::InboxControl::load(store);
    let now = chrono::Local::now();
    let Some(holding) = control.holding(&now) else {
        return;
    };
    let (held, rest): (Vec<&Mail>, Vec<&Mail>) = fresh
        .drain(..)
        .partition(|m| control.holds_with(&holding, m));
    *fresh = rest;
    if held.is_empty() {
        return;
    }
    super::delivery::note_held(store, held, now.timestamp());
    super::delivery::reschedule(backend);
}

/// Announces the mail a delivery surfaced since the last look
/// (`delivery::deliver_due`), an announcement for each account, as new
/// mail. Comes before a pass's checks, so mail arriving after the
/// delivery is announced by them, once.
fn deliver(shared: &Shared, codes: &mut Codes, announce: &Announce) {
    if shared.stopped() {
        return;
    }
    let store = &shared.backend.store;
    for (a, mail) in super::delivery::deliver_due(&shared.backend, &chrono::Local::now()) {
        let Some(latest) = mail.first() else {
            continue;
        };
        let subject = codes.hide(store, &latest.subject, &latest.snippet);
        let ids: Vec<&str> = mail.iter().map(|m| m.id.as_str()).collect();
        announce(Announcement::NewMail {
            account: &a.email,
            account_id: &a.id,
            message: &latest.id,
            messages: &ids,
            sender: &latest.sender,
            subject: &subject,
            count: mail.len(),
        });
    }
    // What's left, or the schedule, may have changed: the next delivery's
    // announcement follows (iOS).
    super::delivery::reschedule(&shared.backend);
}

/// The monitor's summaries of arriving mail (`ahead::work`), on a thread
/// of their own: a pass each time the monitor says threads wait or a
/// digest is due, until it ends (dropped: `cancel` stops the pass, and the
/// channel closes). Digests due come first (announced with `announce`),
/// and once summaries are written, the digest's lines are written ahead
/// of time (`digest::warm`).
fn summaries(shared: &Shared, wake: mpsc::Receiver<()>, announce: &Announce) {
    let store = &shared.backend.store;
    while wake.recv().is_ok() {
        // A burst of checks makes one pass.
        while wake.try_recv().is_ok() {}
        if shared.stopped() {
            return;
        }
        digest::run_due(
            &shared.backend,
            digest::Budget::STEADY,
            &shared.cancel,
            &|d| announce_digest(store, announce, d),
        );
        loop {
            if shared.stopped() {
                return;
            }
            let worked = ahead::work(&shared.backend, ahead::Limit::MONITOR, &shared.cancel);
            if worked.stopped || !worked.more {
                break;
            }
        }
        if !shared.stopped() {
            digest::warm(&shared.backend, &shared.cancel, digest::WARM);
        }
        // Summaries read many messages through the page caches; nothing
        // reads like that again until the next pass.
        store.shrink_memory();
    }
}

fn run(
    shared: &Shared,
    wake: mpsc::Sender<Wake>,
    woken: mpsc::Receiver<Wake>,
    announce: Announce,
    summarize: mpsc::Sender<()>,
) {
    let backend = &shared.backend;
    let store = &backend.store;
    // Unread inbox mail already in the cache was seen in the window (or
    // announced) before; only what arrives after it is new.
    let mut known: HashMap<String, HashSet<String>> = store
        .accounts()
        .unwrap_or_default()
        .into_iter()
        .map(|a| {
            // By id from the index: the inbox's messages aren't read.
            let unread = store
                .unread_ids(&a.id, Folder::Inbox)
                .unwrap_or_default()
                .into_iter()
                .collect();
            (a.id, unread)
        })
        .collect();
    let mut last_check: HashMap<String, Instant> = HashMap::new();
    let mut pushed: HashSet<String> = HashSet::new();
    // Accounts that couldn't sign in: retrying in the background could
    // get them locked out. The window reports them once it opens.
    let mut refused: HashSet<String> = HashSet::new();
    let mut codes = Codes::default();
    let mut later = Later::default();
    // When the summaries' thread was last told threads wait: at once, for
    // what waited from before.
    let mut summarized: Option<Instant> = None;
    // Where scheduled delivery held mail from at the last look
    // (`delivery`): when it moves, counts change though no mail did.
    let mut held_from = super::delivery::held_from(store);
    // Checks the command line asked for, answered once this pass is done.
    let mut asked: Vec<CheckAsked> = Vec::new();
    // Accounts whose drafts a program changed, taken to their servers
    // after this pass's checks.
    let mut drafts: HashSet<String> = HashSet::new();
    loop {
        // Hide mail outside Picacho, as set now, before anything is
        // announced: the background process, and a phone's service, show
        // no window that would have loaded it, and Settings may change it
        // in another process meanwhile.
        super::applock::load_hiding(store);
        // The notification sounds too, and the proxy (Settings → Network).
        super::sounds::load(store);
        crate::sync::proxy::load(store);
        crate::sync::trust::load(store);
        crate::sync::app_config::load(store);
        let accounts = store.accounts().unwrap_or_default();
        let present = |id: &String| accounts.iter().any(|a| &a.id == id);
        known.retain(|id, _| present(id));
        last_check.retain(|id, _| present(id));
        refused.retain(present);
        later.returning.retain(|id, _| present(id));
        later.wakes.retain(|id, _| present(id));
        {
            let stopped = shared.stopped.lock().unwrap_or_else(|e| e.into_inner());
            if *stopped {
                break;
            }
            watch(backend, &accounts, &refused, &wake);
        }
        if send_due(shared, &accounts, &refused, &mut later, &announce).is_err()
            || wake_snoozed(
                shared,
                &accounts,
                &mut refused,
                &mut later,
                &mut codes,
                &announce,
            )
            .is_err()
        {
            return;
        }
        remind_follow_ups(shared, &accounts, &mut later, &mut codes, &announce);
        nudge_keep_in_touch(shared, &mut later, &announce);
        // Answers to meeting polls; a settled poll's invitation goes out.
        if let Ok(check) = backend.check_meeting_polls() {
            for (title, why) in check.failed {
                eprintln!("Picacho: the meeting poll {title:?} couldn't be sent: {why}");
            }
        }
        // Calendars subscribed to in Tuta, copied as Tuta's apps would.
        backend.copy_due_tuta_subscriptions();
        upkeep(shared);
        // Mail a delivery surfaced, announced before the checks; the
        // widgets' and the app icon's counts follow.
        deliver(shared, &mut codes, &announce);
        let now_held_from = super::delivery::held_from(store);
        let delivered = now_held_from != held_from;
        held_from = now_held_from;
        // A scheduled backup that's due, on a thread of its own (an
        // archive may take long); stopped with the monitor.
        super::backend::backup::schedule::start_if_due(
            backend.clone(),
            shared.cancel.clone(),
            |result| {
                if let Err(e) = result {
                    eprintln!("Picacho: the scheduled backup couldn't be made: {e:#}");
                }
            },
        );
        // Accounts with mail back from snooze are checked now, so it lists.
        pushed.extend(later.returning.keys().cloned());
        // And those the command line asked for (looked at as each comes:
        // a check cancelled meanwhile no longer has its accounts checked).
        let now = Instant::now();
        let mut checked = false;
        let mut outcomes: HashMap<String, SyncOutcome> = HashMap::new();
        for a in &accounts {
            // The checks asked for hear of the account once it's done.
            'account: {
                if refused.contains(&a.id) {
                    outcomes.insert(a.id.clone(), skipped(SkipReason::NeedsAttention));
                    break 'account;
                }
                if backend.throttled_until(&a.id).is_some() {
                    outcomes.insert(a.id.clone(), skipped(SkipReason::Throttled));
                    break 'account;
                }
                let every = Duration::from_secs(u64::from(a.sync.refresh_minutes) * 60);
                let due = pushed.remove(&a.id)
                    || asked.iter().any(|c| c.wants(&a.id))
                    || (a.sync.refresh_minutes > 0
                        && last_check
                            .get(&a.id)
                            .is_none_or(|t| now.duration_since(*t) >= every));
                if !due {
                    break 'account;
                }
                if shared.stopped() {
                    return;
                }
                last_check.insert(a.id.clone(), Instant::now());
                checked = true;
                match backend.sync(a, Folder::Inbox, CHECK_LIMIT) {
                    Ok(messages) => {
                        let first = !known.contains_key(&a.id);
                        let mut fresh =
                            fresh_mail(known.entry(a.id.clone()).or_default(), &messages);
                        without_returning(&mut fresh, later.returning.remove(&a.id));
                        // An account added since the monitor started: what it
                        // has now was there before, like the window's first check.
                        if first {
                            outcomes.insert(a.id.clone(), SyncOutcome::Checked { new: 0 });
                            break 'account;
                        }
                        outcomes.insert(a.id.clone(), SyncOutcome::Checked { new: fresh.len() });
                        // Proton's pushes announce mail for accounts that take them.
                        if arrived(shared, a, &messages, fresh, true, &mut codes, &announce) > 0 {
                            summarized = None;
                        }
                    }
                    Err(e) if e.downcast_ref::<AccessFailure>().is_some() => {
                        outcomes.insert(a.id.clone(), failed(&e));
                        refused.insert(a.id.clone());
                        let stopped = shared.stopped.lock().unwrap_or_else(|e| e.into_inner());
                        if !*stopped {
                            backend.stop_watching(&a.id);
                        }
                    }
                    Err(e) => {
                        outcomes.insert(a.id.clone(), failed(&e));
                    }
                }
            }
            tell_asked(&asked, a, &outcomes);
        }
        for c in asked.drain(..) {
            if !c.cancel.is_cancelled() {
                let _ = c
                    .done
                    .send(report(&accounts, c.ids.as_deref(), &mut outcomes));
            }
        }
        // Each once: an account that can't sign in isn't tried (the window
        // reports it), nor one gone; one that fails otherwise waits for
        // the window's next draft sync.
        for id in std::mem::take(&mut drafts) {
            if refused.contains(&id) || shared.stopped() {
                continue;
            }
            if let Some(Err(e)) = upload_drafts(backend, &id)
                && e.downcast_ref::<AccessFailure>().is_some()
            {
                refused.insert(id);
            }
        }
        // A check parses and stores mail, then frees it all again; give that
        // back to the system before waiting.
        if checked {
            super::widgets::publish(store);
            store.shrink_memory();
            super::memory::release_unused();
        } else if delivered {
            super::widgets::publish(store);
        }
        if summarized.is_none_or(|t| t.elapsed() >= SUMMARIES_AGAIN) && ahead::waiting(store) {
            summarized = Some(Instant::now());
            let _ = summarize.send(());
        }
        // A digest due is built on the summaries' thread, which claims it
        // (so it's built once however often this looks).
        if !digest::due(store, chrono::Local::now()).is_empty() {
            let _ = summarize.send(());
        }
        match woken.recv_timeout(TICK) {
            Ok(first) => {
                // A burst of changes makes one check.
                let mut next = Some(first);
                while let Some(wake) = next {
                    match wake {
                        Wake::Pushed(id) => {
                            pushed.insert(id);
                        }
                        Wake::Check(c) => asked.push(c),
                        Wake::Drafts(id) => {
                            drafts.insert(id);
                        }
                        Wake::Stop => return,
                    }
                    next = woken.try_recv().ok();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

/// Tells the checks `asked` for that name `a` what came of it, if it was
/// looked at in this pass (`outcomes`).
fn tell_asked(asked: &[CheckAsked], a: &Account, outcomes: &HashMap<String, SyncOutcome>) {
    let Some(outcome) = outcomes.get(&a.id) else {
        return;
    };
    for c in asked {
        if let Some(each) = &c.each
            && c.wants(&a.id)
        {
            each(AccountSync::new(a, outcome.clone()));
        }
    }
}

fn skipped(reason: SkipReason) -> SyncOutcome {
    SyncOutcome::Skipped { reason }
}

fn failed(e: &anyhow::Error) -> SyncOutcome {
    SyncOutcome::Failed {
        error: super::automation::clean(&format!("{e:#}")),
    }
}

/// What came of checking `accounts` (those `ids` names; all of them for
/// `None`): their `outcomes`, taken.
fn report(
    accounts: &[Account],
    ids: Option<&[String]>,
    outcomes: &mut HashMap<String, SyncOutcome>,
) -> Vec<AccountSync> {
    accounts
        .iter()
        .filter(|a| ids.is_none_or(|ids| ids.contains(&a.id)))
        .map(|a| {
            let outcome = outcomes
                .get(&a.id)
                .cloned()
                .unwrap_or(skipped(SkipReason::NotChecked));
            AccountSync::new(a, outcome)
        })
        .collect()
}

/// Checks the accounts `ids` (every account for `None`) for new mail once,
/// announcing what came with `announce`, where no monitor runs: the command
/// line's `picacho sync` while Picacho isn't running. Each inbox is
/// checked whatever its schedule; unread mail already in the cache isn't
/// announced again. Accounts whose server asked to wait are left. `each`
/// hears of every account as it is done; once `cancel` says so, those
/// left aren't checked (`SkipReason::NotChecked`).
#[cfg_attr(target_os = "android", allow(dead_code))]
pub fn check_now_reporting(
    backend: Arc<Backend>,
    ids: Option<&[String]>,
    announce: &Announce,
    each: Option<&OnAccount>,
    cancel: Option<&Cancel>,
) -> Vec<AccountSync> {
    let shared = Shared {
        backend,
        stopped: Mutex::new(false),
        cancel: Arc::default(),
        light: false,
    };
    let backend = &shared.backend;
    let store = &backend.store;
    super::applock::load_hiding(store);
    super::sounds::load(store);
    crate::sync::proxy::load(store);
    crate::sync::trust::load(store);
    crate::sync::app_config::load(store);
    let accounts: Vec<Account> = store
        .accounts()
        .unwrap_or_default()
        .into_iter()
        .filter(|a| ids.is_none_or(|ids| ids.contains(&a.id)))
        .collect();
    let mut codes = Codes::default();
    deliver(&shared, &mut codes, announce);
    let mut outcomes = HashMap::new();
    let mut checked = false;
    let tell = |a: &Account, outcome: &SyncOutcome| {
        if let Some(each) = each {
            each(AccountSync::new(a, outcome.clone()));
        }
    };
    for a in &accounts {
        if cancel.is_some_and(Cancel::is_cancelled) {
            break;
        }
        if backend.throttled_until(&a.id).is_some() {
            let outcome = skipped(SkipReason::Throttled);
            tell(a, &outcome);
            outcomes.insert(a.id.clone(), outcome);
            continue;
        }
        // Unread inbox mail already here was seen (or announced) before.
        let mut known: HashSet<String> = store
            .unread_ids(&a.id, Folder::Inbox)
            .unwrap_or_default()
            .into_iter()
            .collect();
        checked = true;
        let outcome = match backend.sync(a, Folder::Inbox, CHECK_LIMIT) {
            Ok(messages) => {
                let fresh = fresh_mail(&mut known, &messages);
                let new = fresh.len();
                arrived(&shared, a, &messages, fresh, false, &mut codes, announce);
                SyncOutcome::Checked { new }
            }
            Err(e) => failed(&e),
        };
        tell(a, &outcome);
        outcomes.insert(a.id.clone(), outcome);
    }
    if checked {
        super::widgets::publish(store);
    }
    report(&accounts, None, &mut outcomes)
}

/// The monitor was stopped mid-way.
struct Stopped;

/// Scheduled sends and snooze wakes waiting to be tried again, and
/// messages back from snooze not yet seen by an inbox check.
#[derive(Default)]
struct Later {
    /// Scheduled drafts by id.
    sends: HashMap<String, Instant>,
    /// Accounts whose snoozed mail couldn't be brought back.
    wakes: HashMap<String, Instant>,
    /// Message-IDs back from snooze, by account.
    returning: HashMap<String, HashSet<String>>,
    /// Each account's mail as last looked through for replies to what it
    /// waits on (`Backend::list_revision`), and when.
    replies: HashMap<String, ((u64, u64), Instant)>,
    /// When keep-in-touch reminders were last looked at.
    touch: Option<Instant>,
}

/// How often the monitor looks for people to keep in touch with.
const TOUCH_EVERY: Duration = Duration::from_secs(30 * 60);

/// Nudges about people kept in touch with who are due
/// (`MailApp::keep_in_touch_tick`), now and then. Only the cache is read.
fn nudge_keep_in_touch(shared: &Shared, later: &mut Later, announce: &Announce) {
    if later.touch.is_some_and(|t| t.elapsed() < TOUCH_EVERY) || shared.stopped() {
        return;
    }
    later.touch = Some(Instant::now());
    let now = chrono::Utc::now().timestamp();
    let Ok((nudged, _)) = shared.backend.claim_nudges(now) else {
        return;
    };
    if let Some(first) = nudged.first() {
        let c = &first.cadence;
        announce(Announcement::KeepInTouch {
            name: if c.name.is_empty() {
                &c.address
            } else {
                &c.name
            },
            count: nudged.len(),
        });
    }
}

/// How often the monitor looks for replies to what's waited on even when
/// nothing changed here: another process (the window's) may have synced.
const REPLIES_AGAIN: Duration = Duration::from_secs(10 * 60);

/// Settings shared with the other computers (`settings_sync`), Maildir
/// storage's housekeeping (`maildir`), Local Folders' files following the
/// database's encryption (`local_folders`) and folder cleanup rules
/// (`retention`): each does nothing unless turned on, and none holds up
/// the check for long.
fn upkeep(shared: &Shared) {
    let backend = &shared.backend;
    if let Err(e) = backend.sync_settings(false) {
        eprintln!("Picacho: couldn't share settings: {e:#}");
    }
    if let Err(e) = backend.store.maildir_upkeep(20, &|| shared.stopped()) {
        eprintln!("Picacho: Maildir storage: {e:#}");
    }
    // What an import kept of an archive, once it's no longer being used.
    super::backend::importers::forget_kept_archives(true);
    super::backend::packed_parts::forget(true);
    // Local Folders' files follow the database's encryption.
    if let Err(e) = backend.local_upkeep(200, &|| shared.stopped()) {
        eprintln!("Picacho: Local Folders: {e:#}");
    }
    // One folder cleanup rule that's due, a batch of its mail at most.
    if let Some(ran) = super::backend::retention::upkeep(backend, &|| shared.stopped())
        && let Err(e) = ran.result
    {
        eprintln!("Picacho: a folder cleanup rule couldn't run: {e}");
    }
}

/// Reminds about sent messages waited on that got no reply by their time,
/// and stops waiting on those answered (`MailApp::check_follow_ups`). Only
/// the cache is read: no network.
fn remind_follow_ups(
    shared: &Shared,
    accounts: &[Account],
    later: &mut Later,
    codes: &mut Codes,
    announce: &Announce,
) {
    let backend = &shared.backend;
    later
        .replies
        .retain(|id, _| accounts.iter().any(|a| &a.id == id));
    let now = chrono::Utc::now().timestamp();
    for a in accounts {
        if shared.stopped() {
            return;
        }
        // By the account's own network.
        let _route = crate::sync::proxy::scope(&a.id);
        // Shared with other computers now and then (a no-op otherwise).
        let _ = backend.sync_follow_ups(a, false);
        let _ = backend.share_message_notes(a, false);
        let _ = backend.share_pins(a, false);
        let waiting = backend.follow_ups(&a.id);
        if waiting.is_empty() {
            continue;
        }
        let revision = backend.list_revision(&a.id);
        let replies = later
            .replies
            .get(&a.id)
            .is_none_or(|(seen, at)| *seen != revision || at.elapsed() >= REPLIES_AGAIN);
        if !replies && !waiting.iter().any(|f| !f.reminded && f.overdue(now)) {
            continue;
        }
        let Ok(check) = backend.check_follow_ups_online(a, replies) else {
            continue;
        };
        if replies {
            later
                .replies
                .insert(a.id.clone(), (revision, Instant::now()));
        }
        if let Some(latest) = check.due.iter().max_by_key(|f| f.due) {
            let subject = codes.hide(&backend.store, &latest.subject, "");
            announce(Announcement::NoReply {
                account: &a.email,
                account_id: &a.id,
                message_id: &latest.message_id,
                to: &latest.to,
                subject: &subject,
                count: check.due.len(),
            });
        }
    }
}

/// Sends the scheduled drafts whose time has come, and those waiting in
/// the Outbox (`MailApp::send_due`).
fn send_due(
    shared: &Shared,
    accounts: &[Account],
    refused: &HashSet<String>,
    later: &mut Later,
    announce: &Announce,
) -> Result<(), Stopped> {
    let backend = &shared.backend;
    let Ok(drafts) = backend.store.scheduled_drafts() else {
        return Ok(());
    };
    // Drafts no longer scheduled (sent, deleted, unscheduled) aren't kept.
    later
        .sends
        .retain(|id, _| drafts.iter().any(|d| &d.id == id));
    let now = chrono::Utc::now().timestamp();
    for d in drafts {
        let due = d.send_at.is_some_and(|t| t <= now) && d.send_error.is_empty();
        if !due || later.sends.get(&d.id).is_some_and(|t| *t > Instant::now()) {
            continue;
        }
        let outbox = d.outbox.is_some();
        if shared.stopped() {
            return Err(Stopped);
        }
        let Some(a) = accounts.iter().find(|a| a.id == d.account) else {
            let error = t!("manage-background-its-account-was-removed");
            backend.schedule_failed(&d.id, error);
            announce(Announcement::ScheduledFailed {
                account: &d.account,
                account_id: None,
                draft: &d.id,
                subject: &d.subject,
                error,
                outbox,
            });
            continue;
        };
        // It waits, unchanged, until the account can sign in again.
        if refused.contains(&a.id) {
            continue;
        }
        match backend.send_scheduled(a, &d.id) {
            Ok(Some((sent, _notes))) => {
                later.sends.remove(&d.id);
                // Its copy in the server's Drafts goes too.
                if a.provider != Provider::Pop3 {
                    let _ = backend.sync_drafts(a);
                }
                announce(Announcement::ScheduledSent {
                    account: &a.email,
                    account_id: &a.id,
                    to: &sent.to,
                    subject: &sent.subject,
                    outbox,
                });
            }
            // The window sends it, or did; or it is no longer due.
            Ok(None) => {}
            // Offline, or the server's away: nothing went. One in the
            // Outbox notes the try, and is tried again sooner at first.
            Err(e) if crate::sync::retry::later(&e) => {
                let wait = match &d.outbox {
                    Some(o) => {
                        backend.outbox_deferred(&d.id, &format!("{e:#}"));
                        outbox::retry_after(o.attempts.saturating_add(1))
                    }
                    None => RETRY,
                };
                later.sends.insert(d.id.clone(), Instant::now() + wait);
            }
            Err(e) => {
                let error = format!("{e:#}");
                backend.schedule_failed(&d.id, &error);
                announce(Announcement::ScheduledFailed {
                    account: &a.email,
                    account_id: Some(&a.id),
                    draft: &d.id,
                    subject: &d.subject,
                    error: &error,
                    outbox,
                });
            }
        }
    }
    Ok(())
}

/// Brings back snoozed messages whose time has come
/// (`MailApp::wake_snoozed`), noting them for the next inbox check.
fn wake_snoozed(
    shared: &Shared,
    accounts: &[Account],
    refused: &mut HashSet<String>,
    later: &mut Later,
    codes: &mut Codes,
    announce: &Announce,
) -> Result<(), Stopped> {
    let backend = &shared.backend;
    let now = chrono::Utc::now().timestamp();
    later.wakes.retain(|_, t| *t > Instant::now());
    for a in accounts {
        // By the account's own network.
        let _route = crate::sync::proxy::scope(&a.id);
        // What other computers snoozed or woke (a no-op until it's time).
        if a.provider != Provider::Pop3 && !refused.contains(&a.id) {
            let _ = backend.share_snoozed(a, false);
        }
        if a.provider == Provider::Pop3
            || refused.contains(&a.id)
            || later.wakes.contains_key(&a.id)
            || !backend.snoozed(&a.id).iter().any(|s| s.until <= now)
        {
            continue;
        }
        if shared.stopped() {
            return Err(Stopped);
        }
        match backend.wake_due(a) {
            Ok(woken) => {
                let Some(latest) = woken.iter().max_by_key(|s| s.until) else {
                    continue;
                };
                // Back here: no longer snoozed on other computers either.
                let _ = backend.share_snoozed(a, true);
                let subject = codes.hide(&backend.store, &latest.subject, "");
                announce(Announcement::BackFromSnooze {
                    account: &a.email,
                    account_id: &a.id,
                    message_id: &latest.message_id,
                    sender: &latest.sender,
                    subject: &subject,
                    count: woken.len(),
                });
                later
                    .returning
                    .entry(a.id.clone())
                    .or_default()
                    .extend(woken.into_iter().map(|s| s.message_id));
            }
            Err(e) if e.downcast_ref::<AccessFailure>().is_some() => {
                refused.insert(a.id.clone());
            }
            // Not asked again at every tick: the server is spared, and the
            // window reports a lasting failure once it opens.
            Err(_) => {
                later.wakes.insert(a.id.clone(), Instant::now() + RETRY);
            }
        }
    }
    Ok(())
}

/// Keeps an inbox watch on each account that can have one, as the window
/// does (`MailApp::watch_inboxes`); ends watches of accounts that are gone
/// or can't sign in.
fn watch(
    backend: &Arc<Backend>,
    accounts: &[Account],
    refused: &HashSet<String>,
    wake: &mpsc::Sender<Wake>,
) {
    let watching = backend.watching();
    for id in &watching {
        if !accounts.iter().any(|a| &a.id == id) || refused.contains(id) {
            backend.stop_watching(id);
        }
    }
    backend.watch_directories(|| {});
    for a in accounts {
        if a.provider == Provider::Pop3
            || a.incoming_host.is_empty()
            || watching.contains(&a.id)
            || refused.contains(&a.id)
        {
            continue;
        }
        let (wake, id) = (wake.clone(), a.id.clone());
        backend.watch_inbox(a, move |mailbox| {
            if mailbox == Mailbox::Standard(Folder::Inbox) {
                let _ = wake.send(Wake::Pushed(id.clone()));
            }
        });
    }
}

/// Leaves out of `fresh` the mail back from snooze (by Message-ID): it
/// arrives unread and recent, but was announced as back from snooze.
fn without_returning(fresh: &mut Vec<&Mail>, returning: Option<HashSet<String>>) {
    if let Some(returning) = returning {
        fresh.retain(|m| !returning.contains(m.message_id.trim()));
    }
}

/// Runs the monitor's snooze step once (tests): the accounts whose wake
/// waits to be tried again, those refused, and what was announced.
#[cfg(test)]
pub(super) fn wake_once(
    backend: Arc<Backend>,
    accounts: &[Account],
) -> (Vec<String>, HashSet<String>, Vec<String>) {
    let shared = Shared {
        backend,
        stopped: Mutex::new(false),
        cancel: Arc::default(),
        light: false,
    };
    let (mut refused, mut later, mut codes) = (HashSet::new(), Later::default(), Codes::default());
    let said = Arc::new(Mutex::new(Vec::new()));
    let heard = said.clone();
    let announce: Announce = Box::new(move |a| heard.lock().unwrap().push(format!("{a:?}")));
    let _ = wake_snoozed(
        &shared,
        accounts,
        &mut refused,
        &mut later,
        &mut codes,
        &announce,
    );
    let said = said.lock().unwrap().clone();
    (later.wakes.into_keys().collect(), refused, said)
}

/// Notes the unread messages of a check in `known` and returns those that
/// are new since the last check (`MailApp::note_inbox`'s rule).
fn fresh_mail<'a>(known: &mut HashSet<String>, messages: &'a [Mail]) -> Vec<&'a Mail> {
    let recent = chrono::Utc::now().timestamp() - RECENT_SECONDS;
    let fresh: Vec<&Mail> = messages
        .iter()
        .filter(|m| m.unread && m.date > recent && !known.contains(&m.id))
        .collect();
    let present: HashSet<&String> = messages.iter().map(|m| &m.id).collect();
    known.retain(|m| present.contains(m));
    known.extend(messages.iter().filter(|m| m.unread).map(|m| m.id.clone()));
    fresh
}

/// Sign-in codes kept out of announcements while Local AI hides them, as
/// the window keeps them off the lock screen: those the model finds, or,
/// where it can't load (not installed yet, or damaged), every string shaped
/// like a code. A notification has no Show code to click. The model loads
/// on the first announcement that needs it, is tried again a minute after
/// it couldn't load (it may have been installed since), and is freed with
/// the monitor.
#[derive(Default)]
struct Codes {
    detector: Option<otp::Detector>,
    tried: Option<Instant>,
    /// Never loads the model (`Shared::light`): every string shaped like a
    /// code is hidden.
    shapes_only: bool,
}

impl Codes {
    fn shapes_only() -> Self {
        Self {
            shapes_only: true,
            ..Self::default()
        }
    }

    /// `subject` as announced, its codes hidden; `body` (the message's
    /// preview, not shown) gives the model its context.
    fn hide(&mut self, store: &super::store::Store, subject: &str, body: &str) -> String {
        if !local_ai::otp_enabled(store) {
            self.detector = None;
            return subject.to_owned();
        }
        if self.detector.is_none()
            && !self.shapes_only
            && self
                .tried
                .is_none_or(|t| t.elapsed() > Duration::from_secs(60))
        {
            self.tried = Some(Instant::now());
            self.detector = local_ai::otp_detector(store).ok();
        }
        otp::mask(
            subject,
            &otp::codes_to_hide(self.detector.as_ref(), subject, body),
        )
        .into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(id: &str, unread: bool, age: i64) -> Mail {
        Mail {
            id: id.into(),
            unread,
            date: chrono::Utc::now().timestamp() - age,
            ..demo_mail().remove(0)
        }
    }

    #[test]
    fn only_unread_mail_not_seen_before_is_fresh() {
        let mut known: HashSet<String> = ["a".to_owned()].into();
        let messages = [
            mail("a", true, 60),
            mail("b", true, 60),
            mail("c", false, 60),
            // Arrived long ago, while nothing was checking.
            mail("d", true, 3 * 86400),
        ];
        let fresh: Vec<&str> = fresh_mail(&mut known, &messages)
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert_eq!(fresh, ["b"]);
        assert!(known.contains("b") && known.contains("d") && !known.contains("c"));
        // The next check finds nothing new.
        assert!(fresh_mail(&mut known, &messages).is_empty());
    }

    /// The command line's checks (`picacho sync`) say what came of each
    /// account they asked for: by the monitor's next pass where it runs,
    /// or here where it doesn't; each account told as it is done too.
    #[test]
    fn checks_asked_for_say_what_came_of_each_account() {
        let dir = crate::sys::temp_dir().join(format!("picacho-check-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Arc::new(super::super::store::Store::open_with_keys(&dir, keys).unwrap());
        let mut backend = Backend::new(store);
        backend.set_test_secret(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        // A server nothing answers for: the check fails, and says why.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut a = Account::new(Provider::Pop3);
        a.email = "pop@example.com".into();
        a.incoming_host = "127.0.0.1".into();
        a.incoming_port = port;
        a.sync.refresh_minutes = 0;
        backend.store.save_account(&a).unwrap();
        let mut other = Account::new(Provider::Pop3);
        other.email = "other@example.com".into();
        other.incoming_host = "127.0.0.1".into();
        other.incoming_port = port;
        other.sync.refresh_minutes = 0;
        backend.store.save_account(&other).unwrap();
        let backend = Arc::new(backend);
        let quiet: Announce = Box::new(|_| {});
        let told = Arc::new(Mutex::new(Vec::<AccountSync>::new()));
        let each: OnAccount = {
            let told = told.clone();
            Arc::new(move |a| told.lock().unwrap().push(a))
        };
        let report = check_now_reporting(
            backend.clone(),
            Some(std::slice::from_ref(&a.id)),
            &quiet,
            Some(&each),
            None,
        );
        assert_eq!(*told.lock().unwrap(), report);
        // Cancelled first: nothing is checked, and each is said so.
        let cancel = Cancel::new();
        cancel.cancel();
        let report_cancelled =
            check_now_reporting(backend.clone(), None, &quiet, Some(&each), Some(&cancel));
        assert_eq!(report_cancelled.len(), 2);
        assert!(report_cancelled.iter().all(|r| r.outcome
            == SyncOutcome::Skipped {
                reason: SkipReason::NotChecked
            }));
        assert_eq!(told.lock().unwrap().len(), 1, "nothing more told");
        told.lock().unwrap().clear();
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].email, "pop@example.com");
        assert!(
            matches!(report[0].outcome, SyncOutcome::Failed { .. }),
            "{report:?}"
        );
        let monitor = Monitor::start(backend.clone(), Box::new(|_| {})).unwrap();
        let checker = monitor.checker();
        let report = checker
            .check_reporting(None, Duration::from_secs(60), Some(each), Cancel::new())
            .expect("the monitor answered");
        assert_eq!(report.len(), 2, "{report:?}");
        // Each told as the pass checked it, before the answer.
        let mut told = std::mem::take(&mut *told.lock().unwrap());
        told.sort_by(|x, y| x.id.cmp(&y.id));
        let mut answered = report.clone();
        answered.sort_by(|x, y| x.id.cmp(&y.id));
        assert_eq!(told, answered);
        assert!(report.iter().all(|r| !matches!(
            r.outcome,
            SyncOutcome::Checked { .. }
                | SyncOutcome::Skipped {
                    reason: SkipReason::NotChecked
                }
        )));
        // Cancelled: no longer waited for, its accounts not checked for it.
        let cancel = Cancel::new();
        cancel.cancel();
        let start = Instant::now();
        assert!(
            checker
                .check_reporting(None, Duration::from_secs(60), None, cancel)
                .is_none()
        );
        assert!(start.elapsed() < Duration::from_secs(5));
        drop(monitor);
        // Stopped, it answers nothing rather than leaving the asker waiting.
        assert!(
            checker
                .check_reporting(None, Duration::from_secs(5), None, Cancel::new())
                .is_none()
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while Arc::strong_count(&backend) > 1 {
            assert!(Instant::now() < deadline, "the monitor kept running");
            crate::sys::thread::sleep(Duration::from_millis(10));
        }
        drop(backend);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn dropping_the_monitor_ends_its_thread_and_releases_the_backend() {
        let dir = crate::sys::temp_dir().join(format!("picacho-monitor-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(super::super::store::Store::open(&dir).unwrap());
        let backend = Arc::new(Backend::new(store));
        for _ in 0..3 {
            let monitor = Monitor::start(backend.clone(), Box::new(|_| {})).unwrap();
            assert!(Arc::strong_count(&backend) > 1);
            drop(monitor);
            // The thread wakes at once (not at its next tick) and ends,
            // dropping its share of the backend.
            let deadline = Instant::now() + Duration::from_secs(5);
            while Arc::strong_count(&backend) > 1 {
                assert!(
                    Instant::now() < deadline,
                    "the monitor's thread kept running"
                );
                crate::sys::thread::sleep(Duration::from_millis(10));
            }
        }
        assert!(backend.watching().is_empty());
        drop(backend);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// A store with no accounts, the monitor's state over it, and what it
    /// announces.
    fn quiet() -> (
        Shared,
        Announce,
        Arc<Mutex<Vec<String>>>,
        std::path::PathBuf,
    ) {
        let dir = crate::sys::temp_dir().join(format!("picacho-monitor-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(super::super::store::Store::open(&dir).unwrap());
        let shared = Shared {
            backend: Arc::new(Backend::new(store)),
            stopped: Mutex::new(false),
            cancel: Arc::default(),
            light: false,
        };
        let said = Arc::new(Mutex::new(Vec::new()));
        let heard = said.clone();
        let announce: Announce = Box::new(move |a| heard.lock().unwrap().push(format!("{a:?}")));
        (shared, announce, said, dir)
    }

    fn scheduled(id: &str, account: &str, at: i64) -> Draft {
        Draft {
            id: id.into(),
            account: account.into(),
            to: "ana@example.com".into(),
            subject: "Tomorrow's plans".into(),
            send_at: Some(at),
            ..Default::default()
        }
    }

    #[test]
    fn sent_mail_without_a_reply_is_announced_once() {
        let (shared, announce, said, dir) = quiet();
        let backend = &shared.backend;
        let mut a = Account::new(Provider::Imap);
        a.id = "acct".into();
        a.email = "me@example.com".into();
        let now = chrono::Utc::now().timestamp();
        let waited = |message_id: &str, due: i64| super::super::backend::FollowUp {
            message_id: message_id.into(),
            subject: "Plans".into(),
            to: "ana@example.org".into(),
            sent: now - 7200,
            due,
            reminded: false,
            changed: 0,
        };
        backend
            .note_follow_up(&a.id, waited("<due@me>", now - 60))
            .unwrap();
        backend
            .note_follow_up(&a.id, waited("<later@me>", now + 3600))
            .unwrap();
        let (mut later, mut codes) = (Later::default(), Codes::default());
        let accounts = [a];
        remind_follow_ups(&shared, &accounts, &mut later, &mut codes, &announce);
        remind_follow_ups(&shared, &accounts, &mut later, &mut codes, &announce);
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with("NoReply") && said[0].contains("<due@me>"));
        // Both still wait: one overdue, one not yet.
        assert_eq!(backend.follow_ups("acct").len(), 2);
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn scheduled_mail_waits_until_due() {
        let (shared, announce, said, dir) = quiet();
        let store = &shared.backend.store;
        let later_on = chrono::Utc::now().timestamp() + 3600;
        store
            .save_draft(&scheduled("d1", "gone", later_on))
            .unwrap();
        let mut later = Later::default();
        assert!(send_due(&shared, &[], &HashSet::new(), &mut later, &announce).is_ok());
        let kept = store.draft("d1").unwrap().unwrap();
        assert!(kept.send_error.is_empty() && kept.send_at == Some(later_on));
        assert!(said.lock().unwrap().is_empty());
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn scheduled_mail_of_a_removed_account_stays_in_drafts_saying_why() {
        let (shared, announce, said, dir) = quiet();
        let store = &shared.backend.store;
        let past = chrono::Utc::now().timestamp() - 5;
        store.save_draft(&scheduled("d1", "gone", past)).unwrap();
        let mut later = Later::default();
        assert!(send_due(&shared, &[], &HashSet::new(), &mut later, &announce).is_ok());
        let kept = store.draft("d1").unwrap().expect("kept in Drafts");
        assert_eq!(kept.send_error, "Its account was removed.");
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), 1);
        assert!(said[0].starts_with("ScheduledFailed"), "{said:?}");
        // Failed, it isn't tried (or announced) again.
        let again = Arc::new(Mutex::new(0));
        let counted = again.clone();
        let announce: Announce = Box::new(move |_| *counted.lock().unwrap() += 1);
        assert!(send_due(&shared, &[], &HashSet::new(), &mut later, &announce).is_ok());
        assert_eq!(*again.lock().unwrap(), 0);
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_stopped_monitor_sends_nothing() {
        let (shared, announce, said, dir) = quiet();
        let past = chrono::Utc::now().timestamp() - 5;
        shared
            .backend
            .store
            .save_draft(&scheduled("d1", "gone", past))
            .unwrap();
        *shared.stopped.lock().unwrap() = true;
        let mut later = Later::default();
        assert!(send_due(&shared, &[], &HashSet::new(), &mut later, &announce).is_err());
        assert!(
            shared
                .backend
                .store
                .draft("d1")
                .unwrap()
                .unwrap()
                .send_error
                .is_empty()
        );
        assert!(said.lock().unwrap().is_empty());
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// iOS's background refresh: a pass whose time is up sends nothing,
    /// and a draft whose account is gone is said to have failed.
    #[test]
    fn one_pass_stops_when_its_time_is_up() {
        let (shared, announce, said, dir) = quiet();
        let past = chrono::Utc::now().timestamp() - 5;
        let store = &shared.backend.store;
        store.save_draft(&scheduled("d1", "gone", past)).unwrap();
        let cancel = Arc::new(AtomicBool::new(true));
        assert!(!check_once(shared.backend.clone(), &announce, cancel));
        assert!(store.draft("d1").unwrap().unwrap().send_error.is_empty());
        assert!(said.lock().unwrap().is_empty());
        // With time to run, the orphaned draft is reported, and an account
        // checked only by hand isn't checked.
        let mut manual = Account::new(Provider::Imap);
        manual.email = "manual@example.com".into();
        manual.sync.refresh_minutes = 0;
        store.save_account(&manual).unwrap();
        assert!(check_once(
            shared.backend.clone(),
            &announce,
            Arc::default()
        ));
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with("ScheduledFailed"), "{said:?}");
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn mail_back_from_snooze_is_not_announced_again_as_new() {
        let mut back = mail("back", true, 60);
        back.message_id = "<back@example.com>".into();
        let mut new = mail("new", true, 60);
        new.message_id = "<new@example.com>".into();
        let messages = [back, new];
        let mut known = HashSet::new();
        let mut fresh = fresh_mail(&mut known, &messages);
        without_returning(&mut fresh, Some(["<back@example.com>".to_owned()].into()));
        let fresh: Vec<&str> = fresh.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(fresh, ["new"]);
    }

    /// Summaries as mail arrives: a check's new mail is noted, announced
    /// or not, and nothing while summaries are off.
    #[test]
    fn arriving_mail_is_noted_to_be_summarized() {
        let (shared, announce, said, dir) = quiet();
        let store = &shared.backend.store;
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        a.sync.notify = false;
        store.save_account(&a).unwrap();
        let listed = [Mail {
            account: a.id.as_str().into(),
            ..mail("new", true, 60)
        }];
        let fresh = || listed.iter().collect::<Vec<_>>();
        let mut codes = Codes::default();
        assert_eq!(
            arrived(&shared, &a, &listed, fresh(), false, &mut codes, &announce),
            0
        );
        store
            .set_preference(local_ai::ENABLED_PREFERENCE, "true")
            .unwrap();
        store
            .set_preference(super::super::summarize::ENABLED_PREFERENCE, "true")
            .unwrap();
        assert_eq!(
            arrived(&shared, &a, &listed, fresh(), false, &mut codes, &announce),
            1
        );
        assert!(ahead::waiting(store));
        assert!(said.lock().unwrap().is_empty());
        // A stopped monitor notes nothing.
        store.forget_summary_queue().unwrap();
        shared.cancel.store(true, Ordering::Relaxed);
        assert_eq!(
            arrived(&shared, &a, &listed, fresh(), false, &mut codes, &announce),
            0
        );
        assert!(!ahead::waiting(store));
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// Scheduled delivery: mail arriving between deliveries isn't
    /// announced as it comes, but once, when it's delivered.
    #[test]
    fn held_mail_is_announced_once_when_delivered() {
        let (shared, announce, said, dir) = quiet();
        let store = &shared.backend.store;
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        a.sync.notify = true;
        store.save_account(&a).unwrap();
        // One delivery a day, in two minutes (the last almost a day ago);
        // delivered by hand an hour ago.
        let local = chrono::Local::now();
        let now = local.timestamp();
        let minute = chrono::Timelike::hour(&local) * 60 + chrono::Timelike::minute(&local);
        let mut control = super::super::inbox_control::InboxControl::default();
        control.delivery.set_enabled(true, 0);
        control.delivery.times = vec![((minute + 2) % (24 * 60)) as u16];
        control.delivery.deliver_now(now - 3600);
        control.save(store);
        let listed = [Mail {
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            ..mail("held", true, 60)
        }];
        store.save_messages(&listed).unwrap();
        let mut codes = Codes::default();
        arrived(
            &shared,
            &a,
            &listed,
            listed.iter().collect(),
            false,
            &mut codes,
            &announce,
        );
        assert!(said.lock().unwrap().is_empty(), "held: not announced yet");
        assert!(
            store
                .preference(super::super::delivery::HELD_PREFERENCE)
                .is_some()
        );
        deliver(&shared, &mut codes, &announce);
        assert!(said.lock().unwrap().is_empty(), "not delivered yet");
        // Delivered by hand: announced, once.
        control.delivery.deliver_now(now);
        control.save(store);
        deliver(&shared, &mut codes, &announce);
        deliver(&shared, &mut codes, &announce);
        let said = said.lock().unwrap().clone();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("NewMail") && said[0].contains("\"held\""));
        assert!(
            store
                .preference(super::super::delivery::HELD_PREFERENCE)
                .is_none()
        );
        drop(shared);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn mail_gone_from_the_inbox_is_forgotten() {
        let mut known: HashSet<String> = ["gone".to_owned(), "a".to_owned()].into();
        fresh_mail(&mut known, &[mail("a", true, 60)]);
        assert_eq!(known, ["a".to_owned()].into());
    }
}
