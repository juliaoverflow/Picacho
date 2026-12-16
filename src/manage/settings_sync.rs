//! Settings shared across computers: Picacho on each computer keeps the
//! same appearance, reading and privacy choices, rules and inbox control,
//! and, encrypted, workspaces, folder cleanup rules, what Local AI and the
//! junk filter learned, and notebooks on this computer, through one mail
//! account chosen in Settings → Backup & Sync.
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
//! credentials or anything else.
//!
//! **Encryption** (`seal`): with a passphrase set (the same on each
//! computer), every group is shared sealed, in lists of their own
//! (`SEALED_SETTINGS_LIST`, and `learning`'s for Local AI and the junk
//! filter), and the list in the clear is replaced by a marker saying so
//! (`SEALED_MARKER`), which stops other computers (of this version) from
//! sharing in the clear until they have the passphrase. The groups naming
//! this computer's accounts or holding what it learned (`Group::sealed_only`)
//! are only ever shared sealed; their accounts travel by address
//! (`portable`). A list that can't be opened is never merged or written
//! over (`SyncProblem`).
//!
//! A computer joining a group takes what the others share first: its own
//! settings of the group count as older than any shared, until its first
//! sync of the group is done (`Joined`).
use super::shared::{
    Codec, GONE_FOR_MS, ListKind, ListOutcome, Opened, Stampable, Stamped, SyncState, now_ms,
};
use super::*;
use crate::manage::store::portable_lesson;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[path = "settings_sync_learning.rs"]
mod learning;
#[path = "settings_sync_notebooks.rs"]
mod notebooks;
#[path = "settings_sync_portable.rs"]
mod portable;
#[path = "settings_sync_seal.rs"]
mod seal;
pub use seal::{MIN_PASSPHRASE, SyncProblem};

/// Whether and through which account settings are shared (JSON,
/// `SettingsSync`).
pub const PREFERENCE: &str = "settings_sync";
/// The settings as last shared or changed here, with when each changed:
/// in the clear, and sealed.
const RECORD: &str = "settings_sync_record";
const SEALED_RECORD: &str = "settings_sync_sealed_record";
/// The groups this computer joined (`Joined`).
const JOINED: &str = "settings_sync_joined";
/// Why sharing last stopped, if it did (`Problem`).
const PROBLEM: &str = "settings_sync_problem";
/// When settings of each group were last taken from another computer
/// (`settings_sync_applied`).
const APPLIED: &str = "settings_sync_applied";
/// When encryption was turned off here (milliseconds): the marker set
/// before then no longer holds.
const UNSEALED_AT: &str = "settings_sync_unsealed_at";
/// The account whose list in the clear was replaced by the marker.
const RETIRED: &str = "settings_sync_plain_retired";
/// Where the settings are kept on servers with METADATA.
const ENTRY: &str = "/private/vendor/tech.pinal.picacho/settings";
const SEALED_ENTRY: &str = "/private/vendor/tech.pinal.picacho/settings-sealed";
/// The kinds of note they're kept in otherwise.
const NOTE: &str = "settings";
pub(crate) const SEALED_NOTE: &str = "encrypted-settings";
/// The entry of the list in the clear saying the settings are encrypted.
const SEALED_MARKER: &str = "settings-sync-encrypted";
/// The largest setting shared.
const MAX_VALUE: usize = 256 * 1024;
/// The longest setting's name kept, and the most settings kept.
const MAX_KEY: usize = 128;
const MAX_ENTRIES: usize = 256;
/// How long sharing that stopped (`SyncProblem`) waits before it tries
/// again by itself.
const PROBLEM_WAIT: i64 = 15 * 60;

/// Held while a record is read, stamped or written.
static RECORD_LOCK: Mutex<()> = Mutex::new(());
/// Held while a list here is merged with the server's.
static MERGING: Mutex<()> = Mutex::new(());
static SEALED_MERGING: Mutex<()> = Mutex::new(());

/// A group of settings that is shared or not, as chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Group {
    /// Light or dark, the theme, accent, motion and contrast, toolbars,
    /// text size.
    Appearance,
    /// The interface's language, sorting, links, senders' logos, the
    /// proxy, reading defaults, trusted sites and print options.
    Reading,
    /// Rules, blocked senders, saved searches, VIPs and the Screener,
    /// inbox categories, label colors, who's kept in touch with.
    Organizing,
    /// Workspaces: their accounts (by address), calendars, notifications
    /// and schedules. Encrypted only.
    Workspaces,
    /// Folder cleanup rules and archiving by date. Encrypted only.
    Cleanup,
    /// What Local AI learned: the inbox categories mail was moved to, and
    /// the suggested replies chosen and turned away. Encrypted only.
    LocalAi,
    /// The junk filter's settings and the messages it was taught.
    /// Encrypted only.
    Junk,
    /// Notebooks on this computer and their notes (`journal::share`).
    /// Encrypted only.
    Notebooks,
}

