//! The junk filter on this computer, beside whatever the server's own does:
//! a filter that learns from the mail the person moves into and out of
//! Spam (`bayes`), and rules for which servers' spam headers to believe
//! (`headers`, `HeaderTrust`).
//!
//! New inbox mail is judged as it arrives (the window's checks and the
//! background monitor's alike, `verdicts`), and what is judged junk is
//! moved to Spam before any rule runs and is never announced. Moving mail
//! into Spam teaches the filter it is junk; moving it out (but to Trash),
//! that it isn't (`lesson_of`, `learn_from_change`); undoing either
//! forgets it again (`forget`). A message once taught is judged as taught.
//!
//! Settings are one Store preference (`PREFERENCE`); what was learned is in
//! the store's own tables (`store_junk`). Settings Sync's encrypted Junk
//! Filter group shares the settings (accounts by address) and the messages
//! taught, which each computer teaches its own filter from.
pub mod bayes;
pub mod headers;

pub use headers::{Engine, ServerVerdict, from_headers};

use crate::manage::{
    backend::{Backend, Change},
    categories::{Known, addresses_in},
    model::{Account, Folder, Mail},
    store::{Lesson, Store},
};
use anyhow::Result;
use bayes::Totals;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub const PREFERENCE: &str = "junk";
/// The filter judges nothing before it was taught at least this many
/// messages each way: before, its guesses are mostly noise.
pub const MIN_TAUGHT: u64 = 10;
/// The most messages of each kind, per account, `train_from_mailboxes`
/// takes, and the most of an inbox `sweep_inboxes` looks at.
const TRAIN_LIMIT: usize = 1000;
const SWEEP_LIMIT: usize = 2000;
/// Messages taught at once: one transaction, one read of their texts.
const LEARN_CHUNK: usize = 100;
/// The most accounts with header trust rules kept.
const MAX_TRUSTED: usize = 256;
/// The most token counts one `Judge` keeps read: mail judged together
/// (a sweep of an inbox) shares most of its words.
const MAX_CACHED_COUNTS: usize = 100_000;

/// How sure the filter must be before it calls mail junk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    /// Only what it is all but certain of.
    Cautious,
    #[default]
    Balanced,
    /// More junk caught, more good mail mistaken.
    Aggressive,
}

impl Sensitivity {
    pub const ALL: [Self; 3] = [Self::Cautious, Self::Balanced, Self::Aggressive];
    /// The score (0 good to 1 junk) at which mail is junk.
    pub fn threshold(self) -> f64 {
        match self {
            Self::Cautious => 0.97,
            Self::Balanced => 0.9,
            Self::Aggressive => 0.8,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Cautious => t!("junk-sensitivity-cautious"),
            Self::Balanced => t!("junk-sensitivity-balanced"),
            Self::Aggressive => t!("junk-sensitivity-aggressive"),
        }
    }
}

/// Which of a server's spam verdicts to believe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeaderTrust {
    /// The filters whose headers count.
    pub engines: BTreeSet<Engine>,
    /// Junk from this score on (SpamAssassin, Rspamd and bare scores),
    /// whatever the server decided; `None` follows the server's verdict.
    /// Microsoft's spam confidence level always follows its own scale.
    pub score_at_least: Option<f32>,
}

impl Default for HeaderTrust {
    fn default() -> Self {
        Self {
            engines: Engine::ALL.into_iter().collect(),
            score_at_least: None,
        }
    }
}

impl HeaderTrust {
    /// The scores offered as `score_at_least` in Settings.
    pub const SCORES: [Option<f32>; 4] = [None, Some(3.0), Some(5.0), Some(10.0)];

    /// Whether `v` makes the message junk under this rule. A verdict of
    /// "not spam" never spares one (`headers`): this only junks.
    pub fn says_junk(&self, v: &ServerVerdict) -> bool {
        if !self.engines.contains(&v.engine) {
            return false;
        }
        match (self.score_at_least, v.score, v.engine) {
            (Some(min), Some(score), engine) if engine != Engine::Microsoft => score >= min,
            _ => v.says_spam(),
        }
    }
    fn sanitized(mut self) -> Self {
        self.score_at_least = self
            .score_at_least
            .filter(|s| s.is_finite() && (-100.0..=1000.0).contains(s));
        self
    }
}

