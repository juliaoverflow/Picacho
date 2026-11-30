//! Settings shared across computers: Picacho on each computer keeps the
//! same appearance, reading and privacy choices, rules and inbox control,
//! through one mail account chosen in Settings → Backup & Sync.
//!
//! The settings are kept on that account's server as follow-ups and
//! snoozes are (`shared`): a private annotation on the inbox where the
//! server has METADATA (RFC 5464), otherwise a note in the Picacho folder.
//! Each setting is an entry with when it last changed on any computer, so
//! the newer change of each wins, setting by setting.
//!
//! Only the settings of the groups chosen are shared, and only the
//! settings listed in `Group::keys` are ever taken from the server: what
//! another computer (or the server) writes there can't reach accounts,
//! credentials or anything else. Settings that name this computer's
//! accounts, folders or files (workspaces, sounds' files, storage) aren't
//! among them.
//!
//! A computer joining takes what the others share first: its own settings
//! count as older than any shared, until its first sync is done.
use super::shared::{ListKind, Stampable, Stamped, SyncState, now_ms};
use super::*;
use serde::{Deserialize, Serialize};

/// Whether and through which account settings are shared (JSON,
/// `SettingsSync`).
pub const PREFERENCE: &str = "settings_sync";
/// The settings as last shared or changed here, with when each changed.
const RECORD: &str = "settings_sync_record";
/// Where the settings are kept on servers with METADATA.
const ENTRY: &str = "/private/vendor/tech.pinal.picacho/settings";
/// The kind of note they're kept in otherwise.
const NOTE: &str = "settings";
/// The largest setting shared.
const MAX_VALUE: usize = 256 * 1024;
/// The longest setting's name kept, and the most settings kept.
const MAX_KEY: usize = 128;
const MAX_ENTRIES: usize = 256;

/// Held while the record is read, stamped or written.
static RECORD_LOCK: Mutex<()> = Mutex::new(());
/// Held while the list here is merged with the server's.
static MERGING: Mutex<()> = Mutex::new(());

/// A group of settings that is shared or not, as chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Group {
    /// Light or dark, the theme, accent, motion and contrast, toolbars,
    /// text size.
    Appearance,
    /// The interface's language, sorting, links, senders' logos, the
    /// proxy, reading defaults, trusted sites and print options.
    Reading,
    /// Rules, blocked senders, saved searches, VIPs and the Screener,
    /// inbox categories, label colors.
    Organizing,
}

impl Group {
    pub const ALL: [Self; 3] = [Self::Appearance, Self::Reading, Self::Organizing];

    /// The settings it shares.
    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Appearance => &[
                "theme",
                "accent",
                "custom-theme",
                "reduce_motion",
                "email_contrast",
                "toolbar-layouts",
                "text_zoom",
            ],
            Self::Reading => &[
                "language",
                "outgoing-language",
                "sort",
                "all_mail",
                "clean_links",
                "link_warnings",
                "bimi_auto",
                "proxy_blocks_local_network",
                "reading_defaults",
                "trusted_link_domains",
                "print_options",
            ],
            Self::Organizing => &["organizing", "inbox-control", "categories", "label-colors"],
        }
    }

    /// The group a setting is in, if it is shared at all.
    pub fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.keys().contains(&key))
    }
}

/// Whether settings are shared, through which account, and which.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsSync {
    /// The account whose server keeps them; empty when off.
    #[serde(default)]
    pub account: String,
    #[serde(default = "all_groups")]
    pub groups: Vec<Group>,
}

fn all_groups() -> Vec<Group> {
    Group::ALL.to_vec()
}

impl Default for SettingsSync {
    fn default() -> Self {
        Self {
            account: String::new(),
            groups: all_groups(),
        }
    }
}

impl SettingsSync {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    pub fn on(&self) -> bool {
        !self.account.is_empty()
    }
    /// The settings shared, of the groups chosen.
    fn keys(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.groups.iter().flat_map(|g| g.keys().iter().copied())
    }
    fn shares(&self, key: &str) -> bool {
        Group::of(key).is_some_and(|g| self.groups.contains(&g))
    }
}

/// A shared setting: its value (`None`: not set, the default) and when it
/// last changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncedSetting {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default)]
    pub changed: i64,
}

impl Stampable for SyncedSetting {
    fn key(&self) -> &str {
        &self.key
    }
    fn changed(&self) -> i64 {
        self.changed
    }
}

fn state_key(account: &str) -> String {
    format!("settings_sync_synced:{account}")
}

fn read_record(store: &Store) -> Option<Stamped<SyncedSetting>> {
    store
        .preference(RECORD)
        .and_then(|j| serde_json::from_str(&j).ok())
}

