//! JMAP accounts' changes pushed through the device's push service (RFC
//! 8620 §7.2): for a phone, whose system may stop the connection an event
//! source needs, and for a desktop whose push service keeps one connection
//! for every app. The platform's push distributor (UnifiedPush on Android,
//! and over D-Bus on Linux and the BSDs, `unified_push`; on iOS, Picacho's
//! push relay through APNs, `apns_push`) gives each account an endpoint;
//! the account's server is subscribed to it with this installation's Web
//! Push keys (RFC 8291) and, where the server signs its pushes, registered
//! with its VAPID key (RFC 9749).
//!
//! The pushes themselves only say that something changed: the account is
//! then checked as the background monitor checks it. On a desktop, an
//! account whose subscription the server verified through a distributor
//! that is running keeps no event source open: its watcher waits for the
//! distributor's pushes instead (`Listening`, `ring`), and looks for
//! changes itself now and then, which also tells when pushes stopped
//! coming (`Backend::jmap_push_distrust`).
use super::Backend;
use crate::manage::model::{Account, Provider};
use crate::sync::{jmap, webpush};
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use web_time::Instant;

/// A platform's push distributor: registering an instance (one per
/// account, named by a random token, as UnifiedPush asks: never the
/// account's id, and a new one after a failed registration) asks it for an
/// endpoint, which comes back to `Backend::jmap_push_endpoint`; its
/// messages to `jmap_push_message`.
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
pub trait Distributor: Send + Sync {
    /// Asks for an endpoint for `instance`, whose pushes are signed with
    /// `vapid` (RFC 8292) where given.
    fn register(&self, instance: &str, vapid: Option<&str>);
    /// Gives up `instance`'s endpoint.
    fn unregister(&self, instance: &str);
    /// Whether its pushes reach this process while it runs, so that an
    /// account verified through it needs no event source of its own (a
    /// desktop's distributor, while it's on the session bus). A phone's
    /// pushes wake the app instead, which keeps its event source while it
    /// shows.
    fn replaces_watch(&self) -> bool {
        false
    }
    /// Whether a distributor is there to register with now (a desktop's on
    /// its session bus, an app installed on a phone). Without one, the push
    /// relay reaches the device through FCM instead (`relay_push`).
    fn available(&self) -> bool {
        true
    }
    /// Whether it's the platform's own push service (UnifiedPush, APNs),
    /// rather than the push relay's FCM standing in for one.
    fn native(&self) -> bool {
        true
    }
}

static DISTRIBUTOR: OnceLock<Box<dyn Distributor>> = OnceLock::new();

/// The platform's distributor, once set.
pub(crate) fn distributor() -> Option<&'static dyn Distributor> {
    DISTRIBUTOR.get().map(|d| d.as_ref())
}

/// Whether `account`'s pushes, once its server verified it, reach this
/// process while it runs and stand in for following its changes.
pub(crate) fn replaces_watch(account: &str) -> bool {
    // Tests say so per account: the distributor is the process's.
    #[cfg(test)]
    if TEST_REPLACED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .contains(account)
    {
        return true;
    }
    let _ = account;
    DISTRIBUTOR.get().is_some_and(|d| d.replaces_watch())
}

/// Sets the platform's distributor, once, at start.
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
pub fn set_distributor(d: Box<dyn Distributor>) {
    let _ = DISTRIBUTOR.set(d);
}

/// The data types pushed: new mail and mailboxes' counts.
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
const TYPES: [&str; 9] = [
    "Email",
    "Mailbox",
    "EmailDelivery",
    // Calendars, tasks and contacts (`jmap::PIM_TYPES`), read again as
    // pushes say (`note_pim`).
    "Calendar",
    "CalendarEvent",
    "TaskList",
    "Task",
    "AddressBook",
    "ContactCard",
];
/// The types pushed for one account: `TYPES`, and share invitations where
/// its server has them (another may refuse a type it doesn't know).
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
fn pushed_types(s: &jmap::Session) -> Vec<&'static str> {
    [&TYPES[..], s.share_invitation_types()].concat()
}
/// How long a subscription is asked to last; the server may shorten it,
/// and it is extended once less than `RENEW` is left (RFC 8620 §7.2:
/// servers keep them at least 48 hours).
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
const LIFETIME: i64 = 7 * 86_400;
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
const RENEW: i64 = 2 * 86_400;
/// The keychain entry holding this installation's Web Push keys (tests
/// keep them in memory).
#[cfg_attr(
    any(
        test,
        not(any(
            target_os = "android",
            target_os = "ios",
            target_os = "linux",
            target_os = "freebsd"
        ))
    ),
    allow(dead_code)
)]
const KEYS_ENTRY: &str = "jmap-push-keys";
/// The preference naming this installation (for `deviceClientId`).
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
const INSTALLATION: &str = "jmap_push_installation";

