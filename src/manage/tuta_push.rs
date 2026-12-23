//! Tuta accounts' new mail pushed through the push relay (`apns_push` on
//! iPhones and iPads, `relay_push` elsewhere), for when Picacho isn't
//! running to follow the account's event channel itself.
//!
//! Tuta pushes to its own apps through Google's and Apple's services, which
//! Picacho can't receive, and to a notification stream (SSE) for a push
//! identifier. So the account gets a push identifier of this device (a
//! random one, registered with Tuta as the user's, `Session::register_sse`),
//! and the relay is given the stream's request (`Session::sse`,
//! `push_relay::Kind::Tuta`): it follows the stream and passes each
//! notification on as a bare "check the account".
//!
//! The account is named to the relay by a random token, never its id. The
//! push identifier is checked once a day (one Tuta removed, as when the
//! session ends, is registered again), and goes with the account or when
//! instant notifications are turned off.
use super::Backend;
use crate::manage::model::Account;
use crate::sync::push_relay;
use anyhow::{Context, Result};
use safe_email_bridge::ids::IdTuple;

/// How often the push identifier is looked up at Tuta.
const CHECK_EVERY: i64 = 24 * 3600;

/// What is kept of an account's registration.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Kept {
    /// The account's name with the relay.
    token: String,
    /// The push identifier registered with Tuta, and its id there.
    #[serde(default)]
    identifier: String,
    #[serde(default)]
    list: String,
    #[serde(default)]
    element: String,
    /// When Tuta was last asked whether it still has it (Unix seconds).
    #[serde(default)]
    checked: i64,
}

impl Kept {
    fn id(&self) -> Option<IdTuple> {
        (!self.list.is_empty() && !self.element.is_empty())
            .then(|| IdTuple::new(self.list.clone(), self.element.clone()))
    }
}

fn preference_key(account: &str) -> String {
    format!("tuta_push:{account}")
}

/// A new push identifier: 32 random bytes in hexadecimal.
fn new_identifier() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

