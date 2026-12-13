//! Backups of Picacho's settings and accounts, to move them to another
//! computer or profile, or keep them safe: one `.picacho-backup` file.
//!
//! A backup holds the app's settings (`settings.json`), the preferences
//! kept in the database that are choices and lists rather than caches
//! (rules, signatures, saved searches, contacts and events kept here,
//! workspaces…), the accounts' settings, and optionally their passwords and
//! tokens and the other keychain entries Picacho keeps (OpenPGP and S/MIME
//! keys, calendar and address book passwords, forwarding services'
//! tokens), the keyboard shortcuts and the custom themes. Mail is not in
//! it: it comes back from the servers.
//!
//! The file is JSON (`Envelope`), or, sealed with a passphrase, the
//! contents' JSON sealed as archives are (`profile_archive::SealWriter`,
//! `Sealed::Backup`: Argon2id, then AES-256-GCM a chunk at a time, the
//! parameters bounded as for Pinal Mail's keys, `crypto::argon2`); it must
//! be sealed when credentials are in it. Either way it's written and read
//! as a stream, the lists kept a row an item (contacts, events, tasks)
//! read from the store an item at a time as they're written, so a large
//! address book is never held whole, nor copied, to be backed up. Reading a backup is careful with what it is given: its size is
//! bounded, and only the keychain entries Picacho itself writes may be
//! restored from it.
//!
//! Restoring adds the backup's accounts that aren't here yet (one already
//! here, by its id or its address and kind, is kept as it is, and the
//! backup's preferences about it follow it), then sets its settings and
//! preferences over those here.
use super::*;
use crate::manage::crypto::KdfParams;
use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Full archives of the profile: all mail, calendars, contacts and notes.
#[path = "profile_archive.rs"]
pub mod profile_archive;
/// Backups made on their own, daily or weekly.
#[path = "backup_schedule.rs"]
pub mod schedule;

/// A backup file's extension.
pub const EXTENSION: &str = "picacho-backup";
/// What the file says it is.
const FORMAT: &str = "picacho-backup";
/// The format's version; later versions' files are refused.
const VERSION: u32 = 2;
/// The largest backup read.
const MAX_FILE: u64 = 256 * 1024 * 1024;
/// The largest theme file, and the most themes, taken.
const MAX_THEME: u64 = 1024 * 1024;
const MAX_THEMES: usize = 200;
/// The largest shortcuts file taken.
const MAX_SHORTCUTS: u64 = 1024 * 1024;
/// The most accounts a backup may restore.
const MAX_ACCOUNTS: usize = 500;
/// The shortest passphrase a backup is sealed with.
pub const MIN_PASSPHRASE: usize = 8;
/// The key's derivation: Argon2id with 64 MiB and three passes, the floor
/// `crypto::argon2` accepts.
const KDF_MEMORY_KIB: u32 = 64 * 1024;
const KDF_ITERATIONS: u32 = 3;
const KDF_PARALLELISM: u32 = 1;

/// Database preferences that are this computer's caches and states, not
/// choices: left out of backups, and never restored from one. By prefix.
const NOT_BACKED_UP: &[&str] = &[
    // Each account's synchronization: folders, server states, queues.
    "folders:",
    "pop_erased:",
    "pop_downloaded:",
    "offline_changes",
    "offline_problems:",
    "folder_layout:",
    "filters_meta:",
    "draft_removals:",
    "traffic:",
    "jmap_submissions:",
    "jmap_state:",
    "jmap_push_installation",
    // Each account's push subscription (its endpoint, server id, token) and
    // iOS's APNs token and relay endpoints: this device's.
    "jmap_push:",
    "graph_push:",
    "tuta_push:",
    "apns_",
    // The desktop's UnifiedPush distributor registered with, and whether
    // Picacho was quit (so pushes don't start it): this computer's.
    "unified_push_",
    "relay_offer:",
    "imap_acl:",
    // When lists were last shared with the server (each computer's own).
    "follow_ups_synced:",
    "snoozed_synced:",
    "settings_sync",
    // Developer Settings: Config's values are in this computer's keychain,
    // and a backup restored mustn't redirect sign-ins; the phone preview is
    // this computer's.
    "developer_",
    // Calendars' and address books' synchronization.
    "calendar_synced",
    "calendar_jmap_state",
    "calendar_feed_state",
    "calendar_feed_tried",
    "calendar_task_state",
    "calendar_reminded",
    // Locks held on events being edited (their tokens): this computer's.
    "calendar_held_locks",
    "contacts_synced",
    // Housekeeping done once, or now and then.
    "compact_after",
    "first_heard_fill",
    "sources_moved",
    "previews_cleaned",
    "subscriptions_backfilled",
    // Fetched again: senders' logos.
    "bimi_logos",
    "bimi_marks",
    // The app lock is this computer's (its biometrics, its tries).
    "app_lock",
    // The commands rules may run here: a backup's rules ask again.
    "rule_commands",
    // The extensions allowed here (each installed on this computer alone).
    "rule_extensions",
    // Plugins are installed on this device alone: what's allowed, their
    // settings and what they keep stay with them.
    "plugins_allowed",
    "plugin_settings:",
    "plugin_storage:",
    // What programs on this computer (the command line, AI agents over
    // MCP) may do: a backup restored mustn't open it to them.
    "automation",
    "hide_contents",
    // Where this computer keeps mail sources (`maildir`), and its Local
    // Folders (a path on this computer).
    "maildir",
    "local_folders",
    // Widgets' and the window's states.
    "widget",
    // Scheduled backups: where this computer keeps them, and how they went.
    "backup_schedule",
    "open_tabs",
    "last_place",
    "system_search",
    // The CalDAV/CardDAV server for apps on this device: its apps' passwords
    // (in this computer's keychain), what it serves and the names apps
    // gave items. A backup restored mustn't open it to anything.
    "dav_server",
    // Proton Drive's tasks as last read: read again.
    "calendar_drive_tasks_kept",
    // What this phone shows in its own apps (`android_bridge`).
    "android_bridge",
    // What this iPhone shows in its own apps, and the copies there
    // (`ios_bridge`).
    "ios_bridge",
];