/// This installation's Web Push keys, from the keychain (tests keep them
/// in memory, never in the system's keychain).
#[cfg(not(test))]
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
fn read_keys() -> Result<Option<String>> {
    crate::manage::store::read_secret_text(KEYS_ENTRY)
}
#[cfg(not(test))]
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
fn write_keys(text: &str) -> Result<()> {
    crate::manage::store::write_secret_text(KEYS_ENTRY, text)
}
#[cfg(test)]
static TEST_KEYS: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// Accounts whose pushes tests have stand in for the event source, as a
/// desktop distributor's would (`Distributor::replaces_watch`).
#[cfg(test)]
pub(crate) static TEST_REPLACED: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());
#[cfg(test)]
fn read_keys() -> Result<Option<String>> {
    Ok(TEST_KEYS.lock().unwrap_or_else(|e| e.into_inner()).clone())
}
#[cfg(test)]
fn write_keys(text: &str) -> Result<()> {
    *TEST_KEYS.lock().unwrap_or_else(|e| e.into_inner()) = Some(text.to_owned());
    Ok(())
}

/// What is kept of an account's subscription.
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Subscription {
    /// The push service's endpoint for the account.
    endpoint: String,
    /// The subscription's id on the server, and whether it was verified.
    id: String,
    verified: bool,
    /// When it expires (Unix seconds); 0 where the server didn't say.
    expires: i64,
    /// The VAPID key the endpoint was registered with (RFC 9749 §5: a
    /// changed one means registering and subscribing again).
    vapid: String,
    /// The distributor's name for the account (its connection token).
    #[serde(default)]
    token: String,
    /// When the subscription was made (Unix seconds), to make it again
    /// when its verification never came.
    #[serde(default)]
    made: i64,
    /// The types it's pushed (`TYPES` when it was made or last changed);
    /// empty for one made before calendars, tasks and contacts were.
    #[serde(default)]
    types: Vec<String>,
}

/// How long a subscription may wait for the server's verification push
/// before it is made again.
#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
const VERIFY_WAIT: i64 = 3600;
/// How long a subscription must still have to stand in for the event
/// source (it's extended well before, `RENEW`).
const LIVE_MARGIN: i64 = 600;
/// The largest push message read (encrypted).
pub(crate) const MOST_PUSH: usize = 16 * 1024;

/// Calendars, tasks and contacts pushes said changed, by JMAP account,
/// not yet read again (`Backend::refresh_pushed_pim`): no more entries
/// than there are accounts.
static PIM_PUSHED: Mutex<BTreeMap<String, jmap::Heard>> = Mutex::new(BTreeMap::new());

/// A push (the event source, the WebSocket or the distributor's) said
/// calendars, tasks or contacts changed for JMAP account `account`.
pub(crate) fn note_pim(account: &str, heard: jmap::Heard) {
    if !heard.pim() {
        return;
    }
    let mut pushed = PIM_PUSHED.lock().unwrap_or_else(|e| e.into_inner());
    let was = pushed.get(account).copied().unwrap_or_default();
    pushed.insert(account.to_owned(), was.and(heard));
}

/// What pushes said changed since last asked, by account.
pub(crate) fn take_pim() -> Vec<(String, jmap::Heard)> {
    std::mem::take(&mut *PIM_PUSHED.lock().unwrap_or_else(|e| e.into_inner()))
        .into_iter()
        .collect()
}

/// What wakes an account's watcher when the distributor delivered a change
/// (`ring`), while it waits for pushes rather than following the event
/// source (`Listening`).
#[derive(Default)]
struct Bell {
    /// A change came that the watcher hasn't looked at yet. Set even
    /// before a watcher listens (a push that started Picacho comes before
    /// its watchers do), so the first to listen looks at once.
    rung: AtomicBool,
    /// The watcher's thread, while one listens.
    waiter: Mutex<Option<crate::sys::thread::Thread>>,
}