impl Group {
    pub const ALL: [Self; 8] = [
        Self::Appearance,
        Self::Reading,
        Self::Organizing,
        Self::Workspaces,
        Self::Cleanup,
        Self::LocalAi,
        Self::Junk,
        Self::Notebooks,
    ];
    /// The groups shared with or without encryption.
    pub const PLAIN: [Self; 3] = [Self::Appearance, Self::Reading, Self::Organizing];

    /// Whether it's only ever shared encrypted: it names this computer's
    /// accounts, or holds what it learned from mail.
    pub fn sealed_only(self) -> bool {
        !Self::PLAIN.contains(&self)
    }

    /// The settings it shares as settings (Local AI's learning is shared
    /// apart, `learning`, and notebooks, `notebooks`).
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
                // Conversations shown as trees (`display`'s `thread_tree`).
                "thread_tree",
                "link_warnings",
                "bimi_auto",
                "sender_pictures_contacts",
                "sender_pictures_directory",
                "sender_pictures_gravatar",
                "sender_pictures_libravatar",
                "sender_pictures_icons",
                "sender_icons_route",
                "sender_icons_service",
                "proxy_blocks_local_network",
                "reading_defaults",
                "trusted_link_domains",
                // `reading::REMOTE_SENDERS_PREFERENCE`.
                "remote_content_senders",
                // `spy_pixels::BLOCKED_PREFERENCE`.
                "blocked_trackers",
                "print_options",
                // `speech::PREFERENCE`: how fast mail is read aloud.
                "read-aloud",
            ],
            Self::Organizing => &[
                "organizing",
                "inbox-control",
                "categories",
                "label-colors",
                // `relationships::PREFERENCE`: who's kept in touch with.
                "keep_in_touch",
            ],
            Self::Workspaces => &[crate::manage::workspaces::PREFERENCE],
            Self::Cleanup => &[retention::PREFERENCE],
            Self::LocalAi => &[],
            Self::Junk => &[crate::manage::junk::PREFERENCE],
            Self::Notebooks => &[],
        }
    }

    /// The group a setting is in, if it is shared at all.
    pub fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.keys().contains(&key))
    }
}

/// Whether settings are shared, through which account, and which.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedSync", into = "SavedSync")]
pub struct SettingsSync {
    /// The account whose server keeps them; empty when off.
    pub account: String,
    pub groups: Vec<Group>,
    /// Shared encrypted, with the passphrase set on each computer.
    pub encrypted: bool,
}

/// `SettingsSync` as saved: the groups only shared encrypted apart, so an
/// earlier version reads the others as it always did (rather than failing
/// on a group it doesn't know, and turning sync off); a group a later
/// version added is skipped, not fatal.
#[derive(Serialize, Deserialize)]
struct SavedSync {
    #[serde(default)]
    account: String,
    #[serde(default = "plain_group_names")]
    groups: Vec<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    encrypted_groups: Vec<serde_json::Value>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    encrypted: bool,
}

fn plain_groups() -> Vec<Group> {
    Group::PLAIN.to_vec()
}
fn plain_group_names() -> Vec<serde_json::Value> {
    plain_groups()
        .into_iter()
        .filter_map(|g| serde_json::to_value(g).ok())
        .collect()
}

impl From<SavedSync> for SettingsSync {
    fn from(saved: SavedSync) -> Self {
        let mut groups: Vec<Group> = saved
            .groups
            .into_iter()
            .chain(saved.encrypted_groups)
            .filter_map(|g| serde_json::from_value(g).ok())
            .collect();
        groups.sort_by_key(|g| Group::ALL.iter().position(|x| x == g));
        groups.dedup();
        Self {
            account: saved.account,
            groups,
            encrypted: saved.encrypted,
        }
    }
}

impl From<SettingsSync> for SavedSync {
    fn from(config: SettingsSync) -> Self {
        let mut groups = config.groups;
        groups.sort_by_key(|g| Group::ALL.iter().position(|x| x == g));
        groups.dedup();
        let (sealed, plain): (Vec<Group>, Vec<Group>) =
            groups.into_iter().partition(|g| g.sealed_only());
        let names = |groups: Vec<Group>| {
            groups
                .into_iter()
                .filter_map(|g| serde_json::to_value(g).ok())
                .collect()
        };
        Self {
            account: config.account,
            groups: names(plain),
            encrypted_groups: names(sealed),
            encrypted: config.encrypted,
        }
    }
}