/// The settings here, as shared: the record, with each setting changed
/// here since stamped now (or, before the first sync, as older than any
/// shared: 0, so another computer's win).
fn load_settings(b: &Backend, _account: &str) -> Stamped<SyncedSetting> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let config = SettingsSync::load(&b.store);
    let saved = read_record(&b.store);
    let joined = saved.is_some();
    let mut record = saved.unwrap_or_default();
    let stamp = if joined { now_ms() } else { 0 };
    let mut changed = false;
    for key in config.keys() {
        let current = b.store.preference(key).filter(|v| v.len() <= MAX_VALUE);
        match record.entries.iter_mut().find(|e| e.key == key) {
            Some(e) if e.value == current => {}
            Some(e) => {
                e.value = current;
                e.changed = stamp;
                changed = true;
            }
            // Set here: shared. Never set anywhere: nothing to say.
            None if current.is_some() => {
                record.entries.push(SyncedSetting {
                    key: key.to_owned(),
                    value: current,
                    changed: stamp,
                });
                changed = true;
            }
            None => {}
        }
    }
    record.normalize();
    if changed
        && joined
        && let Ok(json) = serde_json::to_string(&record)
    {
        let _ = b.store.set_preference(RECORD, &json);
    }
    record
}

/// Takes the merged settings: each shared setting of a chosen group whose
/// value differs here is set (or cleared); the record keeps every entry,
/// those of groups not chosen too, for the other computers.
fn store_settings(b: &Backend, _account: &str, merged: &Stamped<SyncedSetting>) -> Result<()> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let config = SettingsSync::load(&b.store);
    for e in &merged.entries {
        if !config.shares(&e.key) || e.value.as_ref().is_some_and(|v| v.len() > MAX_VALUE) {
            continue;
        }
        if b.store.preference(&e.key) == e.value {
            continue;
        }
        match &e.value {
            Some(value) => b.store.set_preference(&e.key, value)?,
            None => b.store.remove_preference(&e.key)?,
        }
    }
    // Every entry is kept, those this version doesn't share too (a newer
    // Picacho's), so the record stays what the server has and isn't
    // shared again for differing; within bounds, whatever the server sent.
    let mut record = merged.clone();
    record.entries.retain(|e| {
        e.key.len() <= MAX_KEY && e.value.as_ref().is_none_or(|v| v.len() <= MAX_VALUE)
    });
    record.entries.truncate(MAX_ENTRIES);
    record.gone.truncate(MAX_ENTRIES);
    b.store
        .set_preference(RECORD, &serde_json::to_string(&record)?)
}

/// The settings, as they're shared (`shared`).
pub(crate) static SETTINGS_LIST: ListKind<SyncedSetting> = ListKind {
    note: NOTE,
    entry: ENTRY,
    gone_entry: None,
    state_key,
    load: load_settings,
    store: store_settings,
    guard: &MERGING,
    always_lock: false,
};

/// How sharing the settings last went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncStatus {
    /// When it was last tried (seconds since the epoch), 0 if never.
    pub at: i64,
    /// Whether the server holds the settings.
    pub remote: bool,
}

impl Backend {
    /// Whether settings are shared, and how.
    pub fn settings_sync(&self) -> SettingsSync {
        SettingsSync::load(&self.store)
    }

    /// Shares settings through account `account` (empty: stops sharing),
    /// the groups in `groups`. Choosing another account starts again from
    /// what its server keeps.
    pub fn set_settings_sync(&self, account: &str, groups: &[Group]) -> Result<()> {
        let before = self.settings_sync();
        if !account.is_empty() {
            let a = self
                .store
                .accounts()?
                .into_iter()
                .find(|a| a.id == account)
                .context(t!("manage-settings-sync-no-account"))?;
            ensure!(
                Self::shares_lists(&a),
                t!("manage-settings-sync-account-cant", email = a.email)
            );
        }
        if before.account != account {
            // A new place to share with: this computer joins it afresh.
            let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            self.store.remove_preference(RECORD)?;
            if !before.account.is_empty() {
                self.store.remove_preference(&state_key(&before.account))?;
            }
        }
        let mut groups: Vec<Group> = groups.to_vec();
        groups.sort_by_key(|g| Group::ALL.iter().position(|x| x == g));
        groups.dedup();
        let config = SettingsSync {
            account: account.to_owned(),
            groups,
        };
        self.store
            .set_preference(PREFERENCE, &serde_json::to_string(&config)?)
    }