/// The junk filter's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JunkSettings {
    /// The learned filter judges new mail (it learns either way).
    pub enabled: bool,
    pub sensitivity: Sensitivity,
    /// Mail from people in the address book or written to is never junk.
    pub spare_known: bool,
    /// Junk is marked read as it is moved.
    pub mark_read: bool,
    /// Accounts the learned filter leaves alone, by id.
    pub off_for: BTreeSet<String>,
    /// Accounts whose server's spam headers are believed, by id.
    pub trust: BTreeMap<String, HeaderTrust>,
}

impl Default for JunkSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            sensitivity: Sensitivity::default(),
            spare_known: true,
            mark_read: false,
            off_for: BTreeSet::new(),
            trust: BTreeMap::new(),
        }
    }
}

impl JunkSettings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default()
            .sanitized()
    }
    /// Odd values from a file or another computer made sane: a bounded
    /// number of accounts, scores within reason.
    pub(crate) fn sanitized(mut self) -> Self {
        self.trust = std::mem::take(&mut self.trust)
            .into_iter()
            .take(MAX_TRUSTED)
            .map(|(k, v)| (k, v.sanitized()))
            .collect();
        while self.off_for.len() > MAX_TRUSTED {
            self.off_for.pop_last();
        }
        self
    }
    /// Whether the learned filter judges `account`'s mail.
    pub fn filters(&self, account: &str) -> bool {
        self.enabled && !self.off_for.contains(account)
    }
    /// The rule for `account`'s server's spam headers, where they count.
    pub fn trust(&self, account: &str) -> Option<&HeaderTrust> {
        self.trust.get(account)
    }
    /// Whether anything here judges `account`'s new mail.
    pub fn applies(&self, account: &str) -> bool {
        self.filters(account) || self.trust.contains_key(account)
    }
    /// Turns the learned filter off for `account`, or back on.
    pub fn toggle_account(&mut self, account: &str) {
        if !self.off_for.remove(account) {
            self.off_for.insert(account.to_owned());
        }
    }
    /// Believes `account`'s server's spam headers, or stops.
    pub fn toggle_trust(&mut self, account: &str) {
        if self.trust.remove(account).is_none() && self.trust.len() < MAX_TRUSTED {
            self.trust
                .insert(account.to_owned(), HeaderTrust::default());
        }
    }
    /// Counts `engine`'s headers from `account`'s server, or stops.
    pub fn toggle_engine(&mut self, account: &str, engine: Engine) {
        if let Some(t) = self.trust.get_mut(account)
            && !t.engines.remove(&engine)
        {
            t.engines.insert(engine);
        }
    }
    pub fn set_score(&mut self, account: &str, score: Option<f32>) {
        if let Some(t) = self.trust.get_mut(account) {
            t.score_at_least = score;
            *t = t.clone().sanitized();
        }
    }
    /// Forgets what's kept for accounts no longer here.
    pub fn retain_accounts(&mut self, ids: &HashSet<&str>) -> bool {
        let before = (self.off_for.len(), self.trust.len());
        self.off_for.retain(|a| ids.contains(a.as_str()));
        self.trust.retain(|a, _| ids.contains(a.as_str()));
        before != (self.off_for.len(), self.trust.len())
    }
}

/// Why a message is junk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The person moved it to Spam before.
    Taught,
    /// A trusted server's spam headers say so.
    Server,
    /// The learned filter is sure enough.
    Learned,
}

/// The new mail judged junk, and what to do with it.
#[derive(Clone, Debug, Default)]
pub struct JunkSet {
    ids: HashSet<String>,
    mark_read: bool,
}

impl JunkSet {
    /// These messages, as junk.
    #[cfg(test)]
    pub fn of(ids: &[&str], mark_read: bool) -> Self {
        Self {
            ids: ids.iter().map(|id| id.to_string()).collect(),
            mark_read,
        }
    }
    pub fn contains(&self, id: &str) -> bool {
        self.ids.contains(id)
    }
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
    /// What happens to junk: marked read where so set, then moved to Spam.
    pub fn changes(&self) -> Vec<Change> {
        let mut changes = Vec::with_capacity(2);
        if self.mark_read {
            changes.push(Change::Read(true));
        }
        changes.push(Change::Move(Folder::Junk));
        changes
    }
}