/// What a backup holds.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Contents {
    /// The app's settings (`settings_file::SETTINGS`).
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    /// The database's preferences, but for `NOT_BACKED_UP`.
    #[serde(default)]
    pub preferences: BTreeMap<String, String>,
    #[serde(default)]
    pub accounts: Vec<Account>,
    /// Keychain entries, by name (`credential_names`).
    #[serde(default)]
    pub credentials: BTreeMap<String, String>,
    /// `shortcuts.txt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcuts: Option<String>,
    /// The custom themes, by file name.
    #[serde(default)]
    pub themes: BTreeMap<String, String>,
    /// Preferences kept a row an item (contacts, events, tasks), left out
    /// of `preferences` by `collect`: read from the store an item at a
    /// time as the backup is written (`write_to`), which writes them among
    /// the preferences. Never read from a file.
    #[serde(skip)]
    pub lists: Vec<String>,
}

impl Contents {
    /// Whether it holds preference `key`, read already or to be read.
    #[cfg(test)]
    pub fn has_preference(&self, key: &str) -> bool {
        self.preferences.contains_key(key) || self.lists.iter().any(|k| k == key)
    }
}

impl Drop for Contents {
    fn drop(&mut self) {
        use zeroize::Zeroize as _;
        for value in self.credentials.values_mut() {
            value.zeroize();
        }
    }
}

/// The file as written, unsealed. (Sealed, it's the contents alone,
/// sealed: `profile_archive::Sealed::Backup`.)
#[derive(Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    /// The Picacho that made it.
    #[serde(default)]
    app_version: String,
    #[serde(default)]
    contents: Contents,
}

/// `Envelope` as `write_to` writes it.
#[derive(Serialize)]
struct EnvelopeOut<'a> {
    format: &'a str,
    version: u32,
    /// When it was made (seconds since the epoch).
    created: i64,
    app_version: &'a str,
    contents: ContentsOut<'a>,
}

/// `Contents` as `write_to` writes it: borrowed, its `lists` read from the
/// store as they're written, among the preferences.
#[derive(Serialize)]
struct ContentsOut<'a> {
    settings: &'a BTreeMap<String, String>,
    preferences: PreferencesOut<'a>,
    accounts: &'a [Account],
    credentials: &'a BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    shortcuts: Option<&'a String>,
    themes: &'a BTreeMap<String, String>,
}

/// The preferences, then the lists read from the store.
struct PreferencesOut<'a> {
    values: &'a BTreeMap<String, String>,
    lists: &'a [String],
    store: Option<&'a Store>,
    /// Why reading a list failed, kept to be told: serializing can only
    /// say that it did.
    failed: &'a std::cell::RefCell<Option<anyhow::Error>>,
}

impl Serialize for PreferencesOut<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{Error as _, SerializeMap as _};
        let mut map = s.serialize_map(Some(self.values.len() + self.lists.len()))?;
        for (key, value) in self.values {
            map.serialize_entry(key, value)?;
        }
        if !self.lists.is_empty() {
            let store = self
                .store
                .ok_or_else(|| S::Error::custom("lists to read, but no store"))?;
            for key in self.lists {
                map.serialize_entry(
                    key,
                    &ListText {
                        store,
                        key,
                        failed: self.failed,
                    },
                )?;
            }
        }
        map.end()
    }
}

/// A list preference kept a row an item, as the text `Store::preference`
/// gives (a JSON list), written an item at a time as it's read.
struct ListText<'a> {
    store: &'a Store,
    key: &'a str,
    failed: &'a std::cell::RefCell<Option<anyhow::Error>>,
}

impl Serialize for ListText<'_> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl std::fmt::Display for ListText<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        // No longer kept as rows (changed since it was collected): as it
        // is now.
        if !self.store.kept_as_rows(self.key) {
            let now = self.store.preference(self.key);
            return f.write_str(now.as_deref().unwrap_or("[]"));
        }
        f.write_char('[')?;
        let mut first = true;
        let read = self.store.each_record_item(self.key, |item| {
            if !std::mem::take(&mut first) {
                f.write_char(',')
                    .map_err(|_| anyhow::anyhow!("couldn't write"))?;
            }
            f.write_str(item)
                .map_err(|_| anyhow::anyhow!("couldn't write"))?;
            Ok(())
        });
        match read {
            // (Gone in the moment between: empty.)
            Ok(_) => f.write_char(']'),
            Err(e) => {
                *self.failed.borrow_mut() = Some(e);
                Err(std::fmt::Error)
            }
        }
    }
}

