//! Push subscriptions (RFC 8620 §7.2): the server POSTs each change to a
//! URL of this device's push service instead of keeping a connection open
//! (an event source, a WebSocket), which a phone asleep can't. The
//! messages are encrypted to this device's keys (RFC 8291, `webpush`),
//! and signed by the server's VAPID key where the push service wants it
//! (RFC 9749).
//!
//! A new subscription is verified: the server first pushes a
//! PushVerification with a code, which is set on the subscription before
//! the server sends anything else.
use super::{Session, set_error, timestamp, utc_date};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;

/// Which kinds of data a pushed change (RFC 8620 §7.1) is to, among what
/// this session reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// Followed in the mail account (as `Push` says).
    pub mail: bool,
    pub calendars: bool,
    pub tasks: bool,
    pub contacts: bool,
    /// Invitations to others' calendars and address books, and answers
    /// to this sign-in's (`invitations.rs`).
    pub invitations: bool,
}
impl Heard {
    /// Anything heard of.
    pub fn any(self) -> bool {
        self.mail || self.pim()
    }
    /// Calendars, tasks or contacts, or invitations to them.
    pub fn pim(self) -> bool {
        self.calendars || self.tasks || self.contacts || self.invitations
    }
    /// Both together.
    pub fn and(self, other: Heard) -> Heard {
        Heard {
            mail: self.mail || other.mail,
            calendars: self.calendars || other.calendars,
            tasks: self.tasks || other.tasks,
            contacts: self.contacts || other.contacts,
            invitations: self.invitations || other.invitations,
        }
    }
}

/// A push subscription on the server (RFC 8620 §7.2): its URL and keys
/// aren't given back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushSubscription {
    pub id: String,
    #[serde(default)]
    pub device_client_id: String,
    #[serde(default)]
    pub verification_code: Option<String>,
    #[serde(default)]
    pub expires: Option<String>,
    #[serde(default)]
    pub types: Option<Vec<String>>,
}
/// What a push message says (RFC 8620 §7.1, §7.2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushMessage {
    /// A new subscription's code, to set on it.
    Verification { subscription: String, code: String },
    /// What changed: each account's changed types, with their new states.
    StateChange(HashMap<String, HashMap<String, String>>),
}
impl PushMessage {
    /// Whether a change names any of `types` in `account`.
    pub fn changes(&self, account: &str, types: &[&str]) -> bool {
        match self {
            Self::StateChange(changed) => changed
                .get(account)
                .is_some_and(|t| t.keys().any(|k| types.contains(&k.as_str()))),
            Self::Verification { .. } => false,
        }
    }
}

/// A push message's JSON, as decrypted (`webpush::Keys::decrypt`).
pub fn read_push(body: &[u8]) -> Result<PushMessage> {
    let v: Value =
        serde_json::from_slice(body).context(t!("sync-webpush-the-push-message-is-malformed"))?;
    match v["@type"].as_str() {
        Some("PushVerification") => Ok(PushMessage::Verification {
            subscription: v["pushSubscriptionId"]
                .as_str()
                .context(t!("sync-webpush-the-push-message-is-malformed"))?
                .to_owned(),
            code: v["verificationCode"]
                .as_str()
                .context(t!("sync-webpush-the-push-message-is-malformed"))?
                .to_owned(),
        }),
        Some("StateChange") => Ok(PushMessage::StateChange(
            v["changed"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(account, types)| {
                    let types = types
                        .as_object()
                        .into_iter()
                        .flatten()
                        .filter_map(|(t, s)| Some((t.clone(), s.as_str()?.to_owned())))
                        .collect();
                    (account.clone(), types)
                })
                .collect(),
        )),
        _ => bail!(t!("sync-webpush-the-push-message-is-malformed")),
    }
}

