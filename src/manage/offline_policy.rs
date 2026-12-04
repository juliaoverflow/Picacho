//! What each folder keeps for reading offline.
//!
//! An account says how far back its messages' contents download ahead of
//! time and whether their attachments come too (`SyncSettings::
//! offline_days`, `offline_attachments`). A folder may say otherwise
//! (`FolderPolicy`): an Archive whose mail is all kept offline, attachments
//! and all, beside an Inbox that keeps only the last month's text, or a
//! busy mailing list's folder that downloads only what is opened.
//!
//! The range can also be kept to (`trim`): what was downloaded of mail
//! older than it, its source with its attachments, is let go again,
//! freeing the space it took. The text stays, for the list's previews and
//! search, and the rest downloads again when the message is opened.
//! Starred mail and drafts are never let go, nor anything of a POP3
//! account, whose server may no longer have it.
//!
//! The policies are one Store preference (`PREFERENCE`), this computer's
//! own: what fits offline is a question of each device's space, so they
//! aren't shared by Settings Sync. A folder's policy follows it as it is
//! renamed and goes with it when it is deleted (`follow_renames`,
//! `forget_folder`, called where the cleanup rules' are).
//!
//! Background downloads and their counts read a `Plan`: the account's own
//! range and each folder's, as `Store::missing_planned` asks the cache.
use super::model::{Account, Folder, Mail, Mailbox, OFFLINE_WHEN_OPENED, Provider};
use super::store::{Prefetch, Store};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};

pub const PREFERENCE: &str = "offline_policies";
/// The most folder policies kept.
pub const MAX_POLICIES: usize = 500;
/// The longest range, in days (a century).
pub const MAX_DAYS: u32 = 36_500;
/// The most of a folder's contents let go at a time (`Store::trim_sources`).
pub const TRIM_BATCH: usize = 500;

/// How far back a folder's messages download ahead of time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Range {
    /// None: each downloads when it is opened.
    WhenOpened,
    /// Mail received in the last this many days.
    Days(u32),
    /// All of it.
    All,
}

impl Range {
    /// The ranges offered in Settings.
    pub const OFFERED: [Self; 5] = [
        Self::Days(30),
        Self::Days(90),
        Self::Days(365),
        Self::All,
        Self::WhenOpened,
    ];
    /// The oldest date whose contents download ahead of time, if any do.
    pub fn since(self, now: i64) -> Option<i64> {
        match self {
            Self::WhenOpened => None,
            Self::All => Some(i64::MIN),
            Self::Days(days) => Some(now.saturating_sub(i64::from(days) * 86_400)),
        }
    }
    /// The range an account's `offline_days` says.
    pub fn of_days(days: u32) -> Self {
        match days {
            OFFLINE_WHEN_OPENED => Self::WhenOpened,
            0 => Self::All,
            days => Self::Days(days),
        }
    }
    /// Whether anything older than it can be let go: only a range of days
    /// leaves mail outside it.
    pub fn bounded(self) -> bool {
        matches!(self, Self::Days(_))
    }
    pub fn label(self) -> String {
        match self {
            Self::WhenOpened => t!("offline-policy-when-opened").to_owned(),
            Self::All => t!("offline-policy-all").to_owned(),
            Self::Days(days) if days % 365 == 0 => {
                t!("offline-policy-years", count = days / 365)
            }
            Self::Days(days) => t!("offline-policy-days", count = days),
        }
    }
    fn sanitized(self) -> Self {
        match self {
            Self::Days(0) => Self::All,
            Self::Days(days) => Self::Days(days.min(MAX_DAYS)),
            other => other,
        }
    }
}

/// A folder's own offline range, in place of its account's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderPolicy {
    /// The account, by id.
    pub account: String,
    pub mailbox: Mailbox,
    pub range: Range,
    /// Attachments download ahead of time too, not just the text.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub attachments: bool,
    /// What was downloaded of mail older than the range is let go again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trim: bool,
}