impl Default for SettingsSync {
    fn default() -> Self {
        Self {
            account: String::new(),
            groups: plain_groups(),
            encrypted: false,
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
    /// The groups shared now: those chosen, the encrypted ones only while
    /// encryption is on.
    pub fn active(&self) -> Vec<Group> {
        self.groups
            .iter()
            .copied()
            .filter(|g| self.encrypted || !g.sealed_only())
            .collect()
    }
    /// The settings shared as settings in the list of `mode`.
    fn keys(&self, mode: Mode) -> Vec<&'static str> {
        self.active()
            .into_iter()
            .filter(|g| mode == Mode::Sealed || !g.sealed_only())
            .flat_map(|g| g.keys().iter().copied())
            .collect()
    }
    fn shares(&self, key: &str) -> bool {
        Group::of(key).is_some_and(|g| self.active().contains(&g))
    }
}

/// Which list settings are shared in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Plain,
    Sealed,
}

impl Mode {
    fn record(self) -> &'static str {
        match self {
            Self::Plain => RECORD,
            Self::Sealed => SEALED_RECORD,
        }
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

/// The groups this computer has joined, in the clear and sealed: its own
/// settings of a group not joined yet count as older than any shared.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Joined {
    #[serde(default)]
    plain: Vec<Group>,
    #[serde(default)]
    sealed: Vec<Group>,
}

impl Joined {
    fn of(&self, mode: Mode) -> &Vec<Group> {
        match mode {
            Mode::Plain => &self.plain,
            Mode::Sealed => &self.sealed,
        }
    }
    fn of_mut(&mut self, mode: Mode) -> &mut Vec<Group> {
        match mode {
            Mode::Plain => &mut self.plain,
            Mode::Sealed => &mut self.sealed,
        }
    }
}

/// The groups joined, written down the first time: a computer that shared
/// settings before groups were joined one by one (a record and no list of
/// them) had joined every group it shared.
fn ensure_joined(store: &Store, config: &SettingsSync) -> Joined {
    if let Some(joined) = store
        .preference(JOINED)
        .and_then(|j| serde_json::from_str(&j).ok())
    {
        return joined;
    }
    let joined = Joined {
        plain: if store.preference(RECORD).is_some() {
            config
                .groups
                .iter()
                .copied()
                .filter(|g| !g.sealed_only())
                .collect()
        } else {
            Vec::new()
        },
        sealed: Vec::new(),
    };
    if let Ok(json) = serde_json::to_string(&joined) {
        let _ = store.set_preference(JOINED, &json);
    }
    joined
}

fn save_joined(store: &Store, joined: &Joined) -> Result<()> {
    store.set_preference(JOINED, &serde_json::to_string(joined)?)
}

/// Why sharing stopped, and when.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Problem {
    problem: SyncProblem,
    at: i64,
}

fn read_problem(store: &Store) -> Option<Problem> {
    store
        .preference(PROBLEM)
        .and_then(|j| serde_json::from_str(&j).ok())
}