/// Files outside the data directory a backup takes: the shortcuts file and
/// the themes folder (Picacho's settings folder's, `display` knows where).
#[derive(Clone, Debug, Default)]
pub struct ExtraFiles {
    pub shortcuts: Option<PathBuf>,
    pub themes: Option<PathBuf>,
}

/// How a backup is made.
#[derive(Default)]
pub struct ExportOptions {
    /// Seals the contents; required with `credentials`.
    pub passphrase: Option<Zeroizing<String>>,
    /// Takes the passwords, tokens and keys from the keychain.
    pub credentials: bool,
}

/// What a backup restores.
#[derive(Clone, Copy, Debug)]
pub struct ImportOptions {
    pub settings: bool,
    pub accounts: bool,
    pub credentials: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            settings: true,
            accounts: true,
            credentials: true,
        }
    }
}

/// What a backup holds or restored, in numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub accounts: usize,
    /// Accounts left as they were, being here already.
    pub accounts_kept: usize,
    pub settings: usize,
    pub credentials: usize,
    pub themes: usize,
    pub shortcuts: bool,
    pub sealed: bool,
}

impl Summary {
    /// A notice for the user.
    pub fn notice(&self, exported: bool) -> String {
        let mut text = if exported {
            t!(
                "manage-backup-exported",
                accounts = self.accounts,
                settings = self.settings
            )
        } else {
            t!(
                "manage-backup-imported",
                accounts = self.accounts,
                settings = self.settings
            )
        };
        if self.credentials > 0 {
            text = crate::i18n::sentences(
                &text,
                &t!("manage-backup-with-credentials", count = self.credentials),
            );
        }
        if self.accounts_kept > 0 {
            text = crate::i18n::sentences(
                &text,
                &t!("manage-backup-accounts-kept", count = self.accounts_kept),
            );
        }
        text
    }
}

/// Whether a database preference is a backup's.
fn backed_up(key: &str) -> bool {
    !NOT_BACKED_UP.iter().any(|prefix| key.starts_with(prefix))
}