/// Each JMAP account's bell, by account id: no more than there are
/// accounts (`ring` is called only for an account a push named).
static BELLS: Mutex<BTreeMap<String, Arc<Bell>>> = Mutex::new(BTreeMap::new());

fn bell(account: &str) -> Arc<Bell> {
    BELLS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(account.to_owned())
        .or_default()
        .clone()
}

/// The distributor delivered a change to `account`: its watcher, waiting
/// for pushes, looks now (or the next one to listen does). Returns whether
/// one was listening; otherwise its event source hears of it itself.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "freebsd", test)),
    allow(dead_code)
)]
pub(crate) fn ring(account: &str) -> bool {
    let bell = bell(account);
    bell.rung.store(true, Ordering::Release);
    let waiter = bell
        .waiter
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    match waiter {
        Some(thread) => {
            thread.unpark();
            true
        }
        None => false,
    }
}

/// An account's watcher waiting for the distributor's pushes; dropping it
/// stops listening.
pub(crate) struct Listening {
    account: String,
    bell: Arc<Bell>,
}

impl Listening {
    /// Listens for `account`'s pushes on this thread.
    pub(crate) fn new(account: &str) -> Self {
        let bell = bell(account);
        *bell.waiter.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(crate::sys::thread::current());
        Self {
            account: account.to_owned(),
            bell,
        }
    }

    /// Waits up to `wait` for a push, or less once `stop` is set (the
    /// watcher's `stop` unparks this thread). Returns whether a push came.
    pub(crate) fn wait(&self, stop: &AtomicBool, wait: Duration) -> bool {
        let until = Instant::now() + wait;
        loop {
            if self.bell.rung.swap(false, Ordering::AcqRel) {
                return true;
            }
            if stop.load(Ordering::Acquire) {
                return false;
            }
            let now = Instant::now();
            if now >= until {
                return false;
            }
            crate::sys::thread::park_timeout(until - now);
        }
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        let mut waiter = self.bell.waiter.lock().unwrap_or_else(|e| e.into_inner());
        if waiter.as_ref().map(crate::sys::thread::Thread::id)
            == Some(crate::sys::thread::current().id())
        {
            *waiter = None;
        }
        drop(waiter);
        // An account gone (or never pushed again) leaves nothing behind.
        let mut bells = BELLS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(kept) = bells.get(&self.account)
            && Arc::ptr_eq(kept, &self.bell)
            && kept
                .waiter
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_none()
            && !kept.rung.load(Ordering::Acquire)
        {
            bells.remove(&self.account);
        }
    }
}

#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
fn preference_key(account: &str) -> String {
    format!("jmap_push:{account}")
}

