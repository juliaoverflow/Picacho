//! Push for new mail: extra connections wait in IDLE (RFC 2177) and say
//! when the server reports a change.
//!
//! Each IMAP account has one watcher on its inbox. Where the server has
//! NOTIFY (RFC 5465), that connection also hears about every other
//! personal mailbox (as STATUS lines), so one connection covers them all.
//! Elsewhere the mailbox open in the window gets a watcher of its own (see
//! `watch_folder`), so it is pushed too; other folders are checked on
//! their schedule.
//!
//! Watchers only notice; the regular mailbox check then syncs, under the
//! account lock, so IDLE never changes the cache itself. Polling stays as
//! the fallback for servers without IDLE and while a watcher reconnects.
use super::*;
use crate::sync::wire::Interrupter;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

#[path = "za_watch.rs"]
mod za_watch;

/// Servers may end an IDLE that lasts too long (RFC 2177 allows 30
/// minutes; some drop it sooner). Renewing it is one short exchange.
const RENEW_IDLE: Duration = Duration::from_secs(9 * 60);
/// Waits after a failure, doubling up to the longest.
const FIRST_RETRY: Duration = Duration::from_secs(30);
const LONGEST_RETRY: Duration = Duration::from_secs(15 * 60);
/// How often a JMAP account whose pushes come through a desktop
/// distributor is looked at even without one (`jmap_await_pushes`).
const PUSH_FALLBACK: Duration = Duration::from_secs(10 * 60);
/// How many of those looks in a row may find changes no push announced
/// before the subscription is made again.
const UNANNOUNCED_CHANGES: u8 = 2;

pub(super) struct Watcher {
    stop: Arc<AtomicBool>,
    /// The waiting connection's socket, to end its read at once.
    socket: Arc<Mutex<Option<Interrupter>>>,
    /// The mailbox it waits in.
    mailbox: Mailbox,
    /// Its server agreed to NOTIFY: it hears about every mailbox.
    notifying: Arc<AtomicBool>,
    /// Its thread, woken from `pause` when stopped.
    thread: Option<crate::sys::thread::Thread>,
}
impl Watcher {
    /// Its thread, `handle`'s. In the browser a Web Worker's thread can't
    /// be had from its handle; a stopped watcher there stops when its pause
    /// next ends.
    fn on<T>(mut self, handle: &crate::sys::thread::JoinHandle<T>) -> Self {
        #[cfg(not(target_family = "wasm"))]
        {
            self.thread = Some(handle.thread().clone());
        }
        #[cfg(target_family = "wasm")]
        let _ = handle;
        self
    }
    fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = &self.thread {
            thread.unpark();
        }
        if let Some(socket) = self.socket.lock().unwrap().take() {
            socket.stop();
        }
    }
}
/// Waits `wait` on a watcher's own thread, or less once `stop` is set
/// (`Watcher::stop` wakes it). Asleep meanwhile, rather than waking every
/// moment to look. Returns whether it was stopped.
pub(super) fn pause(stop: &AtomicBool, wait: Duration) -> bool {
    let until = web_time::Instant::now() + wait;
    loop {
        if stop.load(Ordering::Acquire) {
            return true;
        }
        let now = web_time::Instant::now();
        if now >= until {
            return false;
        }
        // Wakes early on `unpark` (or spuriously): the loop looks again.
        crate::sys::thread::park_timeout(until - now);
    }
}
/// Why a watch ended.
enum Ended {
    Stopped,
    /// The server has no IDLE; polling alone checks this account.
    Unsupported,
}
/// The callback watchers call with the mailbox that changed.
type Changed = Arc<dyn Fn(Mailbox) + Send + Sync>;
/// Hears a Proton account notice: the account, its title and its body.
pub type ProtonNotice = Arc<dyn Fn(&Account, &str, &str) + Send + Sync>;

