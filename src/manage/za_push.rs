//! Hearing of a zero-access account's changes (`sync::za::events`): what an
//! announcement means for the mail, calendars and contacts kept here, and
//! the account's Web Push subscription through the platform's push
//! distributor (`jmap_push::Distributor`), as JMAP accounts have.
//!
//! Pinal Mail always encrypts and pads its pushes, which name ids alone.
//! It signs them with a VAPID key it tells only JMAP clients, so the
//! distributor is registered with without one.
use super::*;
use crate::manage::backend::jmap_push;
use crate::manage::backend::pim_sources::Pim;
use crate::sync::jmap::Heard;
use crate::sync::za::events::{self, Change, Said, Types};

/// How long a subscription is asked to last, and when it's extended.
const LIFETIME: i64 = 7 * 86_400;
const RENEW: i64 = 2 * 86_400;
/// How long the verification push is waited for before subscribing again.
const VERIFY_WAIT: i64 = 3600;
/// How long a subscription must still have to stand in for the stream.
const LIVE_MARGIN: i64 = 600;

fn preference_key(account: &str) -> String {
    format!("za_push:{account}")
}

/// What is kept of an account's subscription.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Subscription {
    /// The distributor's name for the account (a random UUID).
    #[serde(default)]
    token: String,
    #[serde(default)]
    endpoint: String,
    /// The subscription's id at the server.
    #[serde(default)]
    id: String,
    #[serde(default)]
    verified: bool,
    #[serde(default)]
    expires: i64,
    #[serde(default)]
    made: i64,
    #[serde(default)]
    types: Vec<String>,
}

/// The mailboxes as last looked at, so each change is told once: by id,
/// their name, UIDVALIDITY and mod-sequence.
#[derive(Default)]
pub(in super::super) struct Seen(Option<BTreeMap<String, (String, i64, i64)>>);