    /// Shares the settings with the chosen account's server, merging in
    /// what other computers changed there: when it's time, or now with
    /// `force`. Returns whether settings here changed. Does nothing while
    /// sharing is off.
    pub fn sync_settings(&self, force: bool) -> Result<bool> {
        let config = self.settings_sync();
        if !config.on() {
            return Ok(false);
        }
        let Some(a) = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == config.account)
        else {
            return Ok(false);
        };
        let joining = read_record(&self.store).is_none();
        let changed = self.sync_list(&a, &SETTINGS_LIST, force || joining)?;
        if joining && self.settings_list_state(&a.id).shared != 0 {
            // Joined: what this computer had that the others didn't share
            // is its own from now on, newer than anything shared before.
            let mut record = match read_record(&self.store) {
                Some(record) => record,
                None => load_settings(self, &a.id),
            };
            let now = now_ms();
            let mut restamped = false;
            for e in &mut record.entries {
                if e.changed == 0 {
                    e.changed = now;
                    restamped = true;
                }
            }
            {
                let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
                self.store
                    .set_preference(RECORD, &serde_json::to_string(&record)?)?;
            }
            if restamped {
                self.sync_list(&a, &SETTINGS_LIST, true)?;
            }
        }
        Ok(changed)
    }

    fn settings_list_state(&self, account: &str) -> SyncState {
        self.store
            .preference(&state_key(account))
            .and_then(|s| serde_json::from_str::<SyncState>(&s).ok())
            .unwrap_or_default()
    }

    /// How sharing settings last went with the chosen account.
    pub fn settings_sync_status(&self) -> SyncStatus {
        let config = self.settings_sync();
        if !config.on() {
            return SyncStatus::default();
        }
        let s = self.settings_list_state(&config.account);
        SyncStatus {
            at: s.at,
            remote: s.remote,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_settings_are_shared() {
        assert_eq!(Group::of("theme"), Some(Group::Appearance));
        assert_eq!(Group::of("organizing"), Some(Group::Organizing));
        assert_eq!(
            Group::of(crate::manage::label_colors::PREFERENCE),
            Some(Group::Organizing)
        );
        for never in [
            "workspaces",
            "app_lock",
            "settings_sync",
            "folders:a",
            "maildir",
        ] {
            assert_eq!(Group::of(never), None, "{never}");
        }
        let config = SettingsSync {
            account: "a".into(),
            groups: vec![Group::Reading],
        };
        assert!(config.shares("clean_links"));
        assert!(!config.shares("theme"));
        // Every key is in one group only.
        let mut all: Vec<&str> = Group::ALL
            .iter()
            .flat_map(|g| g.keys().iter().copied())
            .collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    #[test]
    fn settings_merge_and_are_taken_as_listed() {
        let dir = std::env::temp_dir().join(format!("picacho-sync-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(
            Store::open_with_keys(&dir, Arc::new(crate::manage::vault::MemoryKeys::default()))
                .unwrap(),
        );
        let b = Backend::new(store.clone());
        b.store
            .set_preference(
                PREFERENCE,
                &serde_json::to_string(&SettingsSync {
                    account: "acc".into(),
                    groups: vec![Group::Appearance, Group::Reading],
                })
                .unwrap(),
            )
            .unwrap();
        b.store.set_preference("theme", "dark").unwrap();
        // Before joining, this computer's settings are older than any.
        let first = load_settings(&b, "acc");
        let theme = first.entries.iter().find(|e| e.key == "theme").unwrap();
        assert_eq!((theme.value.as_deref(), theme.changed), (Some("dark"), 0));

        // Another computer's: a newer theme, a setting of a group not
        // chosen here, and one nobody may share.
        let theirs = Stamped {
            entries: vec![
                SyncedSetting {
                    key: "theme".into(),
                    value: Some("light".into()),
                    changed: 5,
                },
                SyncedSetting {
                    key: "organizing".into(),
                    value: Some("{}".into()),
                    changed: 5,
                },
                SyncedSetting {
                    key: "workspaces".into(),
                    value: Some("[]".into()),
                    changed: 5,
                },
            ],
            gone: Vec::new(),
        };
        let merged = first.merge(theirs, now_ms());
        store_settings(&b, "acc", &merged).unwrap();
        assert_eq!(b.store.preference("theme").as_deref(), Some("light"));
        assert!(
            b.store.preference("organizing").is_none(),
            "not chosen here"
        );
        assert!(b.store.preference("workspaces").is_none(), "never shared");
        // Kept for the other computers, not taken here.
        let record = read_record(&b.store).unwrap();
        assert!(record.entries.iter().any(|e| e.key == "organizing"));
        assert!(record.entries.iter().any(|e| e.key == "workspaces"));
        // So the list here is what was merged, and isn't shared again.
        assert_eq!(load_settings(&b, "acc").fingerprint(), {
            let mut m = merged.clone();
            m.normalize();
            m.fingerprint()
        });

        // Changed here after joining: stamped now, and so newer.
        b.store.set_preference("theme", "dark").unwrap();
        let ours = load_settings(&b, "acc");
        let theme = ours.entries.iter().find(|e| e.key == "theme").unwrap();
        assert_eq!(theme.value.as_deref(), Some("dark"));
        assert!(theme.changed > 5);
        let _ = std::fs::remove_dir_all(dir);
    }
}
