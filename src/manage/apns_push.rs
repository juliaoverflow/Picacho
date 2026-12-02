//! Instant notifications on iPhones and iPads.
//!
//! iOS doesn't let Picacho keep connections open once it leaves the screen,
//! and wakes it to check for mail only when it sees fit (background app
//! refresh: 15 minutes at the soonest, often hours). Pushes reach the phone
//! through Apple's push service (APNs) instead, the only way iOS has: an
//! account whose server pushes (JMAP, RFC 8620 §7.2; Microsoft 365 and
//! Outlook through Graph's change notifications, `graph_push`) is
//! subscribed to an endpoint of Picacho's push relay (`sync::push_relay`),
//! which passes each push on through APNs as a notification with
//! `mutable-content`.
//! iOS then runs Picacho's Notification Service Extension
//! (packaging/ios/NotificationService), which hands the push to `receive`:
//! the message, encrypted to this device's keys (RFC 8291), is decrypted
//! here; a verification is answered, and a change has the account's inbox
//! checked (`background::check_pushed`, with the store the app shares with
//! the extension, `app_group`) and its new mail announced, as Android's
//! push receiver does. The extension shows what was announced in place of
//! the push's own text, and nothing where nothing new arrived.
//!
//! This module is JMAP push's distributor on iOS (`jmap_push::Distributor`),
//! and registers Graph's accounts the same way (`reconcile`):
//! registering an account asks the relay for its endpoint (kept, so the
//! relay is asked again only when the device's token, the relay or the
//! server's VAPID key changes) and subscribes the account's server to it.
//! The device's APNs token comes from the app delegate
//! (`device_token`), at every launch; a new one has every account
//! registered again.
//!
//! On by default where a relay is configured (Settings → Developer →
//! Config, `PICACHO_PUSH_RELAY`); Settings → General turns it off, which
//! removes every subscription. Not offered while the store is encrypted:
//! the extension can't open it where it lives then (`app_group`).
use crate::manage::backend::Backend;
use crate::manage::backend::jmap_push::Distributor;
use crate::manage::background::{self, Announce};
use crate::manage::store::Store;
use crate::sync::push_relay::{self, Kind};
use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock, Weak, mpsc};
use std::time::Duration;

/// Settings → General: instant notifications ("false" turns them off).
pub const PREFERENCE: &str = "instant_notifications";
/// The device's APNs token, as last given (`Device`'s JSON).
const DEVICE: &str = "apns_device";
/// The relay's endpoints, by the distributor's instance (`Cached`).
const ENDPOINTS: &str = "apns_endpoints";
/// How many endpoints are remembered (one per JMAP account).
const MOST_ENDPOINTS: usize = 64;
/// How often every account is registered again: subscriptions are
/// extended before they expire, and made again where they were lost.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
const AGAIN: Duration = Duration::from_secs(6 * 3600);
/// How many registrations may wait for the relay.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
const QUEUE: usize = 64;
/// The largest push payload read (APNs' payloads are at most 4 KiB).
const MOST_PAYLOAD: usize = 8 * 1024;
/// The largest message a push carries (RFC 8030 §7.2's 4096 bytes).
const MOST_MESSAGE: usize = 4096;

/// The device's APNs token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Device {
    /// In hexadecimal.
    token: String,
    /// Signed for development: APNs' sandbox.
    sandbox: bool,
}

impl Device {
    /// What the endpoints are kept for, without keeping the token twice.
    fn digest(&self) -> String {
        use sha2::Digest as _;
        let digest =
            sha2::Sha256::digest(format!("{}:{}", self.token, u8::from(self.sandbox)).as_bytes());
        digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
    }
}

/// An endpoint the relay gave, and for what.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Cached {
    relay: String,
    device: String,
    #[serde(default)]
    vapid: String,
    endpoint: String,
    /// When it was given (Unix seconds), so the oldest go first.
    #[serde(default)]
    made: i64,
}