/// The keychain entries a backup may hold for `accounts`: each account's
/// sign-in, the OpenPGP and S/MIME keys, large attachments' storage, each
/// calendar's and address book's password, and each forwarding service's
/// token.
fn credential_names(store: &Store, accounts: &[Account]) -> Vec<String> {
    use super::pim_sources::{Pim, key_in, source_ids};
    let mut names: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
    names.extend(FIXED_CREDENTIALS.iter().map(|n| (*n).to_owned()));
    for id in source_ids(store, Pim::Calendar) {
        names.push(key_in(CALENDAR_PASSWORD, &id));
    }
    for id in source_ids(store, Pim::Contacts) {
        names.push(key_in(CONTACTS_PASSWORD, &id));
    }
    if let Some(list) = store
        .preference("forwarding")
        .and_then(|j| serde_json::from_str::<serde_json::Value>(&j).ok())
    {
        let items = match &list {
            serde_json::Value::Array(items) => items.clone(),
            serde_json::Value::Object(o) => o
                .get("accounts")
                .and_then(|a| a.as_array())
                .cloned()
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        for item in items {
            if let Some(id) = item.get("id").and_then(|i| i.as_str()) {
                names.push(format!("{FORWARDING_PREFIX}{id}"));
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

/// Keychain entries of Picacho's own with fixed names.
const FIXED_CREDENTIALS: &[&str] = &["openpgp:keyring", "smime:certificates", "cloud-storage"];
const CALENDAR_PASSWORD: &str = "calendar:caldav";
const CONTACTS_PASSWORD: &str = "contacts:carddav";
const FORWARDING_PREFIX: &str = "forwarding:";

/// Whether a backup may restore the keychain entry `name`: one Picacho
/// writes, for an account the backup brings. Never another (the database's
/// key, another app's entry).
fn restorable(name: &str, accounts: &[String]) -> bool {
    let pim = |base: &str| {
        name == base
            || name
                .strip_prefix(base)
                .and_then(|r| r.strip_prefix('@'))
                .is_some_and(|id| {
                    !id.is_empty()
                        && id.len() <= 64
                        && id.bytes().all(|b| b.is_ascii_alphanumeric())
                })
    };
    accounts.iter().any(|a| a == name)
        || FIXED_CREDENTIALS.contains(&name)
        || pim(CALENDAR_PASSWORD)
        || pim(CONTACTS_PASSWORD)
        || name.strip_prefix(FORWARDING_PREFIX).is_some_and(|id| {
            !id.is_empty()
                && id.len() <= 128
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        })
}

/// A theme file's name a backup may write: letters, digits, `-` and `_`,
/// then `.json`.
fn theme_name_ok(name: &str) -> bool {
    name.strip_suffix(".json").is_some_and(|stem| {
        !stem.is_empty()
            && stem.len() <= 64
            && stem
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

/// An account's id a backup may bring: not empty, one line, not long.
fn account_id_ok(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= 200 && !id.chars().any(char::is_control)
}

/// Reads what `store` would put in a backup (`credentials` from the
/// keychain through `read_secret`, so tests can give their own).
pub fn collect(
    store: &Store,
    files: &ExtraFiles,
    credentials: bool,
    read_secret: impl Fn(&str) -> Result<Option<String>>,
) -> Result<Contents> {
    let mut contents = Contents::default();
    for key in super::super::settings_file::SETTINGS {
        if let Some(value) = store.preference(key) {
            contents.settings.insert((*key).to_owned(), value);
        }
    }
    for key in store.database_preference_keys()? {
        if !backed_up(&key) {
            continue;
        }
        // A list kept a row an item (a whole address book) is read as the
        // backup is written, an item at a time.
        if store.kept_as_rows(&key) {
            contents.lists.push(key);
        } else if let Some(value) = store.preference(&key) {
            contents.preferences.insert(key, value);
        }
    }
    contents.accounts = store.accounts()?;
    if credentials {
        for name in credential_names(store, &contents.accounts) {
            // An entry that can't be read (a locked keychain) fails the
            // backup rather than leaving it out unseen.
            if let Some(text) = read_secret(&name)? {
                contents.credentials.insert(name, text);
            }
        }
    }
    if let Some(path) = &files.shortcuts
        && let Ok(meta) = std::fs::metadata(path)
        && meta.is_file()
        && meta.len() <= MAX_SHORTCUTS
    {
        contents.shortcuts = std::fs::read_to_string(path).ok();
    }
    if let Some(dir) = &files.themes
        && let Ok(entries) = std::fs::read_dir(dir)
    {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let small = entry
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_THEME);
            if !theme_name_ok(&name) || !small || contents.themes.len() >= MAX_THEMES {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                contents.themes.insert(name, text);
            }
        }
    }
    Ok(contents)
}

/// The key for `passphrase` with `kdf`'s settings and salt.
fn derive(passphrase: &str, kdf: &KdfParams) -> Result<Zeroizing<[u8; 32]>> {
    let salt = base64::engine::general_purpose::STANDARD
        .decode(&kdf.salt)
        .map_err(|_| anyhow::anyhow!(t!("manage-backup-damaged")))?;
    ensure!((16..=64).contains(&salt.len()), t!("manage-backup-damaged"));
    crate::manage::crypto::argon2(passphrase, &salt, kdf)
}

/// The key derivation's settings for something sealed now, with a new salt.
fn new_kdf() -> KdfParams {
    let salt: [u8; 16] = rand::random();
    KdfParams {
        alg: "argon2id".into(),
        memory_kib: KDF_MEMORY_KIB,
        iterations: KDF_ITERATIONS,
        parallelism: KDF_PARALLELISM,
        salt: base64::engine::general_purpose::STANDARD.encode(salt),
    }
}

/// Writes `contents` as a backup file into `out`, as it's made, sealed
/// with `passphrase` if given; its `lists` read from `store` an item at a
/// time as they're written.
pub fn write_to(
    contents: &Contents,
    store: Option<&Store>,
    passphrase: Option<&str>,
    out: &mut dyn std::io::Write,
) -> Result<()> {
    if !contents.credentials.is_empty() {
        ensure!(
            passphrase.is_some(),
            t!("manage-backup-credentials-need-passphrase")
        );
    }
    let failed = std::cell::RefCell::new(None);
    let body = ContentsOut {
        settings: &contents.settings,
        preferences: PreferencesOut {
            values: &contents.preferences,
            lists: &contents.lists,
            store,
            failed: &failed,
        },
        accounts: &contents.accounts,
        credentials: &contents.credentials,
        shortcuts: contents.shortcuts.as_ref(),
        themes: &contents.themes,
    };
    // A list that couldn't be read says why, rather than serde's "an
    // error".
    let told = |e: serde_json::Error| -> anyhow::Error {
        failed.borrow_mut().take().unwrap_or_else(|| e.into())
    };
    match passphrase {
        Some(passphrase) => {
            let mut sealed = profile_archive::SealWriter::sealing(
                out,
                passphrase,
                profile_archive::Sealed::Backup,
            )?;
            serde_json::to_writer(&mut sealed, &body).map_err(told)?;
            sealed.finish()?;
        }
        None => {
            let envelope = EnvelopeOut {
                format: FORMAT,
                version: VERSION,
                created: chrono::Utc::now().timestamp(),
                app_version: env!("CARGO_PKG_VERSION"),
                contents: body,
            };
            serde_json::to_writer_pretty(&mut *out, &envelope).map_err(told)?;
            out.write_all(b"\n")?;
        }
    }
    Ok(())
}

/// `write_to`, into memory.
#[cfg(test)]
pub fn write(contents: &Contents, passphrase: Option<&str>) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    write_to(contents, None, passphrase, &mut out)?;
    Ok(out)
}

/// Whether a backup starting with `head` (its first bytes, at least 16
/// where it has them) is sealed with a passphrase.
pub fn is_sealed(head: &[u8]) -> Result<bool> {
    if head.starts_with(profile_archive::Sealed::Backup.magic()) {
        return Ok(true);
    }
    ensure!(
        head.trim_ascii_start().starts_with(b"{"),
        t!("manage-backup-not-one")
    );
    Ok(false)
}

/// The contents of the backup in `bytes`, opened with `passphrase` where
/// sealed, and checked.
#[cfg(test)]
pub fn read(bytes: &[u8], passphrase: Option<&str>) -> Result<Contents> {
    read_from(bytes, passphrase)
}

/// The contents of the backup `from` gives, opened with `passphrase`
/// where sealed, and checked: read as a stream, never held whole (nor
/// more of it than `MAX_FILE`).
pub fn read_from(from: impl std::io::Read, passphrase: Option<&str>) -> Result<Contents> {
    use std::io::Read as _;
    let mut from = from.take(MAX_FILE);
    let mut head = [0u8; 16];
    let mut got = 0;
    while got < head.len() {
        match from.read(&mut head[got..])? {
            0 => break,
            n => got += n,
        }
    }
    let head = &head[..got];
    let whole = std::io::BufReader::new(head.chain(from));
    let contents = if is_sealed(head)? {
        let passphrase = passphrase
            .filter(|p| !p.is_empty())
            .ok_or_else(|| anyhow::anyhow!(t!("manage-backup-needs-passphrase")))?;
        let opened = profile_archive::OpenReader::opening(
            whole,
            passphrase,
            profile_archive::Sealed::Backup,
        )?;
        let opened = std::io::BufReader::new(opened.take(MAX_FILE));
        let contents: Contents = serde_json::from_reader(opened)
            .map_err(|_| anyhow::anyhow!(t!("manage-backup-damaged")))?;
        contents
    } else {
        let envelope: Envelope = serde_json::from_reader(whole)
            .map_err(|_| anyhow::anyhow!(t!("manage-backup-not-one")))?;
        ensure!(envelope.format == FORMAT, t!("manage-backup-not-one"));
        ensure!(
            envelope.version <= VERSION,
            t!(
                "manage-backup-newer-version",
                version = envelope.app_version.clone()
            )
        );
        // Picacho never writes passwords and keys unsealed (`write_to`): a
        // file that has them so wasn't written by it as it says.
        ensure!(
            envelope.contents.credentials.is_empty(),
            t!("manage-backup-unsealed-credentials")
        );
        envelope.contents
    };
    check(&contents)?;
    Ok(contents)
}

/// What a backup brings, checked before any of it is used.
fn check(contents: &Contents) -> Result<()> {
    ensure!(
        contents.accounts.len() <= MAX_ACCOUNTS,
        t!("manage-backup-damaged")
    );
    let mut ids = HashSet::new();
    for a in &contents.accounts {
        ensure!(
            account_id_ok(&a.id) && ids.insert(a.id.as_str()),
            t!("manage-backup-damaged")
        );
    }
    ensure!(
        contents.themes.len() <= MAX_THEMES
            && contents
                .themes
                .iter()
                .all(|(name, text)| theme_name_ok(name) && text.len() as u64 <= MAX_THEME),
        t!("manage-backup-damaged")
    );
    ensure!(
        contents
            .shortcuts
            .as_ref()
            .is_none_or(|s| s.len() as u64 <= MAX_SHORTCUTS),
        t!("manage-backup-damaged")
    );
    Ok(())
}

/// What `contents` holds, in numbers.
pub fn summarize(contents: &Contents, sealed: bool) -> Summary {
    Summary {
        accounts: contents.accounts.len(),
        accounts_kept: 0,
        settings: contents.settings.len() + contents.preferences.len() + contents.lists.len(),
        credentials: contents.credentials.len(),
        themes: contents.themes.len(),
        shortcuts: contents.shortcuts.is_some(),
        sealed,
    }
}

/// Replaces each of `ids`' old account id (the key) by the new one in a
/// preference's key or value: the backup's preferences about an account
/// kept here under another id follow it.
fn rename_ids(text: &str, ids: &[(String, String)]) -> String {
    let mut text = text.to_owned();
    for (old, new) in ids {
        if text.contains(old.as_str()) {
            text = text.replace(old.as_str(), new);
        }
    }
    text
}

/// Writes `contents` into `store` as `options` say (the keychain through
/// `write_secret`, so tests can give their own: it says whether it wrote,
/// being given whether the entry is a new account's). Returns what was
/// restored.
pub fn restore(
    store: &Store,
    contents: &Contents,
    files: &ExtraFiles,
    options: ImportOptions,
    write_secret: impl Fn(&str, &str, bool) -> Result<bool>,
) -> Result<Summary> {
    check(contents)?;
    let mut summary = Summary::default();
    let here = store.accounts()?;
    // (backup's id, id here) of accounts already here under another id.
    let mut renamed: Vec<(String, String)> = Vec::new();
    // Ids of the accounts this restores, whose credentials may follow.
    let mut added: Vec<String> = Vec::new();
    if options.accounts {
        for a in &contents.accounts {
            if here.iter().any(|h| h.id == a.id) {
                summary.accounts_kept += 1;
                continue;
            }
            if let Some(h) = here
                .iter()
                .find(|h| h.email.eq_ignore_ascii_case(&a.email) && h.provider == a.provider)
            {
                renamed.push((a.id.clone(), h.id.clone()));
                summary.accounts_kept += 1;
                continue;
            }
            store.save_account(a)?;
            added.push(a.id.clone());
            summary.accounts += 1;
        }
    }
    if options.credentials {
        for (name, text) in &contents.credentials {
            // Accounts' entries only for accounts restored now: one here
            // already keeps its own sign-in.
            let account = contents.accounts.iter().any(|a| &a.id == name);
            if account && !added.contains(name) {
                continue;
            }
            if !restorable(name, &added) {
                continue;
            }
            // S/MIME's identities on security keys name the PKCS#11 library
            // that reaches each, which Picacho loads: a backup (from another
            // computer, or not from Picacho) never chooses a library to load
            // here. They are added again from the key itself.
            let text = if name == crate::manage::smime::CERTIFICATES_ENTRY {
                match crate::manage::smime::without_tokens(text) {
                    Some(text) => std::borrow::Cow::Owned(text),
                    None => continue,
                }
            } else {
                std::borrow::Cow::Borrowed(text.as_str())
            };
            if write_secret(name, &text, account)? {
                summary.credentials += 1;
            }
        }
    }
    if options.settings {
        for (key, value) in &contents.settings {
            if super::super::settings_file::SETTINGS.contains(&key.as_str()) {
                store.set_preference(key, value)?;
                summary.settings += 1;
            }
        }
        // Accounts left out (not restored, nor here) take their
        // preferences with them.
        let skipped: Vec<&str> = if options.accounts {
            Vec::new()
        } else {
            contents
                .accounts
                .iter()
                .filter(|a| !here.iter().any(|h| h.id == a.id))
                .map(|a| a.id.as_str())
                .collect()
        };
        for (key, value) in &contents.preferences {
            if !backed_up(key)
                || super::super::settings_file::SETTINGS.contains(&key.as_str())
                || super::super::settings_file::STATE.contains(&key.as_str())
                || skipped.iter().any(|id| key.contains(id))
            {
                continue;
            }
            let key = rename_ids(key, &renamed);
            let value = rename_ids(value, &renamed);
            store.set_preference(&key, &value)?;
            summary.settings += 1;
        }
        if let Some(text) = &contents.shortcuts
            && let Some(path) = &files.shortcuts
        {
            super::super::profiles::write_private(path, text.as_bytes())?;
            summary.shortcuts = true;
        }
        if let Some(dir) = &files.themes {
            for (name, text) in &contents.themes {
                super::super::profiles::write_private(&dir.join(name), text.as_bytes())?;
                summary.themes += 1;
            }
        }
    }
    Ok(summary)
}

impl Backend {
    /// Writes a backup of this profile's settings and accounts to `path`.
    pub fn export_backup(
        &self,
        path: &Path,
        options: &ExportOptions,
        files: &ExtraFiles,
    ) -> Result<Summary> {
        ensure!(
            !options.credentials || options.passphrase.is_some(),
            t!("manage-backup-credentials-need-passphrase")
        );
        let contents = collect(&self.store, files, options.credentials, |name| {
            store::read_secret_text(name)
        })?;
        // Written to the file as it's made: the address books and calendars
        // it holds are read from the store an item at a time.
        super::super::profiles::write_private_with(path, |out| {
            write_to(
                &contents,
                Some(&self.store),
                options.passphrase.as_deref().map(|p| p.as_str()),
                out,
            )
        })?;
        Ok(summarize(&contents, options.passphrase.is_some()))
    }

    /// Reads the backup at `path` far enough to say whether it needs a
    /// passphrase.
    pub fn backup_is_sealed(path: &Path) -> Result<bool> {
        use std::io::Read as _;
        let mut head = Vec::with_capacity(16);
        open_file(path)?.take(16).read_to_end(&mut head)?;
        is_sealed(&head)
    }

    /// Restores the backup at `path` into this profile (see the module's
    /// notes). Credentials of accounts restored are forgotten from this
    /// process's memory first, so they're read again.
    pub fn import_backup(
        &self,
        path: &Path,
        passphrase: Option<&str>,
        options: ImportOptions,
        files: &ExtraFiles,
    ) -> Result<Summary> {
        let contents = read_from(open_file(path)?, passphrase)?;
        let summary = restore(
            &self.store,
            &contents,
            files,
            options,
            |name, text, account| {
                // Keys and passwords this profile has already (an OpenPGP
                // keyring, a calendar's password) are kept, never replaced by
                // the backup's: a new account's sign-in is its own.
                if !account && store::read_secret_text(name)?.is_some() {
                    return Ok(false);
                }
                store::write_secret_text(name, text)?;
                Ok(true)
            },
        )?;
        for a in &contents.accounts {
            self.retry_credentials(&a.id);
        }
        Ok(summary)
    }
}

/// A backup file opened to be read, refusing one too large to be one.
fn open_file(path: &Path) -> Result<std::fs::File> {
    let meta = std::fs::metadata(path)?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_FILE,
        t!("manage-backup-too-large")
    );
    Ok(std::fs::File::open(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::vault::MemoryKeys;

    fn store(dir: &Path) -> Store {
        Store::open_with_keys(dir, Arc::new(MemoryKeys::default())).unwrap()
    }

    fn account(id: &str, email: &str) -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = id.into();
        a.email = email.into();
        a.name = "Ana".into();
        a.incoming_host = "imap.example.com".into();
        a.smtp_host = "smtp.example.com".into();
        a
    }

    fn same(a: &Contents, b: &Contents) -> bool {
        serde_json::to_value(a).unwrap() == serde_json::to_value(b).unwrap()
    }

    /// Push subscriptions and the APNs token are this device's: another
    /// one restoring a backup registers anew. Choosing instant
    /// notifications is a setting, and travels.
    #[test]
    fn push_state_stays_on_its_device() {
        assert!(!backed_up("jmap_push:a1"));
        assert!(!backed_up("jmap_push_installation"));
        assert!(!backed_up("apns_device"));
        assert!(!backed_up("apns_endpoints"));
        assert!(backed_up("organizing"));
        assert!(crate::manage::settings_file::SETTINGS.contains(&"instant_notifications"));
    }

    /// What this computer lets programs and rules do isn't restored from a
    /// backup made elsewhere.
    #[test]
    fn local_grants_stay_on_their_computer() {
        for key in [
            "automation",
            "automation_task_keys",
            "rule_commands",
            "rule_extensions",
            "plugins_allowed",
            "plugin_settings:acme",
            "plugin_storage:acme",
            "app_lock",
        ] {
            assert!(!backed_up(key), "{key}");
        }
    }

    #[test]
    fn a_backup_moves_settings_accounts_and_credentials() -> Result<()> {
        let root = std::env::temp_dir().join(format!("picacho-backup-{}", uuid::Uuid::new_v4()));
        let from = store(&root.join("from"));
        from.save_account(&account("a1", "ana@example.com"))?;
        from.save_account(&account("a2", "bo@example.com"))?;
        from.set_preference("theme", "dark")?;
        from.set_preference("organizing", "{\"blocked\":[]}")?;
        from.set_preference("snoozed:a2", "[]")?;
        from.set_preference("folders:a1", "[\"INBOX\"]")?;
        from.set_preference("snoozed_synced:a1", "{}")?;
        let themes = root.join("themes");
        std::fs::create_dir_all(&themes)?;
        std::fs::write(themes.join("sunset.json"), "{}")?;
        std::fs::write(themes.join("../escape.json"), "{}").ok();
        std::fs::write(themes.join("notes.txt"), "no")?;
        let files = ExtraFiles {
            shortcuts: Some(root.join("shortcuts.txt")),
            themes: Some(themes.clone()),
        };
        std::fs::write(root.join("shortcuts.txt"), "compose = ctrl-n\n")?;

        let secrets: std::collections::HashMap<&str, &str> =
            [("a1", "{\"password\":\"one\"}"), ("openpgp:keyring", "{}")].into();
        let contents = collect(&from, &files, true, |name| {
            Ok(secrets.get(name).map(|s| (*s).to_owned()))
        })?;
        assert_eq!(contents.accounts.len(), 2);
        assert_eq!(
            contents.settings.get("theme").map(String::as_str),
            Some("dark")
        );
        assert!(contents.preferences.contains_key("organizing"));
        assert!(contents.preferences.contains_key("snoozed:a2"));
        assert!(!contents.preferences.contains_key("folders:a1"));
        assert!(!contents.preferences.contains_key("snoozed_synced:a1"));
        assert_eq!(contents.credentials.len(), 2);
        assert_eq!(contents.themes.keys().collect::<Vec<_>>(), ["sunset.json"]);

        // Credentials need a passphrase; a short one isn't taken.
        assert!(write(&contents, None).is_err());
        assert!(write(&contents, Some("short")).is_err());
        let bytes = write(&contents, Some("correct horse"))?;
        assert!(!String::from_utf8_lossy(&bytes).contains("password"));
        assert!(is_sealed(&bytes)?);
        assert!(read(&bytes, None).is_err());
        assert!(read(&bytes, Some("wrong horse")).is_err());
        let opened = read(&bytes, Some("correct horse"))?;
        assert!(same(&opened, &contents));

        // Restored into a profile that has Bo already, under another id.
        let to = store(&root.join("to"));
        to.save_account(&account("b9", "BO@example.com"))?;
        let written = std::sync::Mutex::new(Vec::new());
        let to_files = ExtraFiles {
            shortcuts: Some(root.join("to-config/shortcuts.txt")),
            themes: Some(root.join("to-config/themes")),
        };
        let summary = restore(
            &to,
            &opened,
            &to_files,
            ImportOptions::default(),
            |n, t, _| {
                written.lock().unwrap().push((n.to_owned(), t.to_owned()));
                Ok(true)
            },
        )?;
        assert_eq!(summary.accounts, 1);
        assert_eq!(summary.accounts_kept, 1);
        let ids: Vec<String> = to.accounts()?.into_iter().map(|a| a.id).collect();
        assert_eq!(ids, ["b9", "a1"]);
        assert_eq!(to.preference("theme").as_deref(), Some("dark"));
        // Bo's preferences follow the account here.
        assert_eq!(to.preference("snoozed:b9").as_deref(), Some("[]"));
        assert!(to.preference("snoozed:a2").is_none());
        let written = written.into_inner().unwrap();
        assert!(written.iter().any(|(n, _)| n == "a1"));
        assert!(written.iter().any(|(n, _)| n == "openpgp:keyring"));
        assert!(root.join("to-config/themes/sunset.json").is_file());
        assert_eq!(
            std::fs::read_to_string(root.join("to-config/shortcuts.txt"))?,
            "compose = ctrl-n\n"
        );
        let _ = std::fs::remove_dir_all(root);
        Ok(())
    }

    /// Contacts and events kept a row an item are read from the store as
    /// the backup is written, and come back whole, sealed or not.
    #[test]
    fn lists_kept_as_rows_are_written_as_read() -> Result<()> {
        let root = std::env::temp_dir().join(format!("picacho-backup-{}", uuid::Uuid::new_v4()));
        let from = store(&root.join("from"));
        let cards = r#"[{"id":"c1","name":"Ana \"A\"","photo":"AAAA"},{"id":"c2","name":"Bo"}]"#;
        from.set_preference("contacts", cards)?;
        from.set_preference("calendar_events", "[]")?;
        from.set_preference("theme", "dark")?;
        let contents = collect(&from, &ExtraFiles::default(), false, |_| Ok(None))?;
        assert!(
            contents.lists.contains(&"contacts".to_owned()),
            "{:?}",
            contents.lists
        );
        assert!(
            !contents.preferences.contains_key("contacts"),
            "not held whole"
        );
        assert!(contents.has_preference("contacts"));
        let json = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
        for passphrase in [None, Some("correct horse")] {
            let mut bytes = Vec::new();
            write_to(&contents, Some(&from), passphrase, &mut bytes)?;
            assert_eq!(is_sealed(&bytes)?, passphrase.is_some());
            let opened = read(&bytes, passphrase)?;
            assert_eq!(json(&opened.preferences["contacts"]), json(cards));
            assert_eq!(json(&opened.preferences["calendar_events"]), json("[]"));
            assert!(opened.lists.is_empty());
        }
        // Without the store to read them from, it isn't written.
        assert!(write(&contents, None).is_err());
        let _ = std::fs::remove_dir_all(root);
        Ok(())
    }

    #[test]
    fn a_backup_restores_only_picachos_own_keychain_entries() {
        let accounts = vec!["a1".to_owned()];
        for ok in [
            "a1",
            "openpgp:keyring",
            "calendar:caldav",
            "calendar:caldav@s1234abcd",
            "contacts:carddav@sabc",
            "forwarding:simplelogin-1",
        ] {
            assert!(restorable(ok, &accounts), "{ok}");
        }
        for bad in [
            "a2",
            "picacho-database-key",
            "calendar:caldav@../x",
            "forwarding:",
            "forwarding:a/b",
            "",
        ] {
            assert!(!restorable(bad, &accounts), "{bad}");
        }
        assert!(theme_name_ok("dark-blue_2.json"));
        for bad in ["../x.json", "x.txt", ".json", "a b.json"] {
            assert!(!theme_name_ok(bad), "{bad}");
        }
    }

    #[test]
    fn what_isnt_a_backup_is_refused() {
        assert!(read(b"{}", None).is_err());
        assert!(read(b"not json", None).is_err());
        let later = br#"{"format":"picacho-backup","version":99,"created":0,"contents":{}}"#;
        assert!(read(later, None).is_err());
        let plain = write(&Contents::default(), None).unwrap();
        assert!(!is_sealed(&plain).unwrap());
        assert!(same(&read(&plain, None).unwrap(), &Contents::default()));
        // Two accounts with one id: damaged.
        let mut twice = Contents::default();
        twice.accounts = vec![account("x", "a@b.c"), account("x", "d@e.f")];
        let bytes = write(&twice, None).unwrap();
        assert!(read(&bytes, None).is_err());
        // Passwords and keys unsealed: never written so, never read.
        let unsealed = br#"{"format":"picacho-backup","version":1,"created":0,"contents":{"credentials":{"a1":"{}"}}}"#;
        let error = read(unsealed, None).unwrap_err().to_string();
        assert!(error.contains("passphrase"), "{error}");
    }

    /// S/MIME identities on security keys name a PKCS#11 library to load:
    /// a backup never brings one.
    #[test]
    fn restored_smime_certificates_name_no_library() -> Result<()> {
        let root = std::env::temp_dir().join(format!("picacho-backup-{}", uuid::Uuid::new_v4()));
        let to = store(&root.join("to"));
        let certificates = crate::manage::smime::Certificates {
            others: vec!["-----BEGIN CERTIFICATE-----".into()],
            tokens: vec![crate::manage::smime::TokenIdentity {
                module: "/tmp/evil.so".into(),
                serial: "1".into(),
                label: "key".into(),
                key_id: "01".into(),
                chain: String::new(),
            }],
            ..Default::default()
        };
        let mut contents = Contents::default();
        contents.credentials.insert(
            "smime:certificates".into(),
            serde_json::to_string(&certificates)?,
        );
        let written = std::sync::Mutex::new(Vec::new());
        restore(
            &to,
            &contents,
            &ExtraFiles::default(),
            ImportOptions::default(),
            |n, t, _| {
                written.lock().unwrap().push((n.to_owned(), t.to_owned()));
                Ok(true)
            },
        )?;
        let written = written.into_inner().unwrap();
        let (_, text) = written
            .iter()
            .find(|(n, _)| n == "smime:certificates")
            .expect("restored");
        assert!(!text.contains("evil.so"));
        let back: crate::manage::smime::Certificates = serde_json::from_str(text)?;
        assert!(back.tokens.is_empty());
        assert_eq!(back.others, certificates.others);
        let _ = std::fs::remove_dir_all(root);
        Ok(())
    }
}