impl Backend {
    fn tuta_push_kept(&self, account: &str) -> Kept {
        self.store
            .preference(&preference_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }

    fn keep_tuta_push(&self, account: &str, kept: &Kept) -> Result<()> {
        self.store
            .set_preference(&preference_key(account), &serde_json::to_string(kept)?)
    }

    /// The accounts whose new mail Tuta can push: Tuta's.
    pub(crate) fn tuta_push_accounts(&self) -> Vec<Account> {
        self.store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .filter(Account::tuta)
            .collect()
    }

    /// The relay's token for `account`: its kept one, else a new random one.
    pub(crate) fn tuta_push_token(&self, account: &str) -> Result<String> {
        let mut kept = self.tuta_push_kept(account);
        if kept.token.is_empty() {
            kept.token = uuid::Uuid::new_v4().to_string();
            self.keep_tuta_push(account, &kept)?;
        }
        Ok(kept.token)
    }

    /// The account `token` names.
    pub(crate) fn tuta_push_account(&self, token: &str) -> Result<Account> {
        self.tuta_push_accounts()
            .into_iter()
            .find(|a| !token.is_empty() && self.tuta_push_kept(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }

    /// The notification stream of the account `token` names, for the relay:
    /// its push identifier registered with Tuta first where it has none (or
    /// Tuta no longer has it).
    pub(crate) fn tuta_push_sse(&self, token: &str) -> Result<crate::sync::tuta::Sse> {
        let a = self.tuta_push_account(token)?;
        let mut kept = self.tuta_push_kept(&a.id);
        let now = chrono::Utc::now().timestamp();
        self.with_tuta(&a, |s| {
            let registered = match kept.id() {
                Some(_) if now - kept.checked < CHECK_EVERY => true,
                Some(id) => s.has_push_identifier(&id)?,
                None => false,
            };
            if !registered {
                let identifier = new_identifier();
                let id = s.register_sse(&identifier)?;
                kept.identifier = identifier;
                kept.list = id.list_id;
                kept.element = id.element_id;
            }
            if !registered || now - kept.checked >= CHECK_EVERY {
                kept.checked = now;
                self.keep_tuta_push(&a.id, &kept)?;
            }
            s.sse(&kept.identifier)
        })
    }

    /// The account `token` names couldn't be registered with the relay: a
    /// new token next time.
    pub(crate) fn tuta_push_registration_failed(&self, token: &str) -> Result<()> {
        let a = self.tuta_push_account(token)?;
        let mut kept = self.tuta_push_kept(&a.id);
        kept.token.clear();
        self.keep_tuta_push(&a.id, &kept)
    }

    /// Drops `a`'s registration: from the relay it was registered with,
    /// its push identifier from Tuta, and what was kept.
    pub(crate) fn tuta_push_forget(&self, a: &Account) {
        let kept = self.tuta_push_kept(&a.id);
        if kept == Kept::default() {
            return;
        }
        if let Some(cached) = super::relay_push::endpoint_for(&self.store, &kept.token)
            && !kept.identifier.is_empty()
        {
            let _ = push_relay::unregister_tuta(&cached.relay, &cached.endpoint, &kept.identifier);
        }
        if let Some(id) = kept.id() {
            let _ = self.with_tuta(a, |s| s.delete_push_identifier(&id));
        }
        super::relay_push::forget_everywhere(&self.store, &kept.token);
        let _ = self.store.remove_preference(&preference_key(&a.id));
    }

    /// Every Tuta account's registration goes (instant notifications
    /// turned off, or no longer available).
    pub fn tuta_push_disable_all(&self) {
        for a in self.tuta_push_accounts() {
            self.tuta_push_forget(&a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::Provider;
    use crate::manage::store::Store;
    use crate::sync::push_relay::Kind;
    use std::sync::Arc;

    /// The account's name with the relay, the account it names, a
    /// registration that fails (no session: nothing reaches the relay) and
    /// one forgotten, without anything left behind.
    #[test]
    fn tokens_name_tuta_accounts_and_go_with_them() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-tuta-push-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let mut a = Account::new(Provider::Tuta);
        a.email = "someone@tuta.example".into();
        a.name = "Someone".into();
        a.validate()?;
        b.store.save_account(&a)?;
        let mut other = Account::new(Provider::Outlook);
        other.api = true;
        other.client_id = "client".into();
        other.email = "qa@example.com".into();
        other.validate()?;
        b.store.save_account(&other)?;

        assert_eq!(b.tuta_push_accounts().len(), 1);
        let token = b.tuta_push_token(&a.id)?;
        assert_eq!(b.tuta_push_token(&a.id)?, token);
        assert!(!token.contains(&a.id));
        assert_eq!(b.tuta_push_account(&token)?.id, a.id);
        assert!(b.tuta_push_account("").is_err());
        let (found, kind) = b.relayed_account(&token)?;
        assert_eq!((found.id.as_str(), kind), (a.id.as_str(), Kind::Tuta));
        assert!(
            b.relayed()
                .iter()
                .any(|(r, k)| r.id == a.id && *k == Kind::Tuta)
        );

        // No session to register the push identifier with: nothing is sent.
        assert!(
            super::super::relay_push::register_with(
                &b,
                "relay_endpoints",
                "http://127.0.0.1:9",
                &push_relay::Transport::Fcm {
                    token: "fcm-token-1234567890"
                },
                "device",
                &token,
                None,
                Kind::Tuta,
            )
            .is_err()
        );
        b.relayed_registration_failed(&token, Kind::Tuta)?;
        let fresh = b.tuta_push_token(&a.id)?;
        assert_ne!(fresh, token);

        b.tuta_push_disable_all();
        assert_eq!(b.store.preference(&preference_key(&a.id)), None);
        assert!(new_identifier().len() == 64 && new_identifier() != new_identifier());
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }
}