/// A message's identity for what it was taught as: its Message-ID, else a
/// hash of who sent it, its subject and date (its cache id changes as it
/// moves).
pub fn key(m: &Mail) -> String {
    let id = m.message_id.trim().trim_matches(|c| c == '<' || c == '>');
    if !id.is_empty() {
        return format!("m:{id}");
    }
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for part in [m.account.as_str(), &m.from, &m.subject, &m.date.to_string()] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part.as_bytes());
    }
    let digest = h.finalize();
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!("h:{hex}")
}

/// What moving mail from `from` by `change` teaches: junk (`true`), not
/// junk (`false`), or nothing. As the server is told (`$Junk` and
/// `$NotJunk`): into Spam is junk; out of Spam, but to Trash, isn't.
pub fn lesson_of(from: Folder, change: &Change) -> Option<bool> {
    match change {
        Change::Move(Folder::Junk) if from != Folder::Junk => Some(true),
        Change::Move(to) if from == Folder::Junk && !matches!(to, Folder::Trash | Folder::Junk) => {
            Some(false)
        }
        Change::MoveTo(_) if from == Folder::Junk => Some(false),
        _ => None,
    }
}

/// Teaches the filter that `mails` are junk (`spam`) or not. Each is read
/// whole where it was downloaded (its text says more than its preview).
/// Returns how many changed what the filter knows.
pub fn learn(store: &Store, mails: &[Mail], spam: bool) -> Result<usize> {
    if mails.is_empty() {
        return Ok(0);
    }
    let salt = store.junk_salt()?;
    let mut changed = 0;
    for chunk in mails.chunks(LEARN_CHUNK) {
        let ids: Vec<String> = chunk
            .iter()
            .filter(|m| m.body.is_none() && !m.pending)
            .map(|m| m.id.clone())
            .collect();
        let whole = if ids.is_empty() {
            Default::default()
        } else {
            store.messages_by_ids(&ids)?
        };
        let lessons: Vec<Lesson> = chunk
            .iter()
            .filter(|m| !m.pending)
            .map(|m| Lesson {
                key: key(m),
                spam,
                tokens: bayes::hashes(&salt, whole.get(&m.id).unwrap_or(m)),
            })
            .collect();
        changed += store.junk_learn(&lessons)?;
    }
    Ok(changed)
}

/// Teaches the filter what moving `before` (the messages as they were) by
/// `change` says, if anything (`lesson_of`). A failure is only noted: the
/// move itself went through.
pub fn learn_from_change(store: &Store, before: &[Mail], change: &Change) {
    let (mut junk, mut good) = (Vec::new(), Vec::new());
    for m in before {
        match lesson_of(m.folder, change) {
            Some(true) => junk.push(m.clone()),
            Some(false) => good.push(m.clone()),
            None => {}
        }
    }
    for (mails, spam) in [(junk, true), (good, false)] {
        if let Err(e) = learn(store, &mails, spam) {
            eprintln!("Picacho: the junk filter couldn't learn from moved mail: {e:#}");
        }
    }
}

/// Forgets what `mails` were taught as.
pub fn forget(store: &Store, mails: &[Mail]) -> Result<usize> {
    let keys: Vec<String> = mails.iter().map(key).collect();
    store.junk_forget(&keys)
}

/// The learned filter's model: its salt and how much it was taught.
struct Model {
    salt: Vec<u8>,
    totals: Totals,
}

/// Judges mail by the settings, what the filter learned and who is known.
pub struct Judge<'a> {
    backend: &'a Backend,
    pub settings: JunkSettings,
    model: Option<Model>,
    known: std::cell::OnceCell<Option<Known>>,
    /// Token counts already read, by hash.
    counts: std::cell::RefCell<std::collections::HashMap<i64, (u64, u64)>>,
}

