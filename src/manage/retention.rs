//! Archiving by date and keeping folders tidy.
//!
//! Archived mail can go to a folder per year or per month rather than one
//! Archive folder (`Granularity`): inside the account's own Archive folder
//! where the server allows folders there (IMAP, as Thunderbird lays them
//! out: `Archives/2026/2026-11`; JMAP), and otherwise in a folder of the
//! account's own called `Archives` (Gmail's labels, Proton, Outlook and
//! Exchange, whose Archive takes no folders of ours). Every archive asked
//! of `Backend::change_many` (the toolbar, keys, swipes, notifications,
//! rules) is filed this way; a folder that can't be made (offline, refused)
//! leaves the mail in the Archive folder as before.
//!
//! Cleanup rules (`Policy`) delete a folder's messages older than so many
//! days, or all but its newest so many, to Trash or for good, sparing
//! starred (and, if asked, unread) mail. They run now and then while
//! Picacho is open or in the background (`upkeep`), a batch at a time,
//! asking the server rather than the cache, which may hold only recent
//! mail. Trash and Spam can also be emptied as Picacho closes
//! (`empty_on_exit`), within a time limit so closing never hangs.
//!
//! Settings are one Store preference (`PREFERENCE`); when each rule last
//! ran is another (`RUNS`), this computer's own. The settings are shared
//! with other computers only where asked (Settings Sync's encrypted
//! Cleanup Rules group, `settings_sync`), naming accounts by address
//! there.
use super::*;
use crate::sync::imap_session::ImapError;
use chrono::{Datelike, TimeZone};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

pub const PREFERENCE: &str = "retention";
/// When each rule last ran, and how it went.
const RUNS: &str = "retention_runs";
/// The folder of the account's own that holds dated archives where its
/// Archive folder takes no folders inside it.
pub const ROOT: &str = "Archives";
/// The most cleanup rules kept.
pub const MAX_POLICIES: usize = 200;
/// The most accounts kept apart from archiving by date, or emptying on
/// closing.
const MAX_ACCOUNTS: usize = 256;
/// The most messages one run of a rule removes; a rule with more to do
/// runs again soon (`RunRecord::more`).
pub const BATCH: usize = 500;
/// The most messages "keep the newest" keeps.
pub const MAX_KEEP: u32 = 5000;
/// The longest "older than", in days (a century).
pub const MAX_DAYS: u32 = 36_500;
/// How often each rule runs.
const RUN_EVERY: i64 = 6 * 3600;
/// How soon a rule that left messages for later runs again.
const RUN_MORE: i64 = 60;
/// How long closing waits for Trash and Spam to be emptied.
pub const EXIT_BUDGET: Duration = Duration::from_secs(15);
/// A search matching every message: before a date no mail has.
const EVERYTHING: &str = "before:2100-01-01";
/// The longest error kept with a run.
const MAX_ERROR: usize = 300;

/// Where archived mail goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Granularity {
    /// The Archive folder itself.
    #[default]
    Single,
    /// A folder per year: `Archive/2026`.
    Yearly,
    /// A folder per month inside its year's: `Archive/2026/2026-11`.
    Monthly,
}

impl Granularity {
    pub const ALL: [Self; 3] = [Self::Single, Self::Yearly, Self::Monthly];

    pub fn label(self) -> &'static str {
        match self {
            Self::Single => t!("retention-archive-single"),
            Self::Yearly => t!("retention-archive-yearly"),
            Self::Monthly => t!("retention-archive-monthly"),
        }
    }
    /// The folders, outermost first, that mail dated `date` (seconds; 0 or
    /// less: unknown, filed under `now`) goes to, by this computer's
    /// time zone.
    pub fn segments(self, date: i64, now: i64) -> Vec<String> {
        self.segments_in(date, now, &chrono::Local)
    }
    /// As `segments`, in time zone `tz`.
    pub fn segments_in<Tz: TimeZone>(self, date: i64, now: i64, tz: &Tz) -> Vec<String> {
        let when = if date > 0 { date } else { now };
        let Some(at) = tz.timestamp_opt(when, 0).earliest() else {
            return Vec::new();
        };
        // Years outside four digits sort and read oddly as folder names.
        let year = at.year().clamp(1000, 9999);
        match self {
            Self::Single => Vec::new(),
            Self::Yearly => vec![year.to_string()],
            Self::Monthly => vec![year.to_string(), format!("{year}-{:02}", at.month())],
        }
    }
}

/// How archived mail is filed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ArchiveLayout {
    pub granularity: Granularity,
    /// Accounts whose archived mail stays in the Archive folder, by id.
    pub off_for: BTreeSet<String>,
}

impl ArchiveLayout {
    /// Whether `a`'s archived mail goes to dated folders.
    pub fn dated_for(&self, a: &Account) -> bool {
        self.granularity != Granularity::Single
            && !self.off_for.contains(&a.id)
            && Backend::can_manage_folders(a)
    }
}

/// What a cleanup rule does with the messages it removes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposal {
    /// Moved to Trash (deleted for good in Trash and Spam).
    #[default]
    Trash,
    /// Deleted for good wherever they are.
    Delete,
}

impl Disposal {
    pub const ALL: [Self; 2] = [Self::Trash, Self::Delete];
    pub fn label(self) -> &'static str {
        match self {
            Self::Trash => t!("retention-disposal-trash"),
            Self::Delete => t!("retention-disposal-delete"),
        }
    }
}

/// A folder's cleanup rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    /// The account, by id.
    pub account: String,
    pub mailbox: Mailbox,
    /// Messages received longer ago than this many days go.
    pub older_than_days: Option<u32>,
    /// All but the newest this many messages go.
    pub keep_latest: Option<u32>,
    pub disposal: Disposal,
    /// Starred mail is never removed.
    pub spare_starred: bool,
    /// Unread mail is never removed.
    pub spare_unread: bool,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            account: String::new(),
            mailbox: Mailbox::Standard(Folder::Trash),
            older_than_days: None,
            keep_latest: None,
            disposal: Disposal::Trash,
            spare_starred: true,
            spare_unread: false,
        }
    }
}