/// Whether instant notifications are on (Settings → General).
pub fn enabled(store: &Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

/// Whether they can be had: a relay is configured and the store isn't
/// encrypted (the extension couldn't open it).
pub fn available(store: &Store) -> bool {
    push_relay::configured().is_some() && !store.encrypted()
}

fn device(store: &Store) -> Option<Device> {
    store
        .preference(DEVICE)
        .and_then(|v| serde_json::from_str(&v).ok())
}

fn endpoints(store: &Store) -> BTreeMap<String, Cached> {
    store
        .preference(ENDPOINTS)
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

fn keep_endpoints(store: &Store, mut kept: BTreeMap<String, Cached>) {
    while kept.len() > MOST_ENDPOINTS {
        let Some(oldest) = kept
            .iter()
            .min_by_key(|(_, c)| c.made)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        kept.remove(&oldest);
    }
    match serde_json::to_string(&kept) {
        Ok(json) => {
            if let Err(e) = store.set_preference(ENDPOINTS, &json) {
                eprintln!("Picacho: instant notifications: couldn't keep the endpoints: {e:#}");
            }
        }
        Err(e) => eprintln!("Picacho: instant notifications: {e}"),
    }
}

/// Registers the account `instance` names: its endpoint from the relay at
/// `relay` (the one kept, if it was for this device, relay and VAPID key),
/// and its server subscribed to it: a JMAP push subscription (`WebPush`),
/// or a Graph change notification subscription (`Graph`).
pub(crate) fn register_now(
    backend: &Backend,
    relay: &str,
    topic: &str,
    instance: &str,
    vapid: Option<&str>,
    kind: Kind,
) -> Result<()> {
    let store = &backend.store;
    let device = device(store).context("no APNs token yet")?;
    let digest = device.digest();
    let mut kept = endpoints(store);
    let wanted =
        |c: &Cached| c.relay == relay && c.device == digest && c.vapid == vapid.unwrap_or_default();
    let endpoint = match kept.get(instance).filter(|c| wanted(c)) {
        Some(c) => c.endpoint.clone(),
        None => {
            let endpoint = push_relay::register(
                relay,
                &push_relay::Registration {
                    device_token: &device.token,
                    topic,
                    sandbox: device.sandbox,
                    instance,
                    vapid,
                    kind,
                },
            )?;
            kept.insert(
                instance.to_owned(),
                Cached {
                    relay: relay.to_owned(),
                    device: digest,
                    vapid: vapid.unwrap_or_default().to_owned(),
                    endpoint: endpoint.clone(),
                    made: chrono::Utc::now().timestamp(),
                },
            );
            keep_endpoints(store, kept);
            endpoint
        }
    };
    match kind {
        Kind::WebPush => backend.jmap_push_endpoint(instance, &endpoint),
        Kind::Graph => backend.graph_push_subscribe(instance, &endpoint),
    }
}

/// A registration waiting for the relay: the instance, the server's VAPID
/// key, and what pushes to it.
type Job = (String, Option<String>, Kind);

/// The distributor's state, for the app's process.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
struct Shared {
    backend: Weak<Backend>,
    /// The app's bundle ID.
    topic: String,
    /// The worker's queue, once it was started.
    jobs: Mutex<Option<mpsc::SyncSender<Job>>>,
}

#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();

#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
impl Shared {
    fn queue(self: &Arc<Self>, instance: &str, vapid: Option<&str>, kind: Kind) {
        let mut jobs = self.jobs.lock().unwrap_or_else(|e| e.into_inner());
        if jobs.is_none() {
            let (send, receive) = mpsc::sync_channel::<Job>(QUEUE);
            let shared = self.clone();
            let started = std::thread::Builder::new()
                .name("picacho-apns".into())
                .spawn(move || {
                    while let Ok((instance, vapid, kind)) = receive.recv() {
                        shared.work(&instance, vapid.as_deref(), kind);
                    }
                });
            match started {
                Ok(_) => *jobs = Some(send),
                Err(e) => {
                    eprintln!("Picacho: instant notifications: {e}");
                    return;
                }
            }
        }
        if let Some(send) = jobs.as_ref()
            && send
                .try_send((instance.to_owned(), vapid.map(str::to_owned), kind))
                .is_err()
        {
            // Full: registered again with the others in a few hours.
            eprintln!("Picacho: instant notifications: too many registrations waiting");
        }
    }

    fn work(&self, instance: &str, vapid: Option<&str>, kind: Kind) {
        let Some(backend) = self.backend.upgrade() else {
            return;
        };
        let Some(relay) = push_relay::configured() else {
            return;
        };
        if let Err(e) = register_now(&backend, &relay, &self.topic, instance, vapid, kind) {
            eprintln!("Picacho: instant notifications: couldn't register an account: {e:#}");
            let mut kept = endpoints(&backend.store);
            if kept.remove(instance).is_some() {
                keep_endpoints(&backend.store, kept);
            }
            let failed = match kind {
                Kind::WebPush => backend.jmap_push_registration_failed(instance),
                Kind::Graph => backend.graph_push_registration_failed(instance),
            };
            if let Err(e) = failed {
                eprintln!("Picacho: instant notifications: {e:#}");
            }
        }
    }
}

/// The relay as JMAP push's distributor.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
struct RelayDistributor(Arc<Shared>);

#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
impl Distributor for RelayDistributor {
    fn register(&self, instance: &str, vapid: Option<&str>) {
        let Some(backend) = self.0.backend.upgrade() else {
            return;
        };
        let store = &backend.store;
        // Without a token yet, the token's arrival registers every account.
        if !enabled(store) || !available(store) || device(store).is_none() {
            return;
        }
        self.0.queue(instance, vapid, Kind::WebPush);
    }

    fn unregister(&self, instance: &str) {
        // The relay keeps nothing: only the endpoint kept here goes.
        if let Some(backend) = self.0.backend.upgrade() {
            let mut kept = endpoints(&backend.store);
            if kept.remove(instance).is_some() {
                keep_endpoints(&backend.store, kept);
            }
        }
    }
}

/// Registers every account (when instant notifications are on and can be
/// had), or removes every subscription (when they aren't).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn reconcile(backend: &Backend) {
    let store = &backend.store;
    if enabled(store) && available(store) {
        backend.jmap_push_register();
        // Graph's accounts, without a distributor of JMAP push's: queued
        // here (once the token is known).
        if let Some(shared) = SHARED.get()
            && device(store).is_some()
        {
            for a in backend.graph_push_accounts() {
                match backend.graph_push_token(&a.id) {
                    Ok(token) => shared.queue(&token, None, Kind::Graph),
                    Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
                }
            }
        }
    } else {
        backend.jmap_push_disable_all();
        backend.graph_push_disable_all();
    }
}

/// Makes the relay JMAP push's distributor in the app's process (once),
/// for `topic` (the app's bundle ID), and registers every account every few
/// hours (at launch, the device token's arrival does: iOS gives it each
/// time, `device_token`).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn install(backend: &Arc<Backend>, topic: &str) {
    if SHARED.get().is_some() || topic.is_empty() {
        return;
    }
    let shared = Arc::new(Shared {
        backend: Arc::downgrade(backend),
        topic: topic.to_owned(),
        jobs: Mutex::new(None),
    });
    if SHARED.set(shared.clone()).is_err() {
        return;
    }
    crate::manage::backend::jmap_push::set_distributor(Box::new(RelayDistributor(shared)));
    let weak = Arc::downgrade(backend);
    let _ = std::thread::Builder::new()
        .name("picacho-push-register".into())
        .spawn(move || {
            loop {
                std::thread::sleep(AGAIN);
                let Some(backend) = weak.upgrade() else { break };
                reconcile(&backend);
            }
        });
}