impl Backend {
    /// Who hears the notices Proton's event stream carries (its
    /// `Notifications`): messages Proton shows its apps' users.
    pub fn on_proton_notice(&self, hear: impl Fn(&Account, &str, &str) + Send + Sync + 'static) {
        *self.proton_notice.lock().unwrap() = Some(Arc::new(hear));
    }
    /// Watches the account's inbox for new mail with IDLE (and, with
    /// NOTIFY, every other mailbox), calling `changed` with the mailbox
    /// whenever the server reports a change, until `stop_watching`. A
    /// watch already running is replaced. Returns at once.
    pub fn watch_inbox(
        self: &Arc<Self>,
        a: &Account,
        changed: impl Fn(Mailbox) + Send + Sync + 'static,
    ) {
        if a.provider == Provider::Proton {
            self.stop_watching(&a.id);
            // Asking Proton for changes is turned off: the regular check
            // finds new mail.
            if a.sync.proton_events_seconds == 0 {
                return;
            }
            if let Some(w) = self.spawn_proton_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        if a.provider == Provider::Jmap {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_jmap_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        // Exchange Server: a streaming subscription, Exchange's own push;
        // through ActiveSync, a Ping.
        if a.activesync() {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_eas_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        if a.ews() {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_ews_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        // The Gmail API and Microsoft Graph: their pushes reach Picacho only
        // through a push relay (`relay_push`), so a small question every
        // half minute stands in, or every ten while the relay's pushes come.
        // Tuta: its event channel, Tuta's own push.
        if a.tuta() {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_tuta_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        if a.zero_access() {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_za_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        if a.native_api() {
            self.stop_watching(&a.id);
            if let Some(w) = self.spawn_api_watch(a, Arc::new(changed)) {
                self.keep_watcher(&self.watchers, &a.id, w);
            }
            return;
        }
        // POP3 has no IDLE: its mail is checked on a timer.
        if !a.imap() {
            return;
        }
        self.stop_watching(&a.id);
        let watcher = self.spawn_watch(a, Mailbox::Standard(Folder::Inbox), Arc::new(changed));
        if let Some(w) = watcher {
            self.keep_watcher(&self.watchers, &a.id, w);
        }
    }
    /// Also watches `mailbox` (the one open in the window) with IDLE, when
    /// the inbox's watcher doesn't already hear about it through NOTIFY.
    /// Replaces the account's earlier folder watch; the inbox and virtual
    /// mailboxes (Starred, All Mail) need none, and `None` just ends it.
    pub fn watch_folder(
        self: &Arc<Self>,
        a: &Account,
        mailbox: Option<Mailbox>,
        changed: impl Fn(Mailbox) + Send + Sync + 'static,
    ) {
        let wanted = mailbox.filter(|m| {
            !m.folder().is_virtual()
                && !matches!(m, Mailbox::Standard(Folder::Inbox | Folder::Drafts))
                && a.imap()
        });
        let notifying = self
            .watchers
            .lock()
            .unwrap()
            .get(&a.id)
            .is_some_and(|w| w.notifying.load(Ordering::Acquire));
        let mut folders = self.folder_watchers.lock().unwrap();
        if let Some(current) = folders.get(&a.id)
            && Some(&current.mailbox) == wanted.as_ref()
            && !notifying
        {
            return;
        }
        if let Some(old) = folders.remove(&a.id) {
            old.stop();
        }
        drop(folders);
        let Some(mailbox) = wanted.filter(|_| !notifying) else {
            return;
        };
        if let Some(w) = self.spawn_watch(a, mailbox, Arc::new(changed)) {
            self.keep_watcher(&self.folder_watchers, &a.id, w);
        }
    }
    /// Proton: its event stream stands in for IDLE, as it does inside
    /// Proton Mail Bridge. One watcher per account hears about every
    /// mailbox (like NOTIFY), so no folder needs one of its own.
    fn spawn_proton_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(true)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("proton-events-{}", a.id))
            .spawn(move || {
                let mut retry = FIRST_RETRY;
                while !stop.load(Ordering::Acquire) {
                    let mut watched = false;
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.proton_events(&a, &stop, &*changed, &mut watched)
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!("manage-watch-protons-events-failed")))
                    });
                    let Err(error) = outcome else {
                        break;
                    };
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    if watched {
                        retry = FIRST_RETRY;
                    }
                    let wait = if error.downcast_ref::<AccessFailure>().is_some() {
                        LONGEST_RETRY
                    } else {
                        retry
                    };
                    retry = (retry * 2).min(LONGEST_RETRY);
                    pause(&stop, wait);
                    // Mail may have arrived while the watch was down.
                    if !stop.load(Ordering::Acquire) {
                        changed(Mailbox::Standard(Folder::Inbox));
                    }
                }
            });
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Follows Proton's events until `stop`, saying which mailboxes
    /// changed. Like IDLE, it only notices: the regular check syncs.
    fn proton_events(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        watched: &mut bool,
    ) -> Result<()> {
        let _route = crate::sync::proxy::scope(&a.id);
        let mut since = self.with_proton(a, |s| s.latest_event())?;
        *watched = true;
        // Notices already told, should a later event repeat one: the
        // latest `TOLD` of them, as hashes (a notice without an id is
        // known by its whole text), so a watch running for months
        // doesn't keep every notice it ever heard.
        let mut told = Told::default();
        loop {
            // As often as the account says, and up to a quarter more, so
            // the requests don't settle into lockstep with anything else.
            let every = Duration::from_secs(u64::from(a.sync.proton_events_seconds.max(1)));
            let wait = every + every.mul_f64(rand::random::<f64>() / 4.0);
            if pause(stop, wait) {
                return Ok(());
            }
            let (news, folders) =
                self.with_proton(a, |s| Ok((s.events_since(&since)?, s.folders())))?;
            let crate::sync::proton::Events {
                latest,
                messages: events,
                refresh,
                notices,
                contacts,
                calendars,
            } = news;
            since = latest;
            // Proton Calendar and Contacts, where a source of them is kept
            // on this account: read again on the UI's next tick
            // (`refresh_pushed_pim`). Each calendar's events have a log of
            // their own, asked as the core events are.
            let (calendar_source, contacts_source) = self.proton_pim_sources(&a.id);
            let heard = crate::sync::jmap::Heard {
                contacts: contacts_source && contacts,
                calendars: calendar_source
                    && (calendars
                        || self
                            .with_proton(a, |s| s.calendar_changes())
                            .unwrap_or(false)),
                ..Default::default()
            };
            super::jmap_push::note_pim(&a.id, heard);
            self.proton_audit_if_due(a);
            let hear = self.proton_notice.lock().unwrap().clone();
            for n in notices {
                let key = {
                    use std::hash::{Hash as _, Hasher as _};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    if n.id.is_empty() {
                        (1u8, n.time, &n.payload.title, &n.payload.body).hash(&mut h);
                    } else {
                        (0u8, &n.id).hash(&mut h);
                    }
                    h.finish()
                };
                if !told.insert(key) {
                    continue;
                }
                if let Some(hear) = &hear {
                    let title = if n.payload.title.is_empty() {
                        "Proton"
                    } else {
                        &n.payload.title
                    };
                    let body = [n.payload.subtitle.as_str(), n.payload.body.as_str()]
                        .into_iter()
                        .filter(|t| !t.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n");
                    hear(a, title, &body);
                }
            }
            let mut boxes: Vec<Mailbox> = Vec::new();
            if refresh {
                boxes.push(Mailbox::Standard(Folder::Inbox));
            }
            for e in events {
                let mut affected = Vec::new();
                if let Some(m) = &e.message {
                    let (folder, remote) = super::proton::location(&m.label_ids, &folders);
                    affected.push(if folder == Folder::Other {
                        Mailbox::Remote(remote)
                    } else {
                        Mailbox::Standard(folder)
                    });
                    if m.is_starred() {
                        affected.push(Mailbox::Standard(Folder::Starred));
                    }
                }
                // Where it was before: a deleted or moved message.
                // (Its row alone, not its text.)
                if let Ok(old) = self
                    .store
                    .summaries_by_ids(&[super::proton::row_id(a, &e.id)])
                    && let Some(old) = old.first()
                {
                    affected.push(old.mailbox());
                }
                for b in affected {
                    if !boxes.contains(&b) {
                        boxes.push(b);
                    }
                }
            }
            for b in boxes {
                changed(b);
            }
        }
    }
    /// JMAP: the server's event source stands in for IDLE (or, where it has
    /// none, asking for changes every minute). One watcher per account
    /// hears about every mailbox, so no folder needs one of its own.
    /// Watches a Gmail API or Microsoft Graph account by asking every
    /// `API_WATCH` whether its mailbox changed (Gmail's history id; the
    /// inbox's counts and newest message at Microsoft): one small request,
    /// and the inbox is said to have changed when the answer does.
    fn spawn_api_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        #[cfg(not(test))]
        const API_WATCH: Duration = Duration::from_secs(30);
        #[cfg(test)]
        const API_WATCH: Duration = Duration::from_millis(50);
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(false)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("api-watch-{}", a.id))
            .spawn(move || backend.poll_signature(&a, &stop, &changed, API_WATCH));
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Asks every `every` whether the account's mailbox changed (see
    /// `mailbox_signature`), saying the inbox did when the answer changes,
    /// until `stop`. While the push relay's pushes for the account reach
    /// this process (`relay_push_live`), it waits for them instead, asking
    /// only every `relay_push::PUSHED_WATCH`.
    fn poll_signature(&self, a: &Account, stop: &AtomicBool, changed: &Changed, every: Duration) {
        let _route = crate::sync::proxy::scope(&a.id);
        let mut last: Option<String> = None;
        let mut wait = every;
        let listening = jmap_push::Listening::new(&a.id);
        loop {
            let stopped = if a.native_api() && self.relay_push_live(a) {
                let longer = wait.max(super::relay_push::PUSHED_WATCH);
                listening.wait(stop, longer);
                stop.load(Ordering::Acquire)
            } else {
                pause(stop, wait)
            };
            if stopped {
                break;
            }
            let asked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.mailbox_signature(a)
            }))
            .unwrap_or_else(|_| Err(anyhow::anyhow!("the mailbox couldn't be asked")));
            match asked {
                Ok(now) => {
                    wait = every;
                    if last.as_ref().is_some_and(|l| *l != now) && !stop.load(Ordering::Acquire) {
                        changed(Mailbox::Standard(Folder::Inbox));
                    }
                    last = Some(now);
                }
                // Signed out or offline: ask less often until it works.
                Err(e) if e.downcast_ref::<AccessFailure>().is_some() => wait = LONGEST_RETRY,
                Err(_) => wait = (wait * 2).min(LONGEST_RETRY),
            }
        }
    }
    /// Watches an Exchange account's inbox with a streaming subscription
    /// (EWS's push, Exchange 2010 SP1 and later), each request held for a
    /// few minutes and asked again. Where streaming keeps failing at once
    /// (an older Exchange, or a proxy that won't hold a request open), the
    /// inbox is asked about every half minute instead. After a broken
    /// stream the inbox is said to have changed, as changes meanwhile
    /// weren't heard. Stopping takes effect at the next answer, at most
    /// `STREAM_MINUTES` later, when the thread ends without telling.
    fn spawn_ews_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        const STREAM_MINUTES: u32 = 5;
        #[cfg(not(test))]
        const POLL: Duration = Duration::from_secs(30);
        #[cfg(test)]
        const POLL: Duration = Duration::from_millis(50);
        #[cfg(not(test))]
        const FIRST_RETRY: Duration = Duration::from_secs(5);
        #[cfg(test)]
        const FIRST_RETRY: Duration = Duration::from_millis(20);
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(false)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("ews-watch-{}", a.id))
            .spawn(move || {
                let mut quick_failures = 0;
                let mut retry = FIRST_RETRY;
                let mut broken = false;
                while !stop.load(Ordering::Acquire) {
                    let started = web_time::Instant::now();
                    let heard = || {
                        if !stop.load(Ordering::Acquire) {
                            changed(Mailbox::Standard(Folder::Inbox));
                        }
                    };
                    let streamed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend
                            .with_ews(&a, |s| s.stream_inbox(&stop, STREAM_MINUTES, broken, heard))
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("the stream couldn't be read")));
                    match streamed {
                        Ok(()) => return,
                        Err(e) => {
                            broken = true;
                            let signed_out = e.downcast_ref::<AccessFailure>().is_some();
                            if !signed_out && started.elapsed() < Duration::from_secs(10) {
                                quick_failures += 1;
                            } else {
                                quick_failures = 0;
                            }
                            if quick_failures >= 3 {
                                backend.poll_signature(&a, &stop, &changed, POLL);
                                return;
                            }
                            let wait = if signed_out { LONGEST_RETRY } else { retry };
                            retry = if started.elapsed() > Duration::from_secs(60) {
                                FIRST_RETRY
                            } else {
                                (retry * 2).min(LONGEST_RETRY)
                            };
                            if pause(&stop, wait) {
                                return;
                            }
                        }
                    }
                }
            });
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Watches an ActiveSync account's inbox with Ping, ActiveSync's push:
    /// each request held until the inbox changes or `HEARTBEAT` passes, then
    /// asked again. Where Ping keeps failing at once, the inbox is asked
    /// about every half minute instead. Stopping takes effect when the Ping
    /// held answers, when the thread ends without telling.
    fn spawn_eas_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        #[cfg(not(test))]
        const POLL: Duration = Duration::from_secs(30);
        #[cfg(test)]
        const POLL: Duration = Duration::from_millis(50);
        #[cfg(not(test))]
        const FIRST_RETRY: Duration = Duration::from_secs(5);
        #[cfg(test)]
        const FIRST_RETRY: Duration = Duration::from_millis(20);
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(false)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("eas-watch-{}", a.id))
            .spawn(move || {
                let _route = crate::sync::proxy::scope(&a.id);
                let mut quick_failures = 0;
                let mut retry = FIRST_RETRY;
                while !stop.load(Ordering::Acquire) {
                    let started = web_time::Instant::now();
                    let pinged = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.eas_ping(&a, &stop)
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("the ping couldn't be read")));
                    let quick = started.elapsed() < Duration::from_secs(10);
                    match pinged {
                        Ok(news) => {
                            retry = FIRST_RETRY;
                            if news && !stop.load(Ordering::Acquire) {
                                changed(Mailbox::Standard(Folder::Inbox));
                            }
                            // Answered at once with no news: a server that
                            // won't hold a Ping open.
                            quick_failures = if !news && quick {
                                quick_failures + 1
                            } else {
                                0
                            };
                        }
                        Err(e) => {
                            let signed_out = e.downcast_ref::<AccessFailure>().is_some();
                            quick_failures = if !signed_out && quick {
                                quick_failures + 1
                            } else {
                                0
                            };
                            let wait = if signed_out { LONGEST_RETRY } else { retry };
                            retry = (retry * 2).min(LONGEST_RETRY);
                            if quick_failures < 3 && pause(&stop, wait) {
                                return;
                            }
                        }
                    }
                    if quick_failures >= 3 {
                        backend.poll_signature(&a, &stop, &changed, POLL);
                        return;
                    }
                }
            });
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Tuta: its event channel stands in for IDLE. One watcher per account
    /// hears about every mailbox. A channel that keeps failing at once (a
    /// proxy that won't hold it open) gives way to asking for the inbox's
    /// newest mail every half minute.
    fn spawn_tuta_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        #[cfg(not(test))]
        const POLL: Duration = Duration::from_secs(30);
        #[cfg(test)]
        const POLL: Duration = Duration::from_millis(50);
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(true)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("tuta-events-{}", a.id))
            .spawn(move || {
                let _route = crate::sync::proxy::scope(&a.id);
                let mut state = Default::default();
                let mut retry = FIRST_RETRY;
                let mut quick_failures = 0;
                while !stop.load(Ordering::Acquire) {
                    let started = web_time::Instant::now();
                    let followed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.tuta_events(&a, &mut state, &stop, &*changed)
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("Tuta's events failed")));
                    let Err(error) = followed else {
                        break;
                    };
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    let signed_out = error.downcast_ref::<AccessFailure>().is_some();
                    if started.elapsed() > Duration::from_secs(60) {
                        retry = FIRST_RETRY;
                        quick_failures = 0;
                    } else if !signed_out {
                        quick_failures += 1;
                    }
                    if quick_failures >= 3 {
                        backend.poll_signature(&a, &stop, &changed, POLL);
                        return;
                    }
                    let wait = if signed_out { LONGEST_RETRY } else { retry };
                    retry = (retry * 2).min(LONGEST_RETRY);
                    if pause(&stop, wait) {
                        break;
                    }
                    // Batches missed meanwhile come first when it reconnects;
                    // the inbox is checked in case they don't.
                    changed(Mailbox::Standard(Folder::Inbox));
                }
            });
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Follows a Tuta account's event channel until `stop`, saying which
    /// mailboxes changed. Like IDLE, it only notices: the regular check syncs.
    fn tuta_events(
        &self,
        a: &Account,
        state: &mut safe_email_bridge::events::SyncState,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
    ) -> Result<()> {
        self.with_tuta(a, |s| {
            s.follow_events(state, stop, &mut |heard| {
                // Calendars and contacts kept on this account: read again on
                // the window's next tick (`refresh_pushed_pim`).
                super::jmap_push::note_pim(
                    &a.id,
                    crate::sync::jmap::Heard {
                        calendars: heard.calendars,
                        contacts: heard.contacts,
                        ..Default::default()
                    },
                );
                // Read again with the inbox's next check.
                if heard.templates {
                    super::tuta_templates::note_changed(&a.id);
                }
                let mut boxes: Vec<Mailbox> = Vec::new();
                // Named the leader: the inbox's check processes new mail.
                if heard.sets_changed || heard.lead {
                    boxes.push(Mailbox::Standard(Folder::Inbox));
                }
                let folders = s.folders();
                for list in &heard.entry_lists {
                    if let Some(b) = folders
                        .iter()
                        .find(|f| &f.entries == list)
                        .and_then(super::tuta::mailbox_of)
                    {
                        boxes.push(b);
                    }
                }
                // Where changed or deleted mails were (their rows alone).
                let rows: Vec<String> = heard
                    .mails
                    .iter()
                    .map(|id| super::tuta::row_id(a, id))
                    .collect();
                if let Ok(old) = self.store.summaries_by_ids(&rows) {
                    boxes.extend(old.iter().map(|m| m.mailbox()));
                }
                let mut told: Vec<Mailbox> = Vec::new();
                for b in boxes {
                    if !told.contains(&b) && !stop.load(Ordering::Acquire) {
                        changed(b.clone());
                        told.push(b);
                    }
                }
            })
        })
    }
    /// Something that changes whenever an API account's mail does.
    fn mailbox_signature(&self, a: &Account) -> Result<String> {
        if a.gmail_api() {
            self.with_gmail(a, |s| Ok(s.profile()?.history_id))
        } else if a.activesync() {
            self.eas_signature(a)
        } else if a.ews() {
            self.with_ews(a, |s| s.inbox_signature())
        } else if a.tuta() {
            self.with_tuta(a, |s| s.inbox_signature())
        } else {
            self.with_graph(a, |s| s.inbox_signature())
        }
    }
    fn spawn_jmap_watch(self: &Arc<Self>, a: &Account, changed: Changed) -> Option<Watcher> {
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: Mailbox::Standard(Folder::Inbox),
            notifying: Arc::new(AtomicBool::new(true)),
            thread: None,
        };
        let stop = watcher.stop.clone();
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("jmap-events-{}", a.id))
            .spawn(move || {
                let mut retry = FIRST_RETRY;
                while !stop.load(Ordering::Acquire) {
                    let mut watched = false;
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.jmap_events(&a, &stop, &*changed, &mut watched)
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!("manage-watch-jmaps-events-failed")))
                    });
                    let Err(error) = outcome else {
                        break;
                    };
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    if watched {
                        retry = FIRST_RETRY;
                    }
                    let wait = if error.downcast_ref::<AccessFailure>().is_some() {
                        LONGEST_RETRY
                    } else {
                        retry
                    };
                    retry = (retry * 2).min(LONGEST_RETRY);
                    pause(&stop, wait);
                    // Mail may have arrived while the watch was down.
                    if !stop.load(Ordering::Acquire) {
                        changed(Mailbox::Standard(Folder::Inbox));
                    }
                }
            });
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Follows a JMAP account's changes until `stop`, saying which
    /// mailboxes changed. Like IDLE, it only notices: the regular check
    /// syncs. Returns only with an error (or once stopped).
    fn jmap_events(
        &self,
        a: &Account,
        stop: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        watched: &mut bool,
    ) -> Result<()> {
        let _route = crate::sync::proxy::scope(&a.id);
        // An account without mail (a calendars or contacts server's) has
        // only those to follow.
        let mail = self.with_jmap(a, |s| Ok(s.has_mail()))?;
        let mut since = if mail {
            self.with_jmap(a, |s| s.state())?
        } else {
            String::new()
        };
        *watched = true;
        // Says which mailboxes changed since `since`; returns whether any did.
        let tell = |since: &mut String| -> Result<bool> {
            if !mail {
                return Ok(false);
            }
            let (boxes, next) = self.with_jmap(a, |s| self.jmap_changed_mailboxes(a, s, since))?;
            if !next.is_empty() {
                *since = next;
            }
            let any = !boxes.is_empty();
            if !stop.load(Ordering::Acquire) {
                for b in boxes {
                    changed(b);
                }
            }
            Ok(any)
        };
        loop {
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            // A desktop distributor's pushes stand in for the event source
            // (`jmap_push`): no connection is held for the account.
            if self.jmap_push_live(a) {
                self.jmap_await_pushes(a, stop, &mut || tell(&mut since))?;
                continue;
            }
            let pushes = self.with_jmap(a, |s| Ok(s.pushes()))?;
            let followed = mail || self.is_jmap_pim_source(&a.id);
            let wait = if pushes && followed {
                let started = web_time::Instant::now();
                // Calendars, tasks and contacts too, where a source of
                // them is kept on this account: read again on the UI's
                // next tick (`refresh_pushed_pim`).
                let push = if self.is_jmap_pim_source(&a.id) {
                    crate::sync::jmap::Push::MAIL_AND_PIM
                } else {
                    crate::sync::jmap::Push::MAIL
                };
                self.with_jmap(a, |s| {
                    s.listen_for(&push, stop, &mut |heard| {
                        super::jmap_push::note_pim(&a.id, heard);
                        if heard.mail {
                            tell(&mut since)?;
                        }
                        Ok(())
                    })
                })?;
                // A stream the server keeps ending at once isn't reopened
                // in a hurry.
                if started.elapsed() < Duration::from_secs(10) {
                    Duration::from_secs(30)
                } else {
                    Duration::ZERO
                }
            } else {
                Duration::from_secs(60)
            };
            if pause(stop, wait) {
                return Ok(());
            }
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            // The stream ended, or a minute passed: something may have
            // changed meanwhile.
            tell(&mut since)?;
        }
    }
    /// Waits for the distributor's pushes for JMAP account `a` (as long as
    /// they stand in for its event source, `jmap_push_live`), calling
    /// `tell` for each, and every `PUSH_FALLBACK` regardless. Changes that
    /// came without a push, twice running, mean pushes stopped coming: the
    /// subscription is made again (`jmap_push_distrust`), and until it's
    /// verified the event source is followed. Returns once stopped, or
    /// once pushes no longer stand in for the event source.
    fn jmap_await_pushes(
        &self,
        a: &Account,
        stop: &AtomicBool,
        tell: &mut dyn FnMut() -> Result<bool>,
    ) -> Result<()> {
        let listening = jmap_push::Listening::new(&a.id);
        // Whatever changed while switching over is said first.
        tell()?;
        let mut unannounced = 0u8;
        loop {
            let pushed = listening.wait(stop, PUSH_FALLBACK);
            if stop.load(Ordering::Acquire) {
                return Ok(());
            }
            let changed = tell()?;
            if pushed {
                unannounced = 0;
            } else if changed {
                unannounced += 1;
                if unannounced >= UNANNOUNCED_CHANGES {
                    unannounced = 0;
                    self.jmap_push_distrust(a);
                }
            }
            if !self.jmap_push_live(a) {
                return Ok(());
            }
        }
    }
    fn spawn_watch(
        self: &Arc<Self>,
        a: &Account,
        mailbox: Mailbox,
        changed: Changed,
    ) -> Option<Watcher> {
        let watcher = Watcher {
            stop: Arc::new(AtomicBool::new(false)),
            socket: Arc::new(Mutex::new(None)),
            mailbox: mailbox.clone(),
            notifying: Arc::new(AtomicBool::new(false)),
            thread: None,
        };
        let (stop, socket, notifying) = (
            watcher.stop.clone(),
            watcher.socket.clone(),
            watcher.notifying.clone(),
        );
        let backend = self.clone();
        let a = a.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("idle-{}-{}", a.id, mailbox.key()))
            .spawn(move || {
                let mut retry = FIRST_RETRY;
                while !stop.load(Ordering::Acquire) {
                    // Whether this attempt got as far as waiting in IDLE.
                    let mut watched = false;
                    // A misbehaving server must not take the app down with it.
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.idle(
                            &a,
                            &mailbox,
                            &stop,
                            &socket,
                            &notifying,
                            &*changed,
                            &mut watched,
                        )
                    }))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!(t!("manage-watch-idle-failed"))));
                    match outcome {
                        Ok(Ended::Unsupported) => break,
                        Ok(Ended::Stopped) => break,
                        Err(error) => {
                            if stop.load(Ordering::Acquire) {
                                break;
                            }
                            backend.tell_alerts(&a);
                            notifying.store(false, Ordering::Release);
                            // A watch that worked and then dropped (the
                            // network went away) starts backing off afresh.
                            if watched {
                                retry = FIRST_RETRY;
                            }
                            // Wrong credentials won't improve by retrying soon;
                            // the mailbox checks report them.
                            let wait = if error.downcast_ref::<AccessFailure>().is_some()
                                || crate::sync::transport::throttled(&error)
                            {
                                LONGEST_RETRY
                            } else {
                                retry
                            };
                            retry = (retry * 2).min(LONGEST_RETRY);
                            pause(&stop, wait);
                            // Mail may have arrived while the watch was down.
                            if !stop.load(Ordering::Acquire) {
                                changed(mailbox.clone());
                            }
                        }
                    }
                }
            });
        // Without a thread, polling checks this mailbox.
        spawned.ok().map(|handle| watcher.on(&handle))
    }
    /// Ends the account's watches, if any; their connections close.
    /// Keeps `w` as `id`'s watcher in `watchers`, stopping the one it
    /// replaces: two watches started at once each stopped the old one and
    /// then put theirs in, the first one's thread and connection left
    /// running with nothing to stop them.
    fn keep_watcher(&self, watchers: &Mutex<HashMap<String, Watcher>>, id: &str, w: Watcher) {
        if let Some(old) = watchers.lock().unwrap().insert(id.to_owned(), w) {
            old.stop();
        }
    }
    pub fn stop_watching(&self, id: &str) {
        if let Some(w) = self.watchers.lock().unwrap().remove(id) {
            w.stop();
        }
        if let Some(w) = self.folder_watchers.lock().unwrap().remove(id) {
            w.stop();
        }
    }
    /// Ends every account's watches. Whoever watches next (the window or
    /// the background monitor, see `background.rs`) starts its own, with its
    /// own callback: a watch outliving its owner would keep its connection
    /// and thread, and report to nobody.
    pub fn stop_all_watching(&self) {
        let inboxes: Vec<Watcher> = self
            .watchers
            .lock()
            .unwrap()
            .drain()
            .map(|(_, w)| w)
            .collect();
        let folders: Vec<Watcher> = self
            .folder_watchers
            .lock()
            .unwrap()
            .drain()
            .map(|(_, w)| w)
            .collect();
        for w in inboxes.iter().chain(&folders) {
            w.stop();
        }
        self.stop_directory_watches();
        self.stop_live();
    }
    /// Signs out of the account's connections (pooled and watching), so the
    /// next ones use changed sign-in settings.
    pub fn reconnect_later(&self, id: &str) {
        self.disconnect(id);
        self.stop_watching(id);
        self.stop_live_of(id);
    }
    /// Accounts whose inbox is being watched.
    pub fn watching(&self) -> Vec<String> {
        self.watchers.lock().unwrap().keys().cloned().collect()
    }
    /// One IDLE connection's life: signs in, opens the mailbox read-only
    /// and waits, renewing the IDLE now and then, until stopped or it fails.
    #[allow(clippy::too_many_arguments)]
    fn idle(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        stop: &AtomicBool,
        socket: &Mutex<Option<Interrupter>>,
        notifying: &AtomicBool,
        changed: &(dyn Fn(Mailbox) + Send + Sync),
        watched: &mut bool,
    ) -> Result<Ended> {
        let _route = crate::sync::proxy::scope(&a.id);
        let secret = self.credentials(a)?;
        let (session, interrupter, tap) =
            imap_login_interruptible(a, &secret, &self.tls_connector()?)?;
        *socket.lock().unwrap() = Some(interrupter);
        let mut c = Connection::open(session)?;
        if stop.load(Ordering::Acquire) {
            return Ok(Ended::Stopped);
        }
        let ext = c.extensions()?;
        if !ext.idle {
            c.session.sign_off();
            return Ok(Ended::Unsupported);
        }
        let names = c.names(false)?.to_vec();
        let remote = remote_name(&names, a, mailbox)?;
        let wire = c.wire(&remote);
        c.session.examine(&wire)?;
        // The inbox's watcher hears about every mailbox where it can.
        let inbox = *mailbox == Mailbox::Standard(Folder::Inbox);
        if inbox && ext.notify && notify_personal(&mut c.session, ext.condstore)? {
            notifying.store(true, Ordering::Release);
        }
        let utf8 = c.enabled.utf8;
        *watched = true;
        while !stop.load(Ordering::Acquire) {
            tap.start();
            let outcome = c.session.idle_wait(RENEW_IDLE)?;
            let heard = tap.take();
            self.tell_alerts(a);
            if stop.load(Ordering::Acquire) {
                break;
            }
            if outcome != crate::sync::transport::IdleOutcome::MailboxChanged {
                continue;
            }
            // NOTIFY's STATUS lines name other mailboxes that changed.
            // After an overflow the server has stopped notifying: every
            // mailbox may have changed, and NOTIFY is set again.
            if let Some(heard) = &heard
                && notification_overflow(heard)
            {
                for n in &names {
                    if !n.has("Noselect") && !n.has("NonExistent") {
                        changed(mailbox_of(&names, a.provider, &n.name));
                    }
                }
                let _ = notify_personal(&mut c.session, ext.condstore);
            }
            if let Some(heard) = &heard {
                for name in status_mailboxes(heard, utf8) {
                    if name != remote {
                        changed(mailbox_of(&names, a.provider, &name));
                    }
                }
                // Folders made, renamed, deleted or (un)subscribed elsewhere
                // (NOTIFY's MailboxName and SubscriptionChange, RFC 5465
                // §5.4–5.5): the Inbox's check is asked for because every
                // check lists the folders again and saves them. However
                // many LIST lines came, once.
                if mailbox_list_changed(heard) {
                    changed(Mailbox::Standard(Folder::Inbox));
                }
            }
            // Any line ends the wait, keepalives too ("* OK still here"
            // in each server's words); only mailbox data is a change.
            if heard.as_deref().is_none_or(reports_change) {
                changed(mailbox.clone());
            }
        }
        c.session.sign_off();
        Ok(Ended::Stopped)
    }
}