impl Policy {
    /// The ages offered in Settings, in days.
    pub const AGES: [Option<u32>; 7] = [
        None,
        Some(7),
        Some(30),
        Some(90),
        Some(180),
        Some(365),
        Some(730),
    ];
    /// The counts offered in Settings.
    pub const COUNTS: [Option<u32>; 6] = [
        None,
        Some(50),
        Some(100),
        Some(500),
        Some(1000),
        Some(MAX_KEEP),
    ];

    pub fn new(account: &str, mailbox: Mailbox) -> Self {
        Self {
            account: account.to_owned(),
            mailbox,
            ..Self::default()
        }
    }
    /// Its run record's name: the account and mailbox.
    pub fn key(&self) -> String {
        format!("{}\u{1f}{}", self.account, self.mailbox.key())
    }
    /// Whether it removes anything at all.
    pub fn active(&self) -> bool {
        self.older_than_days.is_some() || self.keep_latest.is_some()
    }
    /// Whether what it removes is deleted for good rather than moved to
    /// Trash: in Trash and Spam, or when it says so.
    pub fn permanent(&self) -> bool {
        self.disposal == Disposal::Delete
            || matches!(
                self.mailbox,
                Mailbox::Standard(Folder::Trash | Folder::Junk)
            )
    }
    fn sanitized(mut self) -> Self {
        self.older_than_days = self
            .older_than_days
            .filter(|d| *d > 0)
            .map(|d| d.min(MAX_DAYS));
        self.keep_latest = self.keep_latest.map(|n| n.min(MAX_KEEP));
        self
    }
    /// Messages received before this time go (`older_than_days`).
    pub fn cutoff(&self, now: i64) -> Option<i64> {
        self.older_than_days
            .map(|d| now.saturating_sub(i64::from(d) * 86_400))
    }
}

/// Whether a cleanup rule may be set for `mailbox`: a mailbox kept on the
/// server, not Drafts (kept here too) or the assembled Starred and All Mail.
pub fn takes_rules(mailbox: &Mailbox) -> bool {
    match mailbox {
        Mailbox::Standard(f) => !f.is_virtual() && !matches!(f, Folder::Drafts | Folder::Other),
        Mailbox::Remote(name) => !name.trim().is_empty() && name.len() <= 1024,
    }
}

/// Trash and Spam emptied as Picacho closes, per account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExitEmpty {
    pub trash: bool,
    pub spam: bool,
}

impl ExitEmpty {
    fn any(self) -> bool {
        self.trash || self.spam
    }
    /// The folders it empties.
    pub fn folders(self) -> Vec<Folder> {
        let mut out = Vec::new();
        if self.trash {
            out.push(Folder::Trash);
        }
        if self.spam {
            out.push(Folder::Junk);
        }
        out
    }
}

/// Archiving and cleanup settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RetentionSettings {
    pub archive: ArchiveLayout,
    pub policies: Vec<Policy>,
    /// By account id.
    pub empty_on_exit: BTreeMap<String, ExitEmpty>,
}

impl RetentionSettings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default()
            .sanitized()
    }
    pub fn save(&self, store: &Store) -> Result<()> {
        store.set_preference(PREFERENCE, &serde_json::to_string(self)?)
    }
    /// Odd values from a file or another computer made sane: rules for
    /// mailboxes that can't have one dropped, one rule per mailbox, a
    /// bounded number of them.
    pub(crate) fn sanitized(mut self) -> Self {
        let mut seen = BTreeSet::new();
        self.policies = std::mem::take(&mut self.policies)
            .into_iter()
            .filter(|p| !p.account.is_empty() && takes_rules(&p.mailbox))
            .filter(|p| seen.insert(p.key()))
            .take(MAX_POLICIES)
            .map(Policy::sanitized)
            .collect();
        self.empty_on_exit.retain(|_, e| e.any());
        if self.empty_on_exit.len() > MAX_ACCOUNTS {
            self.empty_on_exit = std::mem::take(&mut self.empty_on_exit)
                .into_iter()
                .take(MAX_ACCOUNTS)
                .collect();
        }
        if self.archive.off_for.len() > MAX_ACCOUNTS {
            self.archive.off_for = std::mem::take(&mut self.archive.off_for)
                .into_iter()
                .take(MAX_ACCOUNTS)
                .collect();
        }
        self
    }
    /// Forgets what is kept for accounts no longer here. Returns whether
    /// anything was.
    pub fn retain_accounts(&mut self, ids: &std::collections::HashSet<&str>) -> bool {
        let before = self.clone();
        self.archive.off_for.retain(|id| ids.contains(id.as_str()));
        self.policies.retain(|p| ids.contains(p.account.as_str()));
        self.empty_on_exit.retain(|id, _| ids.contains(id.as_str()));
        *self != before
    }
    pub fn policy(&self, account: &str, mailbox: &Mailbox) -> Option<&Policy> {
        self.policies
            .iter()
            .find(|p| p.account == account && &p.mailbox == mailbox)
    }
    /// Sets the rule for its mailbox, replacing any; a rule removing
    /// nothing removes the mailbox's rule. False if it can't be kept.
    pub fn set_policy(&mut self, policy: Policy) -> bool {
        if !takes_rules(&policy.mailbox) || policy.account.is_empty() {
            return false;
        }
        let policy = policy.sanitized();
        let at = self
            .policies
            .iter()
            .position(|p| p.account == policy.account && p.mailbox == policy.mailbox);
        match (at, policy.active()) {
            (Some(i), true) => self.policies[i] = policy,
            (Some(i), false) => {
                self.policies.remove(i);
            }
            (None, true) if self.policies.len() < MAX_POLICIES => self.policies.push(policy),
            (None, true) => return false,
            (None, false) => {}
        }
        true
    }
    pub fn remove_policy(&mut self, account: &str, mailbox: &Mailbox) {
        self.policies
            .retain(|p| !(p.account == account && &p.mailbox == mailbox));
    }
    /// Rules follow their folders as they are renamed (`moved`: old and
    /// new names, the folders inside included). Returns whether any did.
    pub fn follow_renames(&mut self, account: &str, moved: &[(String, String)]) -> bool {
        let mut changed = false;
        for p in &mut self.policies {
            if p.account != account {
                continue;
            }
            if let Mailbox::Remote(name) = &p.mailbox
                && let Some((_, new)) = moved.iter().find(|(old, _)| old == name)
            {
                p.mailbox = Mailbox::Remote(new.clone());
                changed = true;
            }
        }
        changed
    }
    /// The rules for folders now gone (deleted on the server) dropped.
    pub fn forget_folder(&mut self, account: &str, name: &str) -> bool {
        let before = self.policies.len();
        self.policies
            .retain(|p| !(p.account == account && p.mailbox == Mailbox::Remote(name.to_owned())));
        before != self.policies.len()
    }
    pub fn exit_empty(&self, account: &str) -> ExitEmpty {
        self.empty_on_exit.get(account).copied().unwrap_or_default()
    }
    /// Empties `folder` (Trash or Spam) of `account` as Picacho closes,
    /// or stops.
    pub fn toggle_exit_empty(&mut self, account: &str, folder: Folder) {
        let mut e = self.exit_empty(account);
        match folder {
            Folder::Trash => e.trash = !e.trash,
            Folder::Junk => e.spam = !e.spam,
            _ => return,
        }
        if e.any() {
            self.empty_on_exit.insert(account.to_owned(), e);
        } else {
            self.empty_on_exit.remove(account);
        }
    }
    pub fn toggle_archive_account(&mut self, account: &str) {
        if !self.archive.off_for.remove(account) {
            self.archive.off_for.insert(account.to_owned());
        }
    }
}

