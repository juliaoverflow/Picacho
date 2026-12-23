//! Instant notifications on iPhones and iPads.
//!
//! iOS doesn't let Picacho keep connections open once it leaves the screen,
//! and wakes it to check for mail only when it sees fit (background app
//! refresh: 15 minutes at the soonest, often hours). Pushes reach the phone
//! through Apple's push service (APNs) instead, the only way iOS has: an
//! account whose server pushes (JMAP, RFC 8620 §7.2; Microsoft 365 and
//! Outlook through Graph's change notifications, `graph_push`; Gmail
//! through the relay's Pub/Sub topic, `gmail_push`) is subscribed to an
//! endpoint of a self-hosted push relay (`sync::push_relay`), which passes
//! each push on through APNs as a notification with `mutable-content`.
//! For Tuta the relay follows the account's notification stream itself
//! (`tuta_push`).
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
//! and registers Graph's and Gmail's accounts the same way (`reconcile`):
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
use crate::manage::backend::relay_push::{self, forget};
use crate::manage::background::{self, Announce};
use crate::manage::store::Store;
use crate::sync::push_relay::{self, Kind, Transport};
use anyhow::{Context, Result, ensure};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock, Weak, mpsc};
use std::time::Duration;

/// Settings → General: instant notifications ("false" turns them off).
pub const PREFERENCE: &str = relay_push::PREFERENCE;
/// The device's APNs token, as last given (`Device`'s JSON).
const DEVICE: &str = "apns_device";
/// The relay's endpoints, by the distributor's instance
/// (`relay_push::Cached`).
const ENDPOINTS: &str = relay_push::APNS_ENDPOINTS;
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

/// Whether instant notifications are on (Settings → General).
pub fn enabled(store: &Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

/// Whether they can be had: a relay is configured and the store isn't
/// encrypted (the extension couldn't open it).
pub fn available(store: &Store) -> bool {
    push_relay::configured().is_some() && !store.encrypted()
}

/// How the relay reaches this device through APNs: its token, whether the
/// app was signed for development, and the app's bundle ID (in the app's
/// process, once `install` and the app delegate gave them).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(crate) fn apns_target(store: &Store) -> Option<(String, bool, String)> {
    let device = device(store)?;
    let topic = SHARED.get()?.topic.clone();
    Some((device.token, device.sandbox, topic))
}

fn device(store: &Store) -> Option<Device> {
    store
        .preference(DEVICE)
        .and_then(|v| serde_json::from_str(&v).ok())
}

/// Registers the account `instance` names: its endpoint from the relay at
/// `relay` (the one kept, if it was for this device, relay and VAPID key),
/// and its server subscribed to it: a JMAP push subscription (`WebPush`),
/// a Graph change notification subscription (`Graph`) or Gmail's watch
/// (`Gmail`).
pub(crate) fn register_now(
    backend: &Backend,
    relay: &str,
    topic: &str,
    instance: &str,
    vapid: Option<&str>,
    kind: Kind,
) -> Result<()> {
    let device = device(&backend.store).context("no APNs token yet")?;
    relay_push::register_with(
        backend,
        ENDPOINTS,
        relay,
        &Transport::Apns {
            device_token: &device.token,
            topic,
            sandbox: device.sandbox,
        },
        &device.digest(),
        instance,
        vapid,
        kind,
    )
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
            let started = crate::sys::thread::Builder::new()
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
            forget(&backend.store, ENDPOINTS, instance);
            let failed = backend.relayed_registration_failed(instance, kind);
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
        // The relay keeps nothing of it: only the endpoint kept here goes.
        if let Some(backend) = self.0.backend.upgrade() {
            forget(&backend.store, ENDPOINTS, instance);
        }
    }
}

/// Registers every account (when instant notifications are on and can be
/// had), or removes every subscription (when they aren't).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn reconcile(backend: &Arc<Backend>) {
    let store = &backend.store;
    // Proton's registration with the relay too, where it takes them (it
    // decides for itself; it lasts 30 days after the last).
    backend.reconcile_proton_push();
    if enabled(store) && available(store) {
        backend.jmap_push_register();
        backend.dav_push_register();
        // Graph's and Gmail's accounts, without a distributor of JMAP
        // push's: queued here (once the token is known).
        if let Some(shared) = SHARED.get()
            && device(store).is_some()
        {
            for a in backend.graph_push_accounts() {
                match backend.graph_push_token(&a.id) {
                    Ok(token) => shared.queue(&token, None, Kind::Graph),
                    Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
                }
            }
            for a in backend.gmail_push_accounts() {
                match backend.gmail_push_token(&a.id) {
                    Ok(token) => shared.queue(&token, None, Kind::Gmail),
                    Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
                }
            }
            // Tuta's, where the relay follows Tuta's own deployment.
            let tuta = backend.tuta_push_accounts();
            if !tuta.is_empty()
                && let Some(relay) = push_relay::configured()
            {
                match relay_push::relay_info(&relay) {
                    Ok(info) if info.takes(Kind::Tuta) => {
                        for a in tuta {
                            match backend.tuta_push_token(&a.id) {
                                Ok(token) => shared.queue(&token, None, Kind::Tuta),
                                Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
                }
            }
        }
    } else {
        backend.jmap_push_disable_all();
        backend.dav_push_disable_all();
        backend.graph_push_disable_all();
        backend.gmail_push_disable_all();
        backend.tuta_push_disable_all();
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
    let _ = crate::sys::thread::Builder::new()
        .name("picacho-push-register".into())
        .spawn(move || {
            loop {
                crate::sys::thread::sleep(AGAIN);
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
    let _ = crate::sys::thread::Builder::new()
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
    let _ = crate::sys::thread::Builder::new()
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
        // Proton's, through the relay's connection: the account its session
        // is, checked (the extension doesn't keep Proton's sessions open to
        // show the push itself, and the check applies every filter).
        _ if backend.is_proton_relay(&pushed.instance) => {
            backend.proton_relayed_account(pushed.body.as_deref())?
        }
        Some(body) => match backend.web_push_message(&pushed.instance, body)? {
            Some(account) => account,
            None => {
                // A calendar or contacts source's: read here where it's
                // small, else when Picacho next runs.
                if backend.dav_push_known(&pushed.instance) {
                    backend.read_small_pushed(&cancel);
                }
                return Ok(Received::Quiet);
            }
        },
        // A calendar or contacts source's, too large to carry: the same.
        None if backend.dav_push_unread(&pushed.instance) => {
            backend.read_small_pushed(&cancel);
            return Ok(Received::Quiet);
        }
        // Too large to carry (JMAP), or Graph's and Gmail's, which carry
        // none.
        None => backend
            .push_account(&pushed.instance)
            .or_else(|_| backend.relayed_account(&pushed.instance).map(|(a, _)| a))?,
    };
    let checked = background::check_pushed(backend.clone(), &account, announce, cancel.clone());
    // The subscription is extended here too: the app may not run for days.
    if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
        backend.push_keep_alive(&account);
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
            for entry in crate::sys::fs::read_dir(dir).unwrap().flatten() {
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
            let text = crate::sys::fs::read_to_string(&file).unwrap();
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
        let stubs = crate::sys::fs::read_to_string(
            root.join("packaging/ios/NotificationService/HostStubs.c"),
        )
        .unwrap();
        for name in &wanted {
            let defined = stubs
                .lines()
                .any(|l| l.starts_with("WEAK ") && l.contains(&format!(" {name}(")));
            assert!(defined, "HostStubs.c has no stand-in for {name}");
        }
    }

    #[test]
    fn devices_are_named_by_digest() {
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
    }
}