impl FolderPolicy {
    /// A policy for `mailbox` starting from what its account does.
    pub fn new(a: &Account, mailbox: Mailbox) -> Self {
        Self {
            account: a.id.clone(),
            mailbox,
            range: Range::of_days(a.sync.offline_days),
            attachments: a.sync.offline_attachments,
            trim: a.sync.offline_trim,
        }
    }
    fn key(&self) -> String {
        format!("{}\u{1f}{}", self.account, self.mailbox.key())
    }
    fn sanitized(mut self) -> Self {
        self.range = self.range.sanitized();
        // Nothing to download, nothing to keep or let go.
        if self.range == Range::WhenOpened {
            self.attachments = false;
        }
        if !self.range.bounded() {
            self.trim = false;
        }
        self
    }
    /// What it says, in words.
    pub fn summary(&self) -> String {
        let mut parts = vec![self.range.label()];
        if self.range != Range::WhenOpened {
            parts.push(if self.attachments {
                t!("offline-policy-with-attachments").to_owned()
            } else {
                t!("offline-policy-text-only").to_owned()
            });
        }
        if self.trim {
            parts.push(t!("offline-policy-frees-older").to_owned());
        }
        parts.join(" · ")
    }
}

/// Whether a folder may have a policy of its own: a mailbox whose mail is
/// kept on the server, not Drafts (kept here) or the assembled Starred and
/// All Mail, whose messages are other folders'.
pub fn takes_policy(mailbox: &Mailbox) -> bool {
    match mailbox {
        Mailbox::Standard(f) => !f.is_virtual() && !matches!(f, Folder::Drafts | Folder::Other),
        Mailbox::Remote(name) => !name.trim().is_empty() && name.len() <= 1024,
    }
}

/// Every folder's policy.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OfflinePolicies {
    pub folders: Vec<FolderPolicy>,
}

impl OfflinePolicies {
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
    /// Odd values made sane: one policy per folder, for folders that can
    /// have one, a bounded number of them.
    fn sanitized(mut self) -> Self {
        let mut seen = BTreeSet::new();
        self.folders = std::mem::take(&mut self.folders)
            .into_iter()
            .filter(|p| !p.account.is_empty() && takes_policy(&p.mailbox))
            .filter(|p| seen.insert(p.key()))
            .take(MAX_POLICIES)
            .map(FolderPolicy::sanitized)
            .collect();
        self
    }
    pub fn policy(&self, account: &str, mailbox: &Mailbox) -> Option<&FolderPolicy> {
        self.folders
            .iter()
            .find(|p| p.account == account && &p.mailbox == mailbox)
    }
    /// Sets the policy of its folder, replacing any. False if it can't be
    /// kept (a folder that can't have one, or too many).
    pub fn set_policy(&mut self, policy: FolderPolicy) -> bool {
        if policy.account.is_empty() || !takes_policy(&policy.mailbox) {
            return false;
        }
        let policy = policy.sanitized();
        match self
            .folders
            .iter()
            .position(|p| p.account == policy.account && p.mailbox == policy.mailbox)
        {
            Some(i) => self.folders[i] = policy,
            None if self.folders.len() < MAX_POLICIES => self.folders.push(policy),
            None => return false,
        }
        true
    }
    /// The folder goes back to its account's range.
    pub fn remove_policy(&mut self, account: &str, mailbox: &Mailbox) -> bool {
        let before = self.folders.len();
        self.folders
            .retain(|p| !(p.account == account && &p.mailbox == mailbox));
        before != self.folders.len()
    }
    /// Forgets the policies of accounts no longer here. Whether any went.
    pub fn retain_accounts(&mut self, ids: &HashSet<&str>) -> bool {
        let before = self.folders.len();
        self.folders.retain(|p| ids.contains(p.account.as_str()));
        before != self.folders.len()
    }
    /// Policies follow their folders as they are renamed (`moved`: old and
    /// new names, the folders inside included). Whether any did.
    pub fn follow_renames(&mut self, account: &str, moved: &[(String, String)]) -> bool {
        let mut changed = false;
        for p in &mut self.folders {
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
    /// The policy of a folder now gone dropped. Whether there was one.
    pub fn forget_folder(&mut self, account: &str, name: &str) -> bool {
        self.remove_policy(account, &Mailbox::Remote(name.to_owned()))
    }
}

/// `OfflinePolicies::follow_renames` on the saved policies.
pub fn follow_renames(store: &Store, account: &str, moved: &[(String, String)]) -> Result<()> {
    let mut policies = OfflinePolicies::load(store);
    if policies.follow_renames(account, moved) {
        policies.save(store)?;
    }
    Ok(())
}

/// `OfflinePolicies::forget_folder` on the saved policies.
pub fn forget_folder(store: &Store, account: &str, name: &str) -> Result<()> {
    let mut policies = OfflinePolicies::load(store);
    if policies.forget_folder(account, name) {
        policies.save(store)?;
    }
    Ok(())
}

/// How far a range's downloads go: from when, and how much of each message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reach {
    pub since: i64,
    pub prefetch: Prefetch,
}

impl Reach {
    fn of(range: Range, attachments: bool, now: i64) -> Option<Self> {
        Some(Self {
            since: range.since(now)?,
            prefetch: if attachments {
                Prefetch::Whole
            } else {
                Prefetch::Text
            },
        })
    }
}

/// A folder's part of a `Plan`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderReach {
    /// Its mailbox's key, as the cache's `folder` column has it.
    pub folder: String,
    /// None: it downloads when opened.
    pub reach: Option<Reach>,
    /// What was downloaded before `reach.since` is let go.
    pub trim: bool,
}