/// How a rule's last run went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunRecord {
    /// When it started (seconds).
    pub at: i64,
    /// Messages it removed.
    pub removed: usize,
    /// It found more than one batch: it runs again soon.
    pub more: bool,
    pub error: Option<String>,
}

impl RunRecord {
    fn due(&self, now: i64) -> bool {
        let wait = if self.more && self.error.is_none() {
            RUN_MORE
        } else {
            RUN_EVERY
        };
        // A clock set back doesn't hold rules off for good.
        self.at > now || now - self.at >= wait
    }
}

/// When each rule last ran, by `Policy::key`.
pub fn runs(store: &Store) -> BTreeMap<String, RunRecord> {
    store
        .preference(RUNS)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_run(store: &Store, key: &str, record: RunRecord, settings: &RetentionSettings) {
    let keys: BTreeSet<String> = settings.policies.iter().map(Policy::key).collect();
    let mut all = runs(store);
    // Records of rules no longer set go.
    all.retain(|k, _| keys.contains(k));
    all.insert(key.to_owned(), record);
    match serde_json::to_string(&all) {
        Ok(json) => {
            if let Err(e) = store.set_preference(RUNS, &json) {
                eprintln!("Picacho: couldn't note a cleanup rule's run: {e:#}");
            }
        }
        Err(e) => eprintln!("Picacho: couldn't note a cleanup rule's run: {e:#}"),
    }
}

/// What one run of a rule did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    pub removed: usize,
    /// More was found than one batch removes.
    pub more: bool,
}

/// Which messages `policy` removes: of `older` (those the server found
/// received before its cutoff), those really dated before it; of `ranked`
/// (the mailbox's newest, any order), all but the newest `keep_latest`;
/// starred and unread mail spared as it says. At most `BATCH`, the oldest
/// first; the flag says whether more were found.
pub fn choose(
    policy: &Policy,
    older: &[Mail],
    ranked: Option<&[Mail]>,
    now: i64,
) -> (Vec<Mail>, bool) {
    let spared =
        |m: &Mail| (policy.spare_starred && m.starred) || (policy.spare_unread && m.unread);
    let mut chosen: Vec<Mail> = Vec::new();
    let mut ids = std::collections::HashSet::new();
    if let Some(cutoff) = policy.cutoff(now) {
        // The server's dates (when it arrived) and the message's own may
        // differ: only mail both call old enough goes.
        for m in older {
            if m.date > 0 && m.date < cutoff && !spared(m) && ids.insert(m.id.clone()) {
                chosen.push(m.clone());
            }
        }
    }
    if let (Some(keep), Some(ranked)) = (policy.keep_latest, ranked) {
        let mut ranked: Vec<&Mail> = ranked.iter().collect();
        ranked.sort_by(|a, b| Mail::newest_first(a, b));
        for m in ranked.into_iter().skip(keep as usize) {
            if !spared(m) && ids.insert(m.id.clone()) {
                chosen.push(m.clone());
            }
        }
    }
    chosen.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.id.cmp(&b.id)));
    let more = chosen.len() > BATCH;
    chosen.truncate(BATCH);
    (chosen, more)
}

/// The search for `policy`'s messages received before its cutoff, in this
/// computer's time zone (as `search` reads dates): the day the cutoff
/// falls on is left out, and `choose` keeps to the exact time.
fn older_query(policy: &Policy, now: i64) -> Option<String> {
    let cutoff = policy.cutoff(now)?;
    let day = chrono::Local
        .timestamp_opt(cutoff, 0)
        .earliest()?
        .date_naive()
        .format("%Y-%m-%d");
    let mut q = format!("before:{day}");
    if policy.spare_starred {
        q.push_str(" is:unstarred");
    }
    if policy.spare_unread {
        q.push_str(" is:read");
    }
    Some(q)
}