/// When settings of each group were last taken from another computer
/// (milliseconds, rising).
fn applied(store: &Store) -> BTreeMap<Group, i64> {
    store
        .preference(APPLIED)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

/// When settings of each group were last taken from another computer
/// (milliseconds): compared with what was read before, which to read
/// again.
pub fn applied_at(store: &Store) -> BTreeMap<Group, i64> {
    applied(store)
}

/// Notes that settings of `groups` were taken from another computer, so
/// the window (in this process or another) reads them again.
fn note_applied(store: &Store, groups: &[Group]) -> Result<()> {
    if groups.is_empty() {
        return Ok(());
    }
    let mut map = applied(store);
    let now = now_ms();
    for g in groups {
        let at = map.entry(*g).or_insert(0);
        *at = (*at + 1).max(now);
    }
    store.set_preference(APPLIED, &serde_json::to_string(&map)?)
}

fn state_key(account: &str) -> String {
    format!("settings_sync_synced:{account}")
}
fn sealed_state_key(account: &str) -> String {
    format!("settings_sync_sealed_synced:{account}")
}

fn read_record(store: &Store, key: &str) -> Option<Stamped<SyncedSetting>> {
    store
        .preference(key)
        .and_then(|j| serde_json::from_str(&j).ok())
}

/// Notes setting `key`'s value here (`current`) in `record`: a value
/// changed here (or set here, never shared) is stamped `stamp`. Returns
/// whether the record changed.
fn note_current(
    record: &mut Stamped<SyncedSetting>,
    key: &str,
    current: Option<String>,
    stamp: i64,
) -> bool {
    match record.entries.iter_mut().find(|e| e.key == key) {
        Some(e) if e.value == current => false,
        Some(e) => {
            e.value = current;
            e.changed = stamp;
            true
        }
        // Set here: shared. Never set anywhere: nothing to say.
        None if current.is_some() => {
            record.entries.push(SyncedSetting {
                key: key.to_owned(),
                value: current,
                changed: stamp,
            });
            true
        }
        None => false,
    }
}

/// Forgets settings cleared longer ago than `GONE_FOR_MS` (or before this
/// computer joined). Returns whether any were.
fn forget_old_removals(record: &mut Stamped<SyncedSetting>) -> bool {
    let oldest = now_ms() - GONE_FOR_MS;
    let before = record.entries.len();
    record
        .entries
        .retain(|e| e.value.is_some() || e.changed > oldest);
    before != record.entries.len()
}

/// Setting `key`'s value here as shared: as it is, or, for settings that
/// name accounts, by address (`portable`), carrying over what `recorded`
/// (the value last shared) says of accounts not here.
fn current_value(
    b: &Backend,
    key: &str,
    map: &std::cell::OnceCell<portable::AccountMap>,
    recorded: Option<&str>,
) -> Option<String> {
    let map = || map.get_or_init(|| portable::AccountMap::load(&b.store));
    let value = match key {
        crate::manage::workspaces::PREFERENCE => {
            portable::workspaces_value(&b.store, map(), recorded)
        }
        retention::PREFERENCE => portable::retention_value(&b.store, map(), recorded),
        crate::manage::junk::PREFERENCE => portable::junk_value(&b.store, map(), recorded),
        _ => b.store.preference(key),
    };
    value.filter(|v| v.len() <= MAX_VALUE)
}

/// Takes setting `key`'s shared value here. Returns whether anything
/// changed.
fn take_value(
    b: &Backend,
    key: &str,
    value: Option<&str>,
    map: &std::cell::OnceCell<portable::AccountMap>,
) -> Result<bool> {
    let map = || map.get_or_init(|| portable::AccountMap::load(&b.store));
    match key {
        crate::manage::workspaces::PREFERENCE => portable::take_workspaces(&b.store, map(), value),
        retention::PREFERENCE => portable::take_retention(&b.store, map(), value),
        crate::manage::junk::PREFERENCE => portable::take_junk(&b.store, map(), value),
        crate::manage::backend::relationships::PREFERENCE => b.take_shared_keep_in_touch(value),
        _ => {
            if b.store.preference(key).as_deref() == value {
                return Ok(false);
            }
            match value {
                Some(value) => b.store.set_preference(key, value)?,
                None => b.store.remove_preference(key)?,
            }
            Ok(true)
        }
    }
}

/// The settings here, as shared in the list of `mode`: the record, with
/// each setting changed here since stamped now (or, in a group not joined
/// yet, as older than any shared: 0, so another computer's win).
fn load_settings_list(b: &Backend, mode: Mode) -> Stamped<SyncedSetting> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let config = SettingsSync::load(&b.store);
    let joined = ensure_joined(&b.store, &config);
    let saved = read_record(&b.store, mode.record());
    let mut changed = saved.is_none();
    let mut record = match (saved, mode) {
        (Some(record), _) => record,
        // Encrypted from now on: what was shared in the clear, as it was.
        (None, Mode::Sealed) => {
            let mut record = read_record(&b.store, RECORD).unwrap_or_default();
            record
                .entries
                .retain(|e| Group::of(&e.key).is_some_and(|g| !g.sealed_only()));
            record.gone.clear();
            record
        }
        (None, Mode::Plain) => Stamped::default(),
    };
    let now = now_ms();
    let map = std::cell::OnceCell::new();
    for key in config.keys(mode) {
        let Some(group) = Group::of(key) else {
            continue;
        };
        let stamp = if joined.of(mode).contains(&group) {
            now
        } else {
            0
        };
        let recorded = record
            .entries
            .iter()
            .find(|e| e.key == key)
            .and_then(|e| e.value.clone());
        let current = current_value(b, key, &map, recorded.as_deref());
        changed |= note_current(&mut record, key, current, stamp);
    }
    if mode == Mode::Plain {
        // What is only shared sealed is never kept to be shared in the clear.
        let before = record.entries.len();
        record
            .entries
            .retain(|e| Group::of(&e.key).is_none_or(|g| !g.sealed_only()));
        changed |= before != record.entries.len();
        // Encryption turned off here: the marker set before goes.
        if let Some(at) = b
            .store
            .preference(UNSEALED_AT)
            .and_then(|v| v.parse::<i64>().ok())
        {
            match record.entries.iter_mut().find(|e| e.key == SEALED_MARKER) {
                Some(e) if e.value.is_none() && e.changed >= at => {}
                Some(e) => {
                    e.value = None;
                    e.changed = e.changed.max(at);
                    changed = true;
                }
                None => {
                    record.entries.push(SyncedSetting {
                        key: SEALED_MARKER.to_owned(),
                        value: None,
                        changed: at,
                    });
                    changed = true;
                }
            }
        }
    }
    record.normalize();
    if changed && let Ok(json) = serde_json::to_string(&record) {
        let _ = b.store.set_preference(mode.record(), &json);
    }
    record
}