impl<'a> Judge<'a> {
    /// With the settings as saved.
    pub fn new(backend: &'a Backend) -> Self {
        Self::with(backend, JunkSettings::load(&backend.store))
    }
    pub fn with(backend: &'a Backend, settings: JunkSettings) -> Self {
        let store = &backend.store;
        let model = settings
            .enabled
            .then(|| {
                let totals = store.junk_totals().ok()?;
                if totals.spam < MIN_TAUGHT || totals.ham < MIN_TAUGHT {
                    return None;
                }
                Some(Model {
                    salt: store.junk_salt().ok()?,
                    totals,
                })
            })
            .flatten();
        Self {
            backend,
            settings,
            model,
            known: Default::default(),
            counts: Default::default(),
        }
    }
    /// The learned filter's score for `m` (0 good, 1 junk), where it was
    /// taught enough to say.
    pub fn score(&self, m: &Mail) -> Option<f64> {
        let model = self.model.as_ref()?;
        let hashes = bayes::hashes(&model.salt, m);
        let mut cache = self.counts.borrow_mut();
        let missing: Vec<i64> = hashes
            .iter()
            .filter(|h| !cache.contains_key(h))
            .copied()
            .collect();
        let read = self.backend.store.junk_counts(&missing).ok()?;
        if cache.len() + read.len() > MAX_CACHED_COUNTS {
            cache.clear();
        }
        let mut counts: Vec<(u64, u64)> = hashes
            .iter()
            .filter_map(|h| cache.get(h).copied())
            .collect();
        counts.extend(read.iter().copied());
        cache.extend(missing.into_iter().zip(read));
        bayes::score(model.totals, &counts)
    }
    /// Whether `m`'s sender is someone the person knows.
    fn known_sender(&self, m: &Mail) -> bool {
        let known = self.known.get_or_init(|| {
            let accounts = self.backend.store.accounts().ok()?;
            Some(Known::load(self.backend, &accounts))
        });
        let Some(known) = known else {
            return false;
        };
        addresses_in(&m.from)
            .next()
            .is_some_and(|a| known.people.contains(&a.to_lowercase()))
    }
    /// Why `m` is junk, if it is. `taught`: what it was taught as, if it was.
    pub fn judge(&self, m: &Mail, taught: Option<bool>) -> Option<Reason> {
        if m.pending || !self.settings.applies(&m.account) {
            return None;
        }
        match taught {
            Some(false) => return None,
            Some(true) => return Some(Reason::Taught),
            None => {}
        }
        // Starred elsewhere already: the person has seen it and kept it.
        if m.starred {
            return None;
        }
        let server = self
            .settings
            .trust(&m.account)
            .zip(m.spam_report())
            .is_some_and(|(trust, v)| trust.says_junk(&v));
        let reason = if server {
            Reason::Server
        } else if self.settings.filters(&m.account)
            && self
                .score(m)
                .is_some_and(|s| s >= self.settings.sensitivity.threshold())
        {
            Reason::Learned
        } else {
            return None;
        };
        if self.settings.spare_known && self.known_sender(m) {
            return None;
        }
        Some(reason)
    }
    /// Which of `mails` are junk.
    pub fn judge_all(&self, mails: &[Mail]) -> JunkSet {
        let mut set = JunkSet {
            ids: HashSet::new(),
            mark_read: self.settings.mark_read,
        };
        let mails: Vec<&Mail> = mails
            .iter()
            .filter(|m| !m.pending && self.settings.applies(&m.account))
            .collect();
        if mails.is_empty() {
            return set;
        }
        let keys: Vec<String> = mails.iter().map(|m| key(m)).collect();
        let taught = self.backend.store.junk_taught(&keys).unwrap_or_default();
        for (m, k) in mails.iter().zip(&keys) {
            if self.judge(m, taught.get(k).copied()).is_some() {
                set.ids.insert(m.id.clone());
            }
        }
        set
    }
}

/// Which of the new mail in `a`'s inbox is junk (none where nothing here
/// judges the account's mail).
pub fn verdicts(backend: &Backend, a: &Account, fresh: &[Mail]) -> JunkSet {
    let judge = Judge::new(backend);
    if fresh.is_empty() || !judge.settings.applies(&a.id) {
        return JunkSet::default();
    }
    judge.judge_all(fresh)
}

/// How many messages `train_from_mailboxes` taught each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Taught {
    pub spam: usize,
    pub ham: usize,
}

/// Teaches the filter from the mail already here: each account's Spam as
/// junk, and the read mail in its inbox as good (the newest `TRAIN_LIMIT`
/// of each).
pub fn train_from_mailboxes(backend: &Backend, accounts: &[Account]) -> Result<Taught> {
    let store = &backend.store;
    let mut taught = Taught::default();
    for a in accounts {
        let spam = store.newest(&a.id, Folder::Junk, TRAIN_LIMIT)?;
        taught.spam += learn(store, &spam, true)?;
        drop(spam);
        let ham: Vec<Mail> = store
            .newest(&a.id, Folder::Inbox, TRAIN_LIMIT * 2)?
            .into_iter()
            .filter(|m| !m.unread)
            .take(TRAIN_LIMIT)
            .collect();
        taught.ham += learn(store, &ham, false)?;
    }
    Ok(taught)
}