/// Held while folders of the account's own are found or made for
/// archives (`dated_folder_own`), so two archives at once don't both make
/// the same folder. IMAP and JMAP hold the account's lock throughout.
static FOLDERS: Mutex<()> = Mutex::new(());
/// The stores (by address) whose rules are running in this process: one
/// run at a time each.
static RUNNING: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());

/// A store's claim on running its rules, let go however the run ends.
struct Running(usize);
impl Running {
    fn claim(backend: &Backend) -> Option<Self> {
        let key = Arc::as_ptr(&backend.store) as usize;
        let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
        running.insert(key).then_some(Self(key))
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        RUNNING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.0);
    }
}

/// A rule's run, for the window to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub account: String,
    pub mailbox: Mailbox,
    pub result: std::result::Result<Applied, String>,
}

/// Runs the cleanup rule most overdue, if any is due (each runs every few
/// hours, sooner while it has more to do), of an account that is here and
/// not held back by its server. One rule per call: the background's check
/// and the window's timer call this often, and neither should be held up
/// long. `stopped` is asked before starting.
pub fn upkeep(backend: &Backend, stopped: &dyn Fn() -> bool) -> Option<Ran> {
    let settings = RetentionSettings::load(&backend.store);
    if settings.policies.is_empty() || stopped() {
        return None;
    }
    let _running = Running::claim(backend)?;
    let accounts = backend.store.accounts().unwrap_or_default();
    let now = chrono::Utc::now().timestamp();
    let records = runs(&backend.store);
    let (policy, a) = settings
        .policies
        .iter()
        .filter(|p| p.active())
        .filter_map(|p| {
            let a = accounts.iter().find(|a| a.id == p.account)?;
            if backend.throttled_until(&a.id).is_some() {
                return None;
            }
            let record = records.get(&p.key());
            record
                .is_none_or(|r| r.due(now))
                .then(|| (p, a, record.map_or(0, |r| r.at)))
        })
        .min_by_key(|(_, _, at)| *at)
        .map(|(p, a, _)| (p.clone(), a.clone()))?;
    Some(run_policy(backend, &a, &policy, &settings, now))
}

/// Runs every rule now (Settings' Clean Up Now), each once.
pub fn run_all(backend: &Backend) -> Vec<Ran> {
    let settings = RetentionSettings::load(&backend.store);
    let Some(_running) = Running::claim(backend) else {
        return Vec::new();
    };
    let accounts = backend.store.accounts().unwrap_or_default();
    let now = chrono::Utc::now().timestamp();
    settings
        .policies
        .iter()
        .filter(|p| p.active())
        .filter_map(|p| {
            let a = accounts.iter().find(|a| a.id == p.account)?;
            Some(run_policy(backend, a, p, &settings, now))
        })
        .collect()
}

fn run_policy(
    backend: &Backend,
    a: &Account,
    policy: &Policy,
    settings: &RetentionSettings,
    now: i64,
) -> Ran {
    let key = policy.key();
    // Claimed before it runs: another process looking meanwhile (the
    // window's and the background's) leaves it be.
    save_run(
        &backend.store,
        &key,
        RunRecord {
            at: now,
            ..RunRecord::default()
        },
        settings,
    );
    let result = backend.apply_policy(a, policy, now);
    let record = match &result {
        Ok(applied) => RunRecord {
            at: now,
            removed: applied.removed,
            more: applied.more,
            error: None,
        },
        Err(e) => {
            let mut text = format!("{e:#}");
            if text.len() > MAX_ERROR {
                let mut end = MAX_ERROR;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                text.truncate(end);
                text.push('…');
            }
            RunRecord {
                at: now,
                error: Some(text),
                ..RunRecord::default()
            }
        }
    };
    let error = record.error.clone();
    save_run(&backend.store, &key, record, settings);
    Ran {
        account: a.id.clone(),
        mailbox: policy.mailbox.clone(),
        result: result.map_err(|_| error.unwrap_or_default()),
    }
}

/// Empties the Trash and Spam that `accounts` empty on closing, each
/// account at once on a thread of its own, waiting at most `budget`.
/// Returns how many messages were removed by the accounts that finished.
pub fn empty_on_exit(backend: &Arc<Backend>, accounts: &[Account], budget: Duration) -> usize {
    let settings = RetentionSettings::load(&backend.store);
    let (done, results) = std::sync::mpsc::channel();
    let mut started = 0;
    for a in accounts {
        let folders = settings.exit_empty(&a.id).folders();
        if folders.is_empty() {
            continue;
        }
        started += 1;
        let backend = backend.clone();
        let a = a.clone();
        let done = done.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-empty-on-exit".into())
            .spawn(move || {
                let mut removed = 0;
                for folder in folders {
                    match backend.empty_mailbox(&a, folder) {
                        Ok(n) => removed += n,
                        Err(e) => eprintln!(
                            "Picacho: couldn't empty {} of {} on closing: {e:#}",
                            folder.label(),
                            a.email
                        ),
                    }
                }
                let _ = done.send(removed);
            });
        if spawned.is_err() {
            started -= 1;
        }
    }
    drop(done);
    let deadline = web_time::Instant::now() + budget;
    let mut removed = 0;
    for _ in 0..started {
        let left = deadline.saturating_duration_since(web_time::Instant::now());
        match results.recv_timeout(left) {
            Ok(n) => removed += n,
            // Out of time: the rest are left (each deletion is whole).
            Err(_) => break,
        }
    }
    removed
}

/// Whether any account here empties Trash or Spam on closing.
pub fn empties_on_exit(store: &Store, accounts: &[Account]) -> bool {
    let settings = RetentionSettings::load(store);
    accounts.iter().any(|a| settings.exit_empty(&a.id).any())
}

