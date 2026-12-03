//! Gmail API accounts' new mail pushed through the push relay
//! (`sync::push_relay`, `Kind::Gmail`). Gmail pushes only to a Cloud
//! Pub/Sub topic of the Google Cloud project whose OAuth client watches the
//! mailbox, and says only which address changed: so the relay is told the
//! account's address with the registration, gives the topic, and the
//! mailbox is watched (`users.watch`, the inbox only) with it. The relay's
//! Pub/Sub push subscription then has it tell every device registered for
//! the address to check the account, as for a Graph notification (nothing
//! of Gmail's is passed on).
//!
//! The account is named to the relay by a random token, never its id. A
//! watch lasts seven days: it's renewed when less than a day is left (at
//! launch, every few hours while Picacho runs, after a background refresh
//! and by each push that arrives) and made again where it was for another
//! topic.
use super::Backend;
use crate::manage::model::Account;
use anyhow::{Context, Result};

/// Renewed once less than this is left (Google suggests watching again
/// every day).
const RENEW: i64 = 24 * 3600;

/// What is kept of an account's watch.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Watch {
    /// The account's name with the relay.
    token: String,
    /// The relay that registered it, and its registration (which drops it
    /// from the relay again).
    #[serde(default)]
    relay: String,
    #[serde(default)]
    endpoint: String,
    /// The topic Gmail pushes to, and when the watch expires (Unix seconds).
    #[serde(default)]
    topic: String,
    #[serde(default)]
    expires: i64,
}

fn preference_key(account: &str) -> String {
    format!("gmail_push:{account}")
}

impl Backend {
    fn gmail_watch(&self, account: &str) -> Watch {
        self.store
            .preference(&preference_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }

    fn keep_gmail_watch(&self, account: &str, w: &Watch) -> Result<()> {
        self.store
            .set_preference(&preference_key(account), &serde_json::to_string(w)?)
    }

    /// The accounts whose new mail Gmail can push: those read through its
    /// API.
    pub(crate) fn gmail_push_accounts(&self) -> Vec<Account> {
        self.store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .filter(Account::gmail_api)
            .collect()
    }

    /// The relay's token for `account`: its kept one, else a new random one.
    pub(crate) fn gmail_push_token(&self, account: &str) -> Result<String> {
        let mut kept = self.gmail_watch(account);
        if kept.token.is_empty() {
            kept.token = uuid::Uuid::new_v4().to_string();
            self.keep_gmail_watch(account, &kept)?;
        }
        Ok(kept.token)
    }

    /// The account `token` names.
    pub(crate) fn gmail_push_account(&self, token: &str) -> Result<Account> {
        self.gmail_push_accounts()
            .into_iter()
            .find(|a| !token.is_empty() && self.gmail_watch(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }

    /// The relay registered the account `token` names (`endpoint`, at
    /// `relay`) and gave `topic`: its mailbox is watched with it, unless a
    /// watch on it has more than a day left.
    pub(crate) fn gmail_push_subscribe(
        &self,
        token: &str,
        relay: &str,
        endpoint: &str,
        topic: &str,
    ) -> Result<()> {
        let a = self.gmail_push_account(token)?;
        let mut kept = self.gmail_watch(&a.id);
        let now = chrono::Utc::now().timestamp();
        kept.relay = relay.to_owned();
        kept.endpoint = endpoint.to_owned();
        if kept.topic == topic && kept.expires - now >= RENEW {
            return self.keep_gmail_watch(&a.id, &kept);
        }
        kept.expires = self.with_gmail(&a, |s| s.watch(topic))?;
        kept.topic = topic.to_owned();
        self.keep_gmail_watch(&a.id, &kept)
    }

    /// Whether `account`'s watch is on and lasts a while yet.
    pub(crate) fn gmail_push_watching(&self, account: &Account) -> bool {
        let kept = self.gmail_watch(&account.id);
        !kept.topic.is_empty() && kept.expires - chrono::Utc::now().timestamp() > 600
    }

    /// Renews `account`'s watch if it expires within a day (a push that
    /// arrived: the app may not run for days).
    pub(crate) fn gmail_push_keep_alive(&self, account: &Account) {
        let mut kept = self.gmail_watch(&account.id);
        let now = chrono::Utc::now().timestamp();
        if kept.topic.is_empty() || kept.expires - now >= RENEW {
            return;
        }
        if let Ok(until) = self.with_gmail(account, |s| s.watch(&kept.topic)) {
            kept.expires = until;
            let _ = self.keep_gmail_watch(&account.id, &kept);
        }
    }

    /// The account `token` names couldn't be registered with the relay: a
    /// new token next time, unless it's watched already.
    pub(crate) fn gmail_push_registration_failed(&self, token: &str) -> Result<()> {
        let a = self.gmail_push_account(token)?;
        let mut kept = self.gmail_watch(&a.id);
        if !kept.topic.is_empty() {
            return Ok(());
        }
        kept.token.clear();
        self.keep_gmail_watch(&a.id, &kept)
    }

    /// Every account's watch stops, its registration goes from the relay,
    /// and what was kept of it (instant notifications turned off, or no
    /// longer available). Best effort.
    pub fn gmail_push_disable_all(&self) {
        for a in self.gmail_push_accounts() {
            let kept = self.gmail_watch(&a.id);
            if kept == Watch::default() {
                continue;
            }
            if !kept.topic.is_empty() {
                let _ = self.with_gmail(&a, |s| s.stop_watching());
            }
            if !kept.relay.is_empty() && !kept.endpoint.is_empty() {
                let _ = crate::sync::push_relay::unregister(&kept.relay, &kept.endpoint, &a.email);
            }
            let _ = self.store.remove_preference(&preference_key(&a.id));
        }
    }
}