/// How an account's mail downloads ahead of time, folder by folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Folders without a policy of their own; None: when opened.
    pub default: Option<Reach>,
    /// What was downloaded before `default.since` is let go, in those folders.
    pub default_trim: bool,
    pub folders: Vec<FolderReach>,
}

impl Plan {
    /// Every folder alike.
    #[cfg(test)]
    pub fn uniform(since: i64, prefetch: Prefetch) -> Self {
        Self {
            default: Some(Reach { since, prefetch }),
            ..Self::default()
        }
    }
    /// `a`'s plan at `now`: its own range, and its folders' policies. POP3
    /// downloads everything as it checks, and nothing more.
    pub fn for_account(a: &Account, policies: &OfflinePolicies, now: i64) -> Self {
        if a.provider == Provider::Pop3 {
            return Self::default();
        }
        let range = Range::of_days(a.sync.offline_days);
        Self {
            default: Reach::of(range, a.sync.offline_attachments, now),
            default_trim: a.sync.offline_trim && range.bounded(),
            folders: policies
                .folders
                .iter()
                .filter(|p| p.account == a.id)
                .map(|p| FolderReach {
                    folder: p.mailbox.key(),
                    reach: Reach::of(p.range, p.attachments, now),
                    trim: p.trim && p.range.bounded(),
                })
                .collect(),
        }
    }
    /// Whether anything downloads ahead of time.
    pub fn downloads_any(&self) -> bool {
        self.default.is_some() || self.folders.iter().any(|f| f.reach.is_some())
    }
    /// Whether anything downloaded is let go when it falls out of range.
    pub fn trims_any(&self) -> bool {
        self.default_trim || self.folders.iter().any(|f| f.trim)
    }
    /// How far the folder with key `folder` downloads.
    pub fn reach_of(&self, folder: &str) -> Option<Reach> {
        match self.folders.iter().find(|f| f.folder == folder) {
            Some(f) => f.reach,
            None => self.default,
        }
    }
    /// How much of `m` downloads ahead of time, as its folder says.
    pub fn prefetch_of(&self, m: &Mail) -> Prefetch {
        self.reach_of(&m.mailbox().key())
            .map_or(Prefetch::Text, |r| r.prefetch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(id: &str) -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = id.into();
        a
    }

    #[test]
    fn policies_are_one_per_folder_and_follow_their_folders() {
        let a = account("a");
        let mut p = OfflinePolicies::default();
        let news = Mailbox::Remote("News".into());
        assert!(p.set_policy(FolderPolicy {
            range: Range::All,
            trim: true,
            ..FolderPolicy::new(&a, news.clone())
        }));
        // Again: replaced, not added.
        assert!(p.set_policy(FolderPolicy {
            range: Range::Days(90),
            trim: true,
            ..FolderPolicy::new(&a, news.clone())
        }));
        assert_eq!(p.folders.len(), 1);
        assert_eq!(p.policy("a", &news).unwrap().range, Range::Days(90));
        // Drafts and the assembled mailboxes can't have one.
        assert!(!p.set_policy(FolderPolicy::new(&a, Folder::Drafts.into())));
        assert!(!p.set_policy(FolderPolicy::new(&a, Folder::Starred.into())));
        assert!(p.follow_renames("a", &[("News".into(), "Feeds".into())]));
        assert!(p.policy("a", &Mailbox::Remote("Feeds".into())).is_some());
        assert!(p.forget_folder("a", "Feeds"));
        assert!(p.folders.is_empty());
    }

    #[test]
    fn only_a_range_of_days_can_be_trimmed() {
        let a = account("a");
        let mut p = OfflinePolicies::default();
        p.set_policy(FolderPolicy {
            range: Range::All,
            trim: true,
            ..FolderPolicy::new(&a, Folder::Archive.into())
        });
        p.set_policy(FolderPolicy {
            range: Range::WhenOpened,
            attachments: true,
            trim: true,
            ..FolderPolicy::new(&a, Folder::Junk.into())
        });
        let archive = p.policy("a", &Folder::Archive.into()).unwrap();
        assert!(!archive.trim);
        let junk = p.policy("a", &Folder::Junk.into()).unwrap();
        assert!(!junk.trim && !junk.attachments);
        // A range of 0 days is all of it.
        p.set_policy(FolderPolicy {
            range: Range::Days(0),
            ..FolderPolicy::new(&a, Folder::Sent.into())
        });
        assert_eq!(
            p.policy("a", &Folder::Sent.into()).unwrap().range,
            Range::All
        );
    }

    #[test]
    fn a_plan_puts_folders_policies_over_their_accounts() {
        let mut a = account("a");
        a.sync.offline_days = OFFLINE_WHEN_OPENED;
        let mut p = OfflinePolicies::default();
        p.set_policy(FolderPolicy {
            range: Range::Days(30),
            attachments: true,
            trim: true,
            ..FolderPolicy::new(&a, Folder::Inbox.into())
        });
        // Another account's policy isn't this one's.
        p.set_policy(FolderPolicy {
            range: Range::All,
            ..FolderPolicy::new(&account("b"), Folder::Archive.into())
        });
        let now = 1_000_000_000;
        let plan = Plan::for_account(&a, &p, now);
        assert!(plan.default.is_none());
        assert!(plan.downloads_any() && plan.trims_any());
        assert_eq!(
            plan.reach_of("inbox"),
            Some(Reach {
                since: now - 30 * 86_400,
                prefetch: Prefetch::Whole
            })
        );
        assert_eq!(plan.reach_of("archive"), None);
        // POP3 has nothing to plan.
        let mut pop = account("a");
        pop.provider = Provider::Pop3;
        assert!(!Plan::for_account(&pop, &p, now).downloads_any());
        // Without policies, the account's own range throughout.
        let mut b = account("c");
        b.sync.offline_days = 0;
        let plan = Plan::for_account(&b, &p, now);
        assert_eq!(plan.reach_of("remote:Lists").unwrap().since, i64::MIN);
        assert!(!plan.trims_any());
    }
}