/// The mailbox view a server mailbox is: one of the standard mailboxes, or
/// one of the account's own folders.
fn mailbox_of(names: &[Name], provider: Provider, remote: &str) -> Mailbox {
    if remote.eq_ignore_ascii_case("INBOX") {
        return Mailbox::Standard(Folder::Inbox);
    }
    for folder in [
        Folder::Sent,
        Folder::Drafts,
        Folder::Archive,
        Folder::Junk,
        Folder::Trash,
    ] {
        if resolve_in(names, provider, folder).is_ok_and(|r| r == remote) {
            return Mailbox::Standard(folder);
        }
    }
    Mailbox::Remote(remote.to_owned())
}

/// Whether what a server sent during IDLE reports a change in the watched
/// mailbox: untagged mailbox data (`* 3 EXISTS`, `* 2 EXPUNGE`, `* 5
/// FETCH`…), not status lines (`* OK`, `* NO`, `* BYE`), NOTIFY's STATUS
/// about other mailboxes, an annotation changed elsewhere (unsolicited
/// METADATA, RFC 5464 §4.4.2: no message changed), NOTIFY's LIST about
/// folders (handled as such: `mailbox_list_changed`), the `+ idling`
/// go-ahead, or the tagged reply that ends the IDLE. A copy cut off at its
/// limit is taken to.
fn reports_change(heard: &[u8]) -> bool {
    if heard.len() >= crate::sync::stream::Tap::LIMIT {
        return true;
    }
    String::from_utf8_lossy(heard).lines().any(|line| {
        let mut words = line.split_ascii_whitespace();
        words.next() == Some("*")
            && words.next().is_some_and(|w| {
                ![
                    "OK", "NO", "BAD", "BYE", "PREAUTH", "STATUS", "METADATA", "LIST",
                ]
                .iter()
                .any(|s| s.eq_ignore_ascii_case(w))
            })
    })
}