/// Takes the merged settings: each shared setting of a chosen group whose
/// value differs here is set (or cleared); the record keeps every entry,
/// those of groups not chosen too, for the other computers (but, in the
/// clear, never those only shared sealed).
fn store_settings_list(b: &Backend, mode: Mode, merged: &Stamped<SyncedSetting>) -> Result<()> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let config = SettingsSync::load(&b.store);
    let map = std::cell::OnceCell::new();
    let mut touched: Vec<Group> = Vec::new();
    for e in &merged.entries {
        let Some(group) = Group::of(&e.key) else {
            continue;
        };
        if !config.shares(&e.key)
            || (mode == Mode::Plain && group.sealed_only())
            || e.value.as_ref().is_some_and(|v| v.len() > MAX_VALUE)
        {
            continue;
        }
        if take_value(b, &e.key, e.value.as_deref(), &map)? && !touched.contains(&group) {
            touched.push(group);
        }
    }
    // Every entry is kept, those this version doesn't share too (a newer
    // Picacho's), so the record stays what the server has and isn't
    // shared again for differing; within bounds, whatever the server sent.
    let mut record = merged.clone();
    record.entries.retain(|e| {
        e.key.len() <= MAX_KEY
            && e.value.as_ref().is_none_or(|v| v.len() <= MAX_VALUE)
            && (mode == Mode::Sealed || Group::of(&e.key).is_none_or(|g| !g.sealed_only()))
    });
    record.entries.truncate(MAX_ENTRIES);
    record.gone.truncate(MAX_ENTRIES);
    b.store
        .set_preference(mode.record(), &serde_json::to_string(&record)?)?;
    note_applied(&b.store, &touched)
}

fn load_settings(b: &Backend, _account: &str) -> Stamped<SyncedSetting> {
    load_settings_list(b, Mode::Plain)
}
fn store_settings(b: &Backend, _account: &str, merged: &Stamped<SyncedSetting>) -> Result<()> {
    store_settings_list(b, Mode::Plain, merged)
}
fn load_sealed(b: &Backend, _account: &str) -> Stamped<SyncedSetting> {
    load_settings_list(b, Mode::Sealed)
}
fn store_sealed(b: &Backend, _account: &str, merged: &Stamped<SyncedSetting>) -> Result<()> {
    store_settings_list(b, Mode::Sealed, merged)
}

/// The list in the clear says another computer encrypts the settings
/// (since encryption was last turned off here): nothing is shared in the
/// clear until this computer has the passphrase.
fn check_plain(b: &Backend, theirs: &Stamped<SyncedSetting>) -> Result<()> {
    let unsealed = b
        .store
        .preference(UNSEALED_AT)
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    if theirs
        .entries
        .iter()
        .any(|e| e.key == SEALED_MARKER && e.value.is_some() && e.changed > unsealed)
    {
        bail!(SyncProblem::NeedsPassphrase);
    }
    Ok(())
}

/// Seals a list with this computer's key.
fn seal_list(b: &Backend, list: &str, json: &str) -> Result<String> {
    let keys = seal::keys(&b.store)?;
    let Some(key) = keys.current else {
        bail!(SyncProblem::NeedsPassphrase);
    };
    seal::seal(&key, list, json)
}
/// Opens a sealed list with this computer's keys.
fn open_list(b: &Backend, list: &str, text: &str) -> Result<Opened> {
    let keys = seal::keys(&b.store)?;
    seal::open(&keys, list, text)
}

static CODEC: Codec = Codec {
    seal: seal_list,
    open: open_list,
};

/// The settings, as they're shared in the clear (`shared`).
pub(crate) static SETTINGS_LIST: ListKind<SyncedSetting> = ListKind {
    note: NOTE,
    entry: ENTRY,
    gone_entry: None,
    state_key,
    load: load_settings,
    store: store_settings,
    guard: &MERGING,
    always_lock: false,
    codec: None,
    check: Some(check_plain),
    every: shared::SYNC_EVERY,
};