impl Backend {
    /// Archives `mails` (all `a`'s) into dated folders, if `a` files its
    /// archives so. Returns false, doing nothing, when it doesn't.
    pub(super) fn archive_dated(&self, a: &Account, mails: &[Mail]) -> Result<bool> {
        let settings = RetentionSettings::load(&self.store);
        if !settings.archive.dated_for(a) || mails.is_empty() {
            return Ok(false);
        }
        let granularity = settings.archive.granularity;
        let now = chrono::Utc::now().timestamp();
        let mut periods: BTreeMap<Vec<String>, Vec<Mail>> = BTreeMap::new();
        for m in mails {
            periods
                .entry(granularity.segments(m.date, now))
                .or_default()
                .push(m.clone());
        }
        let mut failed = None;
        for (segments, group) in periods {
            let target = if segments.is_empty() {
                Err(anyhow::anyhow!(t!("retention-no-date")))
            } else {
                self.dated_archive_folder(a, &segments)
            };
            let result = match target {
                Ok(name) => self.change_many_now(a, &group, Change::MoveTo(name)),
                Err(e) => {
                    // Archived all the same, to the Archive folder.
                    eprintln!(
                        "Picacho: archiving to the Archive folder: no dated folder for {}: {e:#}",
                        a.email
                    );
                    self.change_many_now(a, &group, Change::Move(Folder::Archive))
                }
            };
            if let Err(e) = result
                && failed.is_none()
            {
                failed = Some(e);
            }
        }
        failed.map_or(Ok(true), Err)
    }

    /// The server folder for `segments` (`["2026", "2026-11"]`), made
    /// where it isn't yet. Its name as the folder list has it.
    pub fn dated_archive_folder(&self, a: &Account, segments: &[String]) -> Result<String> {
        ensure!(
            Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        ensure!(
            !segments.is_empty()
                && segments.iter().all(|s| {
                    !s.is_empty()
                        && s.len() <= 16
                        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                }),
            t!("retention-no-date")
        );
        if a.provider == Provider::Jmap {
            return self.dated_folder_jmap(a, segments);
        }
        if a.provider == Provider::Proton
            || a.tuta()
            || a.native_api()
            || a.ews()
            || a.zero_access()
        {
            return self.dated_folder_own(a, segments);
        }
        self.dated_folder_imap(a, segments)
    }

    /// IMAP: inside the Archive folder (made where the server can mark
    /// one, `standard_folder`), or on Gmail, whose archive is All Mail, in
    /// `Archives` at the top.
    fn dated_folder_imap(&self, a: &Account, segments: &[String]) -> Result<String> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let (name, folders) = self.with_imap(a, |c| {
            let gmail = a.provider == Provider::Gmail || c.extensions()?.gmail;
            let mut parent = if gmail {
                None
            } else {
                Some(c.standard_folder(a.provider, Folder::Archive)?)
            };
            let namespace = c.namespace()?;
            let mut names = c.names(false)?.to_vec();
            let mut made = false;
            let leaves = gmail
                .then_some(ROOT)
                .into_iter()
                .chain(segments.iter().map(String::as_str));
            for leaf in leaves {
                let name =
                    child_folder_name(&names, parent.as_deref(), leaf, namespace.as_deref())?;
                if !names.iter().any(|n| n.name == name) {
                    let label = decode_name(&name);
                    let wire = c.mailbox(&name)?;
                    match c.session.run_command_and_check_ok(format!("CREATE {wire}")) {
                        // Made meanwhile by another app: there all the same.
                        Err(ImapError::No(why))
                            if why.to_ascii_uppercase().contains("ALREADYEXISTS") => {}
                        result => allowed(result, || t!("manage-backend-create", label = label))?,
                    }
                    subscribe(c, &name)?;
                    names = c.names(true)?.to_vec();
                    ensure!(
                        names.iter().any(|n| n.name == name),
                        t!("retention-folder-not-made", name = label)
                    );
                    made = true;
                }
                parent = Some(name);
            }
            let name = parent.context(t!("retention-no-date"))?;
            Ok((name, made.then(|| custom_folders(&names))))
        })?;
        if let Some(folders) = folders {
            self.store.save_folders(&a.id, &folders)?;
        }
        Ok(name)
    }

