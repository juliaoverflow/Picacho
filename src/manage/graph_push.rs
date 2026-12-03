//! Microsoft 365 and Outlook accounts' new mail pushed through the push
//! relay (`apns_push` on iPhones and iPads, `relay_push` elsewhere): a
//! Microsoft Graph change notification subscription on the account's inbox,
//! whose `notificationUrl` is an endpoint of the relay (`sync::push_relay`,
//! `Kind::Graph`). The relay answers Graph's validation and passes each
//! notification on to the device as a bare "check the account"
//! (notifications aren't encrypted, so nothing of theirs is passed on);
//! the account is then checked as for a JMAP push.
//!
//! The account is named to the relay by a random token, never its id. A
//! subscription on mail lasts at most 4230 minutes: it's extended when less
//! than a day is left (at launch, every few hours while the app runs, after
//! a background refresh, and by each push that arrives), and made again
//! where Graph no longer has it.
use super::Backend;
use crate::manage::model::Account;
use anyhow::{Context, Result};

/// How long a subscription is asked to last: Graph's limit for mail is
/// 4230 minutes.
const LIFETIME: i64 = 4200 * 60;
/// Extended once less than this is left.
const RENEW: i64 = 24 * 3600;

/// What is kept of an account's subscription.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Subscription {
    /// The account's name with the relay.
    token: String,
    /// The relay's endpoint the subscription notifies.
    #[serde(default)]
    endpoint: String,
    /// Graph's id for it, and when it expires (Unix seconds).
    #[serde(default)]
    id: String,
    #[serde(default)]
    expires: i64,
    /// What each notification carries (`clientState`).
    #[serde(default)]
    secret: String,
}

fn preference_key(account: &str) -> String {
    format!("graph_push:{account}")
}

impl Backend {
    fn graph_subscription(&self, account: &str) -> Subscription {
        self.store
            .preference(&preference_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }

    fn keep_graph_subscription(&self, account: &str, s: &Subscription) -> Result<()> {
        self.store
            .set_preference(&preference_key(account), &serde_json::to_string(s)?)
    }

    /// The accounts whose new mail Graph can push: those read through it.
    pub(crate) fn graph_push_accounts(&self) -> Vec<Account> {
        self.store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .filter(Account::graph)
            .collect()
    }

    /// The relay's token for `account`: its kept one, else a new random one.
    pub(crate) fn graph_push_token(&self, account: &str) -> Result<String> {
        let mut kept = self.graph_subscription(account);
        if kept.token.is_empty() {
            kept.token = uuid::Uuid::new_v4().to_string();
            self.keep_graph_subscription(account, &kept)?;
        }
        Ok(kept.token)
    }

    /// The account `token` names.
    pub(crate) fn graph_push_account(&self, token: &str) -> Result<Account> {
        self.graph_push_accounts()
            .into_iter()
            .find(|a| !token.is_empty() && self.graph_subscription(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }

    /// Subscribes the inbox of the account `token` names to `endpoint`:
    /// made where there's none (or one to another endpoint, which goes),
    /// extended where it expires within a day, made again where Graph no
    /// longer has it.
    pub(crate) fn graph_push_subscribe(&self, token: &str, endpoint: &str) -> Result<()> {
        let a = self.graph_push_account(token)?;
        let mut kept = self.graph_subscription(&a.id);
        let now = chrono::Utc::now().timestamp();
        if kept.endpoint == endpoint && !kept.id.is_empty() && kept.expires > now {
            if kept.expires - now >= RENEW {
                return Ok(());
            }
            match self.with_graph(&a, |s| s.renew_subscription(&kept.id, now + LIFETIME)) {
                Ok(until) => {
                    kept.expires = until;
                    return self.keep_graph_subscription(&a.id, &kept);
                }
                Err(e) if crate::sync::rest::not_found(&e) => {}
                Err(e) => return Err(e),
            }
        } else if !kept.id.is_empty() {
            // To another endpoint, or expired: gone.
            let _ = self.with_graph(&a, |s| s.delete_subscription(&kept.id));
        }
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let (id, expires) = self.with_graph(&a, |s| {
            s.create_subscription(endpoint, now + LIFETIME, &secret)
        })?;
        kept = Subscription {
            token: kept.token,
            endpoint: endpoint.to_owned(),
            id,
            expires,
            secret,
        };
        self.keep_graph_subscription(&a.id, &kept)
    }

    /// Whether `account`'s subscription is on and lasts a while yet.
    pub(crate) fn graph_push_subscribed(&self, account: &Account) -> bool {
        let kept = self.graph_subscription(&account.id);
        !kept.id.is_empty() && kept.expires - chrono::Utc::now().timestamp() > 600
    }

    /// Extends `account`'s subscription if it expires within a day (a
    /// push that arrived).
    pub(crate) fn graph_push_keep_alive(&self, account: &Account) {
        let mut kept = self.graph_subscription(&account.id);
        let now = chrono::Utc::now().timestamp();
        if kept.id.is_empty() || kept.expires <= now || kept.expires - now >= RENEW {
            return;
        }
        if let Ok(until) =
            self.with_graph(account, |s| s.renew_subscription(&kept.id, now + LIFETIME))
        {
            kept.expires = until;
            let _ = self.keep_graph_subscription(&account.id, &kept);
        }
    }

    /// The account `token` names couldn't be registered with the relay: a
    /// new token next time, unless it has a subscription already.
    pub(crate) fn graph_push_registration_failed(&self, token: &str) -> Result<()> {
        let a = self.graph_push_account(token)?;
        let mut kept = self.graph_subscription(&a.id);
        if !kept.id.is_empty() {
            return Ok(());
        }
        kept.token.clear();
        self.keep_graph_subscription(&a.id, &kept)
    }

    /// Every account's subscription goes from Graph, and what was kept of
    /// it (instant notifications turned off, or no longer available).
    pub fn graph_push_disable_all(&self) {
        for a in self.graph_push_accounts() {
            let kept = self.graph_subscription(&a.id);
            if kept == Subscription::default() {
                continue;
            }
            if !kept.id.is_empty() {
                let _ = self.with_graph(&a, |s| s.delete_subscription(&kept.id));
            }
            let _ = self.store.remove_preference(&preference_key(&a.id));
        }
    }
}