/// The device's APNs token (hexadecimal; `sandbox` for an app signed for
/// development), as the app delegate got it at launch. A new token has
/// every account registered again (its endpoints lead to the old one).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn device_token(backend: &Arc<Backend>, token: &str, sandbox: bool) {
    if let Err(e) = keep_device(&backend.store, token, sandbox) {
        eprintln!("Picacho: instant notifications: {e:#}");
        return;
    }
    let backend = backend.clone();
    let _ = std::thread::Builder::new()
        .name("picacho-push-token".into())
        .spawn(move || reconcile(&backend));
}

/// Keeps the device's APNs token (checked first).
pub(crate) fn keep_device(store: &Store, token: &str, sandbox: bool) -> Result<()> {
    let token = token.trim().to_ascii_lowercase();
    ensure!(
        push_relay::valid_device_token(&token),
        "iOS gave a malformed push token"
    );
    let given = Device { token, sandbox };
    if device(store).as_ref() != Some(&given) {
        store
            .set_preference(DEVICE, &serde_json::to_string(&given)?)
            .context("couldn't keep the push token")?;
    }
    Ok(())
}

/// Turns instant notifications on or off (Settings → General).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn set_enabled(backend: &Arc<Backend>, on: bool) {
    if let Err(e) = backend
        .store
        .set_preference(PREFERENCE, if on { "true" } else { "false" })
    {
        eprintln!("Picacho: instant notifications: {e:#}");
    }
    let backend = backend.clone();
    let _ = std::thread::Builder::new()
        .name("picacho-push-setting".into())
        .spawn(move || reconcile(&backend));
}