#[cfg_attr(
    not(any(
        target_os = "android",
        target_os = "ios",
        target_os = "linux",
        target_os = "freebsd"
    )),
    allow(dead_code)
)]
impl Backend {
    pub(crate) fn push_keys(&self) -> Result<webpush::Keys> {
        if let Some(text) = read_keys()? {
            return webpush::Keys::from_secret(&text);
        }
        let keys = webpush::Keys::generate()?;
        write_keys(&keys.to_secret()?)?;
        Ok(keys)
    }
    pub(crate) fn device_client_id(&self) -> Result<String> {
        let installation = match self.store.preference(INSTALLATION) {
            Some(i) if !i.is_empty() => i,
            _ => {
                let made = uuid::Uuid::new_v4().to_string();
                self.store.set_preference(INSTALLATION, &made)?;
                made
            }
        };
        Ok(jmap::device_client_id(&installation))
    }
    fn subscription(&self, account: &str) -> Subscription {
        self.store
            .preference(&preference_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn keep_subscription(&self, account: &str, s: &Subscription) -> Result<()> {
        self.store
            .set_preference(&preference_key(account), &serde_json::to_string(s)?)
    }
    /// The JMAP account the distributor's `token` names.
    pub(crate) fn push_account(&self, token: &str) -> Result<Account> {
        self.store
            .accounts()?
            .into_iter()
            .filter(|a| a.provider == Provider::Jmap)
            .find(|a| !token.is_empty() && self.subscription(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }
    /// The distributor's tokens of every JMAP account that has one.
    #[cfg_attr(
        not(any(target_os = "linux", target_os = "freebsd", test)),
        allow(dead_code)
    )]
    pub(crate) fn jmap_push_tokens(&self) -> Vec<String> {
        self.store
            .accounts()
            .unwrap_or_default()
            .iter()
            .filter(|a| a.provider == Provider::Jmap)
            .map(|a| self.subscription(&a.id).token)
            .filter(|t| !t.is_empty())
            .collect()
    }
    /// The distributor's token for `account`: its kept one, else a new
    /// random one (UUIDv4, as UnifiedPush suggests), kept.
    pub(crate) fn jmap_push_token(&self, account: &str) -> Result<String> {
        let mut kept = self.subscription(account);
        if kept.token.is_empty() {
            kept.token = uuid::Uuid::new_v4().to_string();
            self.keep_subscription(account, &kept)?;
        }
        Ok(kept.token)
    }

    /// Registers each JMAP account whose server pushes with the platform's
    /// distributor (with the server's VAPID key, RFC 9749), extends
    /// subscriptions close to expiring, and makes again those that expired
    /// or were never verified. Does nothing without a distributor; done at
    /// start and every few hours after (UnifiedPush: registering again
    /// keeps the two ends in step).
    pub fn jmap_push_register(&self) {
        let Some(d) = DISTRIBUTOR.get() else { return };
        let Ok(accounts) = self.store.accounts() else {
            return;
        };
        for a in accounts.iter().filter(|a| a.provider == Provider::Jmap) {
            let (vapid, types) = self
                .with_jmap(a, |s| {
                    Ok((s.vapid_key().map(str::to_owned), Some(pushed_types(s))))
                })
                .unwrap_or_default();
            let mut kept = self.subscription(&a.id);
            // RFC 9749 §5: a new key means a new endpoint and subscription;
            // the token given up isn't used again (UnifiedPush).
            if !kept.endpoint.is_empty() && kept.vapid != vapid.clone().unwrap_or_default() {
                d.unregister(&kept.token);
                if !kept.id.is_empty() {
                    let _ = self.with_jmap(a, |s| s.destroy_push_subscription(&kept.id));
                }
                kept = Subscription::default();
                let _ = self.keep_subscription(&a.id, &kept);
            }
            let now = chrono::Utc::now().timestamp();
            // Expired (RFC 8620 §7.2: the server destroys it), or never
            // verified: made again for the endpoint already given.
            let expired = kept.expires > 0 && kept.expires <= now;
            let unverified = !kept.verified && kept.made > 0 && now - kept.made > VERIFY_WAIT;
            if !kept.id.is_empty() && (expired || unverified) {
                if !expired {
                    let _ = self.with_jmap(a, |s| s.destroy_push_subscription(&kept.id));
                }
                kept.id.clear();
                kept.verified = false;
                kept.expires = 0;
                let _ = self.keep_subscription(&a.id, &kept);
                let endpoint = kept.endpoint.clone();
                if let Err(e) = self.jmap_push_endpoint(&kept.token, &endpoint) {
                    eprintln!("Picacho: JMAP push: could not subscribe again: {e:#}");
                }
                kept = self.subscription(&a.id);
            }
            // One made for other types (mail's alone, before calendars,
            // tasks and contacts were pushed) is pushed these now.
            if let Some(types) = types
                && kept.verified
                && !kept.id.is_empty()
                && kept.types != types
                && self
                    .with_jmap(a, |s| s.set_push_subscription_types(&kept.id, &types))
                    .is_ok()
            {
                kept.types = types.iter().map(|t| (*t).to_owned()).collect();
                let _ = self.keep_subscription(&a.id, &kept);
            }
            if kept.verified
                && kept.expires > 0
                && kept.expires - now < RENEW
                && let Ok(Some(until)) =
                    self.with_jmap(a, |s| s.extend_push_subscription(&kept.id, now + LIFETIME))
            {
                kept.expires = until;
                let _ = self.keep_subscription(&a.id, &kept);
            }
            match self.jmap_push_token(&a.id) {
                Ok(token) => d.register(&token, vapid.as_deref()),
                Err(e) => eprintln!("Picacho: JMAP push: {e:#}"),
            }
        }
    }

    /// The distributor gave the account its `token` names an endpoint:
    /// the account's server is subscribed to it, replacing a subscription
    /// to another, and the server pushes its verification code.
    pub fn jmap_push_endpoint(&self, token: &str, endpoint: &str) -> Result<()> {
        let a = self.push_account(token)?;
        let mut kept = self.subscription(&a.id);
        if kept.endpoint == endpoint && !kept.id.is_empty() {
            return Ok(());
        }
        let keys = self.push_keys()?;
        let device = self.device_client_id()?;
        let (p256dh, auth) = (keys.p256dh()?, keys.auth());
        let now = chrono::Utc::now().timestamp();
        let (made, vapid, types) = self.with_jmap(&a, |s| {
            // This device's earlier subscriptions (RFC 8620 §7.2: by
            // `deviceClientId`) go: they name an endpoint no longer used.
            for old in s.push_subscriptions()? {
                if old.device_client_id == device {
                    s.destroy_push_subscription(&old.id)?;
                }
            }
            let types = pushed_types(s);
            let made = s.create_push_subscription(
                &device,
                endpoint,
                Some((&p256dh, &auth)),
                Some(&types),
                Some(now + LIFETIME),
            )?;
            Ok((made, s.vapid_key().map(str::to_owned), types))
        })?;
        kept = Subscription {
            endpoint: endpoint.to_owned(),
            id: made.0,
            verified: false,
            expires: made.1.unwrap_or(0),
            vapid: vapid.unwrap_or_default(),
            token: kept.token,
            made: now,
            types: types.iter().map(|t| (*t).to_owned()).collect(),
        };
        self.keep_subscription(&a.id, &kept)
    }

    /// A push for the account `token` names, as the distributor delivered
    /// it (encrypted, RFC 8291). A verification is answered; a change
    /// returns the account to check.
    pub fn jmap_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        // No push service carries more than a few KiB (RFC 8030 §7.2:
        // 4096 bytes are enough), and JMAP's messages are small.
        anyhow::ensure!(
            body.len() <= MOST_PUSH,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let a = self.push_account(token)?;
        let plain = self.push_keys()?.decrypt(body)?;
        match jmap::read_push(&plain)? {
            jmap::PushMessage::Verification { subscription, code } => {
                let mut kept = self.subscription(&a.id);
                // RFC 8620 §7.2.3: the push may come before the creating
                // request returns; then the id isn't known yet, and the
                // code is set on the subscription it names.
                if kept.id.is_empty() || kept.id == subscription {
                    self.with_jmap(&a, |s| s.verify_push_subscription(&subscription, &code))?;
                    kept.id = subscription;
                    kept.verified = true;
                    self.keep_subscription(&a.id, &kept)?;
                }
                Ok(None)
            }
            change => {
                let (id, pim) = self.with_jmap(&a, |s| {
                    // Calendars, tasks and contacts, in the sign-in's
                    // accounts for them and others' shared with it.
                    let mut pim = jmap::Heard::default();
                    if let jmap::PushMessage::StateChange(changed) = &change {
                        for (account, types) in changed {
                            let types: Vec<&str> = types.keys().map(String::as_str).collect();
                            pim = pim.and(s.heard_in(account, &types));
                        }
                    }
                    Ok((s.account().to_owned(), pim))
                })?;
                note_pim(&a.id, pim);
                Ok((pim.invitations || change.changes(&id, &TYPES)).then_some(a))
            }
        }
    }

    /// The distributor dropped the endpoint of the account `token` names:
    /// its subscription goes, and its token (a new one is used next).
    #[cfg_attr(
        not(any(target_os = "android", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn jmap_push_unregistered(&self, token: &str) -> Result<()> {
        let a = self.push_account(token)?;
        let kept = self.subscription(&a.id);
        if !kept.id.is_empty() {
            let _ = self.with_jmap(&a, |s| s.destroy_push_subscription(&kept.id));
        }
        self.store.remove_preference(&preference_key(&a.id))
    }

    /// Extends `account`'s subscription if it expires soon: on a phone
    /// whose app rarely runs (iOS suspends it), each push keeps the
    /// subscription that brought it going (`apns_push::receive`).
    #[cfg_attr(
        not(any(target_os = "ios", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn jmap_push_keep_alive(&self, account: &Account) {
        let mut kept = self.subscription(&account.id);
        let now = chrono::Utc::now().timestamp();
        if !kept.verified || kept.expires <= 0 || kept.expires - now >= RENEW {
            return;
        }
        if let Ok(Some(until)) = self.with_jmap(account, |s| {
            s.extend_push_subscription(&kept.id, now + LIFETIME)
        }) {
            kept.expires = until;
            let _ = self.keep_subscription(&account.id, &kept);
        }
    }

    /// Whether `account`'s pushes stand in for its event source: the
    /// distributor's reach this process while it runs (`replaces_watch`),
    /// and the account's server verified its subscription through it,
    /// which lasts a while yet.
    pub(crate) fn jmap_push_live(&self, account: &Account) -> bool {
        if account.provider != Provider::Jmap {
            return false;
        }
        let kept = self.subscription(&account.id);
        let now = chrono::Utc::now().timestamp();
        kept.verified
            && !kept.id.is_empty()
            && !kept.endpoint.is_empty()
            && (kept.expires <= 0 || kept.expires - now > LIVE_MARGIN)
            && replaces_watch(&account.id)
    }

    /// `account` changed while no push said so, again: its server stopped
    /// pushing (it may drop a subscription whose pushes failed), so the
    /// subscription is made again for the endpoint it had. Until the
    /// server verifies it again, the account's watcher follows the event
    /// source.
    pub(crate) fn jmap_push_distrust(&self, account: &Account) {
        let mut kept = self.subscription(&account.id);
        if kept.id.is_empty() {
            return;
        }
        eprintln!("Picacho: JMAP push: changes came without pushes; subscribing again");
        let _ = self.with_jmap(account, |s| s.destroy_push_subscription(&kept.id));
        kept.id.clear();
        kept.verified = false;
        kept.expires = 0;
        if let Err(e) = self.keep_subscription(&account.id, &kept) {
            eprintln!("Picacho: JMAP push: {e:#}");
            return;
        }
        if !kept.endpoint.is_empty()
            && !kept.token.is_empty()
            && let Err(e) = self.jmap_push_endpoint(&kept.token, &kept.endpoint)
        {
            eprintln!("Picacho: JMAP push: could not subscribe again: {e:#}");
        }
    }

    /// Instant notifications were turned off (or can't be had here any
    /// more): every account's subscription goes from its server, its
    /// endpoint from the distributor, and what was kept of it. Best effort:
    /// a server that can't be reached keeps its subscription until it
    /// expires (the endpoint then leads nowhere).
    #[cfg_attr(
        not(any(target_os = "ios", target_os = "linux", target_os = "freebsd")),
        allow(dead_code)
    )]
    pub fn jmap_push_disable_all(&self) {
        let Ok(accounts) = self.store.accounts() else {
            return;
        };
        for a in accounts.iter().filter(|a| a.provider == Provider::Jmap) {
            let kept = self.subscription(&a.id);
            if kept == Subscription::default() {
                continue;
            }
            if !kept.id.is_empty() {
                let _ = self.with_jmap(a, |s| s.destroy_push_subscription(&kept.id));
            }
            if let Some(d) = DISTRIBUTOR.get()
                && !kept.token.is_empty()
            {
                d.unregister(&kept.token);
            }
            let _ = self.store.remove_preference(&preference_key(&a.id));
        }
    }

    /// The distributor couldn't register the account `token` names: the
    /// next registration uses a new token (UnifiedPush). Ignored once the
    /// token was given an endpoint.
    pub fn jmap_push_registration_failed(&self, token: &str) -> Result<()> {
        let a = self.push_account(token)?;
        let mut kept = self.subscription(&a.id);
        if !kept.endpoint.is_empty() {
            return Ok(());
        }
        kept.token.clear();
        self.keep_subscription(&a.id, &kept)
    }
}

/// Handles a push away from the window: whether the account it names is
/// to be checked, as the background monitor would. For platforms whose
/// push arrives without the app running (`android.rs`).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn on_push(backend: &Arc<Backend>, token: &str, body: &[u8]) -> Result<bool> {
    // JMAP's pushes, and what the push relay passes on for other accounts.
    let account = backend.push_message(token, body)?;
    if let Some(a) = &account {
        backend.push_keep_alive(a);
    }
    Ok(account.is_some())
}