/// The settings, as they're shared encrypted (`shared`).
pub(crate) static SEALED_SETTINGS_LIST: ListKind<SyncedSetting> = ListKind {
    note: SEALED_NOTE,
    entry: SEALED_ENTRY,
    gone_entry: None,
    state_key: sealed_state_key,
    load: load_sealed,
    store: store_sealed,
    guard: &SEALED_MERGING,
    always_lock: false,
    codec: Some(&CODEC),
    check: None,
    every: shared::SYNC_EVERY,
};

/// How sharing the settings last went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncStatus {
    /// When it was last tried (seconds since the epoch), 0 if never.
    pub at: i64,
    /// Whether the server holds the settings.
    pub remote: bool,
    /// Shared encrypted.
    pub encrypted: bool,
    /// Why sharing stopped, if it did.
    pub problem: Option<SyncProblem>,
}

impl Backend {
    /// Whether settings are shared, and how.
    pub fn settings_sync(&self) -> SettingsSync {
        SettingsSync::load(&self.store)
    }

    fn save_settings_sync(&self, config: &SettingsSync) -> Result<()> {
        self.store
            .set_preference(PREFERENCE, &serde_json::to_string(config)?)
    }

    /// Forgets what was shared encrypted through `account` (the records,
    /// the groups joined sealed, when each list was shared).
    fn forget_sealed_lists(&self, account: &str) -> Result<()> {
        for key in [
            SEALED_RECORD,
            learning::AI_RECORD,
            learning::JUNK_RECORD,
            RETIRED,
        ] {
            self.store.remove_preference(key)?;
        }
        if !account.is_empty() {
            self.store.remove_preference(&sealed_state_key(account))?;
            self.store
                .remove_preference(&notebooks::state_key(account))?;
            for key in learning::state_keys(account) {
                self.store.remove_preference(&key)?;
            }
        }
        let config = self.settings_sync();
        let mut joined = ensure_joined(&self.store, &config);
        joined.sealed.clear();
        save_joined(&self.store, &joined)
    }