/// A push as the extension received it: the relay's `picacho` object.
#[derive(Debug, PartialEq, Eq)]
pub struct Pushed {
    /// The distributor's name for the account.
    pub instance: String,
    /// The push's message (encrypted, RFC 8291), or `None` where it was
    /// too large for APNs (or empty): the account is checked unread.
    pub body: Option<Vec<u8>>,
}

/// Reads a push's payload: the notification's `userInfo` (or its
/// `picacho` object alone) as JSON.
pub fn read_payload(json: &[u8]) -> Result<Pushed> {
    ensure!(json.len() <= MOST_PAYLOAD, "the push is too large");
    let all: serde_json::Value = serde_json::from_slice(json).context("the push is malformed")?;
    let p = all.get("picacho").unwrap_or(&all);
    ensure!(
        p.get("v").is_none_or(|v| v == 1),
        "the push is of a version this Picacho doesn't read"
    );
    let instance = p["i"].as_str().context("the push names no account")?;
    ensure!(
        (1..=64).contains(&instance.len())
            && instance
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "the push's account is malformed"
    );
    let body = match p.get("b").and_then(|b| b.as_str()) {
        Some(b) if !b.is_empty() && p.get("x").is_none() => {
            ensure!(
                b.len() <= MOST_MESSAGE.div_ceil(3) * 4 + 4,
                "the push's message is too large"
            );
            let b = b.trim_end_matches('=');
            let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(b)
                .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(b))
                .context("the push's message is malformed")?;
            ensure!(
                bytes.len() <= MOST_MESSAGE,
                "the push's message is too large"
            );
            Some(bytes)
        }
        _ => None,
    };
    Ok(Pushed {
        instance: instance.to_owned(),
        body,
    })
}

/// What a push came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Received {
    /// Nothing to tell: a verification answered, or a change to something
    /// else than mail.
    Quiet,
    /// The account was checked; whether the check went. Anything new was
    /// announced.
    Checked(bool),
}