/// A stable id for this installation's subscriptions (RFC 8620 §7.2:
/// `deviceClientId`, a hash of a device id and the app's own), which
/// names no device: the same on every run, so this device's subscriptions
/// are known again after its state is lost.
pub fn device_client_id(installation: &str) -> String {
    use sha2::Digest as _;
    let hash = sha2::Sha256::digest(format!("tech.pinal.picacho:{installation}").as_bytes());
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

impl Session {
    /// This sign-in's push subscriptions (PushSubscription/get, RFC 8620
    /// §7.2.1).
    pub fn push_subscriptions(&self) -> Result<Vec<PushSubscription>> {
        let v = self.one("PushSubscription/get", json!({ "ids": null }))?;
        Ok(serde_json::from_value(v["list"].clone()).unwrap_or_default())
    }

    /// Subscribes `url` (the push service's address for this device) to
    /// the changes of `types` (all where `None`), its messages encrypted to
    /// `keys` (`p256dh`, `auth`), until `expires` where asked. Returns the
    /// subscription's id and when the server says it expires. The server
    /// then pushes the verification code (`verify_push_subscription`).
    pub fn create_push_subscription(
        &self,
        device_client_id: &str,
        url: &str,
        keys: Option<(&str, &str)>,
        types: Option<&[&str]>,
        expires: Option<i64>,
    ) -> Result<(String, Option<i64>)> {
        let parsed =
            url::Url::parse(url).context(t!("sync-jmap-push-the-push-address-isnt-valid"))?;
        anyhow::ensure!(
            parsed.scheme() == "https" || cfg!(test),
            t!("sync-jmap-push-the-push-address-isnt-valid")
        );
        let mut create = json!({ "deviceClientId": device_client_id, "url": url, "types": types });
        if let Some((p256dh, auth)) = keys {
            create["keys"] = json!({ "p256dh": p256dh, "auth": auth });
        }
        if let Some(at) = expires {
            create["expires"] = json!(utc_date(at));
        }
        let v = self.one("PushSubscription/set", json!({ "create": { "p": create } }))?;
        if let Some(e) = v["notCreated"].get("p") {
            bail!(t!(
                "sync-jmap-push-the-server-refused-the-subscription",
                reason = set_error(e)
            ));
        }
        let made = &v["created"]["p"];
        let id = made["id"]
            .as_str()
            .context(t!(
                "sync-jmap-push-the-server-refused-the-subscription",
                reason = "-"
            ))?
            .to_owned();
        Ok((id, made["expires"].as_str().and_then(timestamp)))
    }

    /// Sets a new subscription's verification code, as pushed (RFC 8620
    /// §7.2.2), after which the server pushes changes.
    pub fn verify_push_subscription(&self, id: &str, code: &str) -> Result<()> {
        self.update_push_subscription(id, json!({ "verificationCode": code }))
            .map(|_| ())
    }

    /// Moves a subscription's expiry (RFC 8620 §7.2.2); returns when the
    /// server says it now expires.
    pub fn extend_push_subscription(&self, id: &str, expires: i64) -> Result<Option<i64>> {
        let v = self.update_push_subscription(id, json!({ "expires": utc_date(expires) }))?;
        Ok(v["expires"].as_str().and_then(timestamp))
    }

    /// Changes what a subscription is pushed (RFC 8620 §7.2: `types`).
    pub fn set_push_subscription_types(&self, id: &str, types: &[&str]) -> Result<()> {
        self.update_push_subscription(id, json!({ "types": types }))?;
        Ok(())
    }

    fn update_push_subscription(&self, id: &str, patch: Value) -> Result<Value> {
        let v = self.one("PushSubscription/set", json!({ "update": { id: patch } }))?;
        if let Some(e) = v["notUpdated"].get(id) {
            bail!(t!(
                "sync-jmap-push-the-server-refused-the-subscription",
                reason = set_error(e)
            ));
        }
        Ok(v["updated"][id].clone())
    }

    /// Ends a subscription.
    pub fn destroy_push_subscription(&self, id: &str) -> Result<()> {
        let v = self.one("PushSubscription/set", json!({ "destroy": [id] }))?;
        match v["notDestroyed"].get(id) {
            // Already gone (expired, or the server ended it).
            Some(e) if e["type"].as_str() == Some("notFound") => Ok(()),
            Some(e) => bail!(t!(
                "sync-jmap-push-the-server-refused-the-subscription",
                reason = set_error(e)
            )),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes_are_read() -> Result<()> {
        let verification = read_push(
            br#"{"@type":"PushVerification","pushSubscriptionId":"P43","verificationCode":"da1f"}"#,
        )?;
        assert_eq!(
            verification,
            PushMessage::Verification {
                subscription: "P43".into(),
                code: "da1f".into()
            }
        );
        let change = read_push(br#"{"@type":"StateChange","changed":{"a1":{"Email":"s9","Mailbox":"m2"},"a2":{"CalendarEvent":"c1"}}}"#)?;
        assert!(change.changes("a1", &["Email"]));
        assert!(!change.changes("a2", &["Email", "Mailbox"]));
        assert!(read_push(b"{}").is_err());
        let id = device_client_id("install-1");
        assert_eq!(id.len(), 32);
        assert_eq!(id, device_client_id("install-1"));
        assert_ne!(id, device_client_id("install-2"));
        Ok(())
    }
}