    /// Shares settings through account `account` (empty: stops sharing),
    /// the groups in `groups` (those only shared encrypted, only while
    /// encryption is on). Choosing another account starts again from what
    /// its server keeps, and asks for the passphrase again (it's salted
    /// with the account's address).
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
        let mut groups: Vec<Group> = groups.to_vec();
        groups.sort_by_key(|g| Group::ALL.iter().position(|x| x == g));
        groups.dedup();
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if before.account != account {
            // A new place to share with: this computer joins it afresh.
            for key in [RECORD, JOINED, PROBLEM, UNSEALED_AT] {
                self.store.remove_preference(key)?;
            }
            if !before.account.is_empty() {
                self.store.remove_preference(&state_key(&before.account))?;
            }
            self.forget_sealed_lists(&before.account)?;
            seal::forget_keys(&self.store)?;
        } else {
            // A group no longer shared is joined afresh if chosen again.
            let mut joined = ensure_joined(&self.store, &before);
            joined.plain.retain(|g| groups.contains(g));
            joined.sealed.retain(|g| groups.contains(g));
            save_joined(&self.store, &joined)?;
        }
        let config = SettingsSync {
            account: account.to_owned(),
            groups,
            encrypted: before.encrypted && !account.is_empty(),
        };
        self.save_settings_sync(&config)
    }

    /// Encrypts settings sync with `passphrase` (the same on each
    /// computer), or changes the passphrase: lists sealed with the one
    /// before are read once more and written again with the new one.
    /// Takes a moment (the key is derived slowly, as it should be): not on
    /// the window's thread.
    pub fn set_settings_sync_passphrase(&self, passphrase: &str) -> Result<()> {
        let mut config = self.settings_sync();
        ensure!(config.on(), t!("manage-settings-sync-choose-account-first"));
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == config.account)
            .context(t!("manage-settings-sync-no-account"))?;
        let key = seal::derive(passphrase, &a.email)?;
        let mut keys = seal::keys(&self.store)?;
        if keys.current.as_ref().is_none_or(|k| k.id() != key.id()) {
            keys.previous = keys.current.take().or(keys.previous);
            keys.current = Some(key);
            seal::save_keys(&self.store, &keys)?;
        }
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if !config.encrypted {
            // Encrypted from now on: the sealed lists start from what was
            // shared in the clear, the groups joined there joined.
            self.forget_sealed_lists(&config.account)?;
            let mut joined = ensure_joined(&self.store, &config);
            joined.sealed = joined.plain.clone();
            save_joined(&self.store, &joined)?;
            self.store.remove_preference(UNSEALED_AT)?;
            config.encrypted = true;
            self.save_settings_sync(&config)?;
        }
        self.store.remove_preference(PROBLEM)
    }

    /// Stops encrypting settings sync here: the passphrase's keys are
    /// forgotten, the groups only shared encrypted stop, and the others
    /// are shared in the clear again (taking the marker away).
    pub fn turn_off_settings_sync_encryption(&self) -> Result<()> {
        let mut config = self.settings_sync();
        seal::forget_keys(&self.store)?;
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        self.forget_sealed_lists(&config.account)?;
        self.store.remove_preference(PROBLEM)?;
        if config.encrypted {
            self.store
                .set_preference(UNSEALED_AT, &now_ms().to_string())?;
            config.encrypted = false;
            self.save_settings_sync(&config)?;
        }
        Ok(())
    }

    /// Shares the settings with the chosen account's server, merging in
    /// what other computers changed there: when it's time, or now with
    /// `force`. Returns whether settings here changed. Does nothing while
    /// sharing is off.
    pub fn sync_settings(&self, force: bool) -> Result<bool> {
        Ok(!self.sync_settings_report(force)?.is_empty())
    }

    /// As `sync_settings`, returning the groups whose settings here
    /// changed. Sharing that can't go on (`SyncProblem`) is noted for
    /// Settings (`settings_sync_status`), not returned as an error, and
    /// tried again by itself only after `PROBLEM_WAIT`.
    pub fn sync_settings_report(&self, force: bool) -> Result<Vec<Group>> {
        let config = self.settings_sync();
        if !config.on() {
            return Ok(Vec::new());
        }
        let Some(a) = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == config.account)
        else {
            return Ok(Vec::new());
        };
        let now = chrono::Utc::now().timestamp();
        if !force
            && read_problem(&self.store).is_some_and(|p| (0..PROBLEM_WAIT).contains(&(now - p.at)))
        {
            return Ok(Vec::new());
        }
        let before = applied(&self.store);
        let result = if config.encrypted {
            self.sync_sealed(&a, &config, force)
        } else {
            self.sync_plain(&a, &config, force)
        };
        match result {
            Ok(()) => {
                if self.store.preference(PROBLEM).is_some() {
                    self.store.remove_preference(PROBLEM)?;
                }
            }
            Err(e) => match seal::problem_of(&e) {
                Some(problem) => {
                    self.store.set_preference(
                        PROBLEM,
                        &serde_json::to_string(&Problem { problem, at: now })?,
                    )?;
                }
                None => return Err(e),
            },
        }
        let after = applied(&self.store);
        Ok(Group::ALL
            .into_iter()
            .filter(|g| after.get(g) != before.get(g))
            .collect())
    }

    /// Shares a list of groups that are joined (`Joined`): at once while a
    /// group isn't, and once it's done, what this computer had that the
    /// others didn't share is its own from then on, newer than anything
    /// shared before.
    #[allow(clippy::too_many_arguments)]
    fn sync_joining(
        &self,
        a: &Account,
        kind: &ListKind<SyncedSetting>,
        mode: Mode,
        record_key: &str,
        joinable: &[Group],
        group_of: fn(&str) -> Option<Group>,
        force: bool,
    ) -> Result<ListOutcome> {
        let config = self.settings_sync();
        let joined = ensure_joined(&self.store, &config);
        let unjoined: Vec<Group> = joinable
            .iter()
            .copied()
            .filter(|g| !joined.of(mode).contains(g))
            .collect();
        let out = self.sync_list_outcome(a, kind, force || !unjoined.is_empty())?;
        if !out.ran || unjoined.is_empty() {
            return Ok(out);
        }
        let restamped = {
            let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let mut joined = ensure_joined(&self.store, &config);
            for g in &unjoined {
                if !joined.of(mode).contains(g) {
                    joined.of_mut(mode).push(*g);
                }
            }
            save_joined(&self.store, &joined)?;
            let mut restamped = false;
            if let Some(mut record) = read_record(&self.store, record_key) {
                let now = now_ms();
                for e in &mut record.entries {
                    if e.changed == 0 && group_of(&e.key).is_some_and(|g| unjoined.contains(&g)) {
                        e.changed = now;
                        restamped = true;
                    }
                }
                if restamped {
                    self.store
                        .set_preference(record_key, &serde_json::to_string(&record)?)?;
                }
            }
            restamped
        };
        if restamped {
            self.sync_list_outcome(a, kind, true)?;
        }
        Ok(out)
    }

    fn sync_plain(&self, a: &Account, config: &SettingsSync, force: bool) -> Result<()> {
        let joinable = config.active();
        self.sync_joining(
            a,
            &SETTINGS_LIST,
            Mode::Plain,
            RECORD,
            &joinable,
            Group::of,
            force,
        )?;
        Ok(())
    }

    fn sync_sealed(&self, a: &Account, config: &SettingsSync, force: bool) -> Result<()> {
        if seal::keys(&self.store)?.current.is_none() {
            bail!(SyncProblem::NeedsPassphrase);
        }
        let active = config.active();
        let settings: Vec<Group> = active
            .iter()
            .copied()
            .filter(|g| !matches!(g, Group::LocalAi | Group::Notebooks))
            .collect();
        self.sync_joining(
            a,
            &SEALED_SETTINGS_LIST,
            Mode::Sealed,
            SEALED_RECORD,
            &settings,
            Group::of,
            force,
        )?;
        if active.contains(&Group::LocalAi) {
            self.sync_joining(
                a,
                &learning::AI_LIST,
                Mode::Sealed,
                learning::AI_RECORD,
                &[Group::LocalAi],
                learning::ai_group,
                force,
            )?;
        }
        if active.contains(&Group::Junk)
            && self.sync_list_outcome(a, &learning::JUNK_LIST, force)?.ran
        {
            learning::apply_lessons(self)?;
        }
        if active.contains(&Group::Notebooks) {
            let out = self.sync_list_outcome(a, &notebooks::NOTEBOOKS_LIST, force)?;
            // What was taken changed the list here past what was written (a
            // notebook kept, or made again, for a note in it): written now,
            // rather than at the next look.
            if out.changed
                && self.list_state_of(notebooks::state_key(&a.id)).shared
                    != notebooks::load(self, &a.id).fingerprint()
            {
                self.sync_list_outcome(a, &notebooks::NOTEBOOKS_LIST, true)?;
            }
        }
        if self.store.preference(RETIRED).as_deref() != Some(a.id.as_str())
            && self.retire_plain_settings(a)?
        {
            self.store.set_preference(RETIRED, &a.id)?;
        }
        Ok(())
    }

    /// Replaces the settings shared in the clear with the marker saying
    /// they're encrypted now: nothing of them is left readable on the
    /// server, and other computers stop sharing in the clear. Returns
    /// whether it was done (not: the account was busy).
    fn retire_plain_settings(&self, a: &Account) -> Result<bool> {
        if !Self::shares_lists(a) {
            return Ok(false);
        }
        let lock = self.account_lock(&a.id);
        let _operation = if a.imap() || a.provider == Provider::Proton {
            match lock.try_lock() {
                Ok(guard) => Some(guard),
                Err(_) => return Ok(false),
            }
        } else {
            None
        };
        let marker = Stamped {
            entries: vec![SyncedSetting {
                key: SEALED_MARKER.to_owned(),
                value: Some("1".to_owned()),
                changed: now_ms(),
            }],
            gone: Vec::new(),
        };
        let json = serde_json::to_string(&marker)?;
        let metadata = a.imap() && self.with_imap(a, |c| Ok(c.extensions()?.metadata))?;
        let notes = if metadata {
            let old = self.with_imap(a, |c| shared::read_metadata_value(c, &SETTINGS_LIST))?;
            self.with_imap(a, |c| c.set_metadata("INBOX", ENTRY, Some(&json)))?;
            if old.as_deref().is_some_and(shared::is_pointer) {
                self.read_notes(a, NOTE)?.unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            self.read_notes(a, NOTE)?.unwrap_or_default()
        };
        if !metadata || !notes.is_empty() {
            let ids: Vec<String> = notes.into_iter().map(|(id, _)| id).collect();
            self.write_note(a, NOTE, &json, &ids)?;
        }
        // What this computer shared in the clear is the marker now.
        self.store.remove_preference(&state_key(&a.id))?;
        Ok(true)
    }

    fn list_state_of(&self, key: String) -> SyncState {
        self.store
            .preference(&key)
            .and_then(|s| serde_json::from_str::<SyncState>(&s).ok())
            .unwrap_or_default()
    }

    /// How sharing settings last went with the chosen account.
    pub fn settings_sync_status(&self) -> SyncStatus {
        let config = self.settings_sync();
        if !config.on() {
            return SyncStatus::default();
        }
        let s = if config.encrypted {
            self.list_state_of(sealed_state_key(&config.account))
        } else {
            self.list_state_of(state_key(&config.account))
        };
        SyncStatus {
            at: s.at,
            remote: s.remote,
            encrypted: config.encrypted,
            problem: read_problem(&self.store).map(|p| p.problem),
        }
    }
}

#[cfg(test)]
#[path = "settings_sync_tests.rs"]
mod tests;