/// Handles a push in the extension: a verification is answered; a change
/// to mail (or a push too large to carry its message) has the account's
/// inbox checked, its new mail announced with `announce`. Stops once
/// `cancel` is set.
pub fn receive(
    backend: &Arc<Backend>,
    pushed: &Pushed,
    announce: &Announce,
    cancel: Arc<AtomicBool>,
) -> Result<Received> {
    let account = match &pushed.body {
        Some(body) => match backend.jmap_push_message(&pushed.instance, body)? {
            Some(account) => account,
            None => return Ok(Received::Quiet),
        },
        // Too large to carry (JMAP), or Graph's, which carry none.
        None => backend
            .push_account(&pushed.instance)
            .or_else(|_| backend.graph_push_account(&pushed.instance))?,
    };
    let checked = background::check_pushed(backend.clone(), &account, announce, cancel.clone());
    // The subscription is extended here too: the app may not run for days.
    if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
        if account.graph() {
            backend.graph_push_keep_alive(&account);
        } else {
            backend.jmap_push_keep_alive(&account);
        }
    }
    Ok(Received::Checked(checked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;

    #[test]
    fn payloads_are_read_and_checked() {
        let message = vec![7u8; 100];
        let json = serde_json::json!({
            "aps": { "alert": { "loc-key": "PICACHO_PUSH_BODY" }, "mutable-content": 1 },
            "picacho": { "v": 1, "i": "0b7f6a2e-4c1d", "b": B64.encode(&message) },
        });
        assert_eq!(
            read_payload(json.to_string().as_bytes()).unwrap(),
            Pushed {
                instance: "0b7f6a2e-4c1d".into(),
                body: Some(message.clone())
            }
        );
        // The object alone, and padded base64.
        let alone = serde_json::json!({ "i": "abc", "b": base64::engine::general_purpose::URL_SAFE.encode(&message) });
        assert_eq!(
            read_payload(alone.to_string().as_bytes()).unwrap().body,
            Some(message)
        );
        // Too large for APNs: checked unread.
        let truncated = serde_json::json!({ "picacho": { "v": 1, "i": "abc", "x": 1 } });
        assert_eq!(
            read_payload(truncated.to_string().as_bytes()).unwrap().body,
            None
        );
        for bad in [
            serde_json::json!({ "picacho": { "v": 2, "i": "abc" } }),
            serde_json::json!({ "picacho": { "v": 1 } }),
            serde_json::json!({ "picacho": { "v": 1, "i": "a b" } }),
            serde_json::json!({ "picacho": { "v": 1, "i": "x".repeat(65) } }),
            serde_json::json!({ "picacho": { "v": 1, "i": "abc", "b": "!!!" } }),
            serde_json::json!({ "picacho": { "v": 1, "i": "abc", "b": B64.encode(vec![0u8; MOST_MESSAGE + 1]) } }),
        ] {
            assert!(read_payload(bad.to_string().as_bytes()).is_err(), "{bad}");
        }
        assert!(read_payload(b"not json").is_err());
        assert!(read_payload(&vec![b' '; MOST_PAYLOAD + 1]).is_err());
    }

    /// The extension links the app's Rust library, which calls functions
    /// the app's Swift implements: each one has a stand-in in the
    /// extension (packaging/ios/NotificationService/HostStubs.c), or the
    /// extension wouldn't link.
    #[test]
    fn the_extension_has_every_host_function() {
        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut files = Vec::new();
        sources(&root.join("src"), &mut files);
        let mut wanted = std::collections::BTreeSet::new();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            let mut rest = text.as_str();
            while let Some(at) = rest.find("extern \"C\" {") {
                let block = &rest[at..];
                let end = block.find("\n}").unwrap_or(block.len());
                for line in block[..end].lines() {
                    if let Some(name) = line.trim().strip_prefix("fn picacho_") {
                        let name: String = name
                            .chars()
                            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                            .collect();
                        wanted.insert(format!("picacho_{name}"));
                    }
                }
                rest = &block[end.min(block.len())..];
                if end == 0 {
                    break;
                }
            }
        }
        assert!(wanted.contains("picacho_ios_notify"), "{wanted:?}");
        let stubs =
            std::fs::read_to_string(root.join("packaging/ios/NotificationService/HostStubs.c"))
                .unwrap();
        for name in &wanted {
            let defined = stubs
                .lines()
                .any(|l| l.starts_with("WEAK ") && l.contains(&format!(" {name}(")));
            assert!(defined, "HostStubs.c has no stand-in for {name}");
        }
    }

    #[test]
    fn endpoints_are_kept_bounded_and_devices_named_by_digest() {
        let dir = std::env::temp_dir().join(format!("picacho-apns-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir).unwrap();
        let mut kept = BTreeMap::new();
        for i in 0..(MOST_ENDPOINTS + 5) {
            kept.insert(
                format!("i{i}"),
                Cached {
                    relay: "https://push.example".into(),
                    device: "d".into(),
                    vapid: String::new(),
                    endpoint: format!("https://push.example/v1/push/{i}"),
                    made: i as i64,
                },
            );
        }
        keep_endpoints(&store, kept);
        let back = endpoints(&store);
        assert_eq!(back.len(), MOST_ENDPOINTS);
        // The oldest went.
        assert!(!back.contains_key("i0") && back.contains_key(&format!("i{}", MOST_ENDPOINTS + 4)));
        let device = Device {
            token: "ab".repeat(32),
            sandbox: false,
        };
        assert!(!device.digest().contains("abab"));
        assert_ne!(
            device.digest(),
            Device {
                sandbox: true,
                ..device.clone()
            }
            .digest()
        );
        assert!(enabled(&store));
        store.set_preference(PREFERENCE, "false").unwrap();
        assert!(!enabled(&store));
        drop(store);
        let _ = std::fs::remove_dir_all(dir);
    }
}