/// How many notices a Proton watch remembers having told (`Told`).
const TOLD: usize = 256;

/// The notices a watch has told, by hash: the latest `TOLD`.
#[derive(Default)]
struct Told {
    set: std::collections::HashSet<u64>,
    order: std::collections::VecDeque<u64>,
}

impl Told {
    /// Notes `key`; false when it was noted already.
    fn insert(&mut self, key: u64) -> bool {
        if !self.set.insert(key) {
            return false;
        }
        self.order.push_back(key);
        if self.order.len() > TOLD
            && let Some(old) = self.order.pop_front()
        {
            self.set.remove(&old);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{TOLD, Told, reports_change};

    /// A notice told is told once; the set keeps only the latest.
    #[test]
    fn notices_told_are_remembered_boundedly() {
        let mut told = Told::default();
        assert!(told.insert(1));
        assert!(!told.insert(1));
        for k in 2..=(TOLD as u64 + 1) {
            assert!(told.insert(k));
        }
        assert_eq!(told.set.len(), TOLD);
        assert!(told.insert(1), "the oldest was let go");
    }

    #[test]
    fn keepalives_are_not_new_mail() {
        let quiet = b"+ idling\r\n* OK Still here\r\n* OK NOOP\r\na7 OK IDLE terminated\r\n";
        assert!(!reports_change(quiet));
        assert!(!reports_change(b"+ idling\r\n* BYE going down\r\n"));
        assert!(!reports_change(b"* STATUS Work (MESSAGES 4)\r\n"));
        assert!(!reports_change(
            b"* METADATA INBOX /private/vendor/tech.pinal.picacho/snoozed\r\n"
        ));
        assert!(!reports_change(b"* LIST () \"/\" Work\r\n"));
        assert!(reports_change(b"+ idling\r\n* 4 EXISTS\r\na7 OK done\r\n"));
        assert!(reports_change(b"* 2 EXPUNGE\r\n"));
        assert!(reports_change(b"* VANISHED 4\r\n"));
        assert!(reports_change(b"* 1 FETCH (FLAGS (\\Seen))\r\n"));
        assert!(reports_change(&vec![b'x'; crate::sync::stream::Tap::LIMIT]));
    }
}