impl Backend {
    /// The mailboxes that moved on since they were last read here, or since
    /// `seen` where told then; the inbox too when the list of mailboxes
    /// itself changed, as its check reads that. A mailbox never listed here
    /// has nothing to bring up to date.
    pub(in super::super) fn za_news(&self, a: &Account, seen: &mut Seen) -> Result<Vec<Mailbox>> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let mut out = Vec::new();
        let mut now = BTreeMap::new();
        for mb in &boxes {
            let (folder, remote) = shown_in(&boxes, mb);
            let told =
                seen.0
                    .as_ref()
                    .and_then(|m| m.get(&mb.id))
                    .is_some_and(|(_, validity, modseq)| {
                        *validity == mb.uid_validity && *modseq >= mb.modseq
                    });
            let behind = match self.za_listing(a, mb) {
                Some(l) => l.validity != mb.uid_validity || l.modseq < mb.modseq,
                None => folder == Folder::Inbox,
            };
            if behind && !told && folder != Folder::Drafts {
                out.push(if folder == Folder::Other {
                    Mailbox::Remote(remote)
                } else {
                    Mailbox::Standard(folder)
                });
            }
            now.insert(mb.id.clone(), (mb.name.clone(), mb.uid_validity, mb.modseq));
        }
        let names = |m: &BTreeMap<String, (String, i64, i64)>| -> Vec<(String, String)> {
            m.iter()
                .map(|(id, (n, ..))| (id.clone(), n.clone()))
                .collect()
        };
        let inbox = Mailbox::Standard(Folder::Inbox);
        if seen.0.as_ref().is_some_and(|m| names(m) != names(&now)) && !out.contains(&inbox) {
            out.push(inbox);
        }
        seen.0 = Some(now);
        Ok(out)
    }

    /// What to follow for `a`: mail, and its calendars and contacts where
    /// they're used here and the sign-in may read them.
    pub(in super::super) fn za_types(&self, a: &Account) -> Result<Types> {
        let (calendars, contacts) = self.pinal_pim_sources(&a.id);
        let scopes = self.credentials(a)?.extra_scopes;
        let may = |scope: &str| scopes.split_whitespace().any(|s| s == scope);
        Ok(Types {
            calendars: calendars && may("calendar.write"),
            contacts: contacts && may("contacts.write"),
        })
    }

    /// Notes the calendars or contacts `change` says moved past what was
    /// read here, for the next tick to read (`refresh_pushed_pim`).
    pub(in super::super) fn za_note_pim(&self, a: &Account, change: &Change) {
        if !change.collections() {
            return;
        }
        let (calendars, contacts) = self.pinal_pim_sources(&a.id);
        let everything = change.truncated
            || change.collections_changed
            || change.destroyed.iter().any(|id| id.starts_with('c'));
        let mut heard = Heard::default();
        if everything {
            (heard.calendars, heard.contacts) = (calendars, contacts);
        } else {
            let read = self.pinal_read_tokens(&a.id);
            for (id, token) in change.changed.iter().filter(|(id, _)| id.starts_with('c')) {
                match read.get(id) {
                    Some((_, had)) if had == token => {}
                    Some((Pim::Calendar, _)) => heard.calendars = true,
                    Some((Pim::Contacts, _)) => heard.contacts = true,
                    None => (heard.calendars, heard.contacts) = (calendars, contacts),
                }
            }
        }
        jmap_push::note_pim(&a.id, heard);
    }

    // The Web Push subscription.

    fn za_subscription(&self, account: &str) -> Subscription {
        self.store
            .preference(&preference_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn keep_za_subscription(&self, account: &str, s: &Subscription) -> Result<()> {
        self.store
            .set_preference(&preference_key(account), &serde_json::to_string(s)?)
    }
    fn za_push_accounts(&self) -> Vec<Account> {
        let mut accounts = self.store.accounts().unwrap_or_default();
        accounts.retain(Account::zero_access);
        accounts
    }
    /// The zero-access account the distributor's `token` names.
    pub(crate) fn za_push_account(&self, token: &str) -> Result<Account> {
        self.za_push_accounts()
            .into_iter()
            .find(|a| !token.is_empty() && self.za_subscription(&a.id).token == token)
            .with_context(|| t!("manage-jmap-push-no-such-account"))
    }
    pub(crate) fn za_push_tokens(&self) -> Vec<String> {
        self.za_push_accounts()
            .iter()
            .map(|a| self.za_subscription(&a.id).token)
            .filter(|t| !t.is_empty())
            .collect()
    }

    /// Registers each zero-access account with the platform's distributor,
    /// and keeps its subscription going: extended before it expires, made
    /// again where it expired, was never verified, was dropped by the
    /// server or follows other types now.
    pub(crate) fn za_push_register(&self) {
        let Some(d) = jmap_push::distributor() else {
            return;
        };
        for a in self.za_push_accounts() {
            if let Err(e) = self.za_push_renew(&a) {
                eprintln!("Picacho: Pinal Mail push: {e:#}");
            }
            let mut kept = self.za_subscription(&a.id);
            if kept.token.is_empty() {
                kept.token = uuid::Uuid::new_v4().to_string();
                if let Err(e) = self.keep_za_subscription(&a.id, &kept) {
                    eprintln!("Picacho: Pinal Mail push: {e:#}");
                    continue;
                }
            }
            d.register(&kept.token, None);
        }
    }
    /// Brings `a`'s subscription up to date, where it has an endpoint.
    pub(in super::super) fn za_push_renew(&self, a: &Account) -> Result<()> {
        let mut kept = self.za_subscription(&a.id);
        if kept.endpoint.is_empty() {
            return Ok(());
        }
        let now = chrono::Utc::now().timestamp();
        let types = self.za_types(a)?;
        let stale = kept.id.is_empty()
            || (kept.expires > 0 && kept.expires <= now)
            || (!kept.verified && now - kept.made > VERIFY_WAIT)
            || kept.types != types.names();
        if stale || !self.za_session(a)?.api.push_kept(&kept.id)? {
            return self.za_push_subscribe(a, types);
        }
        if kept.verified && kept.expires > 0 && kept.expires - now < RENEW {
            kept.expires = self
                .za_session(a)?
                .api
                .push_extend(&kept.id, now + LIFETIME)?;
            self.keep_za_subscription(&a.id, &kept)?;
        }
        Ok(())
    }

    /// The distributor gave the account `token` names an endpoint.
    pub(crate) fn za_push_endpoint(&self, token: &str, endpoint: &str) -> Result<()> {
        let a = self.za_push_account(token)?;
        let mut kept = self.za_subscription(&a.id);
        if kept.endpoint == endpoint && !kept.id.is_empty() {
            return Ok(());
        }
        kept.endpoint = endpoint.to_owned();
        self.keep_za_subscription(&a.id, &kept)?;
        let types = self.za_types(&a)?;
        self.za_push_subscribe(&a, types)
    }
    fn za_push_subscribe(&self, a: &Account, types: Types) -> Result<()> {
        let mut kept = self.za_subscription(&a.id);
        // Forgotten before the new one is asked for: its verification may
        // be pushed before the answer comes, and is taken for any id then.
        kept.id.clear();
        kept.verified = false;
        kept.expires = 0;
        self.keep_za_subscription(&a.id, &kept)?;
        let keys = self.push_keys()?;
        let now = chrono::Utc::now().timestamp();
        let made = self.za_session(a)?.api.push_subscribe(
            &self.device_client_id()?,
            &kept.endpoint,
            (&keys.p256dh()?, &keys.auth()),
            types,
            now + LIFETIME,
        )?;
        let meanwhile = self.za_subscription(&a.id);
        kept.verified = meanwhile.verified && meanwhile.id == made.id;
        kept.expires = made.until();
        kept.id = made.id;
        kept.made = now;
        kept.types = types.names().into_iter().map(str::to_owned).collect();
        self.keep_za_subscription(&a.id, &kept)
    }

    /// A push for the account `token` names (encrypted, RFC 8291): a
    /// verification is answered; a change to its mail returns the account,
    /// to check.
    pub(crate) fn za_push_message(&self, token: &str, body: &[u8]) -> Result<Option<Account>> {
        ensure!(
            body.len() <= jmap_push::MOST_PUSH,
            t!("sync-webpush-the-push-message-is-malformed")
        );
        let a = self.za_push_account(token)?;
        match events::read(&self.push_keys()?.decrypt(body)?)? {
            Said::Verification { subscription, code } => {
                let mut kept = self.za_subscription(&a.id);
                if kept.id.is_empty() || kept.id == subscription {
                    self.za_session(&a)?.api.push_verify(&subscription, &code)?;
                    // The answer to subscribing may have come meanwhile.
                    kept = self.za_subscription(&a.id);
                    kept.id = subscription;
                    kept.verified = true;
                    self.keep_za_subscription(&a.id, &kept)?;
                }
                Ok(None)
            }
            Said::Change(change) => {
                self.za_note_pim(&a, &change);
                Ok(change.mail().then_some(a))
            }
        }
    }

    /// The distributor dropped the account's endpoint.
    pub(crate) fn za_push_unregistered(&self, token: &str) -> Result<()> {
        let a = self.za_push_account(token)?;
        self.za_push_forget(&a)
    }
    /// The distributor couldn't register the account: a new token is used
    /// next. Ignored once it had an endpoint.
    pub(crate) fn za_push_registration_failed(&self, token: &str) -> Result<()> {
        let a = self.za_push_account(token)?;
        let mut kept = self.za_subscription(&a.id);
        if kept.endpoint.is_empty() {
            kept.token.clear();
            self.keep_za_subscription(&a.id, &kept)?;
        }
        Ok(())
    }
    /// A push arrived: a subscription expiring soon is extended.
    pub(crate) fn za_push_keep_alive(&self, a: &Account) {
        let kept = self.za_subscription(&a.id);
        let now = chrono::Utc::now().timestamp();
        if kept.verified
            && kept.expires > 0
            && kept.expires - now < RENEW
            && let Err(e) = self.za_push_renew(a)
        {
            eprintln!("Picacho: Pinal Mail push: {e:#}");
        }
    }
    /// Removes `a`'s subscription, best effort, and what's kept of it.
    fn za_push_forget(&self, a: &Account) -> Result<()> {
        let kept = self.za_subscription(&a.id);
        if !kept.id.is_empty()
            && let Ok(s) = self.za_session(a)
        {
            let _ = s.api.push_unsubscribe(&kept.id);
        }
        self.store.remove_preference(&preference_key(&a.id))
    }
    /// Instant notifications were turned off.
    pub(crate) fn za_push_disable_all(&self) {
        for a in self.za_push_accounts() {
            let kept = self.za_subscription(&a.id);
            if kept == Subscription::default() {
                continue;
            }
            if let Some(d) = jmap_push::distributor()
                && !kept.token.is_empty()
            {
                d.unregister(&kept.token);
            }
            let _ = self.za_push_forget(&a);
        }
    }

    /// Whether `a`'s pushes reach this process and stand in for its event
    /// stream.
    pub(in super::super) fn za_push_live(&self, a: &Account) -> bool {
        let kept = self.za_subscription(&a.id);
        kept.verified
            && !kept.id.is_empty()
            && kept.expires - chrono::Utc::now().timestamp() > LIVE_MARGIN
            && jmap_push::replaces_watch(&a.id)
    }
    /// `a` changed more than once while no push said so: subscribed again,
    /// its stream followed until that's verified.
    pub(in super::super) fn za_push_distrust(&self, a: &Account) {
        eprintln!("Picacho: Pinal Mail push: changes came without pushes; subscribing again");
        let again = self
            .za_types(a)
            .and_then(|types| self.za_push_subscribe(a, types));
        if let Err(e) = again {
            eprintln!("Picacho: Pinal Mail push: {e:#}");
        }
    }
}
