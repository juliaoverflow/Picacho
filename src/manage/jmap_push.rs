//! JMAP accounts' changes pushed through the device's push service (RFC
//! 8620 §7.2): for a phone, whose system may stop the connection an event
//! source needs. The platform's push distributor (UnifiedPush on Android)
//! gives each account an endpoint; the account's server is subscribed to
//! it with this installation's Web Push keys (RFC 8291) and, where the
//! server signs its pushes, registered with its VAPID key (RFC 9749).
//!
//! The pushes themselves only say that something changed: the account is
//! then checked as the background monitor checks it.
use super::Backend;
use crate::manage::model::{Account, Provider};
use crate::sync::{jmap, webpush};
use anyhow::{Context, Result};
use std::sync::{Arc, OnceLock};

/// A platform's push distributor: registering an instance (one per
/// account, named by a random token, as UnifiedPush asks: never the
/// account's id, and a new one after a failed registration) asks it for an
/// endpoint, which comes back to `Backend::jmap_push_endpoint`; its
/// messages to `jmap_push_message`.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub trait Distributor: Send + Sync {
    /// Asks for an endpoint for `instance`, whose pushes are signed with
    /// `vapid` (RFC 8292) where given.
    fn register(&self, instance: &str, vapid: Option<&str>);
    /// Gives up `instance`'s endpoint.
    fn unregister(&self, instance: &str);
}

static DISTRIBUTOR: OnceLock<Box<dyn Distributor>> = OnceLock::new();

/// Sets the platform's distributor, once, at start.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn set_distributor(d: Box<dyn Distributor>) {
    let _ = DISTRIBUTOR.set(d);
}

/// The data types pushed: new mail and mailboxes' counts.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const TYPES: [&str; 3] = ["Email", "Mailbox", "EmailDelivery"];
/// How long a subscription is asked to last; the server may shorten it,
/// and it is extended once less than `RENEW` is left (RFC 8620 §7.2:
/// servers keep them at least 48 hours).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const LIFETIME: i64 = 7 * 86_400;
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const RENEW: i64 = 2 * 86_400;
/// The keychain entry holding this installation's Web Push keys.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const KEYS_ENTRY: &str = "jmap-push-keys";
/// The preference naming this installation (for `deviceClientId`).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const INSTALLATION: &str = "jmap_push_installation";

/// This installation's Web Push keys, from the keychain (tests keep them
/// in memory, never in the system's keychain).
#[cfg(not(test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn read_keys() -> Result<Option<String>> {
    crate::manage::store::read_secret_text(KEYS_ENTRY)
}
#[cfg(not(test))]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn write_keys(text: &str) -> Result<()> {
    crate::manage::store::write_secret_text(KEYS_ENTRY, text)
}
#[cfg(test)]
static TEST_KEYS: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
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
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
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
}

/// How long a subscription may wait for the server's verification push
/// before it is made again.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
const VERIFY_WAIT: i64 = 3600;

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn preference_key(account: &str) -> String {
    format!("jmap_push:{account}")
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
impl Backend {
    fn push_keys(&self) -> Result<webpush::Keys> {
        if let Some(text) = read_keys()? {
            return webpush::Keys::from_secret(&text);
        }
        let keys = webpush::Keys::generate()?;
        write_keys(&keys.to_secret()?)?;
        Ok(keys)
    }
    fn device_client_id(&self) -> Result<String> {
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
    fn push_account(&self, token: &str) -> Result<Account> {
        self.store
            .accounts()?
            .into_iter()
            .filter(|a| a.provider == Provider::Jmap)
            .find(|a| !token.is_empty() && self.subscription(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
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
            let vapid = self
                .with_jmap(a, |s| Ok(s.vapid_key().map(str::to_owned)))
                .ok()
                .flatten();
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
        let (made, vapid) = self.with_jmap(&a, |s| {
            // This device's earlier subscriptions (RFC 8620 §7.2: by
            // `deviceClientId`) go: they name an endpoint no longer used.
            for old in s.push_subscriptions()? {
                if old.device_client_id == device {
                    s.destroy_push_subscription(&old.id)?;
                }
            }
            let made = s.create_push_subscription(
                &device,
                endpoint,
                Some((&p256dh, &auth)),
                Some(&TYPES),
                Some(now + LIFETIME),
            )?;
            Ok((made, s.vapid_key().map(str::to_owned)))
        })?;
        kept = Subscription {
            endpoint: endpoint.to_owned(),
            id: made.0,
            verified: false,
            expires: made.1.unwrap_or(0),
            vapid: vapid.unwrap_or_default(),
            token: kept.token,
            made: now,
        };
        self.keep_subscription(&a.id, &kept)
    }

    /// A push for the account `token` names, as the distributor delivered
    /// it (encrypted, RFC 8291). A verification is answered; a change
    /// returns the account to check.
    pub fn jmap_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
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
                let id = self.with_jmap(&a, |s| Ok(s.account().to_owned()))?;
                Ok(change.changes(&id, &TYPES).then_some(a))
            }
        }
    }

    /// The distributor dropped the endpoint of the account `token` names:
    /// its subscription goes, and its token (a new one is used next).
    pub fn jmap_push_unregistered(&self, token: &str) -> Result<()> {
        let a = self.push_account(token)?;
        let kept = self.subscription(&a.id);
        if !kept.id.is_empty() {
            let _ = self.with_jmap(&a, |s| s.destroy_push_subscription(&kept.id));
        }
        self.store.remove_preference(&preference_key(&a.id))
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
    Ok(backend.jmap_push_message(token, body)?.is_some())
}