/// Moves the junk in every account's inbox (its newest `SWEEP_LIMIT`
/// messages) to Spam now. Returns how many messages moved; an account
/// whose server refused is reported once the others are done.
pub fn sweep_inboxes(backend: &Backend, accounts: &[Account]) -> Result<usize> {
    let judge = Judge::new(backend);
    let mut moved = 0;
    let mut failed = None;
    for a in accounts {
        if !judge.settings.applies(&a.id) {
            continue;
        }
        let inbox = backend.store.newest(&a.id, Folder::Inbox, SWEEP_LIMIT)?;
        let junk = judge.judge_all(&inbox);
        if junk.is_empty() {
            continue;
        }
        let mails: Vec<Mail> = inbox.into_iter().filter(|m| junk.contains(&m.id)).collect();
        let count = mails.len();
        let groups = grouped(&junk, &mails);
        match super::organize::apply_changes(backend, a, groups) {
            Ok(()) => moved += count,
            Err(e) => {
                failed.get_or_insert_with(|| e.context(a.email.clone()));
            }
        }
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(moved),
    }
}

/// `junk`'s changes for `mails`, one request each, marks before the move,
/// leaving out marks already made.
fn grouped(junk: &JunkSet, mails: &[Mail]) -> Vec<(Change, Vec<Mail>)> {
    junk.changes()
        .into_iter()
        .map(|change| {
            let these = mails
                .iter()
                .filter(|m| match &change {
                    Change::Read(true) => m.unread,
                    other => !other.moved_already(m),
                })
                .cloned()
                .collect();
            (change, these)
        })
        .filter(|(_, ms): &(Change, Vec<Mail>)| !ms.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lessons_follow_the_servers() {
        assert_eq!(
            lesson_of(Folder::Inbox, &Change::Move(Folder::Junk)),
            Some(true)
        );
        assert_eq!(
            lesson_of(Folder::Junk, &Change::Move(Folder::Inbox)),
            Some(false)
        );
        assert_eq!(
            lesson_of(Folder::Junk, &Change::MoveTo("Bills".into())),
            Some(false)
        );
        // Out of Spam into Trash says nothing; neither do marks.
        assert_eq!(lesson_of(Folder::Junk, &Change::Move(Folder::Trash)), None);
        assert_eq!(lesson_of(Folder::Inbox, &Change::Read(true)), None);
        assert_eq!(lesson_of(Folder::Junk, &Change::Move(Folder::Junk)), None);
    }

    #[test]
    fn keys() {
        let m = Mail {
            message_id: "<abc@x>".into(),
            ..Mail::default()
        };
        assert_eq!(key(&m), "m:abc@x");
        let a = Mail {
            from: "a@x".into(),
            subject: "Hi".into(),
            date: 5,
            ..Mail::default()
        };
        let b = Mail {
            subject: "Hi!".into(),
            ..a.clone()
        };
        assert!(key(&a).starts_with("h:"));
        assert_eq!(key(&a), key(&a.clone()));
        assert_ne!(key(&a), key(&b));
    }

    #[test]
    fn header_trust_rules() {
        let sa = |spam, score| ServerVerdict {
            engine: Engine::SpamAssassin,
            spam: Some(spam),
            score: Some(score),
            required: Some(5.0),
        };
        let mut t = HeaderTrust::default();
        assert!(t.says_junk(&sa(true, 6.0)));
        assert!(!t.says_junk(&sa(false, 1.0)));
        // A score of the person's own, either way from the server's.
        t.score_at_least = Some(3.0);
        assert!(t.says_junk(&sa(false, 4.0)));
        t.score_at_least = Some(10.0);
        assert!(!t.says_junk(&sa(true, 6.0)));
        // Microsoft's scale is its own.
        let ms = ServerVerdict {
            engine: Engine::Microsoft,
            spam: Some(true),
            score: Some(6.0),
            required: Some(5.0),
        };
        assert!(t.says_junk(&ms));
        // Filters not counted aren't.
        t.engines.remove(&Engine::Microsoft);
        assert!(!t.says_junk(&ms));
    }

    #[test]
    fn settings_sanitize_and_toggle() {
        let mut s = JunkSettings::default();
        assert!(!s.applies("a"));
        s.toggle_trust("a");
        assert!(s.applies("a") && !s.filters("a"));
        s.set_score("a", Some(f32::NAN));
        assert_eq!(s.trust("a").unwrap().score_at_least, None);
        s.set_score("a", Some(5.0));
        assert_eq!(s.trust("a").unwrap().score_at_least, Some(5.0));
        s.toggle_engine("a", Engine::Rspamd);
        assert!(!s.trust("a").unwrap().engines.contains(&Engine::Rspamd));
        s.enabled = true;
        assert!(s.filters("b"));
        s.toggle_account("b");
        assert!(!s.filters("b"));
        let here: HashSet<&str> = ["a"].into_iter().collect();
        assert!(s.retain_accounts(&here));
        assert!(s.off_for.is_empty());
        // Saved settings with odd values read back sane.
        let json = r#"{"enabled":true,"trust":{"x":{"score_at_least":1e30}}}"#;
        let read: JunkSettings = serde_json::from_str(json).unwrap();
        assert!(read.spare_known);
        assert_eq!(read.trust["x"].clone().sanitized().score_at_least, None);
    }

    /// A backend on a store in a folder of its own, removed when dropped.
    struct Temp(std::path::PathBuf, Option<Backend>);
    impl std::ops::Deref for Temp {
        type Target = Backend;
        fn deref(&self) -> &Backend {
            self.1.as_ref().unwrap()
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            drop(self.1.take());
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }
    fn backend() -> Temp {
        let dir = crate::sys::temp_dir().join(format!("picacho-junk-{}", uuid::Uuid::new_v4()));
        let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Store::open_with_keys(&dir, keys).unwrap();
        Temp(dir, Some(Backend::new(std::sync::Arc::new(store))))
    }

    fn mail(id: usize, from: &str, subject: &str, body: &str) -> Mail {
        Mail {
            id: format!("a:{id}"),
            account: "a".into(),
            folder: Folder::Inbox,
            from: from.into(),
            sender: from.into(),
            to: "me@example.com".into(),
            subject: subject.into(),
            body: body.into(),
            message_id: format!("<{id}@test>"),
            unread: true,
            ..Mail::default()
        }
    }
    fn junk_mail(i: usize) -> Mail {
        mail(
            i,
            &format!("Deals <offer{i}@cheap-pills.example>"),
            &format!("Cheap pills discount {i}"),
            "Buy cheap pills now, limited offer, click https://cheap-pills.example/buy viagra casino",
        )
    }
    fn good_mail(i: usize) -> Mail {
        mail(
            1000 + i,
            &format!("Colleague <person{i}@work.example>"),
            &format!("Meeting notes for the project {i}"),
            "Hi, attached are the meeting notes from yesterday. Let me know about the schedule for the review.",
        )
    }

    #[test]
    fn the_learned_filter_judges_once_taught_enough() {
        let b = backend();
        let store = &b.store;
        let settings = JunkSettings {
            enabled: true,
            spare_known: false,
            ..JunkSettings::default()
        };
        // Not taught enough yet: it judges nothing.
        let judge = Judge::with(&b, settings.clone());
        assert_eq!(judge.score(&junk_mail(99)), None);
        let spam: Vec<Mail> = (0..12).map(junk_mail).collect();
        let ham: Vec<Mail> = (0..12).map(good_mail).collect();
        assert_eq!(learn(store, &spam, true).unwrap(), 12);
        assert_eq!(learn(store, &ham, false).unwrap(), 12);
        // Taught again: nothing new.
        assert_eq!(learn(store, &spam, true).unwrap(), 0);

        let judge = Judge::with(&b, settings.clone());
        let new_junk = junk_mail(500);
        let new_good = good_mail(500);
        assert!(judge.score(&new_junk).unwrap() > 0.9);
        assert!(judge.score(&new_good).unwrap() < 0.1);
        let set = judge.judge_all(&[new_junk.clone(), new_good.clone()]);
        assert!(set.contains(&new_junk.id));
        assert!(!set.contains(&new_good.id));

        // Starred elsewhere, or for an account it leaves alone: spared.
        let starred = Mail {
            starred: true,
            ..junk_mail(501)
        };
        assert!(judge.judge(&starred, None).is_none());
        let mut off = settings.clone();
        off.toggle_account("a");
        assert!(Judge::with(&b, off).judge_all(&[junk_mail(502)]).is_empty());
        // Off altogether: nothing.
        let disabled = JunkSettings {
            enabled: false,
            ..settings.clone()
        };
        assert!(
            Judge::with(&b, disabled)
                .judge_all(&[junk_mail(503)])
                .is_empty()
        );

        // Moved out of Spam by hand: taught as good, and judged as taught.
        learn_from_change(
            store,
            &[Mail {
                folder: Folder::Junk,
                ..new_junk.clone()
            }],
            &Change::Move(Folder::Inbox),
        );
        let judge = Judge::with(&b, settings.clone());
        assert!(judge.judge_all(std::slice::from_ref(&new_junk)).is_empty());
        // Forgotten (its Undo): judged by its words again.
        assert_eq!(forget(store, std::slice::from_ref(&new_junk)).unwrap(), 1);
        let judge = Judge::with(&b, settings);
        assert!(
            judge
                .judge_all(std::slice::from_ref(&new_junk))
                .contains(&new_junk.id)
        );
    }

    #[test]
    fn trusted_server_headers_junk_mail() {
        let b = backend();
        let mut m = good_mail(1);
        m.set_spam_report(Some(ServerVerdict {
            engine: Engine::SpamAssassin,
            spam: Some(true),
            score: Some(8.0),
            required: Some(5.0),
        }));
        let mut settings = JunkSettings {
            spare_known: false,
            ..JunkSettings::default()
        };
        // Not trusted: nothing (and the learned filter is off).
        assert!(
            Judge::with(&b, settings.clone())
                .judge_all(std::slice::from_ref(&m))
                .is_empty()
        );
        settings.toggle_trust("a");
        let judge = Judge::with(&b, settings.clone());
        assert_eq!(judge.judge(&m, None), Some(Reason::Server));
        // A server saying "not spam" is never a reason to keep mail out.
        m.set_spam_report(Some(ServerVerdict {
            engine: Engine::SpamAssassin,
            spam: Some(false),
            score: Some(0.0),
            required: Some(5.0),
        }));
        assert_eq!(judge.judge(&m, None), None);
        // Taught as junk before: junk whatever the headers.
        assert_eq!(judge.judge(&m, Some(true)), Some(Reason::Taught));
    }

    #[test]
    fn the_servers_own_header_is_read_and_kept() {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.id = "a".into();
        // The server's own header is on top; the one below came with the
        // message.
        let raw = b"X-Spam-Status: Yes, score=9.1 required=5.0 tests=X\r\nFrom: a@b.example\r\nX-Spam-Status: No, score=-50 required=5.0\r\nSubject: Hi\r\n\r\nBody\r\n";
        let m = crate::sync::transport::parse_message(raw, &a, "a:1", Folder::Inbox, "INBOX", 1)
            .unwrap();
        let v = m.spam_report().unwrap();
        assert_eq!(v.engine, Engine::SpamAssassin);
        assert_eq!(v.score, Some(9.1));
        assert!(v.says_spam());
        // Kept with the message in the cache.
        let json = serde_json::to_string(&m).unwrap();
        let back: Mail = serde_json::from_str(&json).unwrap();
        assert_eq!(back.spam_report(), Some(v));
        // A message without one stores nothing for it.
        let plain = Mail::default();
        assert!(
            !serde_json::to_string(&plain)
                .unwrap()
                .contains("spam_report")
        );
        // Something unreadable where it is saved loses only the verdict.
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value["spam_report"] = serde_json::json!("garbage");
        let back: Mail = serde_json::from_value(value).unwrap();
        assert_eq!(back.spam_report(), None);
        assert_eq!(back.subject, "Hi");
    }

    #[test]
    fn junk_changes() {
        let set = JunkSet {
            ids: ["1".to_owned()].into_iter().collect(),
            mark_read: true,
        };
        assert_eq!(
            set.changes(),
            vec![Change::Read(true), Change::Move(Folder::Junk)]
        );
        let read = Mail {
            id: "1".into(),
            folder: Folder::Inbox,
            unread: false,
            ..Mail::default()
        };
        let groups = grouped(&set, &[read]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].0, Change::Move(Folder::Junk));
    }
}