    /// JMAP: inside the mailbox whose role is archive.
    fn dated_folder_jmap(&self, a: &Account, segments: &[String]) -> Result<String> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            let mut places = self.jmap_places(a, s, false)?;
            let archive = places
                .iter()
                .find(|p| p.folder == Some(Folder::Archive))
                .with_context(|| {
                    t!(
                        "manage-jmap-this-account-has-no-folder",
                        label = Folder::Archive.label()
                    )
                })?;
            let (mut id, mut path) = (archive.id.clone(), archive.path.clone());
            for leaf in segments {
                let want = format!("{path}/{leaf}");
                match places
                    .iter()
                    .find(|p| p.folder.is_none() && !p.collection && p.path == want)
                {
                    Some(p) => id = p.id.clone(),
                    None => {
                        id = s.create_mailbox(leaf, Some(&id))?;
                        places = self.jmap_places(a, s, true)?;
                        ensure!(
                            places.iter().any(|p| p.id == id && p.path == want),
                            t!("retention-folder-not-made", name = want)
                        );
                    }
                }
                path = want;
            }
            Ok(path)
        })
    }

    /// Gmail's API, Proton, Outlook and Exchange: in `Archives`, a folder
    /// of the account's own, as the folder list names them (`a/b`).
    fn dated_folder_own(&self, a: &Account, segments: &[String]) -> Result<String> {
        // Each folder is made under the account's lock, but looking for it
        // first isn't: two archives at once would both make it.
        let _serial = FOLDERS.lock().unwrap_or_else(|e| e.into_inner());
        let mut folders = self.store.folders(&a.id);
        let mut parent: Option<String> = None;
        for leaf in std::iter::once(ROOT).chain(segments.iter().map(String::as_str)) {
            let want = match &parent {
                Some(p) => format!("{p}/{leaf}"),
                None => leaf.to_owned(),
            };
            if !folders.iter().any(|f| f.name == want) {
                folders = self
                    .create_remote_folder(a, parent.as_deref(), leaf)?
                    .folders;
                ensure!(
                    folders.iter().any(|f| f.name == want),
                    t!("retention-folder-not-made", name = want)
                );
            }
            parent = Some(want);
        }
        parent.context(t!("retention-no-date"))
    }

    /// Where an archive of `m` would have put it, if `a` files archives by
    /// date and the folder is there (`names`: the server's; `gmail`: it is
    /// Gmail's, by its extensions): for Undo.
    pub(super) fn dated_archive_target(
        &self,
        a: &Account,
        names: &[Name],
        m: &Mail,
        gmail: bool,
    ) -> Option<String> {
        let settings = RetentionSettings::load(&self.store);
        if !settings.archive.dated_for(a) {
            return None;
        }
        let now = chrono::Utc::now().timestamp();
        let segments = settings.archive.granularity.segments(m.date, now);
        let gmail = gmail || a.provider == Provider::Gmail;
        let mut parent = if gmail {
            None
        } else {
            Some(resolve_in(names, a.provider, Folder::Archive).ok()?)
        };
        let leaves = gmail
            .then_some(ROOT)
            .into_iter()
            .chain(segments.iter().map(String::as_str));
        for leaf in leaves {
            let name = child_folder_name(names, parent.as_deref(), leaf, None).ok()?;
            names.iter().any(|n| n.name == name).then_some(())?;
            parent = Some(name);
        }
        parent
    }

    /// Runs one cleanup rule of `a`'s once (see `choose`). Mail goes to
    /// Trash, or for good where the rule says or is in Trash or Spam
    /// (Gmail deletes for good only from there: elsewhere it goes to
    /// Trash, which Gmail empties after 30 days).
    pub fn apply_policy(&self, a: &Account, policy: &Policy, now: i64) -> Result<Applied> {
        ensure!(
            policy.account == a.id,
            t!("manage-backend-message-belongs-to-another-account")
        );
        ensure!(
            takes_rules(&policy.mailbox),
            t!("retention-not-for-this-mailbox")
        );
        if !policy.active() {
            return Ok(Applied::default());
        }
        let (older, ranked) = if a.provider == Provider::Pop3 {
            // All its mail is here: looked through once, not copied for
            // each way of choosing.
            let all = self.store.summaries(&a.id, policy.mailbox.clone())?;
            (Vec::new(), Some(all))
        } else {
            let older = match older_query(policy, now) {
                Some(q) => self.search_server(a, &policy.mailbox, &q, BATCH + 1)?.mails,
                None => Vec::new(),
            };
            let ranked = match policy.keep_latest {
                Some(keep) => {
                    let limit = keep as usize + BATCH + 1;
                    let found = self.search_server(a, &policy.mailbox, EVERYTHING, limit)?;
                    (found.mails.len() > keep as usize).then_some(found.mails)
                }
                None => None,
            };
            (older, ranked)
        };
        let older = match (&ranked, a.provider) {
            (Some(all), Provider::Pop3) => all.as_slice(),
            _ => older.as_slice(),
        };
        let (chosen, more) = choose(policy, older, ranked.as_deref(), now);
        if chosen.is_empty() {
            return Ok(Applied::default());
        }
        let gmail_keeps = a.provider == Provider::Gmail
            && !matches!(
                policy.mailbox,
                Mailbox::Standard(Folder::Trash | Folder::Junk)
            );
        if policy.permanent() && !gmail_keeps {
            self.delete_forever(a, &chosen)?;
        } else {
            self.change_many(a, &chosen, Change::Move(Folder::Trash))?;
        }
        Ok(Applied {
            removed: chosen.len(),
            more,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(id: &str, date: i64, starred: bool, unread: bool) -> Mail {
        Mail {
            id: id.into(),
            date,
            starred,
            unread,
            ..Mail::default()
        }
    }

    #[test]
    fn periods_by_year_and_month() {
        let utc = chrono::Utc;
        // 2026-11-29 12:00 UTC.
        let date = 1_795_953_600;
        assert_eq!(
            Granularity::Single.segments_in(date, 0, &utc),
            Vec::<String>::new()
        );
        assert_eq!(Granularity::Yearly.segments_in(date, 0, &utc), ["2026"]);
        assert_eq!(
            Granularity::Monthly.segments_in(date, 0, &utc),
            ["2026", "2026-11"]
        );
        // New Year's Eve in UTC is New Year's Day further east.
        let eve = 1_798_718_400; // 2026-12-31 12:00 UTC
        let east = chrono::FixedOffset::east_opt(14 * 3600).unwrap();
        assert_eq!(
            Granularity::Monthly.segments_in(eve, 0, &east),
            ["2027", "2027-01"]
        );
        // No date: filed under now.
        assert_eq!(Granularity::Yearly.segments_in(0, date, &utc), ["2026"]);
    }

    #[test]
    fn settings_sanitize_and_edit() {
        let mut s = RetentionSettings::default();
        let trash = Mailbox::Standard(Folder::Trash);
        // A rule removing nothing isn't kept.
        assert!(s.set_policy(Policy::new("a", trash.clone())));
        assert!(s.policies.is_empty());
        let mut p = Policy::new("a", trash.clone());
        p.older_than_days = Some(30);
        assert!(s.set_policy(p.clone()));
        p.keep_latest = Some(1_000_000);
        assert!(s.set_policy(p));
        assert_eq!(s.policies.len(), 1);
        assert_eq!(s.policy("a", &trash).unwrap().keep_latest, Some(MAX_KEEP));
        assert!(s.policy("a", &trash).unwrap().permanent());
        // Drafts and the assembled mailboxes take none.
        let mut drafts = Policy::new("a", Mailbox::Standard(Folder::Drafts));
        drafts.older_than_days = Some(1);
        assert!(!s.set_policy(drafts));
        // Renames are followed, the folders inside included.
        let mut inner = Policy::new("a", Mailbox::Remote("News/Old".into()));
        inner.keep_latest = Some(10);
        assert!(!inner.permanent());
        s.set_policy(inner);
        assert!(s.follow_renames("a", &[("News/Old".into(), "Feeds/Old".into())]));
        assert!(
            s.policy("a", &Mailbox::Remote("Feeds/Old".into()))
                .is_some()
        );
        assert!(s.forget_folder("a", "Feeds/Old"));
        // Accounts gone take their settings.
        s.toggle_exit_empty("a", Folder::Junk);
        s.toggle_exit_empty("b", Folder::Trash);
        s.toggle_archive_account("b");
        assert!(s.exit_empty("a").spam && !s.exit_empty("a").trash);
        let here: std::collections::HashSet<&str> = ["a"].into_iter().collect();
        assert!(s.retain_accounts(&here));
        assert!(!s.empty_on_exit.contains_key("b") && s.archive.off_for.is_empty());
        s.toggle_exit_empty("a", Folder::Junk);
        assert!(s.empty_on_exit.is_empty());
        // Saved settings with odd values read back sane.
        let json = r#"{"policies":[
            {"account":"a","mailbox":{"Standard":"Trash"},"older_than_days":0},
            {"account":"a","mailbox":{"Standard":"Starred"},"keep_latest":5},
            {"account":"a","mailbox":{"Remote":"X"},"older_than_days":99999999},
            {"account":"a","mailbox":{"Remote":"X"},"keep_latest":3}
        ],"archive":{"granularity":"monthly"}}"#;
        let read = serde_json::from_str::<RetentionSettings>(json)
            .unwrap()
            .sanitized();
        assert_eq!(read.policies.len(), 2);
        assert_eq!(read.policies[0].older_than_days, None);
        assert_eq!(read.policies[1].older_than_days, Some(MAX_DAYS));
        assert!(
            read.policies[1].spare_starred,
            "defaults to sparing starred"
        );
        assert_eq!(read.archive.granularity, Granularity::Monthly);
    }

    #[test]
    fn choosing_what_goes() {
        let day = 86_400;
        let now = 1_000 * day;
        let mut p = Policy::new("a", Mailbox::Standard(Folder::Inbox));
        p.older_than_days = Some(30);
        let older = vec![
            mail("old", now - 40 * day, false, false),
            mail("starred", now - 50 * day, true, false),
            mail("unread", now - 60 * day, false, true),
            // The server called it old; its own date says otherwise.
            mail("recent", now - 2 * day, false, false),
            mail("undated", 0, false, false),
        ];
        let (chosen, more) = choose(&p, &older, None, now);
        let ids: Vec<&str> = chosen.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["unread", "old"], "oldest first, starred spared");
        assert!(!more);
        p.spare_unread = true;
        let (chosen, _) = choose(&p, &older, None, now);
        assert_eq!(chosen.len(), 1);

        // Keep the newest two of five, whatever order they came in.
        let mut keep = Policy::new("a", Mailbox::Standard(Folder::Trash));
        keep.keep_latest = Some(2);
        keep.spare_starred = false;
        let ranked: Vec<Mail> = [3, 1, 5, 2, 4]
            .iter()
            .map(|i| mail(&format!("m{i}"), i * day, false, false))
            .collect();
        let (chosen, _) = choose(&keep, &[], Some(&ranked), now);
        let ids: Vec<&str> = chosen.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["m1", "m2", "m3"]);
        // Both at once: each message once.
        keep.older_than_days = Some(996);
        let (chosen, _) = choose(&keep, &ranked, Some(&ranked), now);
        assert_eq!(chosen.len(), 3);

        // One batch at a time.
        let many: Vec<Mail> = (0..BATCH + 10)
            .map(|i| mail(&format!("x{i}"), 1 + i as i64, false, false))
            .collect();
        let mut all = Policy::new("a", Mailbox::Standard(Folder::Junk));
        all.keep_latest = Some(0);
        let (chosen, more) = choose(&all, &[], Some(&many), now);
        assert_eq!(chosen.len(), BATCH);
        assert!(more);
        assert_eq!(chosen[0].id, "x0", "the oldest go first");
    }

    #[test]
    fn rules_run_now_and_then() {
        let r = RunRecord {
            at: 1000,
            ..RunRecord::default()
        };
        assert!(!r.due(1000 + RUN_EVERY - 1));
        assert!(r.due(1000 + RUN_EVERY));
        // A clock set back.
        assert!(r.due(10));
        let more = RunRecord {
            more: true,
            ..r.clone()
        };
        assert!(more.due(1000 + RUN_MORE));
        let failed = RunRecord {
            error: Some("offline".into()),
            ..more
        };
        assert!(!failed.due(1000 + RUN_MORE));
    }

    #[test]
    fn queries_ask_the_server_for_old_mail_only() {
        let mut p = Policy::new("a", Mailbox::Standard(Folder::Inbox));
        assert_eq!(older_query(&p, 1_795_953_600), None);
        p.older_than_days = Some(30);
        p.spare_unread = true;
        let q = older_query(&p, 1_795_953_600).unwrap();
        assert!(q.starts_with("before:2026-10-"), "{q}");
        assert!(q.ends_with(" is:unstarred is:read"), "{q}");
        // The search reads it as meant.
        let search = crate::manage::search::Search::parse(&q);
        let old = mail("o", 1_795_953_600 - 40 * 86_400, false, false);
        let new = mail("n", 1_795_953_600 - 86_400, false, false);
        assert!(search.matches(&old) && !search.matches(&new));
    }

    /// A backend on a store in a folder of its own, removed when dropped.
    struct Temp(std::path::PathBuf, Option<Arc<Backend>>);
    impl Drop for Temp {
        fn drop(&mut self) {
            drop(self.1.take());
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }
    fn backend() -> Temp {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-retention-{}", uuid::Uuid::new_v4()));
        let keys: Arc<crate::manage::vault::MemoryKeys> = Default::default();
        let store = Store::open_with_keys(&dir, keys).unwrap();
        Temp(dir, Some(Arc::new(Backend::new(Arc::new(store)))))
    }

    /// POP3 keeps its mail here: rules run on it without a server, and
    /// each run is noted.
    #[test]
    fn rules_clean_up_local_mail_and_note_their_runs() {
        let t = backend();
        let b = t.1.as_ref().unwrap();
        let mut a = Account::new(Provider::Pop3);
        a.email = "pop@example.com".into();
        b.store.save_account(&a).unwrap();
        let now = chrono::Utc::now().timestamp();
        let mails: Vec<Mail> = (0..6)
            .map(|i| Mail {
                id: format!("{}:pop:{i}", a.id),
                account: a.id.as_str().into(),
                folder: Folder::Trash,
                date: now - i * 10 * 86_400,
                starred: i == 5,
                ..Mail::default()
            })
            .collect();
        b.store.save_messages(&mails).unwrap();
        let mut settings = RetentionSettings::default();
        let mut p = Policy::new(&a.id, Mailbox::Standard(Folder::Trash));
        p.older_than_days = Some(25);
        assert!(settings.set_policy(p));
        settings.save(&b.store).unwrap();
        let ran = upkeep(b, &|| false).expect("due at first");
        assert_eq!(
            ran.result,
            Ok(Applied {
                removed: 2,
                more: false
            })
        );
        // 30 and 40 days old went; 50, starred, stayed.
        let left = b.store.summaries(&a.id, Folder::Trash).unwrap();
        assert_eq!(left.len(), 4);
        assert!(left.iter().any(|m| m.starred));
        let records = runs(&b.store);
        let record = records.values().next().unwrap();
        assert_eq!(record.removed, 2);
        // Not again until it's time.
        assert!(upkeep(b, &|| false).is_none());
        // Clean Up Now runs it regardless.
        let all = run_all(b);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].result, Ok(Applied::default()));
        // Nothing runs once stopped.
        assert!(upkeep(b, &|| true).is_none());
    }

    #[test]
    fn emptying_on_exit_is_bounded_and_only_where_asked() {
        let t = backend();
        let b = t.1.as_ref().unwrap();
        let mut a = Account::new(Provider::Pop3);
        a.email = "pop@example.com".into();
        b.store.save_account(&a).unwrap();
        let junk = Mail {
            id: format!("{}:pop:j", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Junk,
            date: 1,
            ..Mail::default()
        };
        b.store.save_messages(&[junk]).unwrap();
        let accounts = vec![a.clone()];
        assert!(!empties_on_exit(&b.store, &accounts));
        assert_eq!(empty_on_exit(b, &accounts, EXIT_BUDGET), 0);
        let mut settings = RetentionSettings::default();
        settings.toggle_exit_empty(&a.id, Folder::Junk);
        settings.save(&b.store).unwrap();
        assert!(empties_on_exit(&b.store, &accounts));
        assert_eq!(empty_on_exit(b, &accounts, EXIT_BUDGET), 1);
        assert!(b.store.summaries(&a.id, Folder::Junk).unwrap().is_empty());
    }

    /// Undo looks for an archived message where archiving by date put it,
    /// if that folder is there.
    #[test]
    fn undo_finds_the_dated_folder() {
        let t = backend();
        let b = t.1.as_ref().unwrap();
        let a = Account::new(Provider::Imap);
        let m = mail("m", 1_795_953_600, false, false);
        let segments = Granularity::Monthly.segments(m.date, 0);
        let year = format!("Archive.{}", segments[0]);
        let month = format!("{year}.{}", segments[1]);
        let names = vec![
            Name::for_test("INBOX", ".", &[]),
            Name::for_test("Archive", ".", &["\\Archive"]),
            Name::for_test(&year, ".", &[]),
            Name::for_test(&month, ".", &[]),
        ];
        // Not filing by date: the Archive folder itself.
        assert_eq!(b.dated_archive_target(&a, &names, &m, false), None);
        let mut settings = RetentionSettings::default();
        settings.archive.granularity = Granularity::Monthly;
        settings.save(&b.store).unwrap();
        assert_eq!(b.dated_archive_target(&a, &names, &m, false), Some(month));
        // A folder that isn't there: none.
        settings.archive.granularity = Granularity::Yearly;
        settings.save(&b.store).unwrap();
        let other = mail("o", 1_000_000_000, false, false);
        assert_eq!(b.dated_archive_target(&a, &names, &other, false), None);
        assert_eq!(b.dated_archive_target(&a, &names, &m, false), Some(year));
    }

    /// POP3 has only its inbox here: its archive stays one folder.
    #[test]
    fn accounts_without_folders_archive_as_before() {
        let t = backend();
        let b = t.1.as_ref().unwrap();
        let a = Account::new(Provider::Pop3);
        let mut settings = RetentionSettings::default();
        settings.archive.granularity = Granularity::Monthly;
        settings.save(&b.store).unwrap();
        assert!(!settings.archive.dated_for(&a));
        assert!(!b.archive_dated(&a, &[mail("m", 1, false, false)]).unwrap());
        let imap = Account::new(Provider::Imap);
        assert!(settings.archive.dated_for(&imap));
        settings.toggle_archive_account(&imap.id);
        assert!(!settings.archive.dated_for(&imap));
    }
}
