use crate::manage::model::*;
use crate::manage::offline_policy::{Plan, Reach};
use crate::manage::settings_file::{self, SettingsFile};
use crate::manage::vault::{self, DatabaseKey, KeyStore};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, mpsc},
    time::Duration,
};

/// Connections that only read, at most. In WAL mode they read while a write
/// is in progress, so listing mail, counting unread mail or opening a
/// message never waits for a long synchronization to commit. One is opened
/// with the store; the others only once reads overlap, and are closed again
/// (with their page caches) by `shrink_memory`.
const READERS: usize = 3;
/// How long a connection waits for SQLite's own write lock, held by
/// another connection, before giving up.
const BUSY_TIMEOUT: Duration = Duration::from_secs(60);

/// Set in a process whose memory is small (iOS's Notification Service
/// Extension, a few tens of megabytes in all): one reading connection and
/// small page caches.
static CONSTRAINED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Opens stores from now on as for a process with little memory.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub fn set_constrained() {
    CONSTRAINED.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn constrained() -> bool {
    CONSTRAINED.load(std::sync::atomic::Ordering::Relaxed)
}

static LEAN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Opens stores from now on as for a process in the background (checking
/// mail while the window is closed): page caches a phone's size. Phones
/// have no such process (`display::resident`).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub fn set_lean() {
    LEAN.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn lean() -> bool {
    LEAN.load(std::sync::atomic::Ordering::Relaxed)
}

/// What a process does while the store is being written: on iOS, where the
/// store is in the App Group container it shares with its extension, the
/// app asks for background time, as iOS ends an app suspended while it
/// holds a lock on a file there (a write transaction's).
pub trait WriteActivity: Send + Sync {
    /// A write began, none being under way.
    fn begin(&self);
    /// No write has been under way for a moment.
    fn end(&self);
}

static ACTIVITY: std::sync::OnceLock<Box<dyn WriteActivity>> = std::sync::OnceLock::new();

/// Sets what this process does while writing, once.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub fn set_write_activity(activity: Box<dyn WriteActivity>) {
    let _ = ACTIVITY.set(activity);
}

/// How many writes are under way, whether `WriteActivity::begin` was told,
/// and when the last write ended.
struct Writing {
    count: usize,
    begun: bool,
    idle_since: Option<std::time::Instant>,
    ender: bool,
}

static WRITING: Mutex<Writing> = Mutex::new(Writing {
    count: 0,
    begun: false,
    idle_since: None,
    ender: false,
});
static WRITING_IDLE: std::sync::Condvar = std::sync::Condvar::new();
/// How long after the last write the activity ends: writes come in bursts
/// (a check's batches), and asking iOS for time for each would be many.
const ACTIVITY_GRACE: Duration = Duration::from_millis(1500);

/// Held by a write while it runs (`Store::write`, the preference writer).
struct WriteGuard(bool);

impl WriteGuard {
    fn new() -> Self {
        let Some(activity) = ACTIVITY.get() else {
            return Self(false);
        };
        let mut writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        writing.count += 1;
        writing.idle_since = None;
        if !writing.begun {
            writing.begun = true;
            activity.begin();
        }
        Self(true)
    }
}

impl Drop for WriteGuard {
    fn drop(&mut self) {
        if !self.0 {
            return;
        }
        let mut writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        writing.count = writing.count.saturating_sub(1);
        if writing.count > 0 {
            return;
        }
        writing.idle_since = Some(std::time::Instant::now());
        if !writing.ender {
            // One thread ends the activity once writes have stopped a while.
            let started = std::thread::Builder::new()
                .name("picacho-write-activity".into())
                .spawn(end_write_activity);
            writing.ender = started.is_ok();
            if !writing.ender
                && let Some(activity) = ACTIVITY.get()
            {
                writing.begun = false;
                activity.end();
            }
        }
        WRITING_IDLE.notify_all();
    }
}

/// The thread ending the write activity: waits for writes to stop for
/// `ACTIVITY_GRACE`, ends it, and waits for the next.
fn end_write_activity() {
    let mut writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        match writing.idle_since {
            Some(since) if writing.begun && writing.count == 0 => {
                let waited = since.elapsed();
                if waited >= ACTIVITY_GRACE {
                    writing.begun = false;
                    writing.idle_since = None;
                    if let Some(activity) = ACTIVITY.get() {
                        activity.end();
                    }
                } else {
                    writing = WRITING_IDLE
                        .wait_timeout(writing, ACTIVITY_GRACE - waited)
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                }
            }
            _ => {
                writing = WRITING_IDLE
                    .wait(writing)
                    .unwrap_or_else(|e| e.into_inner());
            }
        }
    }
}

/// The local cache.
///
/// Writes go through one connection, one at a time; reads use a small pool
/// of their own. Preferences changed by the interface are written by a
/// background thread (`set_preference_soon`), so a click never waits for
/// the cache.
pub struct Store {
    db: Mutex<Connection>,
    /// Set by the writer's triggers when a write changes what message lists
    /// show, by account; turned into new `list_revision`s once the write is
    /// committed.
    list_dirty: Arc<Mutex<std::collections::HashSet<String>>>,
    /// Each account's list revision: the `list_changes` count at its latest
    /// list-changing write. Absent for an account not changed since launch.
    list_revisions: Mutex<HashMap<String, u64>>,
    list_changes: std::sync::atomic::AtomicU64,
    /// Raised by every write to the preferences, whichever connection makes
    /// it (`watch_preferences`): what the interface checks on each frame,
    /// rather than reading preferences. Beside it, a count raised only by
    /// changes to the lists kept a row an item (`records_changed`).
    preference_changes: Arc<std::sync::atomic::AtomicU64>,
    record_changes: Arc<std::sync::atomic::AtomicU64>,
    /// Each account's labels as `labels` last found them, with its list
    /// revision then: read again only once its messages changed.
    labels: Mutex<HashMap<String, (u64, Vec<String>)>>,
    /// Reading connections; the first always open, the others `None` until
    /// reads overlap (`read`).
    readers: Vec<Mutex<Option<Connection>>>,
    next_reader: std::sync::atomic::AtomicUsize,
    prefs: Arc<PrefQueue>,
    /// The preference writer's connection, its thread's own but for
    /// `set_encrypted`, which opens it again on the new file.
    pref_db: Arc<Mutex<Connection>>,
    pref_tx: Mutex<Option<mpsc::Sender<()>>>,
    pref_thread: Mutex<Option<std::thread::JoinHandle<()>>>,
    /// What `widget_scans` last found in each account, with the account's
    /// scan generation then.
    widget_scans: Mutex<HashMap<String, WidgetScan>>,
    /// What `widget_scans` last summarized, with what it summarized: the
    /// accounts' generations, the parcel version and the hour.
    widget_summary: Mutex<Option<WidgetSummary>>,
    /// The writing connection's `data_version` when last looked at
    /// (`refresh_after_outside_writes`); -1 before.
    data_version: std::sync::atomic::AtomicI64,
    /// How many times an account's messages were listed for `parcels` and
    /// `receipts` (`scan_rows`), for tests.
    #[cfg(test)]
    pub(crate) scan_rows_calls: std::sync::atomic::AtomicUsize,
    /// The database's key while it is encrypted (see `vault`).
    key: Mutex<Option<DatabaseKey>>,
    /// Where that key is kept: the system keychain, but in tests.
    keys: Arc<dyn KeyStore>,
    pub path: PathBuf,
    /// Where what can be fetched or made again is kept (opened attachments'
    /// copies, senders' logos, revocation lists): the XDG cache folder on
    /// Linux, else `path` (see `paths::cache_dir_for`).
    pub cache_path: PathBuf,
    /// The app's settings (`settings_file::SETTINGS`), in a file of their
    /// own in Picacho's settings folder.
    settings: Arc<SettingsFile>,
    /// How the window was left (`settings_file::STATE`), in its state folder.
    ui_state: Arc<SettingsFile>,
    /// The Maildir tree downloaded sources are kept in while Maildir
    /// storage is on (`maildir`).
    maildir_root: PathBuf,
    maildir_on: std::sync::atomic::AtomicBool,
    /// Where moving sources into the tree last stopped (`maildir_step`).
    maildir_cursor: Mutex<String>,
}

#[path = "store_maildir.rs"]
mod store_maildir;
pub use store_maildir::MaildirStatus;
#[path = "store_junk.rs"]
mod store_junk;
pub use store_junk::{JunkStats, Lesson, portable_lesson};
#[path = "store_diagnostics.rs"]
mod store_diagnostics;
// What programs asked (`automation::audit`), kept with the rest of
// `automation`.
#[path = "automation/audit_store.rs"]
mod store_audit;
// What programs triaged, kept to be undone (`automation::triage`).
#[path = "automation/undo_store.rs"]
mod store_undo;
// The answers given to programs' idempotency keys (`automation::replays`).
#[path = "automation/replay_store.rs"]
mod store_replays;
pub use store_diagnostics::SyncRun;
#[path = "store_digests.rs"]
mod store_digests;
#[path = "store_local.rs"]
mod store_local;
#[path = "store_notes.rs"]
mod store_notes;
#[path = "store_pins.rs"]
mod store_pins;
pub use store_notes::{JournalRow, JournalState, MOST_JOURNAL_NOTES, journal_revision};
pub use store_pins::{
    MOST_FOLDER_BYTES, MOST_KEY_BYTES, MOST_LOCAL_PINS, PINS_GUARD, ThreadOverrideRow,
    pins_revision,
};
#[path = "store_rules.rs"]
mod store_rules;
#[path = "store_senders.rs"]
mod store_senders;
#[path = "store_storage.rs"]
mod store_storage;
pub use store_storage::{AccountBytes, DatabaseBytes, SenderBytes, TopN};
#[path = "store_mail_moves.rs"]
mod store_mail_moves;
#[path = "store_summaries.rs"]
mod store_summaries;
#[path = "store_trips.rs"]
mod store_trips;
#[path = "store_vectors.rs"]
mod store_vectors;
#[path = "store_za.rs"]
mod store_za;
pub use store_digests::DigestRow;
pub use store_local::LocalIndexRow;
pub use store_mail_moves::MAIL_MOVE_KEY_BYTES;
pub use store_summaries::QueuedSummary;
pub use store_za::ZaRow;

/// Preferences waiting to be written, newest value per key. Reads see them
/// before they reach the database.
#[derive(Default)]
struct PrefQueue {
    state: Mutex<PrefState>,
    idle: Condvar,
}
#[derive(Default)]
struct PrefState {
    /// Set but not yet taken by the writer.
    pending: HashMap<String, String>,
    /// Being written now.
    writing: HashMap<String, String>,
    /// Each key's latest `set_preference_soon` ticket.
    latest: HashMap<String, u64>,
    next_ticket: u64,
    /// Why the last write of a key failed, until one succeeds.
    failed: HashMap<String, String>,
}
impl PrefState {
    fn get(&self, key: &str) -> Option<&String> {
        self.pending.get(key).or_else(|| self.writing.get(key))
    }
    fn is_idle(&self) -> bool {
        self.pending.is_empty() && self.writing.is_empty()
    }
    fn busy(&self, key: &str) -> bool {
        self.pending.contains_key(key) || self.writing.contains_key(key)
    }
}

/// The held writing connection. Dropped, after whatever it wrote was
/// committed (or rolled back) and before the connection is free again, it
/// publishes a list-changing write as a new `Store::list_revision`.
struct Writer<'a> {
    db: MutexGuard<'a, Connection>,
    store: &'a Store,
    /// Background time asked for while it writes (iOS).
    _activity: WriteGuard,
}
impl std::ops::Deref for Writer<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.db
    }
}
impl std::ops::DerefMut for Writer<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.db
    }
}
impl Drop for Writer<'_> {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering;
        // A rolled-back write counts too: an extra rebuild, never a stale list.
        let dirty = std::mem::take(
            &mut *self
                .store
                .list_dirty
                .lock()
                .unwrap_or_else(|e| e.into_inner()),
        );
        if !dirty.is_empty() {
            let change = self.store.list_changes.fetch_add(1, Ordering::AcqRel) + 1;
            let mut revisions = self
                .store
                .list_revisions
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            for account in dirty {
                revisions.insert(account, change);
            }
        }
    }
}

fn connect(file: &Path, key: Option<&DatabaseKey>) -> Result<Connection> {
    let db = Connection::open(file)?;
    if let Some(key) = key {
        // First, before anything reads the file. A raw key: no passphrase
        // derivation, so opening each connection costs nothing.
        db.execute_batch(&zeroize::Zeroizing::new(format!(
            "PRAGMA key = \"{}\";",
            key.sql_literal().as_str()
        )))?;
        // A wrong key only shows once a page is read.
        db.query_row("SELECT count(*) FROM sqlite_schema", [], |r| {
            r.get::<_, i64>(0)
        })
        .context(vault::KeyProblem::Wrong)?;
    }
    // A process with little time (iOS's extension, about 30 seconds a push)
    // gives up sooner on a write lock the app holds.
    db.busy_timeout(if constrained() {
        Duration::from_secs(5)
    } else {
        BUSY_TIMEOUT
    })?;
    // The write-ahead log is cut back to this after each checkpoint; left
    // alone it stayed as large as it had ever grown (24 MB here).
    db.pragma_update(None, "journal_size_limit", 4 * 1024 * 1024)?;
    // Per connection, as SQLite keeps it: the preference writer's ran with
    // FULL, a disk flush on each of its many small writes. In WAL mode,
    // NORMAL loses no committed data on a crash of the app.
    db.pragma_update(None, "synchronous", "NORMAL")?;
    // SQLite's default page cache is 2 MiB a connection: with the database
    // encrypted, every page read again past it is decrypted again. More on
    // a computer than a phone; temporary B-trees (sorts, DISTINCT) in
    // memory rather than in files, but in a process with little memory
    // (iOS's extension, killed past 24 MB), where a sort's B-tree could
    // tip it over.
    // Unencrypted, a page read again costs no decryption: the system's
    // file cache already holds the file once for every connection, and
    // pages it holds are given back under memory pressure, which SQLite's
    // own cache never is. So a small cache of its own, and on a computer
    // the file mapped (`mmap_size`): pages read through the mapping are
    // the system's, not the process's. (SQLCipher never maps an encrypted
    // file; phones are left as they were.)
    let cache_kib: i64 = if constrained() {
        512
    } else if key.is_none() {
        2048
    } else if lean() || cfg!(any(target_os = "android", target_os = "ios")) {
        4096
    } else {
        16384
    };
    db.pragma_update(None, "cache_size", -cache_kib)?;
    if key.is_none() && !constrained() && !cfg!(any(target_os = "android", target_os = "ios")) {
        db.pragma_update(None, "mmap_size", MMAP_BYTES)?;
    }
    db.pragma_update(
        None,
        "temp_store",
        if constrained() { "FILE" } else { "MEMORY" },
    )?;
    Ok(db)
}

/// Makes `db` the writing connection: every write that changes the rows
/// lists are built from marks the cache changed (`list_dirty`).
fn prepare_writer(db: &mut Connection, list_dirty: &Arc<Mutex<HashSet<String>>>) -> Result<()> {
    // Other connections write too (preferences); taking the write lock
    // when a transaction begins means one that reads first can't find
    // the database changed under it when it comes to write.
    db.set_transaction_behavior(rusqlite::TransactionBehavior::Immediate);
    // Every write that changes the rows lists are built from marks the
    // cache changed; a write that changes nothing (a sync with no news)
    // leaves the lists as they are, so they need not be built again.
    // Only this connection writes messages; temporary triggers are its own.
    // Changes are kept by account, so a view of every account rebuilds
    // only the part of its list whose account changed.
    let dirty = list_dirty.clone();
    db.create_scalar_function(
        "picacho_list_changed",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            let account = ctx.get::<String>(0)?;
            let mut dirty = dirty.lock().unwrap_or_else(|e| e.into_inner());
            if !dirty.contains(&account) {
                dirty.insert(account);
            }
            Ok(0i64)
        },
    )?;
    db.execute_batch(
        "CREATE TEMP TRIGGER list_inserted AFTER INSERT ON main.messages BEGIN SELECT picacho_list_changed(NEW.account); END;
         CREATE TEMP TRIGGER list_deleted AFTER DELETE ON main.messages BEGIN SELECT picacho_list_changed(OLD.account); END;
         CREATE TEMP TRIGGER list_updated AFTER UPDATE OF account, folder, date, data ON main.messages BEGIN SELECT picacho_list_changed(NEW.account); SELECT picacho_list_changed(OLD.account); END;
         CREATE TEMP TRIGGER list_text_inserted AFTER INSERT ON main.message_bodies BEGIN SELECT picacho_list_changed(account) FROM main.messages WHERE id=NEW.id; END;
         CREATE TEMP TRIGGER list_text_updated AFTER UPDATE OF body, html ON main.message_bodies BEGIN SELECT picacho_list_changed(account) FROM main.messages WHERE id=NEW.id; END;
         CREATE TEMP TRIGGER list_text_deleted AFTER DELETE ON main.message_bodies BEGIN SELECT picacho_list_changed(account) FROM main.messages WHERE id=OLD.id; END;",
    )?;
    Ok(())
}

/// Has every write `db` makes to the preferences raise `changes`.
fn watch_preferences(
    db: &Connection,
    changes: &Arc<std::sync::atomic::AtomicU64>,
    records: &Arc<std::sync::atomic::AtomicU64>,
) -> Result<()> {
    use std::sync::atomic::Ordering;
    records_counter(db, records.clone())?;
    let (changes, records) = (changes.clone(), records.clone());
    db.create_scalar_function(
        "picacho_preference_changed",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            changes.fetch_add(1, Ordering::AcqRel);
            // A list's preference (or which sources there are) changes
            // what's read from its rows too.
            let key: String = ctx.get(0).unwrap_or_default();
            if records_changed(&key) {
                records.fetch_add(1, Ordering::AcqRel);
            }
            Ok(0i64)
        },
    )?;
    db.execute_batch(
        "DROP TRIGGER IF EXISTS temp.preference_inserted;
         DROP TRIGGER IF EXISTS temp.preference_updated;
         DROP TRIGGER IF EXISTS temp.preference_deleted;
         CREATE TEMP TRIGGER preference_inserted AFTER INSERT ON main.preferences BEGIN SELECT picacho_preference_changed(NEW.key); END;
         CREATE TEMP TRIGGER preference_updated AFTER UPDATE ON main.preferences BEGIN SELECT picacho_preference_changed(NEW.key); END;
         CREATE TEMP TRIGGER preference_deleted AFTER DELETE ON main.preferences BEGIN SELECT picacho_preference_changed(OLD.key); END;",
    )?;
    Ok(())
}

/// Raises `records` on every change to the `records` table's rows made
/// through `db`.
fn records_counter(db: &Connection, records: Arc<std::sync::atomic::AtomicU64>) -> Result<()> {
    db.create_scalar_function(
        "picacho_records_changed",
        0,
        rusqlite::functions::FunctionFlags::SQLITE_UTF8,
        move |_| {
            records.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            Ok(0i64)
        },
    )?;
    db.execute_batch(
        "CREATE TEMP TRIGGER IF NOT EXISTS record_inserted AFTER INSERT ON main.records BEGIN SELECT picacho_records_changed(); END;
         CREATE TEMP TRIGGER IF NOT EXISTS record_updated AFTER UPDATE ON main.records BEGIN SELECT picacho_records_changed(); END;
         CREATE TEMP TRIGGER IF NOT EXISTS record_deleted AFTER DELETE ON main.records BEGIN SELECT picacho_records_changed(); END;",
    )?;
    Ok(())
}

/// Whether a change to preference `key` may change what's read from the
/// lists kept a row an item: their own preference, or a list of sources.
fn records_changed(key: &str) -> bool {
    is_record_key(key) || matches!(key, "calendar_sources" | "contacts_sources")
}

/// A reading connection.
/// How much of an unencrypted database file a connection maps (see
/// `connect`): address space, not memory, beyond the pages read.
const MMAP_BYTES: i64 = 256 * 1024 * 1024;

/// A reading connection, held until dropped (`Store::read`).
enum Reader<'a> {
    /// One of the store's.
    Pooled(MutexGuard<'a, Option<Connection>>),
    /// None of the store's could be opened (the database file couldn't be,
    /// again, after `set_encrypted`): an empty database, whose reads fail
    /// as they did on the placeholder connections left then.
    Spare(Connection),
}

impl std::ops::Deref for Reader<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        match self {
            // `Store::read` returns only open ones.
            Reader::Pooled(db) => db.as_ref().expect("an open reader"),
            Reader::Spare(db) => db,
        }
    }
}

fn connect_reader(file: &Path, key: Option<&DatabaseKey>) -> Result<Connection> {
    let r = connect(file, key)?;
    r.execute_batch("PRAGMA query_only=ON;")?;
    Ok(r)
}

impl Store {
    /// Opens the store in `path`, its database decrypted with the key in
    /// the system keychain when it is encrypted.
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_with_keys(path, Arc::new(vault::Keychain))
    }

    /// Opens the store in `path`, keeping its database key (when it has
    /// one, or is given one by `set_encrypted`) in `keys`.
    pub fn open_with_keys(path: &Path, keys: Arc<dyn KeyStore>) -> Result<Self> {
        Self::open_inner(path, keys, false)
    }

    /// Opens the store in `path` beside the process that owns it (iOS's
    /// Notification Service Extension beside the app): what an interrupted
    /// encryption switch left is left to the owner, which may be in the
    /// middle of one.
    #[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
    pub fn open_secondary(path: &Path) -> Result<Self> {
        Self::open_inner(path, Arc::new(vault::Keychain), true)
    }

    fn open_inner(path: &Path, keys: Arc<dyn KeyStore>, secondary: bool) -> Result<Self> {
        std::fs::create_dir_all(path)?;
        // Kept from programs' paths wherever it is (`--data-dir`): its
        // database, keys and drafts' files.
        crate::manage::attachment_files::protect(path);
        crate::manage::attachment_files::protect(&crate::manage::paths::cache_dir_for(path));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
        }
        // The same on Windows: the folder's access list names only this
        // user. Best effort, as some file systems (FAT, network shares)
        // keep no access lists.
        #[cfg(windows)]
        if let Err(e) = crate::display::windows::restrict_to_user(path) {
            eprintln!("Picacho: couldn't limit the data directory to this user: {e}");
        }
        let file = path.join(vault::DATABASE_FILE);
        // What a switch cut short by a crash left; the database it was
        // made from is whole.
        if !secondary {
            remove_database_files(&path.join(vault::CONVERTING_FILE));
        }
        let key = if vault::is_encrypted(&file)? {
            Some(vault::load_key(path, &*keys)?)
        } else {
            None
        };
        crate::manage::sealed_files::set_key(path, key.as_ref().map(DatabaseKey::file_key));
        // The files beside the database follow its encryption: a switch
        // that a crash or a failure cut short carries on now, whichever
        // state the database is in. Not a reason not to open: it is tried
        // again on the next opening or switch.
        if !secondary
            && let Err(e) = crate::manage::sealed_files::resume(path, &*keys, key.as_ref())
        {
            eprintln!(
                "Picacho: draft files haven't all followed the database's encryption yet: {e:#}"
            );
        }
        // Partial downloads are raw mail: never kept in the clear beside an
        // encrypted database (`large.rs` seals them), even ones an older
        // version left.
        if key.is_some()
            && !secondary
            && let Err(e) = crate::manage::sealed_files::discard_plain_partials(path)
        {
            eprintln!("Picacho: couldn't remove partial downloads: {e}");
        }
        let mut db = connect(&file, key.as_ref())?;
        // Free pages go back to the system on `incremental_vacuum` (see
        // `pack_saved_sources`). Takes effect for a new database; an older
        // one is switched by the VACUUM of `compact_on_quit`.
        db.execute_batch("PRAGMA auto_vacuum=INCREMENTAL;")?;
        upgrade_unread_index(&db)?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
            CREATE TABLE IF NOT EXISTS accounts (id TEXT PRIMARY KEY, data TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS messages (id TEXT PRIMARY KEY, account TEXT NOT NULL, folder TEXT NOT NULL, date INTEGER NOT NULL, data TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS mailbox ON messages(account, folder, date DESC);
            -- Partial indexes for the counts and lists asked for most: unread mail
            -- (sidebar counts, on every check and download batch) and mail from
            -- subscriptions. Without them each scanned every message's JSON.
            -- Their conditions must match those queries' WHERE word for word.
            -- Unread mail's by date too, for the newest unread (`newest_unread`).
            CREATE INDEX IF NOT EXISTS unread ON messages(account, folder, date DESC) WHERE json_extract(data,'$.unread');
            CREATE INDEX IF NOT EXISTS subscribed ON messages(account) WHERE json_extract(data,'$.list_unsubscribe') IS NOT NULL;
            CREATE TABLE IF NOT EXISTS drafts (id TEXT PRIMARY KEY, account TEXT NOT NULL, data TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS preferences (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS mailbox_state (account TEXT NOT NULL, remote TEXT NOT NULL, data TEXT NOT NULL, PRIMARY KEY (account, remote));
            -- What each message was found to say about parcels (see `parcels`).
            CREATE TABLE IF NOT EXISTS parcel_scan (id TEXT PRIMARY KEY, account TEXT NOT NULL, state INTEGER NOT NULL, version INTEGER NOT NULL, data TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS parcel_scan_account ON parcel_scan(account);
            -- What each message was found to say about receipts (see `receipts`).
            CREATE TABLE IF NOT EXISTS receipt_scan (id TEXT PRIMARY KEY, account TEXT NOT NULL, state INTEGER NOT NULL, version INTEGER NOT NULL, data TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS receipt_scan_account ON receipt_scan(account);
            -- What each message was found to book: flights, trains, hotels (see `trips`).
            CREATE TABLE IF NOT EXISTS trip_scan (id TEXT PRIMARY KEY, account TEXT NOT NULL, state INTEGER NOT NULL, version INTEGER NOT NULL, data TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS trip_scan_account ON trip_scan(account);
            -- Summaries of mail (see `summarize::cache`, `store_summaries.rs`):
            -- one per message, thread or digest, model and language, never of
            -- encrypted mail; the least recently used go past a bound.
            CREATE TABLE IF NOT EXISTS summaries (key BLOB PRIMARY KEY, account TEXT NOT NULL, fingerprint BLOB NOT NULL, service TEXT NOT NULL, summary TEXT NOT NULL, used INTEGER NOT NULL) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS summaries_used ON summaries(used);
            CREATE INDEX IF NOT EXISTS summaries_account ON summaries(account);
            -- Threads waiting to be summarized as mail arrives (see
            -- `summarize::ahead`): store ids only, bounded, newest first.
            CREATE TABLE IF NOT EXISTS summary_queue (key TEXT PRIMARY KEY, account TEXT NOT NULL, ids TEXT NOT NULL, tries INTEGER NOT NULL, noted INTEGER NOT NULL) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS summary_queue_noted ON summary_queue(noted);
            CREATE INDEX IF NOT EXISTS summary_queue_account ON summary_queue(account);
            -- Mail moving to another account (see `mail_move.rs`,
            -- `store_mail_moves.rs`): each move by its source account, and
            -- what each of its folders' messages were copied as.
            CREATE TABLE IF NOT EXISTS mail_moves (account TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS mail_move_keys (account TEXT NOT NULL, folder TEXT NOT NULL, key TEXT NOT NULL, PRIMARY KEY (account, folder, key)) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS mail_move_done (account TEXT NOT NULL, folder TEXT NOT NULL, id TEXT NOT NULL, PRIMARY KEY (account, folder, id)) WITHOUT ROWID;
            -- Daily digests (see `summarize::digest`, `store_digests.rs`): one
            -- per scope (empty for every inbox), day and period; those of
            -- encrypted mail hold no data (kept in memory only).
            CREATE TABLE IF NOT EXISTS digests (account TEXT NOT NULL, day TEXT NOT NULL, period TEXT NOT NULL, claimed INTEGER NOT NULL, built INTEGER NOT NULL, memory_only INTEGER NOT NULL, data TEXT, PRIMARY KEY (account, day, period)) WITHOUT ROWID;
            CREATE INDEX IF NOT EXISTS digests_day ON digests(day);
            -- Changes made offline, one row each, in order (see `offline.rs`):
            -- the whole queue was one preference, read and written again for
            -- every change.
            CREATE TABLE IF NOT EXISTS offline_changes (seq INTEGER PRIMARY KEY AUTOINCREMENT, account TEXT NOT NULL, messages INTEGER NOT NULL, data TEXT NOT NULL);
            -- What sorting each message into its inbox tab found (see
            -- `save_looks`), kept so it isn't worked out again each launch.
            CREATE TABLE IF NOT EXISTS looks (id TEXT PRIMARY KEY, data TEXT NOT NULL);
            CREATE TRIGGER IF NOT EXISTS looks_forget AFTER DELETE ON messages BEGIN DELETE FROM looks WHERE id=OLD.id; END;
            CREATE INDEX IF NOT EXISTS offline_changes_account ON offline_changes(account, seq);
            -- Lists kept a row each (contacts, events, tasks; `RECORD_KEYS`)
            -- and the keyring's keys (`FIELD_KEYS`): their preference holds
            -- `ROWS` (or `FIELDS`), and a write changes only the rows that
            -- changed, rather than the whole list as one value.
            CREATE TABLE IF NOT EXISTS records (key TEXT NOT NULL, id TEXT NOT NULL, pos INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY (key, id)) WITHOUT ROWID;
            CREATE TRIGGER IF NOT EXISTS records_forget AFTER DELETE ON preferences BEGIN DELETE FROM records WHERE key=OLD.key; END;
            CREATE TRIGGER IF NOT EXISTS records_replaced AFTER UPDATE OF value ON preferences WHEN NEW.value NOT IN ('@rows', '@fields') BEGIN DELETE FROM records WHERE key=NEW.key; END;")?;
        // A database from before `message_sources` has its messages'
        // sources in their rows (`raw`, and since compression `source`):
        // they are moved over below, and the emptied columns dropped as the
        // store closes (`drop_legacy_sources`).
        // Queued offline work besides message changes (`offline.rs`): what
        // kind of action a row is ('' for a message change) and the item it
        // is for (an event's or card's uid), so the folder list's pending
        // changes and an item's earlier edits are found without reading
        // every queued row.
        if !has_column(&db, "offline_changes", "kind")? {
            db.execute_batch(
                "ALTER TABLE offline_changes ADD COLUMN kind TEXT NOT NULL DEFAULT '';
                 ALTER TABLE offline_changes ADD COLUMN item TEXT NOT NULL DEFAULT '';",
            )?;
        }
        db.execute_batch(
            "CREATE INDEX IF NOT EXISTS offline_changes_kind ON offline_changes(account, kind, seq) WHERE kind<>'';
             CREATE INDEX IF NOT EXISTS offline_changes_item ON offline_changes(account, item) WHERE item<>'';",
        )?;
        let legacy_sources = has_column(&db, "messages", "raw")?;
        if legacy_sources && !has_column(&db, "messages", "source")? {
            db.execute_batch("ALTER TABLE messages ADD COLUMN source BLOB;")?;
        }
        // Saved sources live in `message_sources`, not in their message's
        // row: SQLite writes a changed row whole, so with the source in it
        // marking a message read copied all of its source (up to
        // `MAX_SOURCE`) into the log again. `downloaded` says whether a
        // row has one, kept by the triggers below, for the `downloaded`
        // index. A database from before is moved over once, here.
        let has_downloaded: i64 = db.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('messages') WHERE name='downloaded'",
            [],
            |r| r.get(0),
        )?;
        if has_downloaded == 0 {
            db.execute_batch(
                "ALTER TABLE messages ADD COLUMN downloaded INTEGER NOT NULL DEFAULT 0;
                 -- On `raw` and `source`, which `downloaded` replaces.
                 DROP INDEX IF EXISTS downloaded;
                 DROP TRIGGER IF EXISTS scan_generation_update;",
            )?;
        }
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS message_sources (id TEXT PRIMARY KEY, raw BLOB, source BLOB);
             CREATE TRIGGER IF NOT EXISTS message_sources_saved AFTER INSERT ON message_sources BEGIN
               UPDATE messages SET downloaded=1 WHERE id=NEW.id AND downloaded=0;
             END;
             CREATE TRIGGER IF NOT EXISTS message_sources_dropped AFTER DELETE ON message_sources BEGIN
               UPDATE messages SET downloaded=0 WHERE id=OLD.id AND downloaded<>0;
             END;
             CREATE TRIGGER IF NOT EXISTS message_sources_forget AFTER DELETE ON messages BEGIN
               DELETE FROM message_sources WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_sources_renamed AFTER UPDATE OF id ON messages BEGIN
               UPDATE OR REPLACE message_sources SET id=NEW.id WHERE id=OLD.id;
             END;",
        )?;
        if legacy_sources {
            // Sources an older build kept in `messages`, for `move_sources`
            // to find without reading every row.
            db.execute_batch(
                "CREATE INDEX IF NOT EXISTS legacy_sources ON messages(id) WHERE raw IS NOT NULL OR source IS NOT NULL;",
            )?;
            let moved = move_sources(&mut db)?;
            if moved > 0 {
                eprintln!("Picacho: moved {moved} saved message sources into their own table");
            }
        }
        // A preference nothing reads any more: a flag of early builds of
        // the sources' compression, replaced by `sources_moved`.
        db.execute_batch("DELETE FROM preferences WHERE key='sources_packed';")?;
        // Messages' text and HTML live in `message_bodies`, not in their
        // row's JSON (`data`): SQLite writes a changed row whole, so marking
        // a message read rewrote its text too, and every trigger and list
        // query reading `data` went through it (its overflow pages,
        // decrypted again under SQLCipher). A database from before is moved
        // over once, here, with the triggers that read the text from `data`
        // taken away first (they are made again below, reading it from
        // `message_bodies`); moving changes no message's words, so nothing
        // is indexed again.
        let has_bodies: i64 = db.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name='message_bodies'",
            [],
            |r| r.get(0),
        )?;
        if has_bodies == 0 {
            db.execute_batch(
                "DROP TRIGGER IF EXISTS message_text_insert;
                 DROP TRIGGER IF EXISTS message_text_update;
                 DROP TRIGGER IF EXISTS scan_generation_update;
                 DROP TRIGGER IF EXISTS system_search_push_update;
                 CREATE TABLE message_bodies (id TEXT PRIMARY KEY, body TEXT, html TEXT);",
            )?;
            let moved = move_bodies(&mut db)?;
            if moved > 0 {
                eprintln!("Picacho: moved {moved} messages' text into its own table");
            }
        }
        db.execute_batch(&format!(
            // What background downloads count and pick, without reading
            // rows: download progress is counted up to every 400 ms while
            // mail downloads. (`downloads` was an earlier form of it.)
            "DROP INDEX IF EXISTS downloads;
             CREATE INDEX IF NOT EXISTS downloaded ON messages(account, date, json_extract(data,'$.size'), downloaded);
             -- Only those not downloaded, which background downloads pick
             -- (`missing`): the index above has them among every message.
             CREATE INDEX IF NOT EXISTS pending ON messages(account, date, json_extract(data,'$.size')) WHERE downloaded=0;
             -- Copies of one Gmail message (one per label), for sharing a
             -- downloaded source between them (`share_gmail_raw`, `gmail_raw`).
             CREATE INDEX IF NOT EXISTS gmail ON messages(account, {GMAIL_ID}) WHERE {GMAIL_ID} > 0;
             -- Copies of one message in several mailboxes by OBJECTID's
             -- EMAILID (RFC 8474), for the same (`email_raw`).
             CREATE INDEX IF NOT EXISTS email_id ON messages(account, {EMAIL_ID}) WHERE {EMAIL_ID} <> '';
             -- A server mailbox's rows, for replacing or forgetting them
             -- (under the write lock, which a scan of the account held).
             CREATE INDEX IF NOT EXISTS remote_folder ON messages(account, json_extract(data,'$.remote_folder'));
             -- A message by its Message-ID (`by_message_id`: replies, a
             -- notification's message, mid: links), starred mail (Starred's
             -- list and count), and downloaded mail with attachments not yet
             -- indexed (`index_attachments`): each scanned every message's
             -- JSON, bodies and all, before.
             CREATE INDEX IF NOT EXISTS message_id ON messages(json_extract(data,'$.message_id'));
             CREATE INDEX IF NOT EXISTS starred ON messages(account, date) WHERE json_extract(data,'$.starred');
             CREATE INDEX IF NOT EXISTS with_attachments ON messages(account) WHERE json_extract(data,'$.has_attachments');
             -- The Attachments view's newest first (`attachment_mail`).
             CREATE INDEX IF NOT EXISTS with_attachments_date ON messages(account, date) WHERE json_extract(data,'$.has_attachments');
             -- Settings → Storage's largest messages (`largest_messages`):
             -- the largest of an account without sorting all its rows.
             CREATE INDEX IF NOT EXISTS message_size ON messages(account, json_extract(data,'$.size'));
             -- A server conversation's rows (`thread_folders`: where the
             -- reader looks for the rest of an open conversation).
             CREATE INDEX IF NOT EXISTS server_thread_folders ON messages(account, json_extract(data,'$.thread_id'), json_extract(data,'$.remote_folder')) WHERE json_extract(data,'$.thread_id') <> '';
             -- An account's labelled rows (`labels`, read again whenever
             -- its mail changes): few have any (none is written as none).
             CREATE INDEX IF NOT EXISTS labeled ON messages(account) WHERE json_extract(data,'$.labels') IS NOT NULL;"
        ))?;
        // When each sender was first heard from (`first_heard_from`, for
        // RRVS, RFC 7293): the earliest date of mail from them, kept by
        // triggers, as looking it up in every message's sender took a
        // tenth of a second per recipient in a large store. Kept when the
        // mail goes: they were heard from then all the same. A database
        // from before is filled in the background (`fill_first_heard`).
        let has_first_heard: i64 = db.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name='first_heard'",
            [],
            |r| r.get(0),
        )?;
        db.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS first_heard (account TEXT NOT NULL, address TEXT NOT NULL, date INTEGER NOT NULL, PRIMARY KEY (account, address)) WITHOUT ROWID;
             CREATE TRIGGER IF NOT EXISTS first_heard_insert AFTER INSERT ON messages BEGIN {new} END;
             CREATE TRIGGER IF NOT EXISTS first_heard_update AFTER UPDATE OF account, folder, date, data ON messages
               WHEN OLD.account IS NOT NEW.account OR OLD.folder IS NOT NEW.folder OR OLD.date IS NOT NEW.date
                 OR json_extract(OLD.data,'$.from') IS NOT json_extract(NEW.data,'$.from')
             BEGIN {new} END;",
            new = heard_sql("NEW", "SELECT NEW.account, {address}, NEW.date WHERE NEW.folder <> 'sent' AND NEW.date > 0 AND {address} LIKE '%_@_%'"),
        ))?;
        if has_first_heard == 0 {
            db.execute(
                "INSERT OR REPLACE INTO preferences (key, value) VALUES (?1, '')",
                [FIRST_HEARD_FILL],
            )?;
        }
        // Each account's scan generation (`scan_generation`): changed by
        // every write to its messages that changes what `parcels` and
        // `receipts` look at, in any process, so the widgets know when an
        // account's mail needn't be looked through again. Flags and the like
        // leave it.
        let fields = [
            "$.folder",
            "$.remote_folder",
            "$.subject",
            "$.snippet",
            "$.from",
            "$.sender",
            "$.message_id",
            "$.pending",
        ];
        let differs: Vec<String> = fields
            .iter()
            .map(|f| format!("json_extract(OLD.data,'{f}') IS NOT json_extract(NEW.data,'{f}')"))
            .collect();
        // Whether a message has text or HTML is in `message_bodies`: its
        // triggers below bump the generation when that changes.
        let bump = |who: &str| {
            format!(
                "INSERT INTO scan_generation (account, generation) VALUES ({who}.account, 1)
                   ON CONFLICT(account) DO UPDATE SET generation = generation + 1;"
            )
        };
        db.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS scan_generation (account TEXT PRIMARY KEY, generation INTEGER NOT NULL) WITHOUT ROWID;
             CREATE TRIGGER IF NOT EXISTS scan_generation_insert AFTER INSERT ON messages BEGIN {new} END;
             CREATE TRIGGER IF NOT EXISTS scan_generation_delete AFTER DELETE ON messages BEGIN {old} END;
             CREATE TRIGGER IF NOT EXISTS scan_generation_update AFTER UPDATE OF account, folder, date, data, downloaded ON messages
               WHEN OLD.account IS NOT NEW.account OR OLD.folder IS NOT NEW.folder OR OLD.date IS NOT NEW.date
                 OR OLD.downloaded IS NOT NEW.downloaded
                 OR (OLD.data IS NOT NEW.data AND ({differs}))
             BEGIN {new} {old} END;",
            new = bump("NEW"),
            old = bump("OLD"),
            differs = differs.join(" OR "),
        ))?;
        // The local full-text index of messages' subjects, people, text and
        // attachments' text (FTS5, contentless: the text itself stays in
        // `messages`), kept by triggers. Its rows are tied to messages by id
        // in `message_text_ids`: `messages` has no INTEGER PRIMARY KEY, so
        // its rowids change with VACUUM. Attachments' text is read from
        // downloaded sources into `message_attachment_text` (see
        // `index_attachments`), so the triggers can index it again with the
        // rest when a message changes. An index from before attachments were
        // indexed is made again (`index_texts` fills it).
        let indexes_attachments: i64 = db.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('message_text') WHERE name='attachments'",
            [],
            |r| r.get(0),
        )?;
        if indexes_attachments == 0 {
            db.execute_batch(
                "DROP TRIGGER IF EXISTS message_text_insert;
                 DROP TRIGGER IF EXISTS message_text_delete;
                 DROP TRIGGER IF EXISTS message_text_renamed;
                 DROP TRIGGER IF EXISTS message_text_update;
                 DROP TABLE IF EXISTS message_text;
                 DROP TABLE IF EXISTS message_text_ids;",
            )?;
        }
        db.execute_batch(&format!(
            "CREATE VIRTUAL TABLE IF NOT EXISTS message_text USING fts5(subject, people, body, attachments, content='', contentless_delete=1, tokenize='unicode61 remove_diacritics 2');
             CREATE TABLE IF NOT EXISTS message_text_ids (id TEXT PRIMARY KEY, rid INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS message_text_rid ON message_text_ids(rid);
             CREATE TABLE IF NOT EXISTS message_attachment_text (id TEXT PRIMARY KEY, text TEXT NOT NULL, reader INTEGER NOT NULL DEFAULT 0, ocr INTEGER NOT NULL DEFAULT 0);
             CREATE TRIGGER IF NOT EXISTS message_text_insert AFTER INSERT ON messages BEGIN
               DELETE FROM message_text WHERE rowid=(SELECT rid FROM message_text_ids WHERE id=NEW.id);
               DELETE FROM message_text_ids WHERE id=NEW.id;
               INSERT INTO message_text(subject, people, body, attachments) VALUES ({TEXT_COLUMNS_NEW});
               INSERT INTO message_text_ids VALUES (NEW.id, last_insert_rowid());
             END;
             CREATE TRIGGER IF NOT EXISTS message_text_delete AFTER DELETE ON messages BEGIN
               DELETE FROM message_text WHERE rowid=(SELECT rid FROM message_text_ids WHERE id=OLD.id);
               DELETE FROM message_text_ids WHERE id=OLD.id;
               DELETE FROM message_attachment_text WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_text_renamed AFTER UPDATE OF id ON messages BEGIN
               UPDATE message_text_ids SET id=NEW.id WHERE id=OLD.id;
               UPDATE OR REPLACE message_attachment_text SET id=NEW.id WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_text_update AFTER UPDATE OF data ON messages
               WHEN json_extract(OLD.data,'$.subject') IS NOT json_extract(NEW.data,'$.subject')
                 OR json_extract(OLD.data,'$.snippet') IS NOT json_extract(NEW.data,'$.snippet')
             BEGIN
               DELETE FROM message_text WHERE rowid IN (SELECT rid FROM message_text_ids WHERE id IN (OLD.id, NEW.id));
               DELETE FROM message_text_ids WHERE id IN (OLD.id, NEW.id);
               INSERT INTO message_text(subject, people, body, attachments) VALUES ({TEXT_COLUMNS_NEW});
               INSERT INTO message_text_ids VALUES (NEW.id, last_insert_rowid());
             END;"
        ))?;
        // Which reader read each message's attachments
        // (`attachment_text::READER`; 0 before readers were counted), and
        // whether they had pictures or scans (`ocr`: 0 none, 1 not read
        // with OCR, 2 read): text read by an older reader, or without OCR
        // once it is on, is read again (`index_attachments`).
        for (column, ddl) in [
            (
                "reader",
                "ALTER TABLE message_attachment_text ADD COLUMN reader INTEGER NOT NULL DEFAULT 0",
            ),
            (
                "ocr",
                "ALTER TABLE message_attachment_text ADD COLUMN ocr INTEGER NOT NULL DEFAULT 0",
            ),
        ] {
            let has: i64 = db.query_row(
                "SELECT COUNT(*) FROM pragma_table_info('message_attachment_text') WHERE name=?1",
                [column],
                |r| r.get(0),
            )?;
            if has == 0 {
                db.execute_batch(ddl)?;
            }
        }
        // The system's search (Spotlight, Windows Search, AppSearch; see
        // `system_search`): what it was given of each message (by account
        // and name too, for what AppSearch takes out by itself), and the
        // messages to give it again. Triggers queue a message when it is
        // added, removed, moved, or its words change, and only while that
        // search is on where it is given copies (`SYSTEM_SEARCH_PUSH_PREFERENCE`:
        // Spotlight, Windows Search, AppSearch; Linux's ask Picacho instead), so flags
        // and the like cost nothing. A message queued
        // again goes to the back with a new `seq` (never one used before),
        // so one handed over meanwhile is seen to have changed. Removed and
        // added again rather than `OR REPLACE`: in a trigger, the statement
        // that set it off decides conflicts (the cache's upserts abort).
        db.execute_batch(&format!(
            "DROP TRIGGER IF EXISTS system_search_insert;
             DROP TRIGGER IF EXISTS system_search_delete;
             DROP TRIGGER IF EXISTS system_search_update;
             CREATE TABLE IF NOT EXISTS system_search (id TEXT PRIMARY KEY, account TEXT NOT NULL, name TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS system_search_queue (seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT NOT NULL UNIQUE);
             CREATE INDEX IF NOT EXISTS system_search_name ON system_search(account, name);
             CREATE TRIGGER IF NOT EXISTS system_search_push_insert AFTER INSERT ON messages WHEN {on} BEGIN
               {queue_new}
             END;
             CREATE TRIGGER IF NOT EXISTS system_search_push_delete AFTER DELETE ON messages WHEN {on} BEGIN
               {queue_old}
             END;
             CREATE TRIGGER IF NOT EXISTS system_search_push_update AFTER UPDATE OF id, account, folder, date, data ON messages
               WHEN {on} AND (OLD.id IS NOT NEW.id OR OLD.account IS NOT NEW.account OR OLD.folder IS NOT NEW.folder
                 OR OLD.date IS NOT NEW.date OR (OLD.data IS NOT NEW.data AND ({words})))
             BEGIN
               {queue_new}
               {queue_old}
             END;",
            queue_new = "DELETE FROM system_search_queue WHERE id=NEW.id; INSERT INTO system_search_queue(id) VALUES (NEW.id);",
            queue_old = "DELETE FROM system_search_queue WHERE id=OLD.id; INSERT INTO system_search_queue(id) VALUES (OLD.id);",
            on = SYSTEM_SEARCH_ON,
            words = ["$.subject", "$.snippet", "$.from", "$.sender", "$.to", "$.cc", "$.message_id"]
                .iter()
                .map(|f| format!("json_extract(OLD.data,'{f}') IS NOT json_extract(NEW.data,'{f}')"))
                .collect::<Vec<_>>()
                .join(" OR "),
        ))?;
        // Messages' text and HTML (`message_bodies`): kept with their message
        // (gone with it, renamed with it), and what the triggers above did
        // when a message's text changed, done when its row here does: the
        // scan generation where having text changed, the full-text index,
        // and the system's search queue. `write_messages` writes a
        // message's text before its row, so a new message is indexed once,
        // by the row's own trigger (the text's finds no row yet).
        let reindex = |who: &str| {
            format!(
                "DELETE FROM message_text WHERE rowid IN (SELECT rid FROM message_text_ids WHERE id={who}.id);
                 DELETE FROM message_text_ids WHERE id={who}.id;
                 INSERT INTO message_text(subject, people, body, attachments) SELECT {TEXT_COLUMNS} FROM messages WHERE messages.id={who}.id;
                 INSERT INTO message_text_ids SELECT {who}.id, last_insert_rowid() FROM messages WHERE messages.id={who}.id;"
            )
        };
        let bump_body = |who: &str, when: &str| {
            format!(
                "INSERT INTO scan_generation (account, generation) SELECT account, 1 FROM messages WHERE id={who}.id{when}
                   ON CONFLICT(account) DO UPDATE SET generation = generation + 1;"
            )
        };
        let has_text =
            |who: &str| format!("({who}.body IS NOT NULL OR coalesce({who}.html,'')<>'')");
        let queue = |who: &str| {
            format!(
                "DELETE FROM system_search_queue WHERE id={who}.id AND EXISTS (SELECT 1 FROM messages WHERE id={who}.id);
                 INSERT INTO system_search_queue(id) SELECT {who}.id FROM messages WHERE id={who}.id;"
            )
        };
        db.execute_batch(&format!(
            "CREATE TRIGGER IF NOT EXISTS message_bodies_forget AFTER DELETE ON messages BEGIN
               DELETE FROM message_bodies WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_renamed AFTER UPDATE OF id ON messages BEGIN
               UPDATE OR REPLACE message_bodies SET id=NEW.id WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_inserted AFTER INSERT ON message_bodies BEGIN
               {bump_new}
               {reindex_new}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_updated AFTER UPDATE OF body, html ON message_bodies
               WHEN {had} IS NOT {has} BEGIN
               {bump_new}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_reindexed AFTER UPDATE OF body ON message_bodies
               WHEN OLD.body IS NOT NEW.body BEGIN
               {reindex_new}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_deleted AFTER DELETE ON message_bodies BEGIN
               {bump_old}
               {reindex_old}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_search_insert AFTER INSERT ON message_bodies WHEN {on} BEGIN
               {queue_new}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_search_update AFTER UPDATE OF body ON message_bodies
               WHEN {on} AND OLD.body IS NOT NEW.body BEGIN
               {queue_new}
             END;
             CREATE TRIGGER IF NOT EXISTS message_bodies_search_delete AFTER DELETE ON message_bodies WHEN {on} BEGIN
               {queue_old}
             END;",
            bump_new = bump_body("NEW", ""),
            bump_old = bump_body("OLD", ""),
            had = has_text("OLD"),
            has = has_text("NEW"),
            reindex_new = reindex("NEW"),
            reindex_old = reindex("OLD"),
            on = SYSTEM_SEARCH_ON,
            queue_new = queue("NEW"),
            queue_old = queue("OLD"),
        ))?;
        // Search by meaning (see `semantic`, `store_vectors.rs`): each
        // message's vector, by id, with its account and date (a search
        // reads every row, so no other index). A vector goes when its
        // message goes, is renamed, moves to another account or date, or
        // its subject, preview or text changes, and is made again from what
        // it says now.
        // Messages newest first, across accounts, for making the newest
        // vectors first (`vectors_wanted`).
        db.execute_batch(
            "CREATE INDEX IF NOT EXISTS messages_date ON messages(date, id);
             CREATE TABLE IF NOT EXISTS message_vectors (id TEXT PRIMARY KEY, account TEXT NOT NULL, date INTEGER NOT NULL, model INTEGER NOT NULL, vector BLOB NOT NULL) WITHOUT ROWID;
             -- Counting a model's vectors (`vector_counts`, after each
             -- batch made) from keys alone, not the vectors' pages.
             CREATE INDEX IF NOT EXISTS message_vectors_model ON message_vectors(model);
             CREATE TRIGGER IF NOT EXISTS message_vectors_forget AFTER DELETE ON messages BEGIN
               DELETE FROM message_vectors WHERE id=OLD.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_vectors_changed AFTER UPDATE OF id, account, date, data ON messages
               WHEN OLD.id IS NOT NEW.id OR OLD.account IS NOT NEW.account OR OLD.date IS NOT NEW.date
                 OR (OLD.data IS NOT NEW.data
                   AND (json_extract(OLD.data,'$.subject') IS NOT json_extract(NEW.data,'$.subject')
                     OR json_extract(OLD.data,'$.snippet') IS NOT json_extract(NEW.data,'$.snippet')))
             BEGIN
               DELETE FROM message_vectors WHERE id IN (OLD.id, NEW.id);
             END;
             CREATE TRIGGER IF NOT EXISTS message_vectors_body_inserted AFTER INSERT ON message_bodies BEGIN
               DELETE FROM message_vectors WHERE id=NEW.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_vectors_body_updated AFTER UPDATE OF body ON message_bodies
               WHEN OLD.body IS NOT NEW.body BEGIN
               DELETE FROM message_vectors WHERE id=NEW.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_vectors_body_deleted AFTER DELETE ON message_bodies BEGIN
               DELETE FROM message_vectors WHERE id=OLD.id;
             END;",
        )?;
        let list_dirty: Arc<Mutex<HashSet<String>>> = Arc::default();
        prepare_writer(&mut db, &list_dirty)?;
        let preference_changes: Arc<std::sync::atomic::AtomicU64> = Arc::default();
        let record_changes: Arc<std::sync::atomic::AtomicU64> = Arc::default();
        watch_preferences(&db, &preference_changes, &record_changes)?;
        // One now, the rest as reads overlap (`read`).
        let mut readers = vec![Mutex::new(Some(connect_reader(&file, key.as_ref())?))];
        readers.resize_with(if constrained() { 1 } else { READERS }, || Mutex::new(None));
        let prefs = Arc::new(PrefQueue::default());
        // A process with little memory has no preference writer (its own
        // connection and thread): `set_preference_soon` writes in place.
        let (pref_db, tx, thread) = if constrained() {
            (
                Arc::new(Mutex::new(Connection::open_in_memory()?)),
                None,
                None,
            )
        } else {
            let (tx, rx) = mpsc::channel::<()>();
            let pref_db = connect(&file, key.as_ref())?;
            // It writes small rows, and reads only what it replaces.
            pref_db.pragma_update(None, "cache_size", -1024)?;
            watch_preferences(&pref_db, &preference_changes, &record_changes)?;
            let pref_db = Arc::new(Mutex::new(pref_db));
            let writer = pref_db.clone();
            let queue = prefs.clone();
            let thread = std::thread::Builder::new()
                .name("preferences".into())
                .spawn(move || write_preferences(&writer, &queue, rx))?;
            (pref_db, Some(tx), Some(thread))
        };
        let store = Self {
            db: Mutex::new(db),
            list_dirty,
            list_revisions: Default::default(),
            list_changes: Default::default(),
            preference_changes,
            record_changes,
            labels: Default::default(),
            readers,
            next_reader: Default::default(),
            prefs,
            pref_db,
            pref_tx: Mutex::new(tx),
            pref_thread: Mutex::new(thread),
            widget_scans: Default::default(),
            widget_summary: Default::default(),
            data_version: std::sync::atomic::AtomicI64::new(-1),
            #[cfg(test)]
            scan_rows_calls: Default::default(),
            key: Mutex::new(key),
            keys,
            path: path.into(),
            cache_path: crate::manage::paths::cache_dir_for(path),
            settings: SettingsFile::open(
                crate::manage::paths::config_dir_for(path).join(settings_file::SETTINGS_FILE),
            ),
            ui_state: SettingsFile::open(
                crate::manage::paths::state_dir_for(path).join(settings_file::STATE_FILE),
            ),
            maildir_root: crate::manage::maildir::root_for(path),
            maildir_on: Default::default(),
            maildir_cursor: Default::default(),
        };
        if let Err(e) = store.open_maildir() {
            eprintln!("Picacho: couldn't set up Maildir storage: {e:#}");
        }
        if let Err(e) = store.open_junk() {
            eprintln!("Picacho: couldn't set up the junk filter's tables: {e:#}");
        }
        if let Err(e) = store.open_rules() {
            eprintln!("Picacho: couldn't set up the rules' tables: {e:#}");
        }
        if let Err(e) = store.open_notes() {
            eprintln!("Picacho: couldn't set up the notes' tables: {e:#}");
        }
        if let Err(e) = store.open_pins() {
            eprintln!("Picacho: couldn't set up pins' and conversations' tables: {e:#}");
        }
        if let Err(e) = store.open_senders() {
            eprintln!("Picacho: couldn't set up senders' pictures' table: {e:#}");
        }
        if let Err(e) = store.open_local() {
            eprintln!("Picacho: couldn't set up Local Folders' index: {e:#}");
        }
        if let Err(e) = store.open_za() {
            eprintln!("Picacho: couldn't set up zero-access mail's tables: {e:#}");
        }
        if let Err(e) = store.open_diagnostics() {
            eprintln!("Picacho: couldn't set up the diagnostics' tables: {e:#}");
        }
        if let Err(e) = store.open_audit() {
            eprintln!("Picacho: couldn't set up the log of programs' requests: {e:#}");
        }
        if let Err(e) = store.open_undo() {
            eprintln!("Picacho: couldn't set up the undo of programs' changes: {e:#}");
        }
        if let Err(e) = store.open_replays() {
            eprintln!("Picacho: couldn't set up the answers to programs' idempotency keys: {e:#}");
        }
        store.move_preferences_out();
        if let Err(e) = store.split_records() {
            eprintln!("Picacho: couldn't keep lists a row each: {e:#}");
        }
        // Whatever opens the store (the window, the background process, a
        // phone's service or widget refresh) announces mail with Hide mail
        // outside Picacho as set.
        crate::manage::applock::load_hiding(&store);
        // And with the notification sounds chosen.
        crate::manage::sounds::load(&store);
        // Whether requests strangers chose may go through the system's
        // proxy (Settings → Reading), for this process's requests.
        crate::sync::public_net::load_proxy_setting(&store);
        // And through the proxy Settings → Network names, trusting the
        // certificates it lists, with the organization's policy's first.
        crate::manage::policy::install();
        crate::sync::proxy::load(&store);
        crate::sync::trust::load(&store);
        // And with the values Settings → Developer sets over the build's.
        crate::sync::app_config::load(&store);
        // And the phone layout preview's choices (Settings → Developer).
        crate::manage::developer::load(&store);
        Ok(store)
    }
    /// Whether another process wrote to the database since this was last
    /// asked (iOS's Notification Service Extension, which checks an
    /// account when its server pushes): every account's lists are then
    /// read again, and the preferences. SQLite's `data_version` changes
    /// with any other connection's commit, this process's preference
    /// writer's too: at worst a list is read again for nothing.
    #[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
    pub fn refresh_after_outside_writes(&self) -> bool {
        use std::sync::atomic::Ordering;
        let version = {
            let db = self.db.lock().unwrap_or_else(|e| e.into_inner());
            match db.query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0)) {
                Ok(v) => v,
                Err(_) => return false,
            }
        };
        let before = self.data_version.swap(version, Ordering::AcqRel);
        if before < 0 || before == version {
            return false;
        }
        let accounts = self.accounts().unwrap_or_default();
        let change = self.list_changes.fetch_add(1, Ordering::AcqRel) + 1;
        {
            let mut revisions = self
                .list_revisions
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            for a in accounts {
                revisions.insert(a.id, change);
            }
        }
        self.preference_changes.fetch_add(1, Ordering::AcqRel);
        self.record_changes.fetch_add(1, Ordering::AcqRel);
        true
    }
    /// Gives back what the connections' page caches hold beyond what is in
    /// use (`PRAGMA shrink_memory`), before a process waits a while (the
    /// background check between checks). A connection busy now is let be.
    /// The reading connections beyond the first, idle now, are closed
    /// (opened again when reads overlap): each held its own page cache and
    /// prepared statements.
    pub fn shrink_memory(&self) {
        let shrink = |db: &Connection| {
            let _ = db.execute_batch("PRAGMA shrink_memory;");
        };
        if let Ok(db) = self.db.try_lock() {
            shrink(&db);
        }
        for (i, r) in self.readers.iter().enumerate() {
            if let Ok(mut db) = r.try_lock() {
                if i > 0 {
                    *db = None;
                } else if let Some(db) = db.as_ref() {
                    shrink(db);
                }
            }
        }
        if let Ok(db) = self.pref_db.try_lock() {
            shrink(&db);
        }
    }
    /// Whether the database is encrypted (Settings → Privacy).
    pub fn encrypted(&self) -> bool {
        self.key.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }
    /// The database's key while it is encrypted, for wrapping it with
    /// security keys (`vault_keys`).
    pub(crate) fn database_key(&self) -> Option<DatabaseKey> {
        self.key.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    /// Encrypts the database with a new key kept in the keychain (`on`), or
    /// decrypts it and forgets its key.
    ///
    /// The whole database is copied into a new file (`sqlcipher_export`),
    /// which then replaces it; every connection is opened again on it. The
    /// cache is held meanwhile, for as long as copying takes (some seconds
    /// for a large one), and anything wanting it waits. All or nothing: on
    /// a failure, or a crash, the database is as it was. The new key is in
    /// the keychain before the new file replaces the old, and the old key
    /// is forgotten only after.
    ///
    /// The files kept beside the database (`sealed_files`) follow it as a
    /// journaled migration, begun before the database changes, with the
    /// old key kept apart until every file is converted and read back.
    /// Success means the database and every file are as asked; an error
    /// after the database changed leaves the migration pending, and asking
    /// again (the same switch included) or opening the store resumes it.
    pub fn set_encrypted(&self, on: bool) -> Result<()> {
        // The organization's policy keeps it encrypted (`manage::policy`).
        ensure!(
            on || !crate::manage::policy::current().require_database_encryption,
            t!("applock-encryption-required-by-organization")
        );
        if on == self.encrypted() {
            return self.finish_file_migration();
        }
        // Mail kept as Maildir files would stay readable beside an
        // encrypted database: it comes back inside first (`maildir`).
        if on {
            self.maildir_bring_back()?;
        }
        // Preferences waiting to be written go into the copy.
        self.flush();
        let mut held = self.hold_all();
        // Again, holding everything: another switch may have finished while
        // this one waited, and going on would replace its key (and, on a
        // failure, forget the key the database is now encrypted with).
        if on == self.encrypted() {
            drop(held);
            return self.finish_file_migration();
        }
        let file = self.path.join(vault::DATABASE_FILE);
        let converting = self.path.join(vault::CONVERTING_FILE);
        remove_database_files(&converting);
        let old_key = self.key.lock().unwrap_or_else(|e| e.into_inner()).clone();
        // Before anything changes: the files must follow, and the key they
        // may be sealed with now is kept until they have.
        crate::manage::sealed_files::begin(&self.path, &*self.keys, old_key.as_ref())?;
        let new_key = on.then(DatabaseKey::random);
        if let Some(key) = &new_key {
            vault::save_key(&self.path, &*self.keys, key)?;
        }
        let copied = (|| -> Result<()> {
            // Everything in the log goes into the file first, so the copy
            // is all of it.
            // The main database only: the writer's temporary triggers keep
            // its temporary database in use, and checkpointing every
            // database then failed ("database table is locked") right after
            // a switch, so a second switch in one session never worked.
            held.writer
                .execute_batch("PRAGMA main.wal_checkpoint(TRUNCATE);")?;
            let literal = match &new_key {
                Some(key) => key.sql_literal(),
                None => zeroize::Zeroizing::new(String::new()),
            };
            held.writer.execute(
                "ATTACH DATABASE ?1 AS converted KEY ?2",
                params![converting.to_string_lossy(), literal.as_str()],
            )?;
            let exported = held
                .writer
                .execute_batch(
                    // Gives free pages back as it goes, as `open` sets up;
                    // only takes effect before the copy makes a table.
                    "PRAGMA converted.auto_vacuum=INCREMENTAL;
                     SELECT sqlcipher_export('converted');",
                )
                .with_context(|| t!("manage-store-couldnt-copy-the-local-database"));
            let detached = held.writer.execute_batch("DETACH DATABASE converted;");
            exported?;
            detached?;
            Ok(())
        })();
        if let Err(e) = copied {
            remove_database_files(&converting);
            if new_key.is_some() {
                let _ = vault::forget_key(&self.path, &*self.keys);
            }
            return Err(e);
        }
        // Every connection to the old file is closed before the new one
        // takes its place (Windows can't replace an open file).
        let closed = || Connection::open_in_memory();
        drop(std::mem::replace(&mut *held.writer, closed()?));
        for r in held.readers.iter_mut() {
            **r = None;
        }
        drop(std::mem::replace(&mut *held.prefs, closed()?));
        let replaced = (|| -> Result<()> {
            std::fs::rename(&converting, &file)
                .with_context(|| t!("manage-store-couldnt-replace-the-local-database"))?;
            // The old file's log and index, now empty, are not the new one's.
            for suffix in ["-wal", "-shm"] {
                let mut name = file.clone().into_os_string();
                name.push(suffix);
                let _ = std::fs::remove_file(PathBuf::from(name));
            }
            Ok(())
        })();
        let key = match &replaced {
            Ok(()) => new_key.clone(),
            Err(_) => old_key.clone(),
        };
        // Open again: the new file, or the old one if it couldn't be replaced.
        let reopened = (|| -> Result<()> {
            let mut db = connect(&file, key.as_ref())?;
            db.execute_batch("PRAGMA journal_mode=WAL;")?;
            prepare_writer(&mut db, &self.list_dirty)?;
            watch_preferences(&db, &self.preference_changes, &self.record_changes)?;
            *held.writer = db;
            // The others are opened as needed, with the key as it is then.
            if let Some(r) = held.readers.first_mut() {
                **r = Some(connect_reader(&file, key.as_ref())?);
            }
            if !constrained() {
                let prefs = connect(&file, key.as_ref())?;
                prefs.pragma_update(None, "cache_size", -1024)?;
                watch_preferences(&prefs, &self.preference_changes, &self.record_changes)?;
                *held.prefs = prefs;
            }
            Ok(())
        })();
        if let Err(e) = replaced {
            remove_database_files(&converting);
            if new_key.is_some() {
                let _ = vault::forget_key(&self.path, &*self.keys);
            }
            reopened?;
            return Err(e);
        }
        *self.key.lock().unwrap_or_else(|e| e.into_inner()) = key.clone();
        crate::manage::sealed_files::set_key(&self.path, key.as_ref().map(DatabaseKey::file_key));
        drop(held);
        // The old key opens no database now. The files that may still need
        // it have their own copy (`sealed_files::begin`), forgotten only
        // once they are all converted.
        if !on && let Err(e) = vault::forget_key(&self.path, &*self.keys) {
            eprintln!("Picacho: couldn't remove the old database key from the keychain: {e:#}");
        }
        reopened.with_context(|| t!("manage-store-couldnt-open-the-local-database-again"))?;
        // The files kept beside the database follow it: sealed with the new
        // key, or opened again with the old one kept.
        self.finish_file_migration()
    }
    /// Carries a pending migration of the files beside the database to its
    /// encryption as it is now (`sealed_files::resume`): Ok once nothing
    /// is pending.
    fn finish_file_migration(&self) -> Result<()> {
        let key = self.key.lock().unwrap_or_else(|e| e.into_inner()).clone();
        crate::manage::sealed_files::resume(&self.path, &*self.keys, key.as_ref())
    }
    /// Every connection, held: for replacing the file under them. Taken
    /// all at once or not at all, so this never waits holding one that a
    /// thread waiting for another holds (a write that reads, say).
    fn hold_all(&self) -> HeldConnections<'_> {
        loop {
            if let Ok(writer) = self.db.try_lock() {
                let readers: Vec<_> = self
                    .readers
                    .iter()
                    .map_while(|r| r.try_lock().ok())
                    .collect();
                if readers.len() == self.readers.len()
                    && let Ok(prefs) = self.pref_db.try_lock()
                {
                    return HeldConnections {
                        writer,
                        readers,
                        prefs,
                    };
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    /// The writing connection, held until the returned guard is dropped.
    fn write(&self) -> Writer<'_> {
        let db = self.db.lock().unwrap();
        Writer {
            db,
            store: self,
            _activity: WriteGuard::new(),
        }
    }
    /// Changes whenever a committed write changes what `account`'s message
    /// lists show (its messages added, removed, or their data, folder or
    /// date changed). Read it before reading a list: an unchanged revision
    /// later means the list read is still current. Writes that change
    /// nothing, or only other accounts' mail, keep it.
    pub fn list_revision(&self, account: &str) -> u64 {
        self.list_revisions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(account)
            .copied()
            .unwrap_or(0)
    }
    /// A connection for reading: a free open one if any; otherwise one not
    /// opened yet, opened now; otherwise the next in turn.
    fn read(&self) -> Reader<'_> {
        let mut vacant = None;
        for r in &self.readers {
            match r.try_lock() {
                Ok(db) if db.is_some() => return Reader::Pooled(db),
                Ok(db) if vacant.is_none() => vacant = Some(db),
                _ => {}
            }
        }
        let mut db = vacant.unwrap_or_else(|| {
            let i = self
                .next_reader
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                % self.readers.len();
            self.readers[i].lock().unwrap_or_else(|e| e.into_inner())
        });
        if db.is_none() {
            let key = self.key.lock().unwrap_or_else(|e| e.into_inner()).clone();
            match connect_reader(&self.path.join(vault::DATABASE_FILE), key.as_ref()) {
                Ok(opened) => *db = Some(opened),
                Err(e) => {
                    eprintln!("Picacho: couldn't open a reading connection: {e:#}");
                    return Reader::Spare(
                        Connection::open_in_memory().expect("an in-memory database"),
                    );
                }
            }
        }
        Reader::Pooled(db)
    }
    /// Waits until preferences set with `set_preference_soon` are written.
    pub fn flush(&self) {
        let mut state = self.prefs.state.lock().unwrap_or_else(|e| e.into_inner());
        while !state.is_idle() {
            // The writer may have stopped; don't wait for it forever.
            let (next, timeout) = self
                .prefs
                .idle
                .wait_timeout(state, BUSY_TIMEOUT)
                .unwrap_or_else(|e| e.into_inner());
            state = next;
            if timeout.timed_out() {
                break;
            }
        }
    }
    pub fn accounts(&self) -> Result<Vec<Account>> {
        let db = self.read();
        let mut q = db.prepare("SELECT data FROM accounts ORDER BY rowid")?;
        q.query_map([], |r| r.get::<_, String>(0))?
            .map(|r| Ok(serde_json::from_str(&r?)?))
            .collect()
    }
    pub fn save_account(&self, a: &Account) -> Result<()> {
        // OAuth client secrets are credentials, just like refresh tokens.
        let mut safe = a.clone();
        safe.client_secret.clear();
        self.write().execute(
            "INSERT OR REPLACE INTO accounts VALUES (?1,?2)",
            params![a.id, serde_json::to_string(&safe)?],
        )?;
        Ok(())
    }
    pub fn remove_account(&self, id: &str) -> Result<()> {
        self.flush();
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "DELETE FROM preferences WHERE key=?1",
            [format!("folders:{id}")],
        )?;
        for key in [
            format!("pop_erased:{id}"),
            format!("pop_downloaded:{id}"),
            // Changes and draft removals waiting for a connection that
            // will never come, the picture, and traffic and folder order.
            format!("offline_changes:{id}"),
            format!("draft_removals:{id}"),
            // What couldn't be applied of them, the folder layout new
            // folders are named by offline, and the filter server's
            // capabilities shown with filters saved offline.
            format!("offline_problems:{id}"),
            format!("offline_replayed:{id}"),
            format!("folder_layout:{id}"),
            format!("filters_meta:{id}"),
            format!("avatar:{id}"),
            format!("avatar_source:{id}"),
            format!("traffic:{id}"),
            format!("folder_order:{id}"),
            format!("jmap_submissions:{id}"),
            // ActiveSync's device id, policy key and sync keys.
            format!("activesync:{id}"),
            // Its subscribed JMAP folders and their query state.
            format!("jmap_subscribed:{id}"),
            // Sent mail's tracking secrets (RFC 3885), and the domains
            // whose mail waits at a relay (RFC 1985, RFC 2645).
            format!("mtrk:{id}"),
            format!("relay_domains:{id}"),
            format!("relay_offer:{id}"),
            // Whether its server shares mailboxes (ACL).
            format!("imap_acl:{id}"),
            // Sent mail waited on for a reply.
            format!("follow_ups:{id}"),
            format!("follow_ups_gone:{id}"),
            format!("follow_ups_synced:{id}"),
            // Snoozed mail, as shared with other computers.
            format!("snoozed:{id}"),
            format!("snoozed_gone:{id}"),
            format!("snoozed_synced:{id}"),
            // Notes on its messages, as shared, and whether its server
            // keeps notes itself (ANNOTATE).
            format!("message_notes_synced:{id}"),
            format!("message_notes_annotate:{id}"),
            // Pins Picacho keeps, as shared.
            format!("pins_synced:{id}"),
        ] {
            tx.execute("DELETE FROM preferences WHERE key=?1", [key])?;
        }
        // Each JMAP mailbox's state (`jmap_state:<account>:<mailbox>`); by
        // prefix with substr, as an id may hold LIKE's wildcards.
        let state = format!("jmap_state:{id}:");
        tx.execute(
            "DELETE FROM preferences WHERE substr(key,1,length(?1))=?1",
            [&state],
        )?;
        tx.execute(
            "DELETE FROM preferences WHERE substr(key,1,8)='reading:' AND json_valid(substr(key,9)) AND json_extract(substr(key,9),'$[0]')=?1", [id],
        )?;
        // The text encodings chosen for its messages.
        tx.execute(
            "DELETE FROM preferences WHERE substr(key,1,8)='charset:' AND json_valid(substr(key,9)) AND json_extract(substr(key,9),'$[0]')=?1", [id],
        )?;
        for table in [
            "accounts",
            "messages",
            "drafts",
            "mailbox_state",
            "parcel_scan",
            "receipt_scan",
            "trip_scan",
            "offline_changes",
            "first_heard",
            "summaries",
            "summary_queue",
            "digests",
            "mail_moves",
            "mail_move_keys",
            "mail_move_done",
            "za_messages",
            "za_mailboxes",
            "message_notes",
            "message_notes_gone",
            "message_note_cache",
            "message_pins",
            "shared_pins",
            "shared_pins_gone",
            "thread_overrides",
            // What Settings → Developer → Sync Diagnostics recorded of its syncs, and what
            // its own connections heard of its servers.
            "sync_runs",
            "server_observations",
        ] {
            tx.execute(
                &format!(
                    "DELETE FROM {table} WHERE {}=?1",
                    if table == "accounts" { "id" } else { "account" }
                ),
                [id],
            )?;
        }
        // Digests of every inbox held its mail too.
        tx.execute("DELETE FROM digests WHERE account=''", [])?;
        tx.commit()?;
        drop(db);
        // Nor is what was worked out from its mail kept in memory.
        self.widget_scans
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        self.labels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        self.list_revisions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        Ok(())
    }
    /// Forgets an account's cached mail, folders and server states, keeping
    /// the account and its drafts (which upload afresh): for an account that
    /// now reaches its mailbox another way, whose messages have other ids.
    pub fn forget_mail(&self, id: &str) -> Result<()> {
        self.flush();
        let mut db = self.write();
        let tx = db.transaction()?;
        for key in [
            format!("folders:{id}"),
            format!("offline_changes:{id}"),
            format!("offline_problems:{id}"),
            format!("offline_replayed:{id}"),
            format!("folder_layout:{id}"),
            format!("draft_removals:{id}"),
            format!("folder_order:{id}"),
            format!("gmail_history:{id}"),
            format!("activesync:{id}"),
        ] {
            tx.execute("DELETE FROM preferences WHERE key=?1", [key])?;
        }
        tx.execute(
            "DELETE FROM preferences WHERE substr(key,1,length(?1))=?1",
            [format!("jmap_state:{id}:")],
        )?;
        for table in [
            "messages",
            "mailbox_state",
            "offline_changes",
            "parcel_scan",
            "receipt_scan",
            "trip_scan",
            "summaries",
            "summary_queue",
            "digests",
            "za_messages",
            "za_mailboxes",
        ] {
            tx.execute(&format!("DELETE FROM {table} WHERE account=?1"), [id])?;
        }
        // Digests of every inbox held its mail too.
        tx.execute("DELETE FROM digests WHERE account=''", [])?;
        tx.commit()?;
        drop(db);
        for mut d in self.drafts(id)? {
            if d.remote.take().is_some() {
                d.uploaded = String::new();
                self.save_draft(&d)?;
            }
        }
        Ok(())
    }
    /// The newest `limit` cached messages of a mailbox, bodies included.
    #[cfg(test)]
    pub fn messages(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        self.query_messages(account, mailbox.into(), limit, false)
    }
    /// Adds up to `batch` cached messages not yet in the full-text index
    /// (cached before it, or by an earlier build) to it, those after
    /// `after` by id, and moves `after` past them. Returns how many; 0 once
    /// every message after `after` is in it. A pass starts from `""` and
    /// goes on from where the last batch ended, so the messages are looked
    /// through once, not again for each batch; ones saved meanwhile are
    /// indexed as they are saved (the triggers).
    pub fn index_texts(&self, after: &mut String, batch: usize) -> Result<usize> {
        // Found with a reader: the writer isn't held while looking.
        let ids: Vec<String> = {
            let db = self.read();
            let mut q = db.prepare_cached(
                "SELECT m.id FROM messages m LEFT JOIN message_text_ids t ON t.id=m.id
                 WHERE m.id>?1 AND t.id IS NULL ORDER BY m.id LIMIT ?2",
            )?;
            q.query_map(params![after.as_str(), batch as i64], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let Some(last) = ids.last() else {
            // A pass over the whole cache is done: what it left in the
            // page caches goes.
            self.shrink_memory();
            return Ok(0);
        };
        let mut db = self.write();
        let tx = db.transaction()?;
        for id in &ids {
            index_text(&tx, id)?;
        }
        tx.commit()?;
        after.clone_from(last);
        Ok(ids.len())
    }
}

/// The system's search (`system_search`).
#[cfg_attr(target_os = "ios", allow(dead_code))]
impl Store {
    /// Up to `limit` messages waiting for the system's search, first queued
    /// first: each as it is now and as it was listed there before.
    pub fn system_search_items(&self, limit: usize) -> Result<Vec<SystemSearchItem>> {
        use rusqlite::OptionalExtension;
        let db = self.read();
        let mut queued = db.prepare_cached(
            "SELECT q.id, q.seq, s.account, s.name FROM system_search_queue q
             LEFT JOIN system_search s ON s.id=q.id ORDER BY q.seq LIMIT ?1",
        )?;
        let rows = queued
            .query_map([limit as i64], |r| {
                let listed = match (
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ) {
                    (Some(account), Some(name)) => Some((account, name)),
                    _ => None,
                };
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, listed))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut message = db.prepare_cached(SYSTEM_SEARCH_MESSAGE)?;
        let mut out = Vec::with_capacity(rows.len());
        for (id, queued, listed) in rows {
            let now = message
                .query_row(params![id, SYSTEM_SEARCH_TEXT], system_search_message)
                .optional()?;
            out.push(SystemSearchItem {
                id,
                queued,
                now,
                listed,
            });
        }
        Ok(out)
    }
    /// Each of `ids` still here, as the system's search shows it, with
    /// at most `text` characters of its text, in their order.
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    pub fn system_search_messages(
        &self,
        ids: &[String],
        text: usize,
    ) -> Result<Vec<(String, SystemSearchMessage)>> {
        use rusqlite::OptionalExtension;
        let db = self.read();
        let mut message = db.prepare_cached(SYSTEM_SEARCH_MESSAGE)?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(m) = message
                .query_row(params![id, text as i64], system_search_message)
                .optional()?
            {
                out.push((id.clone(), m));
            }
        }
        Ok(out)
    }
    /// Records what the system's search now has of queued messages: each
    /// `(id, place in the queue, listed as)`, `None` for nothing. A message
    /// queued again meanwhile (a new place) stays queued.
    pub fn system_search_done(&self, done: &[SystemSearchDone]) -> Result<()> {
        if done.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut keep = tx.prepare_cached(
                "INSERT OR REPLACE INTO system_search (id, account, name) VALUES (?1, ?2, ?3)",
            )?;
            let mut forget = tx.prepare_cached("DELETE FROM system_search WHERE id=?1")?;
            let mut dequeue =
                tx.prepare_cached("DELETE FROM system_search_queue WHERE id=?1 AND seq=?2")?;
            for (id, queued, listed) in done {
                match listed {
                    Some((account, name)) => keep.execute(params![id, account, name])?,
                    None => forget.execute([id])?,
                };
                dequeue.execute(params![id, queued])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// Queues every message for the system's search, newest first (so
    /// recent mail is found first, and kept where the index has no room
    /// for all), and every one it has (as when it is turned on).
    pub fn system_search_queue_all(&self) -> Result<()> {
        self.write().execute_batch(
            "INSERT OR REPLACE INTO system_search_queue(id) SELECT id FROM messages ORDER BY date DESC;
             INSERT OR REPLACE INTO system_search_queue(id) SELECT id FROM system_search WHERE id NOT IN (SELECT id FROM messages);",
        )?;
        Ok(())
    }
    /// The system's index was emptied by itself (AppSearch's): nothing is
    /// listed there any more, and every message is given again, newest
    /// first.
    #[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]
    pub fn system_search_relist(&self) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute_batch(
            "DELETE FROM system_search;
             INSERT OR REPLACE INTO system_search_queue(id) SELECT id FROM messages ORDER BY date DESC;",
        )?;
        tx.commit()?;
        Ok(())
    }
    /// What the system's index took out by itself (AppSearch, to make room
    /// for newer mail): each `(account, name)` is no longer listed.
    #[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]
    pub fn system_search_unlist(&self, gone: &[(String, String)]) -> Result<()> {
        if gone.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut forget =
                tx.prepare_cached("DELETE FROM system_search WHERE account=?1 AND name=?2")?;
            for (account, name) in gone {
                forget.execute(params![account, name])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// How many messages wait for the system's search.
    pub fn system_search_waiting(&self) -> Result<usize> {
        let n: i64 =
            self.read()
                .query_row("SELECT COUNT(*) FROM system_search_queue", [], |r| r.get(0))?;
        Ok(n as usize)
    }
    /// Everything listed in the system's search: `(id, account, name)`.
    pub fn system_search_listed(&self) -> Result<Vec<(String, String, String)>> {
        let db = self.read();
        let mut q = db.prepare("SELECT id, account, name FROM system_search")?;
        let rows = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// Queues again whatever the system's search was given of `accounts`'
    /// mail (to be taken back out: accounts whose mail mustn't be there).
    pub fn system_search_requeue_accounts(&self, accounts: &[String]) -> Result<()> {
        if accounts.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut queue = tx.prepare_cached(
                "INSERT OR REPLACE INTO system_search_queue(id)
                 SELECT s.id FROM system_search s
                 WHERE s.account=?1 AND NOT EXISTS (SELECT 1 FROM system_search_queue q WHERE q.id=s.id)",
            )?;
            for account in accounts {
                queue.execute([account])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// Forgets what the system's search was given and what it waited for
    /// (once it has been emptied).
    pub fn system_search_forget(&self) -> Result<()> {
        self.write()
            .execute_batch("DELETE FROM system_search; DELETE FROM system_search_queue;")?;
        Ok(())
    }
}

impl Store {
    /// Reads the text of up to `batch` downloaded messages' attachments
    /// that haven't been read yet (`attachment_text::extract`), those after
    /// `after` by id, and indexes it with the rest of each message; moves
    /// `after` past them. Returns how many messages were read; 0 once every
    /// downloaded message with attachments after `after` has been. As for
    /// `index_texts`, a pass starts from `""`; a message downloaded behind
    /// it is read by the next pass.
    ///
    /// Sources are read one at a time, each let go before the next is read,
    /// and a batch stops once it has read `SOURCE_BATCH_BYTES` of them: what
    /// `batch` limits is rows, and a source may be tens of megabytes.
    ///
    /// Text read before by an older reader (`attachment_text::READER`) is
    /// read again where the message's attachments may now give more (from
    /// their list, without the source); and with OCR on (`ocr::for_store`),
    /// that of messages whose pictures or scans weren't read with it. A
    /// batch that reads with OCR stops after `OCR_BATCH_TIME`, as OCR takes
    /// seconds a picture.
    pub fn index_attachments(&self, after: &mut String, batch: usize) -> Result<usize> {
        use crate::manage::attachment_text::{self, Pictures};
        let engine = crate::manage::ocr::for_store(self);
        // Which, and how large, first: their sizes without their contents
        // (SQLite's length() of a blob doesn't read it); for text read by
        // an older reader, the attachments listed.
        type Candidate = (String, usize, bool, Option<String>);
        let candidates: Vec<Candidate> = {
            let db = self.read();
            let mut q = db.prepare_cached(&format!(
                "SELECT s.id, ifnull(length(s.raw),0)+ifnull(length(s.source),0), a.id IS NOT NULL,
                   CASE WHEN a.reader < ?3 THEN json_extract(m.data,'$.attachments') END
                 FROM message_sources s JOIN messages m ON m.id=s.id
                 LEFT JOIN message_attachment_text a ON a.id=s.id
                 WHERE s.id>?1 AND (a.id IS NULL OR a.reader < ?3 OR (?4 AND a.ocr = 1))
                   AND json_extract(m.data,'$.has_attachments') AND {DOWNLOADED_M}
                 ORDER BY s.id LIMIT ?2"
            ))?;
            q.query_map(
                params![
                    after.as_str(),
                    batch as i64,
                    attachment_text::READER,
                    engine.is_some()
                ],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?.max(0) as usize,
                        r.get::<_, bool>(2)?,
                        r.get::<_, Option<String>>(3)?,
                    ))
                },
            )?
            .collect::<rusqlite::Result<_>>()?
        };
        // Read without the write lock, nor a reader held while parsing:
        // inflating and parsing sources takes a while, and checks and
        // downloads write meanwhile.
        let mut found: Vec<(String, String, Pictures, bool)> = Vec::new();
        // Text read before that this reader would read the same: only
        // marked as read by it (and whether it may have pictures).
        let mut same: Vec<(String, Pictures)> = Vec::new();
        let mut bytes = 0;
        let started = std::time::Instant::now();
        for (id, size, existed, listed) in candidates {
            if !found.is_empty() && bytes + size > SOURCE_BATCH_BYTES {
                break;
            }
            if engine.is_some() && started.elapsed() > OCR_BATCH_TIME {
                break;
            }
            if let Some(listed) = listed
                && let Ok(list) = serde_json::from_str::<Vec<Attachment>>(&listed)
            {
                let (differently, pictures) = list.iter().fold((false, false), |acc, a| {
                    let (d, p) = attachment_text::read_differently(&a.mime, &a.name);
                    (acc.0 || d, acc.1 || p)
                });
                let ocr_now = engine.is_some() && pictures;
                if !differently && !ocr_now && !list.is_empty() {
                    same.push((
                        id,
                        if pictures {
                            Pictures::Unread
                        } else {
                            Pictures::None
                        },
                    ));
                    continue;
                }
            }
            bytes += size;
            let source = {
                use rusqlite::OptionalExtension;
                let db = self.read();
                let mut q = db.prepare_cached(&format!(
                    "SELECT {SOURCE_COLUMNS} FROM message_sources s WHERE s.id=?1"
                ))?;
                q.query_row([&id], |r| source_columns(r, 0)).optional()?
            };
            // A source that can't be read has no text to find. Nor has one
            // whose reading panics: it is kept as read (with no text) rather
            // than tried, and panicking, every time.
            let extracted = source
                .and_then(|(raw, source)| unpack(raw, source).ok().flatten())
                .and_then(|raw| {
                    std::panic::catch_unwind(|| attachment_text::extract(&raw, engine)).ok()
                })
                .unwrap_or_default();
            found.push((id, extracted.text, extracted.pictures, existed));
        }
        // Where the batch ended: the last message looked at, read or not.
        let last = match (found.last(), same.last()) {
            (Some((a, ..)), Some((b, _))) => a.max(b).clone(),
            (Some((a, ..)), None) => a.clone(),
            (None, Some((b, _))) => b.clone(),
            (None, None) => return Ok(0),
        };
        let ocr_column = |p: Pictures| match p {
            Pictures::None => 0i64,
            Pictures::Unread => 1,
            Pictures::Read => 2,
        };
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut keep = tx.prepare_cached(
                "INSERT OR REPLACE INTO message_attachment_text (id, text, reader, ocr) SELECT ?1, ?2, ?3, ?4 WHERE EXISTS (SELECT 1 FROM messages WHERE id=?1)",
            )?;
            for (id, text, pictures, existed) in &found {
                // Indexed again where there's text, or was (text read
                // again may differ).
                if keep.execute(params![
                    id,
                    text,
                    attachment_text::READER,
                    ocr_column(*pictures)
                ])? > 0
                    && (!text.is_empty() || *existed)
                {
                    index_text(&tx, id)?;
                }
            }
            let mut mark = tx.prepare_cached(
                "UPDATE message_attachment_text SET reader=?2, ocr=max(ocr, ?3) WHERE id=?1",
            )?;
            for (id, pictures) in &same {
                mark.execute(params![id, attachment_text::READER, ocr_column(*pictures)])?;
            }
        }
        tx.commit()?;
        *after = last;
        Ok(found.len() + same.len())
    }
    /// Messages whose subject, people, text or attachments' text hold every
    /// one of `words` (each a phrase, its last word's start enough) and
    /// none of `without`, in any account, best matches first: the local
    /// full-text search, which needs no server.
    pub fn search_texts(
        &self,
        words: &[String],
        without: &[String],
        limit: usize,
    ) -> Result<Vec<String>> {
        let Some(query) = fts_query(words, without) else {
            return Ok(Vec::new());
        };
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT t.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid WHERE message_text MATCH ?1 ORDER BY rank LIMIT ?2",
        )?;
        let ids = q
            .query_map(params![query, limit as i64], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    /// Whether some of `account`'s mail in `mailbox` (any of it, for All
    /// Mail and Starred) has only its headers and preview here: its text
    /// is in no local index, so only a server's search finds it.
    pub fn has_undownloaded(&self, account: &str, mailbox: &Mailbox) -> Result<bool> {
        use rusqlite::OptionalExtension;
        let which = if mailbox.folder().is_virtual() {
            "1"
        } else {
            "folder=?2"
        };
        Ok(self
            .read()
            .query_row(
                &format!("SELECT 1 FROM messages WHERE account=?1 AND {which} AND {NOT_DOWNLOADED} LIMIT 1"),
                params![account, mailbox.key()],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }
    /// Every cached message in a mailbox, newest first, without bodies: the
    /// catalog a message list shows. Opening a message reads its body.
    pub fn summaries(&self, account: &str, mailbox: impl Into<Mailbox>) -> Result<Vec<Mail>> {
        self.query_messages(account, mailbox.into(), usize::MAX >> 1, true)
    }
    /// The newest `limit` cached messages of a mailbox, newest first,
    /// without bodies.
    pub fn newest_summaries(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        self.query_messages(account, mailbox.into(), limit, true)
    }
    /// `summaries`, oldest first, given to `each` `batch` at a time rather
    /// than all at once: for work that goes through a whole mailbox one
    /// message after another (exporting it, emptying it), which held every
    /// message of a large one (each a few kB) for as long as it took. Read
    /// a page after another by date and id, so work that removes what it
    /// was given is read past, not again. A virtual mailbox (All Mail,
    /// Starred), which lists a message once however often it's kept, is
    /// given whole.
    pub fn each_summary_batch(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        batch: usize,
        mut each: impl FnMut(Vec<Mail>) -> Result<()>,
    ) -> Result<()> {
        let mailbox = mailbox.into();
        if mailbox.folder().is_virtual() {
            let mut all = self.summaries(account, mailbox)?;
            all.reverse();
            return each(all);
        }
        let batch = batch.max(1);
        let mut after = (i64::MIN, String::new());
        loop {
            let page = {
                let db = self.read();
                let mut q = db.prepare_cached(
                    "SELECT date, id, data FROM messages WHERE account=?1 AND folder=?2 AND (date, id) > (?3, ?4)
                     ORDER BY date, id LIMIT ?5",
                )?;
                let mut rows = q.query(params![
                    account,
                    mailbox.key(),
                    after.0,
                    after.1,
                    i64::try_from(batch).unwrap_or(i64::MAX)
                ])?;
                let mut page = Vec::with_capacity(batch);
                while let Some(row) = rows.next()? {
                    after = (row.get(0)?, row.get(1)?);
                    let mut mail: Mail = serde_json::from_str(row.get_ref(2)?.as_str()?)?;
                    mail.body = crate::manage::model::OptText::NONE;
                    mail.html = crate::manage::model::OptText::NONE;
                    page.push(mail);
                }
                page
            };
            if page.is_empty() {
                return Ok(());
            }
            let full = page.len() >= batch;
            each(page)?;
            if !full {
                return Ok(());
            }
        }
    }
    /// The cached messages of a mailbox dated `since` or later, each only
    /// as its id, account and date: what a check compares with what the
    /// server listed. From the (account, folder, date) index alone, no row
    /// read or parsed: `summaries` read and parsed every row of the mailbox
    /// (tens of thousands) on every check. A virtual mailbox (no index of
    /// its own) is read as `summaries` reads it.
    pub fn cached_since(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        since: i64,
    ) -> Result<Vec<Mail>> {
        let mailbox = mailbox.into();
        if mailbox.folder().is_virtual() {
            return Ok(self
                .summaries(account, mailbox)?
                .into_iter()
                .filter(|m| m.date >= since)
                .collect());
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id, date FROM messages WHERE account=?1 AND folder=?2 AND date>=?3",
        )?;
        let rows = q.query_map(params![account, mailbox.key(), since], |r| {
            Ok(Mail {
                id: r.get(0)?,
                account: account.to_owned().into(),
                date: r.get(1)?,
                ..Default::default()
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// What came to `account`'s Inbox since `since` (Unix seconds), newest
    /// first, for the Summary's activity: each message's date, sender's
    /// name and address, and whether it's unread. From the mailbox's index;
    /// no message is parsed whole.
    pub fn inbox_activity(&self, account: &str, since: i64) -> Result<Vec<ActivityRow>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT date, COALESCE(json_extract(data,'$.sender'),''), \
             COALESCE(json_extract(data,'$.from'),''), COALESCE(json_extract(data,'$.unread'),0) \
             FROM messages WHERE account=?1 AND folder=?2 AND date>=?3 ORDER BY date DESC LIMIT ?4",
        )?;
        let rows = q.query_map(
            params![
                account,
                Mailbox::from(Folder::Inbox).key(),
                since,
                ACTIVITY_ROWS as i64
            ],
            |r| {
                Ok(ActivityRow {
                    date: r.get(0)?,
                    sender: r.get(1)?,
                    from: r.get(2)?,
                    unread: r.get::<_, i64>(3)? != 0,
                })
            },
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// The newest `limit` cached messages in a mailbox, without bodies: what
    /// a check reports (new mail to announce, flags), not what is read.
    pub fn newest(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        self.query_messages(account, mailbox.into(), limit, true)
    }
    /// Cached message identities that start with `prefix`.
    pub fn cached_ids(
        &self,
        account: &str,
        prefix: &str,
    ) -> Result<std::collections::HashSet<String>> {
        let db = self.read();
        // A range of the primary key (ids sort bytewise): only the matching
        // rows are visited, not every message of the account.
        let mut q =
            db.prepare_cached("SELECT id FROM messages WHERE id >= ?2 AND id < ?3 AND account=?1")?;
        let end = format!("{prefix}\u{10FFFF}");
        let ids = q
            .query_map(params![account, prefix, end], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    /// As `cached_ids`, only those whose whole source is saved here.
    pub fn downloaded_ids(
        &self,
        account: &str,
        prefix: &str,
    ) -> Result<std::collections::HashSet<String>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT id FROM messages WHERE id >= ?2 AND id < ?3 AND account=?1 AND {DOWNLOADED}"
        ))?;
        let end = format!("{prefix}\u{10FFFF}");
        let ids = q
            .query_map(params![account, prefix, end], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    fn query_messages(
        &self,
        account: &str,
        mailbox: Mailbox,
        limit: usize,
        summaries: bool,
    ) -> Result<Vec<Mail>> {
        self.query_list(account, mailbox, limit, summaries, |_, data| {
            // Parsed where SQLite holds the text, without copying it first.
            let mut mail: Mail = serde_json::from_str(data)?;
            if summaries {
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
            }
            Ok(mail)
        })
    }
    /// `summaries` as the message list holds them (`MailRow`): rows of
    /// `reuse` (the list being replaced) whose stored JSON is unchanged are
    /// taken as they are, shared, rather than read again; only the others
    /// are parsed. A mailbox listed again after a sync that changed a few
    /// messages so holds its rows once, not twice while the new list is
    /// built, and parses only the few.
    #[cfg(test)]
    pub fn summary_rows(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        reuse: &RowReuse,
    ) -> Result<Vec<MailRow>> {
        self.summary_rows_into(account, mailbox, reuse, |row| row)
    }
    /// `summary_rows`, each row given to `into` as it's read, and what it
    /// makes of it kept: a long list made ready a row at a time holds only
    /// what it keeps of each, not every row at once.
    pub fn summary_rows_into<T>(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        reuse: &RowReuse,
        into: impl FnMut(MailRow) -> T,
    ) -> Result<Vec<T>> {
        self.query_list_into(
            account,
            mailbox.into(),
            usize::MAX >> 1,
            true,
            |id, data| {
                let source = row_source(data);
                if let Some(row) = reuse.get(id, source) {
                    return Ok(row);
                }
                let mut mail: Mail = serde_json::from_str(data)?;
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
                Ok(MailRow::read(mail, source))
            },
            into,
        )
    }
    /// A mailbox's rows, newest first, at most `limit`, each made by `make`
    /// from its id and stored JSON (with its text and HTML unless
    /// `summaries`).
    fn query_list<T: std::borrow::Borrow<Mail>>(
        &self,
        account: &str,
        mailbox: Mailbox,
        limit: usize,
        summaries: bool,
        make: impl FnMut(&str, &str) -> Result<T>,
    ) -> Result<Vec<T>> {
        self.query_list_into(account, mailbox, limit, summaries, make, |made| made)
    }
    /// `query_list`, each row kept as `into` makes it.
    fn query_list_into<T: std::borrow::Borrow<Mail>, U>(
        &self,
        account: &str,
        mailbox: Mailbox,
        limit: usize,
        summaries: bool,
        mut make: impl FnMut(&str, &str) -> Result<T>,
        mut into: impl FnMut(T) -> U,
    ) -> Result<Vec<U>> {
        let folder = mailbox.folder();
        let db = self.read();
        // Summaries without their text (no longer in `data`); whole
        // messages with it, from `message_bodies`.
        let (data, bodies) = if summaries {
            ("data", "")
        } else {
            (FULL_DATA, BODIES)
        };
        // All Mail is everything but drafts; Starred, the starred mail. An
        // ordinary mailbox is asked for alone, so that SQLite reads it from
        // the (account, folder, date) index rather than scanning and
        // sorting every message of the account.
        let which = virtual_listed(folder).unwrap_or("folder=?2");
        let mut q = db.prepare(&format!("SELECT messages.id, {data} FROM messages {bodies} WHERE account=?1 AND {which} ORDER BY date DESC, messages.id DESC LIMIT ?3"))?;
        let mut rows = q.query(params![
            account,
            mailbox.key(),
            if folder.is_virtual() {
                usize::MAX >> 1
            } else {
                limit
            }
        ])?;
        let mut result: Vec<U> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        while let Some(row) = rows.next()? {
            let made = make(row.get_ref(0)?.as_str()?, row.get_ref(1)?.as_str()?)?;
            let mail: &Mail = made.borrow();
            if folder != Folder::Starred || mail.starred {
                // A message in several mailboxes (Gmail's labels) is listed once.
                if folder.is_virtual()
                    && !seen.insert(if mail.message_id.is_empty() {
                        mail.id.clone()
                    } else {
                        mail.message_id.clone()
                    })
                {
                    continue;
                }
                result.push(into(made));
                // Rows come newest first: the rest would only be cut off.
                // (Virtual mailboxes ask SQLite for every row, as some are
                // left out above; reading and parsing them all for All Mail
                // cost as much as the account's whole cache.)
                if result.len() >= limit {
                    break;
                }
            }
        }
        result.truncate(limit);
        Ok(result)
    }
    pub fn save_messages(&self, messages: &[Mail]) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        write_messages(&tx, messages)?;
        tx.commit()?;
        Ok(())
    }
    /// Marks every cached message in `mailbox` read, in the database itself:
    /// reading each whole (bodies included) only to flip one flag cost as
    /// much memory as the mailbox's text.
    pub fn mark_mailbox_read(&self, account: &str, mailbox: impl Into<Mailbox>) -> Result<()> {
        let mailbox = mailbox.into();
        // Starred and All Mail gather rows of other mailboxes; they are
        // marked in place too, not read whole and written back. Every copy
        // of a message (Gmail's labels) is marked, as it is on the server.
        let which = virtual_rows(mailbox.folder()).unwrap_or("folder=?2");
        // The same condition as the `unread` index, so it finds the rows.
        self.write().execute(
            &format!("UPDATE messages SET data=json_set(data,'$.unread',json('false')) WHERE account=?1 AND {which} AND json_extract(data,'$.unread')"),
            params![account, mailbox.key()],
        )?;
        Ok(())
    }
    /// The newest `limit` unread messages of an ordinary mailbox, without
    /// bodies: a search of the `unread` index (by date), however much read
    /// mail is newer and however much unread mail is older.
    pub fn newest_unread(&self, account: &str, folder: Folder, limit: usize) -> Result<Vec<Mail>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(NEWEST_UNREAD)?;
        let mut rows = q.query(params![
            account,
            folder.key(),
            i64::try_from(limit).unwrap_or(i64::MAX)
        ])?;
        let mut out = Vec::with_capacity(limit.min(64));
        while let Some(row) = rows.next()? {
            let mut mail: Mail = serde_json::from_str(row.get_ref(0)?.as_str()?)?;
            mail.body = crate::manage::model::OptText::NONE;
            mail.html = crate::manage::model::OptText::NONE;
            out.push(mail);
        }
        Ok(out)
    }
    /// The newest flagged messages of `account` (any mailbox), without
    /// bodies, newest first: at most `limit`, found by the `starred` index.
    pub fn newest_starred(&self, account: &str, limit: usize) -> Result<Vec<Mail>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(NEWEST_STARRED)?;
        let mut rows = q.query(params![account, i64::try_from(limit).unwrap_or(i64::MAX)])?;
        let mut out = Vec::with_capacity(limit.min(64));
        while let Some(row) = rows.next()? {
            let mut mail: Mail = serde_json::from_str(row.get_ref(0)?.as_str()?)?;
            mail.body = crate::manage::model::OptText::NONE;
            mail.html = crate::manage::model::OptText::NONE;
            out.push(mail);
        }
        Ok(out)
    }
    /// The unread messages of `mailbox`, without bodies, newest first:
    /// what marking it read changes. Read mail isn't read at all.
    pub fn unread_summaries(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
    ) -> Result<Vec<Mail>> {
        let mailbox = mailbox.into();
        let which = virtual_rows(mailbox.folder()).unwrap_or("folder=?2");
        let db = self.read();
        let mut q = db.prepare(&format!(
            "SELECT data FROM messages WHERE account=?1 AND {which} AND json_extract(data,'$.unread') ORDER BY date DESC, id DESC"
        ))?;
        let mut rows = q.query(params![account, mailbox.key()])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(serde_json::from_str(row.get_ref(0)?.as_str()?)?);
        }
        Ok(out)
    }
    /// How many messages `mailbox` has cached, counted by the database
    /// rather than by reading them all.
    pub fn count_messages(&self, account: &str, mailbox: impl Into<Mailbox>) -> Result<usize> {
        let mailbox = mailbox.into();
        if let Some(rows) = virtual_listed(mailbox.folder()) {
            // Starred and All Mail count each message once, as they list it
            // (`query_messages`), by the database: reading every message of
            // the account into memory only to count them cost as much as
            // its whole cache, on every sidebar count.
            let n: i64 = self.read().query_row(
                &format!(
                    "SELECT COUNT(DISTINCT {LISTED_ONCE}) FROM messages WHERE account=?1 AND {rows}"
                ),
                params![account, mailbox.key()],
                |r| r.get(0),
            )?;
            return Ok(n as usize);
        }
        let n: i64 = self.read().query_row(
            "SELECT COUNT(*) FROM messages WHERE account=?1 AND folder=?2",
            params![account, mailbox.key()],
            |r| r.get(0),
        )?;
        Ok(n as usize)
    }
    /// The ids of `mailbox`'s unread cached messages, from the `unread`
    /// index, without reading the messages.
    pub fn unread_ids(&self, account: &str, mailbox: impl Into<Mailbox>) -> Result<Vec<String>> {
        let mailbox = mailbox.into();
        if let Some(rows) = virtual_listed(mailbox.folder()) {
            // As listed (`query_messages`): each message once, as its newest
            // copy, unread or not; by the database, not read whole.
            let db = self.read();
            // The unread ones (the `unread` index) with no newer copy listed
            // (the `message_id` index): numbering every message of the
            // account by its Message-ID sorted them all, to keep a few.
            let mut q = db.prepare_cached(&format!(
                "SELECT id FROM messages WHERE account=?1 AND {rows} AND json_extract(data,'$.unread')
                   AND NOT EXISTS (
                     SELECT 1 FROM messages o
                     WHERE json_extract(messages.data,'$.message_id') <> ''
                       AND json_extract(o.data,'$.message_id') = json_extract(messages.data,'$.message_id')
                       AND o.account=?1
                       AND (o.date > messages.date OR (o.date = messages.date AND o.id > messages.id))
                       AND {inner})
                 ORDER BY id",
                inner = rows.replace("data", "o.data").replace("folder", "o.folder"),
            ))?;
            let ids = q
                .query_map(params![account, mailbox.key()], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            return Ok(ids);
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id FROM messages WHERE account=?1 AND folder=?2 AND json_extract(data,'$.unread')",
        )?;
        let ids = q
            .query_map(params![account, mailbox.key()], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    /// RFC 3501 §6.3.5 (RFC 9051 §6.3.6): a renamed IMAP folder keeps its
    /// UIDVALIDITY and UIDs, so its cache can follow it instead of being
    /// downloaded again. Re-keys every reference to the folder's messages
    /// (ids `{account}:{old}:{validity}:{uid}`) to `new`, in one
    /// transaction: the messages (id, remote folder, mailbox key, thread
    /// ids), their parcel and receipt findings, the folder's sync state,
    /// drafts answering them, changes queued offline (including moves into
    /// `old`), reading choices, and snoozed mail waiting in it. Nothing
    /// survives naming the old prefix. See docs/design-mailboxid-renames.md.
    pub fn rename_mailbox(&self, account: &str, old: &str, new: &str) -> Result<()> {
        self.rename_mailbox_with(account, old, new, true)
    }
    /// `rename_mailbox` for a folder renamed offline, before the server
    /// has it: the cache follows the new name, but changes queued before
    /// the rename still name the old one, which the server has until the
    /// rename reaches it.
    pub fn rename_mailbox_cache(&self, account: &str, old: &str, new: &str) -> Result<()> {
        self.rename_mailbox_with(account, old, new, false)
    }
    fn rename_mailbox_with(
        &self,
        account: &str,
        old: &str,
        new: &str,
        queued_too: bool,
    ) -> Result<()> {
        let from = format!("{account}:{old}:");
        let to = format!("{account}:{new}:");
        let end = format!("{from}\u{10FFFF}");
        let rekey = |id: &str| -> Option<String> {
            id.strip_prefix(&from).map(|rest| format!("{to}{rest}"))
        };
        let (thread_from, thread_to) = (format!("t:{old}:"), format!("t:{new}:"));
        let mut db = self.write();
        let tx = db.transaction()?;
        // Pins kept here go with their messages, first (see `store_pins`).
        store_pins::carry_pins_renamed(&tx, account, old, new)?;
        // Messages: read whole (their JSON holds the id, folder and thread),
        // rewritten, and the source columns carried over untouched.
        let rows: Vec<(String, String)> = {
            let mut q = tx.prepare(
                "SELECT id, data FROM messages WHERE id >= ?2 AND id < ?3 AND account=?1",
            )?;
            q.query_map(params![account, from, end], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        for (id, data) in rows {
            let mut m: Mail = serde_json::from_str(&data)?;
            let Some(next) = rekey(&id) else { continue };
            m.id = next.clone();
            if m.remote_folder == old {
                m.remote_folder = new.to_owned().into();
            }
            if let Some(rest) = m.thread_id().strip_prefix(&thread_from) {
                let thread = format!("{thread_to}{rest}");
                m.set_thread_id(thread);
            }
            tx.execute(
                "UPDATE messages SET id=?2, folder=?3, data=json_remove(?4,'$.body','$.html') WHERE id=?1",
                params![id, next, m.mailbox().key(), m.metadata_json()?],
            )?;
        }
        // Parcel and receipt findings: keyed by message id, and naming it
        // in their sightings (`mail_id`).
        for table in ["parcel_scan", "receipt_scan", "trip_scan"] {
            let rows: Vec<(String, String)> = {
                let mut q = tx.prepare(&format!(
                    "SELECT id, data FROM {table} WHERE id >= ?2 AND id < ?3 AND account=?1"
                ))?;
                q.query_map(params![account, from, end], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?
            };
            for (id, data) in rows {
                let Some(next) = rekey(&id) else { continue };
                let data = data.replace(&format!("\"{from}"), &format!("\"{to}"));
                tx.execute(
                    &format!("UPDATE {table} SET id=?2, data=?3 WHERE id=?1"),
                    params![id, next, data],
                )?;
            }
        }
        // The folder's sync state (UIDVALIDITY, MODSEQ, …) moves with it.
        tx.execute(
            "UPDATE OR REPLACE mailbox_state SET remote=?3 WHERE account=?1 AND remote=?2",
            params![account, old, new],
        )?;
        // Drafts answering one of its messages.
        let drafts: Vec<(String, String)> = {
            let mut q = tx.prepare("SELECT id, data FROM drafts WHERE account=?1")?;
            q.query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        for (id, data) in drafts {
            let mut d: Draft = serde_json::from_str(&data)?;
            if let Some(next) = rekey(&d.original) {
                d.original = next;
                tx.execute(
                    "UPDATE drafts SET data=?2 WHERE id=?1",
                    params![id, serde_json::to_string(&d)?],
                )?;
            }
        }
        // Changes queued offline replay against the new name, with the same
        // UIDs; a move into the old name moves into the new one, and folder
        // changes naming it (or a folder inside it) name the new one.
        if queued_too {
            rewrite_queued(&tx, account, old, new, Some(&rekey))?;
        }
        // Reading choices and chosen text encodings, keyed by (account,
        // message id).
        type Key = fn(&str, &str) -> String;
        for (prefix, key_of) in [
            ("reading:", crate::manage::reading::message_key as Key),
            ("charset:", crate::manage::reading::charset_key as Key),
        ] {
            let readings: Vec<(String, String)> = {
                let lo = format!("{prefix}[{},", serde_json::to_string(account)?);
                let hi = format!("{lo}\u{10FFFF}");
                let mut q =
                    tx.prepare("SELECT key, value FROM preferences WHERE key >= ?1 AND key < ?2")?;
                q.query_map(params![lo, hi], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<rusqlite::Result<_>>()?
            };
            for (key, value) in readings {
                let Ok((acct, id)) = serde_json::from_str::<(String, String)>(&key[prefix.len()..])
                else {
                    continue;
                };
                if let Some(next) = rekey(&id) {
                    tx.execute("DELETE FROM preferences WHERE key=?1", [&key])?;
                    tx.execute(
                        "INSERT OR REPLACE INTO preferences VALUES (?1, ?2)",
                        params![key_of(&acct, &next), value],
                    )?;
                }
            }
        }
        // Snoozed mail waits in a folder by name.
        let snooze_key = format!("snoozed:{account}");
        let snoozed: Option<String> = {
            use rusqlite::OptionalExtension;
            tx.query_row(
                "SELECT value FROM preferences WHERE key=?1",
                [&snooze_key],
                |r| r.get(0),
            )
            .optional()?
        };
        if let Some(value) = snoozed
            && let Ok(mut list) =
                serde_json::from_str::<Vec<crate::manage::backend::snooze::Snoozed>>(&value)
            && list.iter().any(|s| s.folder == old)
        {
            for s in &mut list {
                if s.folder == old {
                    s.folder = new.to_owned();
                }
            }
            tx.execute(
                "UPDATE preferences SET value=?2 WHERE key=?1",
                params![snooze_key, serde_json::to_string(&list)?],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Moves the cached rows of server folders to their new names, (old,
    /// new) in order: a folder and those inside it, moved or renamed
    /// together, in the database itself rather than reading each message
    /// whole. One
    /// transaction, so a failure leaves every row where it was rather than
    /// some folders moved and others not; each statement uses the
    /// `mailbox` index.
    pub fn rename_remotes(&self, account: &str, moved: &[(String, String)]) -> Result<()> {
        self.rename_remotes_with(account, moved, true)
    }
    /// `rename_remotes` for folders renamed or moved offline, before the
    /// server has them: changes queued before still name the old folders
    /// (see `rename_mailbox_cache`).
    pub fn rename_remotes_cache(&self, account: &str, moved: &[(String, String)]) -> Result<()> {
        self.rename_remotes_with(account, moved, false)
    }
    fn rename_remotes_with(
        &self,
        account: &str,
        moved: &[(String, String)],
        queued_too: bool,
    ) -> Result<()> {
        if moved.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        // Changes queued offline name the folders' new names.
        if queued_too {
            for (old, new) in moved {
                rewrite_queued(&tx, account, old, new, None)?;
            }
        }
        {
            let mut update = tx.prepare_cached(
                "UPDATE messages SET folder=?3, data=json_set(data,'$.remote_folder',?4) WHERE account=?1 AND folder=?2",
            )?;
            for (old, new) in moved {
                // Pins kept here go with their messages, first.
                store_pins::carry_pins_moved(&tx, account, old, new)?;
                update.execute(params![
                    account,
                    Mailbox::Remote(old.clone()).key(),
                    Mailbox::Remote(new.clone()).key(),
                    new
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// Saves what reading a message found, keeping its flags and place as
    /// cached now: they may have changed since it was read. Returns the
    /// message as saved, or `None` when it is no longer cached (moved or
    /// deleted meanwhile), in which case nothing is saved.
    pub fn refresh_message(&self, read: &Mail) -> Result<Option<Mail>> {
        use rusqlite::OptionalExtension;
        let mut db = self.write();
        let tx = db.transaction()?;
        let current: Option<String> = tx
            .query_row("SELECT data FROM messages WHERE id=?1", [&read.id], |r| {
                r.get(0)
            })
            .optional()?;
        let Some(current) = current else {
            return Ok(None);
        };
        let current: Mail = serde_json::from_str(&current)?;
        let labels = current.labels().to_vec();
        let pinned = current.pinned();
        let mut next = Mail {
            unread: current.unread,
            starred: current.starred,
            folder: current.folder,
            remote_folder: current.remote_folder,
            ..read.clone()
        };
        next.set_shared_labels(&labels);
        next.set_pinned(pinned);
        write_messages(&tx, std::slice::from_ref(&next))?;
        tx.commit()?;
        Ok(Some(next))
    }
    /// Commit a completed download and its stable identity together. A failed
    /// write must never leave POP3 thinking a missing body was downloaded.
    pub fn save_download(&self, mail: &Mail, raw: &[u8]) -> Result<()> {
        let source = self.source_blob(&mail.id, raw, Some(mail))?;
        let mut db = self.write();
        let tx = db.transaction()?;
        write_messages(&tx, std::slice::from_ref(mail))?;
        tx.execute(SAVE_SOURCE, params![mail.id, source])?;
        tx.commit()?;
        Ok(())
    }
    /// Apply one verified IMAP snapshot atomically. Search identities cover the
    /// entire retention window, even if only the newest headers were requested.
    pub fn apply_snapshot(&self, snapshot: &MailboxSnapshot<'_>, messages: &[Mail]) -> Result<()> {
        let MailboxSnapshot {
            account,
            mailbox,
            remote,
            validity,
            ids,
            starred_only,
        } = snapshot;
        ensure!(
            *validity > 0,
            t!("manage-store-the-server-did-not-supply-a")
        );
        let prefix = format!("{account}:{remote}:{validity}:");
        let keep: std::collections::HashSet<_> = ids.iter().collect();
        ensure!(
            messages.iter().all(|m| m.account == *account
                && m.remote_folder == *remote
                && m.id.starts_with(&prefix)
                && keep.contains(&m.id)),
            t!("manage-store-invalid-mailbox-snapshot")
        );
        let mut db = self.write();
        let tx = db.transaction()?;
        // Invalidate old generations across standard and custom-folder views,
        // including snapshots obtained through the virtual Starred mailbox.
        tx.execute("DELETE FROM messages WHERE account=?1 AND json_extract(data,'$.remote_folder')=?2 AND substr(id,1,?3)<>?4", params![account, remote, prefix.chars().count(), prefix])?;
        if *starred_only {
            let old: Vec<String> = {
                let mut q = tx.prepare_cached("SELECT id FROM messages WHERE account=?1 AND json_extract(data,'$.remote_folder')=?2 AND json_extract(data,'$.starred')")?;
                q.query_map(params![account, remote], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?
            };
            for id in old {
                if !keep.contains(&id) {
                    change_data(&tx, &id, |mail| {
                        let was = mail.starred;
                        mail.starred = false;
                        was
                    })?;
                }
            }
        } else {
            let old: Vec<String> = {
                let mut q = tx.prepare("SELECT id FROM messages WHERE account=?1 AND folder=?2")?;
                q.query_map(params![account, mailbox.key()], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?
            };
            for id in old {
                if !keep.contains(&id) {
                    tx.prepare_cached("DELETE FROM messages WHERE id=?1")?
                        .execute([id])?;
                }
            }
        }
        write_messages(&tx, messages)?;
        tx.commit()?;
        Ok(())
    }
    /// The subscriptions detected in `accounts`' cached mail.
    pub fn subscriptions(
        &self,
        accounts: &[String],
    ) -> Result<Vec<crate::manage::subscriptions::Subscription>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT data FROM messages WHERE account=?1 AND json_extract(data,'$.list_unsubscribe') IS NOT NULL",
        )?;
        // Counted as read: every message from a list was held at once
        // before, tens of thousands in a large mailbox.
        let mut grouping = crate::manage::subscriptions::Grouping::default();
        for account in accounts {
            let mut rows = q.query([account])?;
            while let Some(row) = rows.next()? {
                if let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) {
                    grouping.add(&mail);
                }
            }
        }
        Ok(grouping.finish())
    }
    /// Fills `first_heard` from messages kept before it was (`batch` at a
    /// time, by id, from where the last batch ended). Returns how many
    /// messages were looked at; 0 once all were.
    pub fn fill_first_heard(&self, batch: usize) -> Result<usize> {
        use rusqlite::OptionalExtension;
        let Some(after) = self.preference(FIRST_HEARD_FILL) else {
            return Ok(0);
        };
        // Found with a reader: the writer isn't held while looking.
        let found: Option<(String, i64)> = self
            .read()
            .query_row(
                "SELECT max(id), count(*) FROM (SELECT id FROM messages WHERE id > ?1 ORDER BY id LIMIT ?2)",
                params![after, batch as i64],
                |r| Ok((r.get::<_, Option<String>>(0)?, r.get(1)?)),
            )
            .optional()?
            .and_then(|(last, n)| last.map(|l| (l, n)));
        let Some((last, n)) = found else {
            self.remove_preference(FIRST_HEARD_FILL)?;
            return Ok(0);
        };
        self.write().execute(
            &heard_sql(
                "m",
                "SELECT account, {address}, min(date) FROM messages m
                   WHERE id > ?1 AND id <= ?2 AND folder <> 'sent' AND date > 0 AND {address} LIKE '%_@_%'
                   GROUP BY account, {address}",
            ),
            params![after, last],
        )?;
        self.set_preference(FIRST_HEARD_FILL, &last)?;
        Ok(n as usize)
    }
    /// When mail from `address` first arrived in `account` (its oldest
    /// message from them), where any did.
    pub fn first_heard_from(&self, account: &str, address: &str) -> Result<Option<i64>> {
        let address = address.trim().to_lowercase();
        if address.is_empty() || !address.contains('@') {
            return Ok(None);
        }
        use rusqlite::OptionalExtension;
        let db = self.read();
        Ok(db
            .query_row(
                "SELECT date FROM first_heard WHERE account=?1 AND address=?2",
                params![account, address],
                |r| r.get(0),
            )
            .optional()?)
    }
    /// Everyone `accounts` have written to: the addresses in their sent
    /// mail's To and Cc, lowercase (`categories::Known`).
    pub fn correspondents(&self, accounts: &[String]) -> Result<HashSet<String>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT json_extract(data,'$.to'), json_extract(data,'$.cc') FROM messages WHERE account=?1 AND folder='sent'",
        )?;
        let mut out = HashSet::new();
        for account in accounts {
            let mut rows = q.query([account])?;
            while let Some(row) = rows.next()? {
                for i in 0..2 {
                    if let Some(list) = row.get_ref(i)?.as_str_or_null()? {
                        out.extend(crate::manage::categories::addresses_in(list));
                    }
                }
            }
        }
        Ok(out)
    }
    /// The From and shown sender name of `account`'s latest `limit`
    /// messages in `folder`, newest first, each cut to
    /// `ADDRESSING_CHARS` characters (`impersonation::Familiar`). Read
    /// along the `mailbox` index, so only those rows are looked at.
    pub fn recent_senders(
        &self,
        account: &str,
        folder: Folder,
        limit: usize,
    ) -> Result<Vec<(String, String)>> {
        self.recent_addressing(account, folder, "from", "sender", limit)
    }
    /// The To and Cc of `account`'s latest `limit` sent messages, newest
    /// first, each cut to `ADDRESSING_CHARS` characters.
    pub fn recent_recipients(&self, account: &str, limit: usize) -> Result<Vec<(String, String)>> {
        self.recent_addressing(account, Folder::Sent, "to", "cc", limit)
    }
    fn recent_addressing(
        &self,
        account: &str,
        folder: Folder,
        first: &str,
        second: &str,
        limit: usize,
    ) -> Result<Vec<(String, String)>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT substr(coalesce(json_extract(data,'$.{first}'),''),1,{ADDRESSING_CHARS}),
                    substr(coalesce(json_extract(data,'$.{second}'),''),1,{ADDRESSING_CHARS})
               FROM messages WHERE account=?1 AND folder=?2 ORDER BY date DESC LIMIT ?3"
        ))?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let rows = q.query_map(params![account, folder.key(), limit], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// The text of messages, lowercase, for searching the Summary's
    /// packages by what their emails say: by message id, as `parcels`
    /// reads them (the kept text, the HTML's text, or the downloaded
    /// source's; else the preview), up to `PARCEL_SEARCH_TEXT` characters
    /// each. Encrypted mail gives only its preview. Read on several
    /// threads, a batch at a time.
    ///
    /// Each text is kept as its distinct words, once each (`distinct_words`):
    /// the search looks for each of its words within the text's words,
    /// which that finds the same, in a fraction of the memory (the window
    /// holds every package's and receipt's emails' text while it searches).
    pub fn parcel_search_texts(&self, ids: &[String]) -> Result<HashMap<String, String>> {
        let mut out = HashMap::new();
        self.source_batches(ids.iter().map(String::as_str), PARCEL_BATCH, |rows| {
            let texts = parallel_map(rows, |(id, data, raw, source)| {
                let raw = unpack_scan(raw, source);
                let text = serde_json::from_str::<Mail>(&data).ok().map(|mail| {
                    let read = ParcelText::of(mail, raw.as_deref());
                    let text: String = read.text().chars().take(PARCEL_SEARCH_TEXT).collect();
                    distinct_words(&text.to_lowercase())
                });
                (id, text)
            });
            out.extend(texts.into_iter().filter_map(|(id, text)| Some((id, text?))));
            Ok(())
        })?;
        Ok(out)
    }
    /// Every parcel `accounts`' cached mail tells of, outside Sent, Drafts
    /// and Spam, last updated first (see `parcels::summarize`), and the
    /// shipping mail known only by its headers, to download (newest first).
    ///
    /// What was found in each message is kept in `parcel_scan`, with
    /// whether its text had been downloaded and how it was read, so a
    /// message is read again only once it is downloaded, or the way of
    /// reading (`PARCEL_SCAN`, the model) changes. Messages whose text
    /// wasn't kept are read from their downloaded source, or from their
    /// HTML's text; encrypted ones, and those not downloaded, only by their
    /// subject and preview. (The Summary and the widgets read them with
    /// receipts and trips, `summary_scan` and `mail_kinds`.)
    #[cfg(test)]
    pub fn parcels(
        &self,
        accounts: &[String],
        model: Option<&crate::manage::local_ai::parcel::Confirmer>,
    ) -> Result<ParcelScan> {
        let mut out = ParcelsFound::keeping_ids();
        for account in accounts {
            self.scan_account(account, false, &["parcel_scan"], |page| {
                self.parcels_in(account, page, model, &mut out)
            })?;
        }
        Ok(out.scan())
    }
    /// What the Summary shows of `accounts`' mail: its parcels, receipts
    /// and trips, as `parcels`, `receipts` and `trips` find them, each
    /// account's messages listed once for all three (rather than once each).
    pub fn summary_scan(
        &self,
        accounts: &[String],
        model: Option<&crate::manage::local_ai::parcel::Confirmer>,
    ) -> Result<SummaryScan> {
        let mut parcels = ParcelsFound::keeping_ids();
        let mut receipts = ReceiptsFound::default();
        let mut trips = store_trips::TripsFound::default();
        for account in accounts {
            self.scan_account(account, false, &SCAN_TABLES, |page| {
                self.parcels_in(account, page, model, &mut parcels)?;
                self.receipts_in(account, page, &mut receipts)?;
                self.trips_in(account, page, &mut trips)
            })?;
        }
        Ok(SummaryScan {
            parcels: parcels.scan(),
            receipts: receipts.scan(),
            trips: trips.scan(),
        })
    }
    /// The way of reading parcels `parcel_scan` rows were found with.
    fn parcel_version(model: Option<&crate::manage::local_ai::parcel::Confirmer>) -> i64 {
        Self::parcel_version_with(model.is_some())
    }
    /// `parcel_version`, for parcels read with the model or without.
    fn parcel_version_with(model: bool) -> i64 {
        PARCEL_SCAN * 2 + i64::from(model)
    }
    /// `parcels` for one account, whose messages are `listed`, added to `out`.
    fn parcels_in(
        &self,
        account: &str,
        listed: &[ScanRow],
        model: Option<&crate::manage::local_ai::parcel::Confirmer>,
        out: &mut ParcelsFound,
    ) -> Result<()> {
        use crate::manage::parcels::{self, MailText, Parcel, Sighting};
        let version = Self::parcel_version(model);
        let download_since = chrono::Utc::now().timestamp() - PARCEL_DOWNLOAD_DAYS * 86_400;
        // What was found before comes with each row (`ScanRow::parcel`);
        // what's found now, by the row's place in `listed`.
        let mut fresh: Vec<(String, bool, Vec<Parcel>)> = Vec::new();
        let mut results: Vec<Option<Vec<Parcel>>> = vec![None; listed.len()];
        let mut unread: HashMap<&str, usize> = HashMap::new();
        for (i, row) in listed.iter().enumerate() {
            if !row.looked_through() {
                continue;
            }
            out.scanned += 1;
            match &row.parcel {
                Some((state, v, data)) if *state == row.content && *v == version => {
                    let list: Vec<Parcel> = data
                        .as_deref()
                        .and_then(|d| serde_json::from_str(d).ok())
                        .unwrap_or_default();
                    results[i] = Some(list);
                }
                // Downloaded, but nothing in its subject, preview or
                // sender is about orders or shipping: not worth
                // reading whole (in a large mailbox, minutes of work).
                _ if row.content
                    && !parcels::worth_reading(&row.subject, &row.snippet, &row.from) =>
                {
                    fresh.push((row.id.clone(), true, Vec::new()));
                    results[i] = Some(Vec::new());
                }
                _ if row.content => {
                    unread.insert(row.id.as_str(), i);
                }
                _ => {
                    let list = parcels::find_in_mail(
                        &MailText {
                            subject: &row.subject,
                            text: &row.snippet,
                            html: None,
                            sent: row.date,
                        },
                        model,
                    );
                    fresh.push((row.id.clone(), false, list.clone()));
                    results[i] = Some(list);
                }
            }
            // A message saying a delivery moved is downloaded however
            // old: without it an old parcel never reaches "Delivered".
            if !row.content
                && (row.date >= download_since || parcels::delivery_news(&row.subject))
                && parcels::looks_like_shipping(&row.subject, &row.snippet, &row.from)
            {
                out.to_download
                    .push((row.date, account.to_owned(), row.id.clone()));
            }
        }
        // In batches, so other work gets the cache in between. Each
        // batch's sources are inflated, parsed and read on several
        // threads; with the model, which reads on one thread, only the
        // first two.
        let with_model = model.is_some();
        let order: Vec<&str> = listed
            .iter()
            .map(|r| r.id.as_str())
            .filter(|id| unread.contains_key(id))
            .collect();
        self.source_batches(order, PARCEL_BATCH, |rows| {
            let read = parallel_map(rows, |(id, data, raw, source)| {
                // A source that can't be read leaves the cached text.
                let raw = unpack_scan(raw, source);
                let readable = serde_json::from_str::<Mail>(&data)
                    .ok()
                    .map(|mail| ParcelText::of(mail, raw.as_deref()));
                let found = readable
                    .as_ref()
                    .filter(|_| !with_model)
                    .map(|r| r.find(None));
                (id, readable, found)
            });
            for (id, readable, found) in read {
                let list = match (found, readable) {
                    (Some(list), _) => list,
                    (None, Some(r)) => r.find(model),
                    (None, None) => Vec::new(),
                };
                fresh.push((id.clone(), true, list.clone()));
                if let Some(&i) = unread.get(id.as_str()) {
                    results[i] = Some(list);
                }
            }
            Ok(())
        })?;
        if !fresh.is_empty() {
            let mut db = self.write();
            let tx = db.transaction()?;
            {
                let mut put = tx.prepare(
                    "INSERT OR REPLACE INTO parcel_scan (id, account, state, version, data) VALUES (?1, ?2, ?3, ?4, ?5)",
                )?;
                for (id, content, list) in &fresh {
                    put.execute(params![
                        id,
                        account,
                        i64::from(*content),
                        version,
                        serde_json::to_string(list)?
                    ])?;
                }
            }
            tx.commit()?;
        }
        for (row, list) in listed.iter().zip(results) {
            let Some(list) = list else {
                continue;
            };
            // Which messages were looked at, only for those asking: the
            // widgets don't, and it is every message's id.
            if out.keep_ids {
                out.looked_at.insert(row.id.clone());
                if !list.is_empty() {
                    out.with_parcels.insert(row.id.clone());
                }
            }
            for parcel in list {
                out.found.push((
                    parcel,
                    Sighting {
                        account: account.to_owned(),
                        mail_id: row.id.clone(),
                        message_id: row.message_id.clone(),
                        mailbox: row.mailbox(),
                        subject: row.subject.clone(),
                        sender: if row.sender.is_empty() {
                            row.from.clone()
                        } else {
                            row.sender.clone()
                        },
                        sent: row.date,
                    },
                ));
            }
        }
        Ok(())
    }
    /// Every receipt `accounts`' cached mail holds, outside Sent, Drafts
    /// and Spam, newest first (see `receipts::summarize`), and how many
    /// messages were looked at.
    ///
    /// As with `parcels`, what was found in each message is kept (in
    /// `receipt_scan`), so a message is read again only once its text is
    /// downloaded or the way of reading (`RECEIPT_SCAN`) changes. Only
    /// downloaded mail whose subject or sender may be a receipt's
    /// (`receipts::worth_reading`) is read whole; mail not downloaded is
    /// read by its subject and preview.
    #[cfg(test)]
    pub fn receipts(&self, accounts: &[String]) -> Result<ReceiptScan> {
        let mut out = ReceiptsFound::default();
        for account in accounts {
            self.scan_account(account, false, &["receipt_scan"], |page| {
                self.receipts_in(account, page, &mut out)
            })?;
        }
        Ok(out.scan())
    }
    /// `receipts` for one account, whose messages are `listed`, added to `out`.
    fn receipts_in(
        &self,
        account: &str,
        listed: &[ScanRow],
        out: &mut ReceiptsFound,
    ) -> Result<()> {
        use crate::manage::parcels::Sighting;
        use crate::manage::receipts::{self, MailText, Receipt};
        let download_since = chrono::Utc::now().timestamp() - PARCEL_DOWNLOAD_DAYS * 86_400;
        // As `parcels`: none kept for messages that hold no receipt.
        let mut fresh: Vec<(String, bool, Option<Receipt>)> = Vec::new();
        let mut results: Vec<Option<Receipt>> = vec![None; listed.len()];
        let mut unread: HashMap<&str, usize> = HashMap::new();
        for (i, row) in listed.iter().enumerate() {
            if !row.looked_through() {
                continue;
            }
            out.scanned += 1;
            let from = row.sender_line();
            if !row.content
                && row.date >= download_since
                && receipts::worth_downloading(&row.subject, &from)
            {
                out.to_download
                    .push((row.date, account.to_owned(), row.id.clone()));
            }
            match &row.receipt {
                Some((state, v, data)) if *state == row.content && *v == RECEIPT_SCAN => {
                    let r: Option<Receipt> = data
                        .as_deref()
                        .and_then(|d| serde_json::from_str(d).ok())
                        .unwrap_or_default();
                    results[i] = r;
                }
                _ if !receipts::worth_reading(&row.subject, &from) => {
                    fresh.push((row.id.clone(), row.content, None));
                }
                _ if row.content => {
                    unread.insert(row.id.as_str(), i);
                }
                _ => {
                    let r = receipts::find(&MailText {
                        subject: &row.subject,
                        text: &row.snippet,
                        html: None,
                        from: &from,
                    });
                    fresh.push((row.id.clone(), false, r.clone()));
                    results[i] = r;
                }
            }
        }
        let order: Vec<&str> = listed
            .iter()
            .map(|r| r.id.as_str())
            .filter(|id| unread.contains_key(id))
            .collect();
        self.source_batches(order, PARCEL_BATCH, |rows| {
            let read = parallel_map(rows, |(id, data, raw, source)| {
                let raw = unpack_scan(raw, source);
                let r = serde_json::from_str::<Mail>(&data).ok().and_then(|mail| {
                    let from = format!("{} <{}>", mail.sender, mail.from);
                    let read = ParcelText::of(mail, raw.as_deref());
                    receipts::find(&MailText {
                        subject: &read.mail.subject,
                        text: read.text(),
                        html: read.mail.html.as_deref(),
                        from: &from,
                    })
                });
                (id, r)
            });
            for (id, r) in read {
                fresh.push((id.clone(), true, r.clone()));
                if let Some(&i) = unread.get(id.as_str()) {
                    results[i] = r;
                }
            }
            Ok(())
        })?;
        if !fresh.is_empty() {
            let mut db = self.write();
            let tx = db.transaction()?;
            {
                let mut put = tx.prepare(
                    "INSERT OR REPLACE INTO receipt_scan (id, account, state, version, data) VALUES (?1, ?2, ?3, ?4, ?5)",
                )?;
                for (id, content, r) in &fresh {
                    put.execute(params![
                        id,
                        account,
                        i64::from(*content),
                        RECEIPT_SCAN,
                        serde_json::to_string(r)?
                    ])?;
                }
            }
            tx.commit()?;
        }
        for (row, receipt) in listed.iter().zip(results) {
            let Some(receipt) = receipt else {
                continue;
            };
            out.found.push((
                receipt,
                Sighting {
                    account: account.to_owned(),
                    mail_id: row.id.clone(),
                    message_id: row.message_id.clone(),
                    mailbox: row.mailbox(),
                    subject: row.subject.clone(),
                    sender: if row.sender.is_empty() {
                        row.from.clone()
                    } else {
                        row.sender.clone()
                    },
                    sent: row.date,
                },
            ));
        }
        Ok(())
    }
    /// An account's scan generation: changes with every write, by any
    /// process, that changes what `parcels` and `receipts` look at in its
    /// messages (see the triggers made in `open`).
    fn scan_generation(&self, account: &str) -> Result<i64> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .query_row(
                "SELECT generation FROM scan_generation WHERE account=?1",
                [account],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0))
    }
    /// The parcels, receipts and trips of `accounts`' mail, as `parcels`,
    /// `receipts` and `trips` find them, for the widgets: an account whose
    /// scan generation hasn't changed since the last call (with the same way
    /// of reading parcels) isn't looked through again, and one that has is
    /// listed once for all three. What is kept is what was found in the
    /// mail; it is summed up (which depends on the day) on every call.
    /// `with_model` says whether parcels are read with Local AI's model;
    /// `load` loads it only once an account must be looked through again
    /// (as `scan_findings`): most publishes need none, and it's read from
    /// disk.
    pub fn widget_scans(
        &self,
        accounts: &[String],
        with_model: bool,
        load: impl FnOnce() -> Option<crate::manage::local_ai::parcel::Confirmer>,
    ) -> Result<WidgetScans> {
        let version = Self::parcel_version_with(with_model);
        // Summarized again only when something it summarizes changed, or
        // an hour on (what's late depends on the time): each widget publish
        // otherwise summarized every account's findings again.
        let key = self.scan_generations(accounts)?;
        let hour = chrono::Utc::now().timestamp() / 3600;
        if let Some(kept) = self
            .widget_summary
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            && kept.key == key
            && kept.parcel_version == version
            && kept.hour == hour
        {
            return Ok(kept.scans.clone());
        }
        let loaded = std::cell::OnceCell::new();
        let load = std::cell::Cell::new(Some(load));
        let model = || {
            loaded
                .get_or_init(|| load.take().and_then(|load| load()))
                .as_ref()
        };
        let model = || if with_model { model() } else { None };
        let found = self.findings_for(&key, version, &model)?;
        let scans = WidgetScans {
            parcels: crate::manage::parcels::summarize(found.parcels),
            receipts: crate::manage::receipts::summarize(found.receipts),
            trips: crate::manage::trips::summarize(found.trips),
        };
        *self
            .widget_summary
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(WidgetSummary {
            key,
            parcel_version: version,
            hour,
            scans: scans.clone(),
        });
        Ok(scans)
    }
    /// What each message of `accounts`' mail tells of parcels, receipts and
    /// trips, before they're gathered (`parcels::summarize`,
    /// `receipts::summarize`, `trips::summarize`): for a reader that keeps
    /// some messages out first (`automation::extracts`, which leaves out
    /// what programs may not read). Shares `widget_scans`' findings, so an
    /// account whose mail didn't change isn't looked through again.
    /// `with_model` says whether parcels are read with Local AI's model, as
    /// the widgets and the Summary read them (so the findings kept stay
    /// theirs); `load` loads it, only once an account must be looked
    /// through again (it takes a while, and most calls need none).
    pub fn scan_findings(
        &self,
        accounts: &[String],
        with_model: bool,
        load: impl FnOnce() -> Option<crate::manage::local_ai::parcel::Confirmer>,
    ) -> Result<ScanFindings> {
        let key = self.scan_generations(accounts)?;
        let loaded = std::cell::OnceCell::new();
        let load = std::cell::Cell::new(Some(load));
        let model = || {
            loaded
                .get_or_init(|| load.take().and_then(|load| load()))
                .as_ref()
        };
        let model = || if with_model { model() } else { None };
        self.findings_for(&key, Self::parcel_version_with(with_model), &model)
    }
    /// Each of `accounts` with its scan generation (`scan_generation`).
    fn scan_generations(&self, accounts: &[String]) -> Result<Vec<(String, i64)>> {
        let mut key: Vec<(String, i64)> = Vec::with_capacity(accounts.len());
        for account in accounts {
            key.push((account.clone(), self.scan_generation(account)?));
        }
        Ok(key)
    }
    /// What `scan_findings` gives for `key` (accounts and their scan
    /// generations), parcels read the way `version` says: each account's
    /// findings as kept since its generation last changed, else looked
    /// through once for all three, and kept. `model` gives the parcel model
    /// when an account's parcels are read again (and only then); where it
    /// gives none after all, what's kept says so (`parcel_version`).
    fn findings_for<'m>(
        &self,
        key: &[(String, i64)],
        version: i64,
        model: &dyn Fn() -> Option<&'m crate::manage::local_ai::parcel::Confirmer>,
    ) -> Result<ScanFindings> {
        let mut out = ScanFindings::default();
        for (account, generation) in key {
            let generation = *generation;
            let kept = self
                .widget_scans
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(account)
                .filter(|k| k.generation == generation)
                .cloned();
            let parcels_kept = kept
                .as_ref()
                .and_then(|k| (k.parcel_version == version).then(|| k.parcels.clone()));
            let receipts_kept = kept.as_ref().map(|k| k.receipts.clone());
            let trips_kept = kept.as_ref().map(|k| k.trips.clone());
            let (found_parcels, found_receipts, found_trips) =
                match (parcels_kept, receipts_kept, trips_kept) {
                    (Some(p), Some(r), Some(t)) => (p, r, t),
                    (p, r, t) => {
                        // Only the scans not kept, a page of messages at a
                        // time for all of them.
                        let mut parcels = p.is_none().then(ParcelsFound::default);
                        let mut receipts = r.is_none().then(ReceiptsFound::default);
                        let mut trips = t.is_none().then(store_trips::TripsFound::default);
                        let mut parcel_version = version;
                        let model = if parcels.is_some() {
                            let model = model();
                            parcel_version = Self::parcel_version(model);
                            model
                        } else {
                            None
                        };
                        let tables: Vec<&'static str> = [
                            (parcels.is_some(), SCAN_TABLES[0]),
                            (receipts.is_some(), SCAN_TABLES[1]),
                            (trips.is_some(), SCAN_TABLES[2]),
                        ]
                        .into_iter()
                        .filter_map(|(run, table)| run.then_some(table))
                        .collect();
                        self.scan_account(account, false, &tables, |page| {
                            if let Some(out) = parcels.as_mut() {
                                self.parcels_in(account, page, model, out)?;
                            }
                            if let Some(out) = receipts.as_mut() {
                                self.receipts_in(account, page, out)?;
                            }
                            if let Some(out) = trips.as_mut() {
                                self.trips_in(account, page, out)?;
                            }
                            Ok(())
                        })?;
                        let p = p.unwrap_or_else(|| {
                            Arc::new(parcels.map(|o| o.found).unwrap_or_default())
                        });
                        let r = r.unwrap_or_else(|| {
                            Arc::new(receipts.map(|o| o.found).unwrap_or_default())
                        });
                        let t = t.unwrap_or_else(|| {
                            Arc::new(trips.map(|o| o.found).unwrap_or_default())
                        });
                        self.widget_scans
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(
                                account.clone(),
                                WidgetScan {
                                    generation,
                                    parcel_version,
                                    parcels: p.clone(),
                                    receipts: r.clone(),
                                    trips: t.clone(),
                                },
                            );
                        (p, r, t)
                    }
                };
            out.parcels.extend(found_parcels.iter().cloned());
            out.receipts.extend(found_receipts.iter().cloned());
            out.trips.extend(found_trips.iter().cloned());
        }
        Ok(out)
    }
    /// Hands `account`'s messages, as `parcels`, `receipts` and `trips`
    /// look through them (without their text, with what each found in
    /// them before), to `each` a page (`SCAN_PAGE` rows) at a time: never
    /// a whole mailbox at once. Mail pending sending, sent and drafted
    /// isn't listed, nor Spam's unless `with_junk`. Then what `tables`
    /// (those of the scans `each` ran) kept of messages gone, or no longer
    /// looked through, is forgotten.
    fn scan_account(
        &self,
        account: &str,
        with_junk: bool,
        tables: &[&'static str],
        mut each: impl FnMut(&[ScanRow]) -> Result<()>,
    ) -> Result<()> {
        #[cfg(test)]
        self.scan_rows_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // The rows first, by rowid alone (from an index, 8 bytes each),
        // then a page of them at a time: paging by a key in SQL sorted the
        // whole account again for each page.
        let mut rows: Vec<i64> = {
            let db = self.read();
            let junk = if with_junk { "" } else { " AND folder<>'junk'" };
            let mut q = db.prepare_cached(&format!(
                "SELECT rowid FROM messages WHERE account=?1 AND folder NOT IN ('sent','drafts'){junk}"
            ))?;
            q.query_map([account], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        rows.sort_unstable();
        let mut looked = 0;
        for chunk in rows.chunks(SCAN_PAGE) {
            let page = self.scan_page(chunk)?;
            looked += page.iter().filter(|r| r.looked_through()).count();
            each(&page)?;
        }
        drop(rows);
        for table in tables {
            self.forget_gone_scans(table, account, looked)?;
        }
        Ok(())
    }
    /// One page of `scan_account`: the messages of rowids `rows` still
    /// there, and not pending sending.
    fn scan_page(&self, rows: &[i64]) -> Result<Vec<ScanRow>> {
        let db = self.read();
        let trip_bytes = store_trips::TRIP_ROW_BYTES;
        let mut q = db.prepare_cached(&format!(
            "SELECT messages.rowid, messages.id, json_extract(messages.data,'$.folder'), \
             json_extract(messages.data,'$.remote_folder'), messages.date, \
             coalesce(json_extract(messages.data,'$.subject'),''), coalesce(json_extract(messages.data,'$.snippet'),''), \
             coalesce(json_extract(messages.data,'$.from'),''), coalesce(json_extract(messages.data,'$.sender'),''), \
             coalesce(json_extract(messages.data,'$.message_id'),''), \
             (b.body IS NOT NULL OR coalesce(b.html,'')!='' OR messages.{DOWNLOADED}), \
             p.state, p.version, nullif(p.data,'[]'), \
             r.state, r.version, nullif(r.data,'null'), \
             t.state, t.version, \
             CASE WHEN t.data='[]' OR length(CAST(t.data AS BLOB))>{trip_bytes} THEN NULL ELSE t.data END \
             FROM messages {BODIES_ON} \
             LEFT JOIN parcel_scan p ON p.id=messages.id AND p.account=messages.account \
             LEFT JOIN receipt_scan r ON r.id=messages.id AND r.account=messages.account \
             LEFT JOIN trip_scan t ON t.id=messages.id AND t.account=messages.account \
             WHERE messages.rowid IN (SELECT value FROM json_each(?1)) \
             AND NOT coalesce(json_extract(messages.data,'$.pending'),0) \
             ORDER BY messages.rowid"
        ))?;
        let kept = |r: &rusqlite::Row, at: usize| -> rusqlite::Result<ScanKept> {
            Ok(match r.get::<_, Option<i64>>(at)? {
                Some(state) => Some((state != 0, r.get(at + 1)?, r.get(at + 2)?)),
                None => None,
            })
        };
        let rows = serde_json::to_string(rows)?;
        let rows = q
            .query_map([rows], |r| {
                Ok(ScanRow {
                    id: r.get(1)?,
                    folder: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    remote: r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    date: r.get(4)?,
                    subject: r.get(5)?,
                    snippet: r.get(6)?,
                    from: r.get(7)?,
                    sender: r.get(8)?,
                    message_id: r.get(9)?,
                    content: r.get::<_, i64>(10)? != 0,
                    parcel: kept(r, 11)?,
                    receipt: kept(r, 14)?,
                    trip: kept(r, 17)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }
    /// Forgets what scan table `table` kept of `account`'s messages gone,
    /// or no longer looked through (moved to Spam, say), once it keeps
    /// more of them than the `looked` just looked through.
    fn forget_gone_scans(&self, table: &str, account: &str, looked: usize) -> Result<()> {
        debug_assert!(["parcel_scan", "receipt_scan", "trip_scan"].contains(&table));
        let kept: i64 = self.read().query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE account=?1"),
            [account],
            |r| r.get(0),
        )?;
        if usize::try_from(kept).unwrap_or(0) <= looked {
            return Ok(());
        }
        self.write().execute(
            &format!(
                "DELETE FROM {table} WHERE account=?1 AND id NOT IN \
                 (SELECT id FROM messages WHERE account=?1 AND folder NOT IN ('sent','drafts','junk') \
                 AND NOT coalesce(json_extract(data,'$.pending'),0))"
            ),
            [account],
        )?;
        Ok(())
    }
    /// The kept data and saved source of messages, by id: (id, data, raw,
    /// source), for `unpack`, handed to `each` a batch at a time. A batch
    /// has at most `max_rows` rows and, unless one row alone is larger,
    /// `SOURCE_BATCH_BYTES` of saved data; the cache is free for other
    /// work between batches. Ids no longer cached are left out.
    fn source_batches<'a>(
        &self,
        ids: impl IntoIterator<Item = &'a str>,
        max_rows: usize,
        mut each: impl FnMut(Vec<SourceRow>) -> Result<()>,
    ) -> Result<()> {
        let mut ids = ids.into_iter().peekable();
        while ids.peek().is_some() {
            let rows = {
                let db = self.read();
                let mut q = db.prepare_cached(&format!(
                    "SELECT {FULL_DATA}, {SOURCE_COLUMNS} FROM messages {SOURCES} {BODIES_ON} WHERE messages.id=?1"
                ))?;
                let mut rows = Vec::new();
                let mut bytes = 0;
                while rows.len() < max_rows && bytes < SOURCE_BATCH_BYTES {
                    let Some(id) = ids.next() else { break };
                    if let Some(r) = q
                        .query_map([id], |r| {
                            Ok((r.get::<_, String>(0)?, source_columns(r, 1)?))
                        })?
                        .next()
                    {
                        let (data, (raw, source)) = r?;
                        bytes += data.len()
                            + raw.as_ref().map_or(0, Vec::len)
                            + source.as_ref().map_or(0, Vec::len);
                        rows.push((id.to_owned(), data, raw, source));
                    }
                }
                rows
            };
            if !rows.is_empty() {
                each(rows)?;
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn for_each_diag_text(&self, mut each: impl FnMut(&str, &str)) -> Result<()> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT coalesce(json_extract(m.data,'$.subject'),''), \
             coalesce(b.body, json_extract(m.data,'$.snippet'), '') \
             FROM messages m LEFT JOIN message_bodies b ON b.id = m.id",
        )?;
        let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows.flatten() {
            each(&row.0, &row.1);
        }
        Ok(())
    }
    /// Which of `accounts`' messages have a sign-in or verification code,
    /// which tell where a package is, and which are receipts (see
    /// `mail_kinds`). Package updates and receipts are what the Summary
    /// finds (`parcels`, with the same `parcel_model`, and `receipts`, so
    /// the findings kept for it are used; receipts hidden by hand are left
    /// out); code mail is
    /// what its subject and preview suggest, confirmed by `detector` from
    /// its text, or else by `mail_kinds::code_by_rule`. Mail `previous`
    /// looked at (worked out the same way) isn't read again.
    pub fn mail_kinds(
        &self,
        accounts: &[String],
        parcel_model: Option<&crate::manage::local_ai::parcel::Confirmer>,
        detector: Option<&crate::manage::local_ai::otp::Detector>,
        previous: Option<&crate::manage::mail_kinds::Kinds>,
    ) -> Result<crate::manage::mail_kinds::Kinds> {
        use crate::manage::mail_kinds::{self, Kinds};
        let mut kinds = Kinds::default();
        let mut parcels = ParcelsFound::keeping_ids();
        let mut receipts = ReceiptsFound::default();
        for account in accounts {
            // Each account's messages listed once, for parcels, receipts and
            // codes alike (as `summary_scan` does), not once for each, and
            // a page at a time. Codes are received (in Spam too), not sent
            // or drafted, which isn't listed.
            let mut maybe: Vec<String> = Vec::new();
            self.scan_account(account, true, &SCAN_TABLES[..2], |listed| {
                self.parcels_in(account, listed, parcel_model, &mut parcels)?;
                self.receipts_in(account, listed, &mut receipts)?;
                for row in listed {
                    match previous.filter(|p| p.checked.contains(&row.id)) {
                        Some(p) => {
                            if p.codes.contains(&row.id) {
                                kinds.codes.insert(row.id.clone());
                            }
                        }
                        None if mail_kinds::might_be_code(&row.subject, &row.snippet) => {
                            maybe.push(row.id.clone())
                        }
                        None => {}
                    }
                    kinds.checked.insert(row.id.clone());
                }
                Ok(())
            })?;
            // Each likely one read whole, then judged.
            let with_model = detector.is_some();
            self.source_batches(maybe.iter().map(String::as_str), PARCEL_BATCH, |rows| {
                let read = parallel_map(rows, |(id, data, raw, source)| {
                    let raw = unpack_scan(raw, source);
                    let read = serde_json::from_str::<Mail>(&data)
                        .ok()
                        .map(|mail| ParcelText::of(mail, raw.as_deref()));
                    let by_rule = read
                        .as_ref()
                        .filter(|_| !with_model)
                        .map(|r| mail_kinds::code_by_rule(&r.mail.subject, r.text()));
                    (id, read, by_rule)
                });
                for (id, read, by_rule) in read {
                    let code = match (by_rule, read, detector) {
                        (Some(code), _, _) => code,
                        // The model's code, given in a sentence naming it.
                        (None, Some(r), Some(d)) => {
                            mail_kinds::code_in_a_sentence(&r.mail.subject, r.text())
                                && !d.codes(&r.mail.subject, r.text()).is_empty()
                        }
                        _ => false,
                    };
                    if code {
                        kinds.codes.insert(id);
                    }
                }
                Ok(())
            })?;
        }
        let scan = parcels.scan();
        kinds.packages = scan.with_parcels;
        kinds.checked.extend(scan.looked_at);
        // Receipts as the Summary lists them, without those hidden by hand
        // (taken for receipts wrongly).
        let hidden: Vec<String> = self
            .preference(crate::manage::receipts::HIDDEN_PREFERENCE)
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let mut found = receipts.scan().listed;
        crate::manage::receipts::apply_hidden(&mut found, &hidden);
        kinds.receipts = found
            .iter()
            .filter(|l| !l.hidden)
            .flat_map(|l| l.emails.iter().map(|s| s.mail_id.clone()))
            .collect();
        // A tracking number is shaped like a code: package updates aren't
        // code mail.
        let Kinds {
            codes, packages, ..
        } = &mut kinds;
        codes.retain(|id| !packages.contains(id));
        Ok(kinds)
    }
    /// Every copy of the mail from `address` in `account` that offers to
    /// unsubscribe, outside Junk and Trash, newest first. Copies of one
    /// message are all listed; `subscriptions::one_copy_each` picks one.
    pub fn subscription_mail(&self, account: &str, address: &str) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT data FROM messages WHERE account=?1 AND lower(trim(json_extract(data,'$.from')))=?2 AND json_extract(data,'$.list_unsubscribe') IS NOT NULL ORDER BY date DESC, id DESC",
        )?;
        let mut out = Vec::new();
        for row in q.query_map(params![account, address.trim().to_lowercase()], |r| {
            r.get::<_, String>(0)
        })? {
            if let Ok(mail) = serde_json::from_str::<Mail>(&row?)
                && crate::manage::subscriptions::Subscription::of(&mail).is_some()
            {
                out.push(mail);
            }
        }
        Ok(out)
    }
    /// `subscription_mail` as the message list holds it (`MailRow`s read
    /// from the store, so let go of and read again by id), each row given
    /// to `into` as it's read and what it makes of it kept: a long list of
    /// one sender's mail holds only what it keeps of each row.
    pub fn subscription_rows_into<T>(
        &self,
        account: &str,
        address: &str,
        mut into: impl FnMut(MailRow) -> T,
    ) -> Result<Vec<T>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT data FROM messages WHERE account=?1 AND lower(trim(json_extract(data,'$.from')))=?2 AND json_extract(data,'$.list_unsubscribe') IS NOT NULL ORDER BY date DESC, id DESC",
        )?;
        let mut rows = q.query(params![account, address.trim().to_lowercase()])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let data = row.get_ref(0)?.as_str()?;
            let Ok(mut mail) = serde_json::from_str::<Mail>(data) else {
                continue;
            };
            if crate::manage::subscriptions::Subscription::of(&mail).is_none() {
                continue;
            }
            mail.body = crate::manage::model::OptText::NONE;
            mail.html = crate::manage::model::OptText::NONE;
            out.push(into(MailRow::read(mail, row_source(data))));
        }
        Ok(out)
    }
    /// The Reading stream: the newest `limit` messages in `accounts`'
    /// inboxes that offer to unsubscribe and that `keep` keeps, newest
    /// first, each once, as the message list holds them (no text).
    pub fn reading_rows(
        &self,
        accounts: &[String],
        limit: usize,
        keep: impl Fn(&Mail) -> bool,
    ) -> Result<Vec<MailRow>> {
        let db = self.read();
        // Along the `mailbox` index: only the inbox's rows are looked at.
        let mut q = db.prepare_cached(
            "SELECT data FROM messages WHERE account=?1 AND folder='inbox' AND json_extract(data,'$.list_unsubscribe') IS NOT NULL ORDER BY date DESC, id DESC",
        )?;
        let mut out: Vec<MailRow> = Vec::new();
        for account in accounts {
            let mut seen = HashSet::new();
            let mut taken = 0;
            let mut rows = q.query([account])?;
            while taken < limit
                && let Some(row) = rows.next()?
            {
                let data = row.get_ref(0)?.as_str()?;
                let Ok(mut mail) = serde_json::from_str::<Mail>(data) else {
                    continue;
                };
                if crate::manage::subscriptions::Subscription::of(&mail).is_none()
                    || !keep(&mail)
                    || !seen.insert(crate::manage::subscriptions::identity(&mail).to_owned())
                {
                    continue;
                }
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
                out.push(MailRow::read(mail, row_source(data)));
                taken += 1;
            }
        }
        out.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        out.truncate(limit);
        Ok(out)
    }
    /// The newest `limit` messages from `address` in `account` that offer
    /// to unsubscribe, newest first, each once, outside Junk and Trash.
    pub fn subscription_messages(
        &self,
        account: &str,
        address: &str,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT data FROM messages WHERE account=?1 AND lower(trim(json_extract(data,'$.from')))=?2 AND json_extract(data,'$.list_unsubscribe') IS NOT NULL ORDER BY date DESC, id DESC",
        )?;
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for row in q.query_map(params![account, address.trim().to_lowercase()], |r| {
            r.get::<_, String>(0)
        })? {
            let Ok(mail) = serde_json::from_str::<Mail>(&row?) else {
                continue;
            };
            if crate::manage::subscriptions::Subscription::of(&mail).is_none() {
                continue;
            }
            let identity = if mail.message_id.is_empty() {
                mail.id.clone()
            } else {
                mail.message_id.clone()
            };
            if seen.insert(identity) {
                out.push(mail);
                if out.len() == limit {
                    break;
                }
            }
        }
        Ok(out)
    }
    /// The newest `limit` messages with attachments in `accounts`, without
    /// their text, newest first: in `mailbox` where given, else outside
    /// Drafts, Spam and Trash (`attachments::Library`). Copies of one
    /// message (Gmail's labels, several folders) are listed once. Also how
    /// many of them have attachments not listed yet: only headers were
    /// downloaded, which tell there are attachments but not which.
    pub fn attachment_mail(
        &self,
        accounts: &[String],
        mailbox: Option<&Mailbox>,
        limit: usize,
    ) -> Result<(Vec<Mail>, usize)> {
        // The `with_attachments` index's condition, word for word.
        let which = match mailbox {
            Some(m) => virtual_listed(m.folder()).unwrap_or("folder=?2"),
            None => "(folder NOT IN ('drafts','junk','trash') AND ?2 IS NOT NULL)",
        };
        let key = mailbox.map_or_else(String::new, Mailbox::key);
        let db = self.read();
        // The newest ids first, by the `with_attachments_date` index; only
        // the rows kept are then read: sorting the rows themselves read
        // every match's JSON, text and all, before the limit.
        let mut q = db.prepare(&format!(
            "SELECT data FROM messages WHERE id IN
               (SELECT id FROM messages WHERE account=?1 AND json_extract(data,'$.has_attachments') AND {which} ORDER BY date DESC, id DESC LIMIT ?3)
             ORDER BY date DESC, id DESC"
        ))?;
        let mut out = Vec::new();
        let mut unlisted = 0;
        for account in accounts {
            let mut mails = Vec::new();
            let mut rows = q.query(params![account, key, limit as i64])?;
            while let Some(row) = rows.next()? {
                let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) else {
                    continue;
                };
                if mail.attachments().is_empty() {
                    unlisted += 1;
                } else {
                    mails.push(mail);
                }
            }
            out.extend(crate::manage::subscriptions::one_copy_each(mails));
        }
        out.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        out.truncate(limit);
        Ok((out, unlisted))
    }
    /// The messages whose attachments' text (read by `index_attachments`)
    /// holds every one of `words`, each a phrase, its last word's start
    /// enough: up to `limit` of them, in any account.
    pub fn attachment_text_matches(
        &self,
        words: &[String],
        limit: usize,
    ) -> Result<HashSet<String>> {
        let Some(query) = fts_column_query("attachments", words) else {
            return Ok(HashSet::new());
        };
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT t.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid WHERE message_text MATCH ?1 LIMIT ?2",
        )?;
        let ids = q
            .query_map(params![query, limit as i64], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    /// The attachments' text read for each of `ids` (`index_attachments`),
    /// where some was: what a search result shows around its words.
    pub fn attachment_texts(&self, ids: &[String]) -> Result<HashMap<String, String>> {
        let mut out = HashMap::new();
        let db = self.read();
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!(
                "SELECT id, text FROM message_attachment_text WHERE id IN ({marks}) AND text<>''"
            ))?;
            let mut rows = q.query(rusqlite::params_from_iter(chunk.iter()))?;
            while let Some(row) = rows.next()? {
                out.insert(row.get(0)?, row.get(1)?);
            }
        }
        Ok(out)
    }
    /// The messages whose downloaded text (the body column of the
    /// full-text index, not their subjects, people or attachments) holds
    /// every one of `words`, each a phrase, its last word's start enough:
    /// up to `limit` of them, in any account. The Quick Filter's Body scope.
    pub fn body_text_matches(&self, words: &[String], limit: usize) -> Result<HashSet<String>> {
        let Some(query) = fts_column_query("body", words) else {
            return Ok(HashSet::new());
        };
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT t.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid WHERE message_text MATCH ?1 LIMIT ?2",
        )?;
        let ids = q
            .query_map(params![query, limit as i64], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
    /// The newest `limit` messages from or to `address` in `accounts`,
    /// without their text, outside Drafts, Spam and Trash, each once: what
    /// the reader's contact panel lists. Found through the full-text
    /// index's people (sender, From, To and Cc), then checked address by
    /// address, so `ana@example.com` doesn't find `diana@example.com`.
    pub fn mail_with(&self, address: &str, accounts: &[String], limit: usize) -> Result<Vec<Mail>> {
        let address = address.trim().to_lowercase();
        let Some(query) = fts_column_query("people", std::slice::from_ref(&address)) else {
            return Ok(Vec::new());
        };
        // The phrase, not its start: `ana@example.co` is someone else.
        let query = query.replace("\"*", "\"");
        let db = self.read();
        let mut q = db.prepare_cached(
            // The newest ids first, then only those rows read (as
            // `attachment_mail`): a frequent sender has thousands.
            "SELECT data FROM messages WHERE id IN
               (SELECT m.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid JOIN messages m ON m.id=t.id
                WHERE message_text MATCH ?1 AND m.folder NOT IN ('drafts','junk','trash') ORDER BY m.date DESC, m.id DESC LIMIT ?2)
             ORDER BY date DESC, id DESC",
        )?;
        // Some found are only near the address (another account's copy,
        // a similar address): a few more are read than are kept.
        let mut rows = q.query(params![query, (limit * 4).max(40) as i64])?;
        let mut mails = Vec::new();
        while let Some(row) = rows.next()? {
            let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) else {
                continue;
            };
            if accounts.iter().any(|a| *a == mail.account)
                && crate::manage::attachments::involves(&mail, &address)
            {
                mails.push(mail);
            }
        }
        let mut mails = crate::manage::subscriptions::one_copy_each(mails);
        mails.truncate(limit);
        Ok(mails)
    }
    /// When `accounts` last sent `address` mail (to or copied), from what
    /// their Sent folders hold.
    pub fn last_written_to(&self, address: &str, accounts: &[String]) -> Result<Option<i64>> {
        let address = address.trim().to_lowercase();
        let Some(query) = fts_column_query("people", std::slice::from_ref(&address)) else {
            return Ok(None);
        };
        let query = query.replace("\"*", "\"");
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT m.data FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid JOIN messages m ON m.id=t.id
             WHERE message_text MATCH ?1 AND m.folder='sent' ORDER BY m.date DESC, m.id DESC LIMIT 40",
        )?;
        let mut rows = q.query(params![query])?;
        while let Some(row) = rows.next()? {
            let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) else {
                continue;
            };
            if accounts.iter().any(|a| *a == mail.account)
                && crate::manage::attachments::involves(&mail, &address)
            {
                return Ok(Some(mail.date));
            }
        }
        Ok(None)
    }
    /// The latest mail of `accounts` with anyone at `domain` (lowercase, or
    /// a domain under it), newest first, one copy each, Drafts, Spam and
    /// Trash aside.
    pub fn mail_at_domain(
        &self,
        domain: &str,
        accounts: &[String],
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let domain = domain.trim().trim_start_matches('@').to_lowercase();
        // The domain's words as one phrase: `acme com` is found in
        // `ana@acme.com`, and in `acme.com.evil`, which is then left out.
        let Some(query) = fts_column_query("people", std::slice::from_ref(&domain)) else {
            return Ok(Vec::new());
        };
        let query = query.replace("\"*", "\"");
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT data FROM messages WHERE id IN
               (SELECT m.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid JOIN messages m ON m.id=t.id
                WHERE message_text MATCH ?1 AND m.folder NOT IN ('drafts','junk','trash') ORDER BY m.date DESC, m.id DESC LIMIT ?2)
             ORDER BY date DESC, id DESC",
        )?;
        let mut rows = q.query(params![query, (limit * 3).max(60) as i64])?;
        let mut mails = Vec::new();
        while let Some(row) = rows.next()? {
            let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) else {
                continue;
            };
            if accounts.iter().any(|a| *a == mail.account)
                && crate::manage::backend::relationships::involves_domain(&mail, &domain)
            {
                mails.push(mail);
            }
        }
        let mut mails = crate::manage::subscriptions::one_copy_each(mails);
        mails.truncate(limit);
        Ok(mails)
    }
    /// Works out again the preview (and text, where kept) of cached
    /// messages from their downloaded source, after how mail is read as
    /// text changed (Office markup, character references and invisible
    /// padding used to show in previews). Background downloads keep only a
    /// preview, so it is worked out from the source whenever there is one.
    /// Returns how many changed.
    pub fn refresh_previews(&self) -> Result<usize> {
        let ids: Vec<String> = {
            let db = self.read();
            let mut q = db.prepare(&format!(
                "SELECT id FROM messages {BODIES} WHERE {DOWNLOADED} OR b.body IS NOT NULL OR json_extract(data,'$.snippet')<>''"
            ))?;
            q.query_map([], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut changed = 0;
        // In batches, so other work gets the cache in between.
        self.source_batches(ids.iter().map(String::as_str), 100, |rows| {
            let mut updates = Vec::new();
            for (id, data, raw, source) in rows {
                let Ok(mail) = serde_json::from_str::<Mail>(&data) else {
                    continue;
                };
                // Inflated one at a time: a batch's sources were all held
                // inflated at once before.
                let raw = unpack_scan(raw, source);
                // Encrypted sources hold no readable text; what is cached stays.
                let parsed = raw
                    .as_deref()
                    .filter(|raw| {
                        !crate::manage::crypto::is_encrypted(raw)
                            && !raw.windows(27).any(|w| w == b"-----BEGIN PGP MESSAGE-----")
                    })
                    .and_then(|raw| {
                        let mut a = Account::new(Provider::Imap);
                        a.id = mail.account.to_string();
                        crate::sync::mime::parse_message(
                            raw,
                            &a,
                            &mail.id,
                            mail.folder,
                            &mail.remote_folder,
                            mail.uid,
                        )
                        .ok()
                    });
                let (body, snippet) = match parsed {
                    Some(p) => (
                        // Only text that was kept is replaced.
                        mail.body
                            .as_ref()
                            .and(p.body.clone().into_option())
                            .or(mail.body.clone().into_option()),
                        p.snippet,
                    ),
                    None => {
                        let text = mail.body.as_deref().unwrap_or(&mail.snippet);
                        (
                            mail.body.clone().into_option(),
                            crate::sync::mime::snippet(text),
                        )
                    }
                };
                if mail.body != body || snippet != mail.snippet {
                    updates.push((id, body, snippet));
                }
            }
            if updates.is_empty() {
                return Ok(());
            }
            let mut db = self.write();
            let tx = db.transaction()?;
            for (id, body, snippet) in &updates {
                // The text is in `message_bodies`; the preview in the row.
                if let Some(body) = body {
                    tx.prepare_cached("UPDATE message_bodies SET body=?2 WHERE id=?1")?
                        .execute(params![id, body])?;
                }
                tx.prepare_cached(
                    "UPDATE messages SET data=json_set(data,'$.snippet',?2) WHERE id=?1",
                )?
                .execute(params![id, snippet])?;
            }
            tx.commit()?;
            changed += updates.len();
            Ok(())
        })?;
        Ok(changed)
    }
    /// Reads List-Unsubscribe from the downloaded source of messages cached
    /// before it was kept. Returns how many were found.
    pub fn backfill_subscriptions(&self) -> Result<usize> {
        self.backfill_subscriptions_of(None)
    }
    /// `backfill_subscriptions` for the mail of `accounts` only.
    pub fn backfill_subscriptions_in(&self, accounts: &[String]) -> Result<usize> {
        accounts
            .iter()
            .map(|id| self.backfill_subscriptions_of(Some(id)))
            .sum()
    }
    fn backfill_subscriptions_of(&self, account: Option<&str>) -> Result<usize> {
        let ids: Vec<String> = {
            let db = self.read();
            let mut q = db.prepare(&format!(
                "SELECT id FROM messages WHERE {DOWNLOADED} AND json_extract(data,'$.list_unsubscribe') IS NULL AND (?1 IS NULL OR account=?1)"
            ))?;
            q.query_map([account], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut total = 0;
        // In batches, as refresh_previews does, so sync and the interface
        // get the cache in between.
        for chunk in ids.chunks(100) {
            let rows: Vec<(String, Vec<u8>)> = {
                let db = self.read();
                let mut q = db.prepare(&format!(
                    "SELECT {SOURCE_COLUMNS} FROM messages {SOURCES} WHERE messages.id=?1 AND json_extract(data,'$.list_unsubscribe') IS NULL"
                ))?;
                let mut rows = Vec::new();
                for id in chunk {
                    if let Some(saved) = q.query_map([id], |r| source_columns(r, 0))?.next() {
                        let (raw, source) = saved?;
                        // Only the headers are needed, which come first.
                        if let Some(head) = unpack_head(raw, source, 65536)? {
                            rows.push((id.clone(), head));
                        }
                    }
                }
                rows
            };
            let mut found = Vec::new();
            for (id, head) in rows {
                if !head
                    .windows(16)
                    .any(|w| w.eq_ignore_ascii_case(b"list-unsubscribe"))
                {
                    continue;
                }
                let Ok((headers, _)) = mailparse::parse_headers(&head) else {
                    continue;
                };
                use mailparse::MailHeaderMap;
                let header = headers
                    .get_first_value("List-Unsubscribe")
                    .unwrap_or_default();
                if header.trim().is_empty() {
                    continue;
                }
                let one_click = headers
                    .get_first_value("List-Unsubscribe-Post")
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .replace(' ', "")
                    .contains("list-unsubscribe=one-click");
                found.push((id, header.trim().to_owned(), one_click));
            }
            if found.is_empty() {
                continue;
            }
            let mut db = self.write();
            let tx = db.transaction()?;
            for (id, header, one_click) in &found {
                tx.prepare_cached("UPDATE messages SET data=json_set(data,'$.list_unsubscribe',?2,'$.one_click',json(?3)) WHERE id=?1")?.execute(
                    params![id, header, if *one_click { "true" } else { "false" }],
                )?;
            }
            tx.commit()?;
            total += found.len();
        }
        Ok(total)
    }
    /// The newest message with this Message-ID (`<…>`), in any account.
    pub fn by_message_id(&self, message_id: &str) -> Result<Option<Mail>> {
        use rusqlite::OptionalExtension;
        let json: Option<String> = self
            .read()
            .query_row(
                &format!("SELECT {FULL_DATA} FROM messages {BODIES} WHERE json_extract(data,'$.message_id')=?1 ORDER BY date DESC LIMIT 1"),
                [message_id],
                |r| r.get(0),
            )
            .optional()?;
        json.map(|s| serde_json::from_str(&s).map_err(Into::into))
            .transpose()
    }
    /// Every cached copy of `account`'s message with this Message-ID (one
    /// per mailbox it is in), newest first.
    pub fn copies_of(&self, account: &str, message_id: &str) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            &format!("SELECT {FULL_DATA} FROM messages {BODIES} WHERE json_extract(data,'$.message_id')=?2 AND account=?1 ORDER BY date DESC"),
        )?;
        let rows = q.query_map(params![account, message_id], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for json in rows {
            if let Ok(m) = serde_json::from_str(&json?) {
                out.push(m);
            }
        }
        Ok(out)
    }
    /// `account`'s cached Sent mail dated from `from` to `to` (seconds).
    pub fn sent_between(&self, account: &str, from: i64, to: i64) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            &format!("SELECT {FULL_DATA} FROM messages {BODIES} WHERE account=?1 AND folder='sent' AND date BETWEEN ?2 AND ?3"),
        )?;
        let rows = q.query_map(params![account, from, to], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for json in rows {
            if let Ok(m) = serde_json::from_str(&json?) {
                out.push(m);
            }
        }
        Ok(out)
    }
    /// The server mailboxes `account`'s messages in server conversation
    /// `thread` are listed in here, at most `most` (by the
    /// `server_thread_folders` index alone, without reading the rows).
    pub fn thread_folders(&self, account: &str, thread: &str, most: usize) -> Result<Vec<String>> {
        if thread.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT DISTINCT json_extract(data,'$.remote_folder') FROM messages WHERE account=?1 AND json_extract(data,'$.thread_id')=?2 AND json_extract(data,'$.thread_id') <> '' LIMIT ?3",
        )?;
        let rows = q.query_map(
            params![account, thread, i64::try_from(most).unwrap_or(i64::MAX)],
            |r| r.get::<_, Option<String>>(0),
        )?;
        let mut out = Vec::new();
        for row in rows {
            if let Some(folder) = row?.filter(|f| !f.is_empty()) {
                out.push(folder);
            }
        }
        Ok(out)
    }
    /// The server conversation id of `account`'s message with this
    /// Message-ID, where a copy of it has one.
    pub fn thread_of(&self, account: &str, message_id: &str) -> Result<Option<String>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .query_row(
                "SELECT json_extract(data,'$.thread_id') FROM messages WHERE json_extract(data,'$.message_id')=?2 AND account=?1 AND coalesce(json_extract(data,'$.thread_id'),'')<>'' LIMIT 1",
                params![account, message_id],
                |r| r.get(0),
            )
            .optional()?)
    }
    /// `account`'s messages dated `since` or later that name `message_id` in
    /// their References or In-Reply-To, or are in server conversation
    /// `thread` (when not empty): the replies to it and the rest of its
    /// conversation, its own copies too (`follow_up`). Their headers only:
    /// the text and HTML aren't read.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn replies_to(
        &self,
        account: &str,
        message_id: &str,
        thread: &str,
        since: i64,
    ) -> Result<Vec<Mail>> {
        self.replies_to_any(account, &[(message_id, thread)], since)
    }
    /// The ids of `account`'s messages dated `since` or later whose subject
    /// contains `needle` (in any case), newest first, at most `most`.
    pub fn messages_with_subject(
        &self,
        account: &str,
        needle: &str,
        since: i64,
        most: usize,
    ) -> Result<Vec<String>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id FROM messages WHERE account=?1 AND date>=?2 AND instr(lower(coalesce(json_extract(data,'$.subject'),'')), ?3)>0 ORDER BY date DESC LIMIT ?4",
        )?;
        let rows = q.query_map(
            params![account, since, needle.to_lowercase(), most as i64],
            |r| r.get::<_, String>(0),
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// `replies_to` for several messages (Message-ID, server thread) at
    /// once, in one pass over what came since `since`.
    pub fn replies_to_any(
        &self,
        account: &str,
        wanted: &[(&str, &str)],
        since: i64,
    ) -> Result<Vec<Mail>> {
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT data, coalesce(json_extract(data,'$.references'),''), coalesce(json_extract(data,'$.thread_id'),'') FROM messages WHERE account=?1 AND date>=?2",
        )?;
        let rows = q.query_map(params![account, since], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (json, references, thread) = row?;
            let matches = wanted.iter().any(|(id, t)| {
                (!id.is_empty() && references.contains(id)) || (!t.is_empty() && thread == *t)
            });
            if matches && let Ok(m) = serde_json::from_str(&json) {
                out.push(m);
            }
        }
        Ok(out)
    }
    /// `account`'s messages that may be in one conversation with a message
    /// dated `around` (`automation::thread_get`, which decides with
    /// `conversation::conversation`), without their text, at most `most`:
    /// those in server conversation `thread` (by the
    /// `server_thread_folders` index), those whose Message-ID is among
    /// `ids` (by the `message_id` index; with or without angle brackets),
    /// and every later one, from `window` before the oldest of these and
    /// `around` (by the account and date of the `downloaded` index), whose
    /// References name one of `ids` or whose subject `subject_wanted`
    /// takes: replies at any date after the conversation started. Each
    /// row once.
    #[allow(clippy::too_many_arguments)]
    pub fn conversation_candidates(
        &self,
        account: &str,
        thread: &str,
        ids: &[String],
        around: i64,
        window: i64,
        subject_wanted: &dyn Fn(&str) -> bool,
        most: usize,
    ) -> Result<Vec<Mail>> {
        let mut found: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut oldest = around;
        let db = self.read();
        if !thread.is_empty() {
            let mut q = db.prepare_cached(
                "SELECT id, date FROM messages WHERE account=?1 AND json_extract(data,'$.thread_id')=?2 AND json_extract(data,'$.thread_id') <> '' LIMIT ?3",
            )?;
            let rows = q.query_map(params![account, thread, most as i64], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?;
            for row in rows {
                let (id, date) = row?;
                oldest = oldest.min(date);
                if seen.insert(id.clone()) {
                    found.push(id);
                }
            }
        }
        let keys: Vec<String> = ids
            .iter()
            .map(|id| id.trim().trim_matches(|c| c == '<' || c == '>'))
            .filter(|id| !id.is_empty())
            .flat_map(|id| [id.to_owned(), format!("<{id}>")])
            .collect();
        for chunk in keys.chunks(400) {
            if found.len() >= most {
                break;
            }
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!(
                "SELECT id, account, date FROM messages WHERE json_extract(data,'$.message_id') IN ({marks})"
            ))?;
            let rows = q.query_map(rusqlite::params_from_iter(chunk.iter()), |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?;
            for row in rows {
                let (id, of, date) = row?;
                if of != account {
                    continue;
                }
                oldest = oldest.min(date);
                if seen.insert(id.clone()) {
                    found.push(id);
                }
            }
        }
        let bare: Vec<&str> = ids
            .iter()
            .map(|id| id.trim().trim_matches(|c| c == '<' || c == '>'))
            .filter(|id| !id.is_empty())
            .collect();
        let since = oldest.saturating_sub(window.max(0));
        let mut q = db.prepare_cached(
            "SELECT id, coalesce(json_extract(data,'$.references'),''), coalesce(json_extract(data,'$.subject'),'') FROM messages WHERE account=?1 AND date >= ?2",
        )?;
        let mut rows = q.query(params![account, since])?;
        while let Some(row) = rows.next()? {
            if found.len() >= most {
                break;
            }
            let references = row.get_ref(1)?.as_str()?;
            let subject = row.get_ref(2)?.as_str()?;
            let linked = !references.is_empty()
                && crate::manage::conversation::referenced(references).any(|r| bare.contains(&r));
            if linked || subject_wanted(subject) {
                let id: String = row.get(0)?;
                if seen.insert(id.clone()) {
                    found.push(id);
                }
            }
        }
        drop(rows);
        drop(q);
        drop(db);
        found.truncate(most);
        self.summaries_by_ids(&found)
    }
    /// Message `id` with its text and HTML: as kept, else read from the
    /// first `MAX_SCAN_SOURCE` bytes of its saved source unless that is
    /// encrypted (`fill_from`). `None` when there's no such message.
    pub fn readable_message(&self, id: &str) -> Result<Option<Mail>> {
        let Some(mut mail) = self.message(id)? else {
            return Ok(None);
        };
        if mail.html.as_deref().is_some_and(str::is_empty) {
            mail.html = crate::manage::model::OptText::NONE;
        }
        if mail.body.is_none() && mail.html.is_none() {
            let raw = self.raw_head(id, MAX_SCAN_SOURCE)?;
            fill_from(&mut mail, raw.as_deref());
        }
        Ok(Some(mail))
    }
    /// Whether message `id`'s whole source is kept here, without reading it.
    pub fn has_source(&self, id: &str) -> Result<bool> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .prepare_cached(&format!(
                "SELECT 1 FROM messages WHERE id=?1 AND {DOWNLOADED}"
            ))?
            .query_row([id], |_| Ok(()))
            .optional()?
            .is_some())
    }
    /// Whether message `id` is cached, without reading it (its JSON holds
    /// its whole text): what sync loops ask of each listed message.
    pub fn has_message(&self, id: &str) -> Result<bool> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .prepare_cached("SELECT 1 FROM messages WHERE id=?1")?
            .query_row([id], |_| Ok(()))
            .optional()?
            .is_some())
    }
    /// Gives each row `to` the downloaded source row `from` has, as stored
    /// (compressed, not read back): messages whose ids changed (an EWS
    /// move). Both rows must exist.
    pub fn copy_sources(&self, pairs: &[(String, String)]) -> Result<()> {
        if pairs.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            // `to` ends with what `from` has, nothing included.
            let mut copy = tx.prepare_cached(
                "INSERT INTO message_sources (id, raw, source) SELECT m.id, s.raw, s.source FROM messages m, message_sources s
                 WHERE m.id=?2 AND s.id=?1 ON CONFLICT(id) DO UPDATE SET raw=excluded.raw, source=excluded.source",
            )?;
            let mut clear = tx.prepare_cached(
                "DELETE FROM message_sources WHERE id=?2 AND NOT EXISTS (SELECT 1 FROM message_sources WHERE id=?1)",
            )?;
            for (from, to) in pairs {
                copy.execute(params![from, to])?;
                clear.execute(params![from, to])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// The earliest date (past 0) of the cached messages among `ids`.
    pub fn oldest_date(&self, ids: &[String]) -> Result<Option<i64>> {
        let db = self.read();
        let mut oldest: Option<i64> = None;
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let found: Option<i64> = db.query_row(
                &format!("SELECT MIN(date) FROM messages WHERE date > 0 AND id IN ({marks})"),
                rusqlite::params_from_iter(chunk.iter()),
                |r| r.get(0),
            )?;
            oldest = match (oldest, found) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        Ok(oldest)
    }
    /// The cached messages among `ids`, whole, by id: one query for a page
    /// of a listing rather than one for each message.
    pub fn messages_by_ids(&self, ids: &[String]) -> Result<HashMap<String, Mail>> {
        let mut out = HashMap::new();
        let db = self.read();
        // SQLite's limit on bound parameters, with room.
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!(
                "SELECT {DATA_AND_TEXT} FROM messages {BODIES} WHERE id IN ({marks})"
            ))?;
            let mut rows = q.query(rusqlite::params_from_iter(chunk.iter()))?;
            while let Some(row) = rows.next()? {
                let mail = mail_and_text(row)?;
                out.insert(mail.id.clone(), mail);
            }
        }
        Ok(out)
    }
    /// The rows among `ids` as a list holds them (`summary_rows`: without
    /// their text, each remembering the stored JSON it was read from), in
    /// no particular order: a long list's rows read again as they're
    /// needed. Ids not stored are left out.
    ///
    /// Only the rows `keep` keeps are parsed: it's given each row's id and
    /// stored JSON first, so the rest cost no more than reading them (a
    /// search looking through what a list doesn't hold).
    pub fn rows_by_ids_where(
        &self,
        ids: &[&str],
        keep: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Vec<MailRow>> {
        let mut out = Vec::new();
        let db = self.read();
        // SQLite's limit on bound parameters, with room.
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!(
                "SELECT id, data FROM messages WHERE id IN ({marks})"
            ))?;
            let mut rows = q.query(rusqlite::params_from_iter(chunk.iter()))?;
            while let Some(row) = rows.next()? {
                let data = row.get_ref(1)?.as_str()?;
                if !keep(row.get_ref(0)?.as_str()?, data) {
                    continue;
                }
                let mut mail: Mail = serde_json::from_str(data)?;
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
                out.push(MailRow::read(mail, row_source(data)));
            }
        }
        Ok(out)
    }
    /// The cached messages among `ids`, without their text (as
    /// `summaries` lists them), in no particular order: a search's
    /// candidates (`automation::search`), read a page at a time.
    pub fn summaries_by_ids(&self, ids: &[String]) -> Result<Vec<Mail>> {
        let mut out = Vec::with_capacity(ids.len());
        let db = self.read();
        // SQLite's limit on bound parameters, with room.
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!("SELECT data FROM messages WHERE id IN ({marks})"))?;
            let mut rows = q.query(rusqlite::params_from_iter(chunk.iter()))?;
            while let Some(row) = rows.next()? {
                let mut mail: Mail = serde_json::from_str(row.get_ref(0)?.as_str()?)?;
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
                out.push(mail);
            }
        }
        Ok(out)
    }
    /// The cached messages among the next `limit` rows stored after the
    /// row `after` (0 for the first) that `keep` keeps, without their text,
    /// and the row to continue after: a pass over every message (a
    /// search's) that holds a reader only for a batch and walks the
    /// table's own rowid, with nothing sorted. `keep` is given each row's
    /// id, account, folder and stored JSON as SQLite holds them, before
    /// anything is copied or parsed: only the rows it keeps are.
    pub fn summaries_batch(
        &self,
        after: i64,
        limit: usize,
        keep: &mut dyn FnMut(&str, &str, &str, &str) -> bool,
    ) -> Result<(Vec<Mail>, i64)> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT rowid, id, account, folder, data FROM messages WHERE rowid > ?1 ORDER BY rowid LIMIT ?2",
        )?;
        let mut rows = q.query(params![after, limit as i64])?;
        let mut out = Vec::new();
        let mut last = after;
        while let Some(row) = rows.next()? {
            last = row.get(0)?;
            let data = row.get_ref(4)?.as_str()?;
            if !keep(
                row.get_ref(1)?.as_str()?,
                row.get_ref(2)?.as_str()?,
                row.get_ref(3)?.as_str()?,
                data,
            ) {
                continue;
            }
            let mut mail: Mail = serde_json::from_str(data)?;
            mail.body = crate::manage::model::OptText::NONE;
            mail.html = crate::manage::model::OptText::NONE;
            out.push(mail);
        }
        Ok((out, last))
    }
    /// A message's text as other programs read it (`automation::search`'s
    /// results): its text as kept, else its HTML's text (read to
    /// `MAX_TEXT_HTML` bytes), else what its saved source holds unless
    /// encrypted (`fill_from`). `None` where none of it is downloaded, or
    /// there is no such message.
    pub fn readable_text(&self, id: &str) -> Result<Option<String>> {
        let Some(mut mail) = self.message(id)? else {
            return Ok(None);
        };
        if mail.html.as_deref().is_some_and(str::is_empty) {
            mail.html = crate::manage::model::OptText::NONE;
        }
        if mail.body.is_none() && mail.html.is_none() {
            let raw = self.raw(id)?;
            fill_from(&mut mail, raw.as_deref());
        }
        Ok(match (mail.body.into_option(), mail.html.into_option()) {
            (Some(text), _) => Some(text),
            (None, Some(html)) => {
                let mut end = html.len().min(MAX_TEXT_HTML);
                while !html.is_char_boundary(end) {
                    end -= 1;
                }
                Some(crate::sync::mime::html_to_text(&html[..end]))
            }
            (None, None) => None,
        })
    }
    pub fn message(&self, id: &str) -> Result<Option<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT {DATA_AND_TEXT} FROM messages {BODIES} WHERE id=?1"
        ))?;
        let mut rows = q.query([id])?;
        rows.next()?.map(mail_and_text).transpose()
    }
    #[cfg(test)]
    pub fn reconcile(
        &self,
        account: &str,
        mailbox: impl Into<Mailbox>,
        ids: &[String],
    ) -> Result<()> {
        let key = mailbox.into().key();
        let mut db = self.write();
        let tx = db.transaction()?;
        let old: Vec<String> = {
            let mut q = tx.prepare("SELECT id FROM messages WHERE account=?1 AND folder=?2")?;
            q.query_map(params![account, key], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let keep: std::collections::HashSet<_> = ids.iter().collect();
        for id in old {
            if !keep.contains(&id) {
                tx.prepare_cached("DELETE FROM messages WHERE id=?1")?
                    .execute([id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// Compresses the sources kept as downloaded in `raw` into `source`, a
    /// batch at a time so other work gets the cache in between; then gives
    /// the freed pages back to the system, where the database can do that
    /// a few at a time (see `compact_on_quit` for one that can't yet).
    /// Returns how many sources were moved.
    pub fn pack_saved_sources(&self) -> Result<usize> {
        // Batches of at most 50 sources and about 16 MiB of them, so a few
        // large attachments don't make one batch hundreds of MiB.
        const BATCH_BYTES: u64 = 16 * 1024 * 1024;
        let ids: Vec<(String, u64)> = {
            let db = self.read();
            let mut q =
                db.prepare("SELECT id, length(raw) FROM message_sources WHERE raw IS NOT NULL")?;
            q.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64)))?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut batches: Vec<Vec<String>> = Vec::new();
        let mut bytes = 0;
        for (id, len) in ids {
            match batches.last_mut() {
                Some(batch) if batch.len() < 50 && bytes + len <= BATCH_BYTES => {
                    bytes += len;
                    batch.push(id);
                }
                _ => {
                    bytes = len;
                    batches.push(vec![id]);
                }
            }
        }
        let mut packed = 0;
        for chunk in &batches {
            let rows: Vec<(String, Vec<u8>)> = {
                let db = self.read();
                let mut q =
                    db.prepare("SELECT raw FROM message_sources WHERE id=?1 AND raw IS NOT NULL")?;
                let mut rows = Vec::new();
                for id in chunk {
                    if let Some(raw) = q.query_map([id], |r| r.get::<_, Vec<u8>>(0))?.next() {
                        let raw = raw?;
                        let source = match raw.strip_prefix(LEGACY_PACKED) {
                            // Compressed already. A damaged one is left as it
                            // is (reading it says so), not moved.
                            Some(packed) if inflate(packed, MAX_SOURCE, true).is_ok() => {
                                packed.to_vec()
                            }
                            Some(_) => continue,
                            None => pack(&raw)?,
                        };
                        rows.push((id.clone(), source));
                    }
                }
                rows
            };
            let mut db = self.write();
            let tx = db.transaction()?;
            for (id, source) in &rows {
                // Unless it was saved again meanwhile (into `source`, then).
                packed += tx.prepare_cached("UPDATE message_sources SET source=?2, raw=NULL WHERE id=?1 AND raw IS NOT NULL")?.execute(
                    params![id, source],
                )?;
            }
            tx.commit()?;
        }
        self.free_pages()?;
        Ok(packed)
    }
    /// Gives free pages back to the system a batch at a time, releasing the
    /// cache in between, in a database that can (`auto_vacuum` incremental).
    /// Gives the space of deleted rows back to the system, where the cache
    /// does so when asked (see `free_pages`).
    pub fn give_back_space(&self) -> Result<()> {
        self.free_pages()
    }
    fn free_pages(&self) -> Result<()> {
        let mut left = i64::MAX;
        loop {
            let db = self.write();
            let mode: i64 = db.query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
            let free: i64 = db.query_row("PRAGMA freelist_count", [], |r| r.get(0))?;
            // None left, or none freed by the last batch.
            if mode != 2 || free == 0 || free >= left {
                break;
            }
            left = free;
            // Frees a page per step: run it to the end (execute_batch steps once).
            let mut q = db.prepare("PRAGMA incremental_vacuum(2048)")?;
            let mut rows = q.query([])?;
            while rows.next()?.is_some() {}
        }
        // The main database only, as in `set_encrypted`.
        self.write()
            .execute_batch("PRAGMA main.wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }
    /// Rebuilds a database made before free pages were given back, so that
    /// it gives back the space compressed sources freed, and from then on
    /// does so as it goes. Only when it would give back enough (a tenth of
    /// the file, and 16 MB) and nothing else is writing to the cache.
    ///
    /// Meant for quitting: the rebuild (VACUUM) holds the cache until it is
    /// done, some seconds for a large one, and anything wanting to write in
    /// the meantime would wait. It is all or nothing: stopped part way, the
    /// database is as it was. One that fails (often for want of disk space:
    /// it needs about twice the database's size) isn't tried again for a
    /// week. Returns whether it ran.
    pub fn compact_on_quit(&self) -> Result<bool> {
        const RETRY: &str = "compact_after";
        let not_before = self
            .preference(RETRY)
            .and_then(|t| t.parse::<i64>().ok())
            .unwrap_or(0);
        let now = chrono::Utc::now().timestamp();
        if now < not_before {
            return Ok(false);
        }
        // A write running (a sync finishing): another time.
        let Ok(db) = self.db.try_lock() else {
            return Ok(false);
        };
        let dropped = drop_legacy_sources(&db)?;
        let pragma = |name: &str| pragma_number(&db, name);
        let (mode, pages, free, size) = (
            pragma("auto_vacuum")?,
            pragma("page_count")?,
            pragma("freelist_count")?,
            pragma("page_size")?,
        );
        if free * size < 16 * 1024 * 1024 || free * 10 < pages {
            return Ok(dropped);
        }
        if mode == 2 {
            // Gives pages back as it goes, but only when asked: the space
            // deleted mail (or a removed account) left was otherwise kept
            // for good, as only the one-time move of sources asked.
            drop(db);
            self.free_pages()?;
            return Ok(true);
        }
        if let Err(e) = db.execute_batch(
            "PRAGMA auto_vacuum=INCREMENTAL; VACUUM; PRAGMA main.wal_checkpoint(TRUNCATE);",
        ) {
            let week = 7 * 24 * 60 * 60;
            db.execute(PUT_PREFERENCE, params![RETRY, (now + week).to_string()])?;
            return Err(e).with_context(|| t!("manage-store-couldnt-compact-the-mail-cache"));
        }
        Ok(true)
    }
    pub fn raw(&self, id: &str) -> Result<Option<Vec<u8>>> {
        use rusqlite::OptionalExtension;
        let saved = self
            .read()
            .query_row(
                "SELECT raw, source FROM message_sources WHERE id=?1",
                [id],
                |r| source_columns(r, 0),
            )
            .optional()?;
        match saved {
            Some((raw, source)) => unpack(raw, source),
            None => Ok(None),
        }
    }
    /// The first `limit` bytes of a message's saved source, at most: its
    /// header section, without inflating the rest (up to `MAX_SOURCE`).
    pub fn raw_head(&self, id: &str, limit: u64) -> Result<Option<Vec<u8>>> {
        use rusqlite::OptionalExtension;
        let saved = self
            .read()
            .query_row(
                "SELECT raw, source FROM message_sources WHERE id=?1",
                [id],
                |r| source_columns(r, 0),
            )
            .optional()?;
        match saved {
            Some((raw, source)) => unpack_head(raw, source, limit),
            None => Ok(None),
        }
    }
    /// Adds a change made offline to the end of `account`'s queue: `data`
    /// (JSON), for `messages` messages.
    pub fn queue_change(&self, account: &str, messages: usize, data: &str) -> Result<()> {
        self.write().execute(
            "INSERT INTO offline_changes (account, messages, data) VALUES (?1, ?2, ?3)",
            params![account, messages, data],
        )?;
        Ok(())
    }
    /// Puts changes queued before this table (an earlier version's) at the
    /// front of `account`'s queue, in their order: they were made before
    /// any queued since. (data, messages) each.
    pub fn queue_changes_first(&self, account: &str, older: &[(String, usize)]) -> Result<()> {
        if older.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let lowest: i64 = tx.query_row(
            "SELECT COALESCE(MIN(seq), 1) FROM offline_changes",
            [],
            |r| r.get(0),
        )?;
        // Numbers below every row's, in order (`seq` may go below 1).
        let first = lowest - older.len() as i64;
        for (i, (data, messages)) in older.iter().enumerate() {
            tx.execute(
                "INSERT INTO offline_changes (seq, account, messages, data) VALUES (?1, ?2, ?3, ?4)",
                params![first + i as i64, account, messages, data],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Adds an action made offline (not a message change) to the end of
    /// `queue`: of `kind`, for `item` (empty: none in particular), counted
    /// as `count` changes, `data` (JSON). Returns its number.
    pub fn queue_action(
        &self,
        queue: &str,
        kind: &str,
        item: &str,
        count: usize,
        data: &str,
    ) -> Result<i64> {
        let db = self.write();
        db.execute(
            "INSERT INTO offline_changes (account, messages, data, kind, item) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![queue, count, data, kind, item],
        )?;
        Ok(db.last_insert_rowid())
    }
    /// `account`'s queued changes, oldest first: (its number, JSON).
    #[cfg(test)]
    pub fn queued_changes(&self, account: &str) -> Result<Vec<(i64, String)>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT seq, data FROM offline_changes WHERE account=?1 ORDER BY seq",
        )?;
        let rows = q
            .query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// Up to `limit` of `queue`'s rows after number `after`, oldest first:
    /// (number, kind, JSON). A queue is gone through a page at a time, so
    /// a long one is never read into memory whole.
    pub fn queued_page(
        &self,
        queue: &str,
        after: i64,
        limit: usize,
    ) -> Result<Vec<(i64, String, String)>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT seq, kind, data FROM offline_changes WHERE account=?1 AND seq>?2 ORDER BY seq LIMIT ?3",
        )?;
        let rows = q
            .query_map(params![queue, after, limit], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// `queue`'s rows of `kind`, oldest first: (number, JSON). From the
    /// `offline_changes_kind` index.
    pub fn queued_of_kind(&self, queue: &str, kind: &str) -> Result<Vec<(i64, String)>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT seq, data FROM offline_changes WHERE account=?1 AND kind=?2 AND kind<>'' ORDER BY seq",
        )?;
        let rows = q
            .query_map(params![queue, kind], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// `queue`'s rows for `item`, oldest first: (number, JSON). From the
    /// `offline_changes_item` index.
    pub fn queued_for_item(&self, queue: &str, item: &str) -> Result<Vec<(i64, String)>> {
        if item.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT seq, data FROM offline_changes WHERE account=?1 AND item=?2 AND item<>'' ORDER BY seq",
        )?;
        let rows = q
            .query_map(params![queue, item], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// How many rows `queue` has, and how many changes they count.
    pub fn queue_size(&self, queue: &str) -> Result<(usize, usize)> {
        let (rows, count): (i64, i64) = self.read().query_row(
            "SELECT COUNT(*), COALESCE(SUM(messages),0) FROM offline_changes WHERE account=?1",
            [queue],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok((rows.max(0) as usize, count.max(0) as usize))
    }
    /// Empties `queue` (its source was disconnected).
    pub fn clear_queue(&self, queue: &str) -> Result<()> {
        self.write()
            .execute("DELETE FROM offline_changes WHERE account=?1", [queue])?;
        Ok(())
    }
    /// How many messages `account`'s queued changes are for, without
    /// reading them (the account list shows it).
    pub fn queued_messages(&self, account: &str) -> usize {
        self.read()
            .query_row(
                "SELECT COALESCE(SUM(messages),0) FROM offline_changes WHERE account=?1",
                [account],
                |r| r.get::<_, i64>(0),
            )
            .map_or(0, |n| n as usize)
    }
    /// Takes a queued change off the queue (sent, or let go).
    pub fn dequeue_change(&self, seq: i64) -> Result<()> {
        self.write()
            .execute("DELETE FROM offline_changes WHERE seq=?1", [seq])?;
        Ok(())
    }
    /// Whether message `id`'s source is saved here, without reading it (a
    /// source read whole, and inflated, only to say that it's there).
    pub fn has_raw(&self, id: &str) -> Result<bool> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .query_row(
                &format!("SELECT 1 FROM messages WHERE id=?1 AND {DOWNLOADED}"),
                [id],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }
    pub fn save_raw(&self, id: &str, raw: &[u8]) -> Result<()> {
        let source = self.source_blob(id, raw, None)?;
        // Through the writer as every write is: iOS's guard against being
        // suspended mid-write, and the lists' change tracking.
        self.write().execute(SAVE_SOURCE, params![id, source])?;
        Ok(())
    }
    /// `save_raw` and, where given, the message's row brought up to date
    /// from it, in one transaction: background downloads committed two for
    /// every message. Compressed before the writer is taken.
    pub fn save_raw_with(&self, id: &str, raw: &[u8], row: Option<&Mail>) -> Result<()> {
        let source = self.source_blob(id, raw, row)?;
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(SAVE_SOURCE, params![id, source])?;
        if let Some(row) = row {
            write_messages(&tx, std::slice::from_ref(row))?;
        }
        tx.commit()?;
        Ok(())
    }
    /// `save_raw_with` for a batch of downloaded messages, in one
    /// transaction: each compressed first, before the writer is taken.
    pub fn save_raws(&self, items: &[(&str, &[u8], Option<Mail>)]) -> Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        let packed: Vec<(&str, Vec<u8>, Option<&Mail>)> = items
            .iter()
            .map(|(id, raw, row)| Ok((*id, self.source_blob(id, raw, row.as_ref())?, row.as_ref())))
            .collect::<Result<_>>()?;
        let mut db = self.write();
        let tx = db.transaction()?;
        for (id, source, row) in &packed {
            tx.execute(SAVE_SOURCE, params![id, source])?;
            if let Some(row) = row {
                write_messages(&tx, std::slice::from_ref(*row))?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// A batch of downloaded sources (and their rows) to save together:
    /// `SourceBatch::push` each as it downloads; they are saved in one
    /// transaction once `SOURCE_BATCH_BYTES` of them are held, and the rest
    /// when the batch is finished or dropped (a download failing midway
    /// keeps those before it, as saving each at once did).
    pub fn source_batch(&self) -> SourceBatch<'_> {
        SourceBatch {
            store: self,
            items: Vec::new(),
            bytes: 0,
        }
    }
    /// One accepted remote command is one local transaction. Earlier confirmed
    /// groups remain committed if a later mailbox rejects a bulk operation.
    /// Removes every message of `account`'s `mailbox` from the cache (as
    /// `summaries` lists them), without reading them first: a mailbox
    /// emptied or deleted on the server.
    pub fn delete_mailbox(&self, account: &str, mailbox: impl Into<Mailbox>) -> Result<()> {
        let mailbox = mailbox.into();
        if mailbox.folder().is_virtual() {
            // Listed once however often kept: by what's listed.
            let listed = self.summaries(account, mailbox)?;
            return self.commit_changes(&listed, true);
        }
        self.write().execute(
            "DELETE FROM messages WHERE account=?1 AND folder=?2",
            params![account, mailbox.key()],
        )?;
        Ok(())
    }
    pub fn commit_changes(&self, messages: &[Mail], delete: bool) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        if delete {
            let mut q = tx.prepare_cached("DELETE FROM messages WHERE id=?1 AND account=?2")?;
            for mail in messages {
                q.execute(params![mail.id, mail.account])?;
            }
        } else {
            write_messages(&tx, messages)?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Messages dated `since` or later still to download in the background
    /// as `prefetch` says, newest first: those whose source isn't saved,
    /// less those already read as far as `prefetch` goes.
    #[cfg(test)]
    pub fn missing(
        &self,
        account: &str,
        max_size: usize,
        limit: usize,
        since: i64,
        prefetch: Prefetch,
    ) -> Result<Vec<Mail>> {
        self.missing_planned(account, max_size, limit, &Plan::uniform(since, prefetch))
    }
    /// `missing`, each folder as far as `plan` says (`offline_policy`).
    pub fn missing_planned(
        &self,
        account: &str,
        max_size: usize,
        limit: usize,
        plan: &Plan,
    ) -> Result<Vec<Mail>> {
        let Some((reached, values)) = plan_condition(plan, 4) else {
            return Ok(Vec::new());
        };
        let db = self.read();
        let mut q = db.prepare(&format!(
            "SELECT {FULL_DATA} FROM messages {BODIES} WHERE account=?1 AND {NOT_DOWNLOADED}
             AND json_extract(data,'$.size') <= ?2 AND {reached} ORDER BY date DESC, id DESC LIMIT ?3"
        ))?;
        let mut all: Vec<rusqlite::types::Value> = vec![
            account.to_owned().into(),
            (max_size as i64).into(),
            (limit as i64).into(),
        ];
        all.extend(values);
        q.query_map(rusqlite::params_from_iter(all), |r| r.get::<_, String>(0))?
            .map(|r| Ok(serde_json::from_str(&r?)?))
            .collect()
    }
    /// Lets go of up to `limit` downloaded sources of `account`'s mail that
    /// `plan` keeps no longer (older than its folder's range, where it says
    /// to trim): their attachments and the rest download again when opened;
    /// their text stays. Starred mail and drafts are kept, and, with
    /// `need_uid`, mail without a server UID (IMAP: kept only here).
    /// Returns how many went.
    pub fn trim_sources(
        &self,
        account: &str,
        plan: &Plan,
        need_uid: bool,
        limit: usize,
    ) -> Result<usize> {
        let Some((outside, values)) = trim_condition(plan, 3) else {
            return Ok(0);
        };
        let uid = if need_uid {
            "AND coalesce(json_extract(data,'$.uid'),0) > 0"
        } else {
            ""
        };
        let ids: Vec<String> = {
            let db = self.read();
            let mut q = db.prepare(&format!(
                "SELECT id FROM messages WHERE account=?1 AND {DOWNLOADED} AND folder<>'drafts'
                 AND NOT coalesce(json_extract(data,'$.starred'),0) {uid} AND {outside}
                 ORDER BY date LIMIT ?2"
            ))?;
            let mut all: Vec<rusqlite::types::Value> =
                vec![account.to_owned().into(), (limit as i64).into()];
            all.extend(values);
            q.query_map(rusqlite::params_from_iter(all), |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        if ids.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut gone = 0;
        {
            // The triggers mark the row not downloaded, and note a Maildir
            // file to remove.
            let mut q = tx.prepare_cached("DELETE FROM message_sources WHERE id=?1")?;
            for id in &ids {
                gone += q.execute([id])?;
            }
        }
        tx.commit()?;
        Ok(gone)
    }
    /// Lets go of the downloaded sources of messages `ids` (their text
    /// stays; they download again when opened), as `trim_sources` does:
    /// what a full archive downloaded only to write it
    /// (`backup::profile_archive`). Returns how many went.
    pub fn forget_sources(&self, ids: &[String]) -> Result<usize> {
        if ids.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut gone = 0;
        {
            let mut q = tx.prepare_cached("DELETE FROM message_sources WHERE id=?1")?;
            for id in ids {
                gone += q.execute([id])?;
            }
        }
        tx.commit()?;
        Ok(gone)
    }
    /// Messages that download in the background, and how many of those have
    /// not yet, across accounts. `since` gives each account's oldest date,
    /// and how far its downloads go (`missing`); accounts that download
    /// only on open are left out.
    #[cfg(test)]
    pub fn download_counts(
        &self,
        max_size: usize,
        since: &[(String, i64, Prefetch)],
    ) -> Result<(usize, usize)> {
        let plans: Vec<(String, Plan)> = since
            .iter()
            .map(|(account, since, prefetch)| (account.clone(), Plan::uniform(*since, *prefetch)))
            .collect();
        self.download_counts_planned(max_size, &plans)
    }
    /// `download_counts`, each account's folders as far as its plan says.
    pub fn download_counts_planned(
        &self,
        max_size: usize,
        plans: &[(String, Plan)],
    ) -> Result<(usize, usize)> {
        let db = self.read();
        let mut totals = (0, 0);
        for (account, plan) in plans {
            let (Some((reached, values)), Some((pending, more))) = (
                plan_condition_counted(plan, 3, false),
                plan_condition_counted(plan, 3, true),
            ) else {
                continue;
            };
            let mut q = db.prepare_cached(&format!(
                "SELECT COUNT(*), COALESCE(SUM({NOT_DOWNLOADED} AND {pending}),0) FROM messages
                 WHERE account=?1 AND json_extract(data,'$.size') <= ?2 AND {reached}"
            ))?;
            debug_assert_eq!(values, more, "both conditions take the same values");
            let mut all: Vec<rusqlite::types::Value> =
                vec![account.clone().into(), (max_size as i64).into()];
            all.extend(values);
            let (total, missing) = q.query_row(rusqlite::params_from_iter(all), |r| {
                Ok((r.get::<_, i64>(0)? as usize, r.get::<_, i64>(1)? as usize))
            })?;
            totals.0 += total;
            totals.1 += missing;
        }
        Ok(totals)
    }
    /// Copies already-downloaded content to other copies of the same Gmail
    /// message (one per label). Returns how many copies were filled.
    #[cfg(test)]
    pub fn share_gmail_raw(&self, account: &str) -> Result<usize> {
        self.share_gmail_raw_planned(account, &Plan::uniform(i64::MIN, Prefetch::Whole))
    }
    /// `share_gmail_raw`, only for copies `plan` keeps offline: a copy
    /// whose contents were let go as out of range isn't filled again.
    pub fn share_gmail_raw_planned(&self, account: &str, plan: &Plan) -> Result<usize> {
        let Some((reached, values)) = plan_condition_counted(plan, 2, false) else {
            return Ok(0);
        };
        // Only the copies not downloaded are visited (on a reading
        // connection, so the cache stays free for writes meanwhile), and the
        // downloaded copy of each is looked up by the `gmail` index. Before,
        // every Gmail row of the account was read, under the write lock, on
        // every download batch, even one with nothing to fill.
        let pairs: Vec<(String, String)> = {
            let db = self.read();
            let mut missing = db.prepare_cached(&format!(
                "SELECT id, json_extract(data,'$.gmail_id') FROM messages
                 WHERE account=?1 AND {NOT_DOWNLOADED} AND {GMAIL_ID} > 0 AND {reached}"
            ))?;
            let mut donor = db.prepare_cached(&format!(
                "SELECT id FROM messages WHERE account=?1 AND {GMAIL_ID} > 0
                 AND {GMAIL_ID}=?2 AND {DOWNLOADED} LIMIT 1"
            ))?;
            let mut all: Vec<rusqlite::types::Value> = vec![account.to_owned().into()];
            all.extend(values);
            let wanted = missing
                .query_map(rusqlite::params_from_iter(all), |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let mut pairs = Vec::new();
            for (id, gmail_id) in wanted {
                if let Some(from) = donor
                    .query_map(params![account, gmail_id], |r| r.get::<_, String>(0))?
                    .next()
                {
                    pairs.push((id, from?));
                }
            }
            pairs
        };
        if pairs.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut filled = 0;
        {
            let mut copy = tx.prepare(&format!(
                "INSERT INTO message_sources (id, raw, source) SELECT m.id, s.raw, s.source FROM messages m, message_sources s
                 WHERE m.id=?1 AND m.{NOT_DOWNLOADED} AND s.id=?2 ON CONFLICT(id) DO NOTHING"
            ))?;
            for (id, from) in &pairs {
                filled += copy.execute(params![id, from])?;
            }
        }
        tx.commit()?;
        Ok(filled)
    }
    /// The downloaded source of another copy of the message `email_id`
    /// (OBJECTID's EMAILID) in the same account, if any: one id names one
    /// unchanging message across the account's mailboxes (RFC 8474 §5.1).
    /// Only copies downloaded whole have one; an empty id has none.
    pub fn email_raw(&self, account: &str, email_id: &str) -> Result<Option<Vec<u8>>> {
        use rusqlite::OptionalExtension;
        if email_id.is_empty() {
            return Ok(None);
        }
        let saved = self
            .read()
            .query_row(
                &format!(
                    "SELECT {SOURCE_COLUMNS} FROM messages {SOURCES} WHERE account=?1 AND {DOWNLOADED}
                     AND {EMAIL_ID} <> '' AND {EMAIL_ID}=?2 LIMIT 1"
                ),
                params![account, email_id],
                |r| source_columns(r, 0),
            )
            .optional()?;
        match saved {
            Some((raw, source)) => unpack(raw, source),
            None => Ok(None),
        }
    }
    /// Downloaded content of another copy of a Gmail message, if any.
    pub fn gmail_raw(&self, account: &str, gmail_id: u64) -> Result<Option<Vec<u8>>> {
        use rusqlite::OptionalExtension;
        if gmail_id == 0 {
            return Ok(None);
        }
        let saved = self
            .read()
            .query_row(
                &format!(
                    "SELECT {SOURCE_COLUMNS} FROM messages {SOURCES} WHERE account=?1 AND {DOWNLOADED}
                     AND {GMAIL_ID} > 0 AND {GMAIL_ID}=?2 LIMIT 1"
                ),
                params![account, gmail_id as i64],
                |r| source_columns(r, 0),
            )
            .optional()?;
        match saved {
            Some((raw, source)) => unpack(raw, source),
            None => Ok(None),
        }
    }
    /// What the last synchronization of a server mailbox saw.
    pub fn mailbox_state(&self, account: &str, remote: &str) -> Result<Option<MailboxState>> {
        use rusqlite::OptionalExtension;
        let data: Option<String> = self
            .read()
            .query_row(
                "SELECT data FROM mailbox_state WHERE account=?1 AND remote=?2",
                params![account, remote],
                |r| r.get(0),
            )
            .optional()?;
        Ok(data.and_then(|d| serde_json::from_str(&d).ok()))
    }
    /// What the last synchronization saw of each of the account's server
    /// mailboxes, by name, in one query (the table's primary key starts
    /// with the account).
    pub fn mailbox_states(
        &self,
        account: &str,
    ) -> Result<std::collections::HashMap<String, MailboxState>> {
        let db = self.read();
        let mut q = db.prepare_cached("SELECT remote, data FROM mailbox_state WHERE account=?1")?;
        let mut out = std::collections::HashMap::new();
        for row in q.query_map([account], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })? {
            let (remote, data) = row?;
            // A state an older version wrote differently counts as none,
            // as `mailbox_state` reads it.
            if let Ok(state) = serde_json::from_str(&data) {
                out.insert(remote, state);
            }
        }
        Ok(out)
    }
    /// RFC 8474 §4.1: the account's mailboxes with a known MAILBOXID, as
    /// (name, id), for recognizing a rename made elsewhere.
    pub fn mailbox_ids(&self, account: &str) -> Result<Vec<(String, String)>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT remote, json_extract(data,'$.mailbox_id') FROM mailbox_state WHERE account=?1 AND json_extract(data,'$.mailbox_id') <> ''",
        )?;
        let rows = q
            .query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// Saved only after the mail it describes has been committed.
    pub fn save_mailbox_state(
        &self,
        account: &str,
        remote: &str,
        state: Option<&MailboxState>,
    ) -> Result<()> {
        let db = self.write();
        match state {
            // Most checks leave it as it was: then nothing is written.
            Some(state) => db.execute(
                "INSERT INTO mailbox_state VALUES (?1,?2,?3) ON CONFLICT(account, remote) DO UPDATE SET data=excluded.data WHERE data IS NOT excluded.data",
                params![account, remote, serde_json::to_string(state)?],
            )?,
            None => db.execute(
                "DELETE FROM mailbox_state WHERE account=?1 AND remote=?2",
                params![account, remote],
            )?,
        };
        Ok(())
    }
    /// Commits one incremental synchronization: new messages, flag changes
    /// for cached ones (by UID, within `prefix`'s generation), and removal of
    /// mail older than the account's sync window (`before`).
    #[allow(clippy::too_many_arguments)]
    pub fn apply_changes(
        &self,
        mailbox: &Mailbox,
        account: &str,
        prefix: &str,
        fresh: &[Mail],
        flags: &[FlagUpdate],
        removed: &[String],
        before: Option<i64>,
    ) -> Result<()> {
        ensure!(
            fresh
                .iter()
                .all(|m| m.account == account && m.id.starts_with(prefix)),
            t!("manage-store-invalid-mailbox-update")
        );
        let mut db = self.write();
        let tx = db.transaction()?;
        write_messages(&tx, fresh)?;
        for FlagUpdate {
            uid,
            unread,
            starred,
            labels,
            answered,
            forwarded,
            mdn_sent,
            pinned,
        } in flags
        {
            let id = format!("{prefix}{uid}");
            change_data(&tx, &id, |mail| {
                let labels_changed = labels.as_ref().is_some_and(|l| *l != mail.labels());
                // A receipt handled here stays handled: where the mailbox
                // can't keep $MDNSent (no \* in PERMANENTFLAGS, RFC 3503
                // §3.1), the server never shows it, and asking again would
                // send a second receipt.
                let marks = (*answered, *forwarded, *mdn_sent || mail.mdn_sent);
                if (mail.unread, mail.starred, mail.pinned()) == (*unread, *starred, *pinned)
                    && !labels_changed
                    && (mail.answered, mail.forwarded, mail.mdn_sent) == marks
                {
                    return false;
                }
                mail.unread = *unread;
                mail.starred = *starred;
                mail.set_pinned(*pinned);
                (mail.answered, mail.forwarded, mail.mdn_sent) = marks;
                if let Some(labels) = labels {
                    mail.set_labels(labels.clone());
                }
                true
            })?;
        }
        // Removed on the server (QRESYNC's VANISHED), within this generation.
        for id in removed.iter().filter(|id| id.starts_with(prefix)) {
            tx.execute(
                "DELETE FROM messages WHERE id=?1 AND account=?2",
                params![id, account],
            )?;
        }
        // Pinned mail stays whatever its age (the window's SEARCH asks for
        // it too, `backend::search`): it's what the folder keeps on top.
        if let Some(before) = before {
            tx.execute(
                "DELETE FROM messages WHERE account=?1 AND folder=?2 AND date < ?3 AND NOT coalesce(json_extract(data,'$.pinned'),0)",
                params![account, mailbox.key(), before],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Sets the server's conversation ids on cached messages (IMAP THREAD).
    pub fn set_thread_ids(&self, ids: &[(String, String)]) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        for (id, thread) in ids {
            change_data(&tx, id, |mail| {
                if mail.thread_id() == thread.as_str() {
                    return false;
                }
                mail.set_thread_id(thread.clone());
                true
            })?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Deletes cached messages by id (removed on the server).
    pub fn delete_ids(&self, account: &str, ids: &[String]) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        for id in ids {
            tx.execute(
                "DELETE FROM messages WHERE id=?1 AND account=?2",
                params![id, account],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    /// The labels on an account's cached mail, sorted.
    ///
    /// Kept while the account's messages don't change (`list_revision`):
    /// finding them reads every message's JSON. `cached_labels` gives what
    /// was found without reading.
    pub fn labels(&self, account: &str) -> Result<Vec<String>> {
        let revision = self.list_revision(account);
        if let Some(labels) = self.cached_labels(account) {
            return Ok(labels);
        }
        let found = self.read_labels(account)?;
        self.labels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(account.to_owned(), (revision, found.clone()));
        Ok(found)
    }
    /// The ids of an account's cached messages labelled `label`, at most
    /// `limit` (the `labeled` index).
    pub fn ids_labelled(&self, account: &str, label: &str, limit: usize) -> Result<Vec<String>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT messages.id FROM messages
             WHERE messages.account=?1 AND json_extract(messages.data,'$.labels') IS NOT NULL
               AND EXISTS (SELECT 1 FROM json_each(json_extract(messages.data,'$.labels')) AS l
                           WHERE l.value=?2)
             LIMIT ?3",
        )?;
        let rows = q.query_map(
            params![account, label, i64::try_from(limit).unwrap_or(i64::MAX)],
            |r| r.get::<_, String>(0),
        )?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
    /// The account's labels if `labels` found them since its messages last
    /// changed: no query, for the interface's thread.
    pub fn cached_labels(&self, account: &str) -> Option<Vec<String>> {
        let revision = self.list_revision(account);
        self.labels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(account)
            .filter(|(seen, _)| *seen == revision)
            .map(|(_, labels)| labels.clone())
    }
    fn read_labels(&self, account: &str) -> Result<Vec<String>> {
        let db = self.read();
        let mut q = db.prepare(LABELS)?;
        let mut out = Vec::new();
        for label in q.query_map([account], |r| r.get::<_, String>(0))? {
            let label = label?;
            // A team inbox's status, assignee and replying marks.
            if !crate::manage::backend::team::is_team_label(&label) {
                out.push(label);
            }
        }
        Ok(out)
    }
    /// Unread counts keyed by (account, mailbox key).
    pub fn unread_counts(&self) -> Result<HashMap<(String, String), usize>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT account, folder, COUNT(*) FROM messages
             WHERE json_extract(data,'$.unread') GROUP BY account, folder",
        )?;
        q.query_map([], |r| {
            Ok((
                (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                r.get::<_, i64>(2)? as usize,
            ))
        })?
        .map(|r| Ok(r?))
        .collect()
    }
    /// `account`'s unread inbox mail: a search of the `unread` index for
    /// the inbox's rows alone, not every unread message's.
    pub fn inbox_unread(&self, account: &str) -> Result<usize> {
        let db = self.read();
        let mut q = db.prepare_cached(INBOX_UNREAD)?;
        let count: i64 = q.query_row(params![account, Folder::Inbox.key()], |r| r.get(0))?;
        Ok(usize::try_from(count).unwrap_or(0))
    }
    /// The senders (`from`, as stored) of `account`'s unread inbox mail
    /// that arrived after `after` and by `until` (Unix seconds), at most
    /// `limit` of them: what scheduled delivery holds back from the counts
    /// (`delivery::held_unread`). A range of the `unread` index, whose
    /// partial condition the query repeats so SQLite uses it; only the
    /// sender is read from each row.
    pub fn inbox_unread_senders(
        &self,
        account: &str,
        after: i64,
        until: i64,
        limit: usize,
    ) -> Result<Vec<String>> {
        if until <= after || limit == 0 {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(INBOX_UNREAD_SENDERS)?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        q.query_map(
            params![account, Folder::Inbox.key(), after, until, limit],
            |r| r.get::<_, Option<String>>(0),
        )?
        .map(|r| Ok(r?.unwrap_or_default()))
        .collect()
    }
    /// How many unread messages of `account` are in any of `mailboxes`,
    /// each counted once however many of them hold it (a message under
    /// several of Gmail's labels, copies in two folders), as a virtual
    /// folder of them lists it: by its newest copy among them, so a
    /// message read in a newer copy there isn't counted. The unread rows come
    /// from the `unread` index, their newer copies from `message_id`.
    pub fn unread_in(&self, account: &str, mailboxes: &[Mailbox]) -> Result<usize> {
        let mut keys: Vec<String> = Vec::new();
        let (mut all, mut starred) = (false, false);
        for m in mailboxes {
            match m {
                Mailbox::Standard(Folder::All) => all = true,
                Mailbox::Standard(Folder::Starred) => starred = true,
                Mailbox::Standard(Folder::Other | Folder::Drafts) => {}
                other => {
                    let key = other.key();
                    if !keys.contains(&key) {
                        keys.push(key);
                    }
                }
            }
        }
        let which = if all {
            "folder<>'drafts'".to_owned()
        } else {
            let mut parts = Vec::new();
            if !keys.is_empty() {
                // ?2, ?3…: the account is ?1.
                let marks: Vec<String> = (0..keys.len()).map(|i| format!("?{}", i + 2)).collect();
                parts.push(format!("folder IN ({})", marks.join(",")));
            }
            if starred {
                parts.push("json_extract(data,'$.starred')".to_owned());
            }
            if parts.is_empty() {
                return Ok(0);
            }
            parts.join(" OR ")
        };
        let db = self.read();
        let mut q = db.prepare(&format!(
            "SELECT COUNT(DISTINCT {LISTED_ONCE}) FROM messages
             WHERE account=?1 AND json_extract(data,'$.unread') AND ({which})
               AND NOT EXISTS (
                 SELECT 1 FROM messages o
                 WHERE json_extract(messages.data,'$.message_id') <> ''
                   AND json_extract(o.data,'$.message_id') = json_extract(messages.data,'$.message_id')
                   AND o.account=?1
                   AND ({inner})
                   AND NOT coalesce(json_extract(o.data,'$.unread'), 0)
                   AND (o.date > messages.date OR (o.date = messages.date AND o.id > messages.id)))",
            inner = which.replace("data", "o.data").replace("folder", "o.folder"),
        ))?;
        let mut values: Vec<&str> = vec![account];
        if !all {
            values.extend(keys.iter().map(String::as_str));
        }
        let n: i64 = q.query_row(rusqlite::params_from_iter(values), |r| r.get(0))?;
        Ok(usize::try_from(n).unwrap_or_default())
    }
    /// Each unread message's account, mailbox key and recipients.
    pub fn unread_recipients(&self) -> Result<Vec<crate::manage::forwarding::UnreadRow>> {
        let db = self.read();
        let mut q = db.prepare(
            "SELECT account, folder, coalesce(json_extract(data,'$.to'),''), coalesce(json_extract(data,'$.cc'),'')
             FROM messages WHERE json_extract(data,'$.unread')",
        )?;
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .map(|r| Ok(r?))
            .collect()
    }
    /// The account's folders as shown: as the server last listed them,
    /// with the folder changes made offline that haven't reached it yet
    /// (made, renamed, moved, deleted) applied, in the order they were made.
    pub fn folders(&self, account: &str) -> Vec<RemoteFolder> {
        let listed = self.listed_folders(account);
        let pending = self
            .queued_of_kind(account, crate::manage::backend::offline::KIND_FOLDER)
            .unwrap_or_default();
        if pending.is_empty() {
            return listed;
        }
        crate::manage::backend::offline::overlay_folders(
            listed,
            pending
                .iter()
                .filter_map(|(_, data)| crate::manage::backend::offline::parse_action(data)),
        )
    }
    /// The account's folders as the server last listed them.
    pub fn listed_folders(&self, account: &str) -> Vec<RemoteFolder> {
        self.preference(&format!("folders:{account}"))
            .and_then(|s| serde_json::from_str::<Vec<RemoteFolder>>(&s).ok())
            .unwrap_or_default()
            .into_iter()
            // Lists saved before Gmail's system container was left out.
            .filter(|f| !crate::sync::transport::gmail_system(&f.name))
            .collect()
    }
    /// Forgets a deleted server folder: its cached mail and sync state.
    pub fn forget_mailbox(&self, account: &str, remote: &str) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "DELETE FROM messages WHERE account=?1 AND json_extract(data,'$.remote_folder')=?2",
            params![account, remote],
        )?;
        tx.execute(
            "DELETE FROM mailbox_state WHERE account=?1 AND remote=?2",
            params![account, remote],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn save_folders(&self, account: &str, folders: &[RemoteFolder]) -> Result<()> {
        self.set_preference(
            &format!("folders:{account}"),
            &serde_json::to_string(folders)?,
        )
    }
    /// What sorting messages into the inbox's tabs found in them, kept:
    /// (message id, fingerprint, what was found), as the window's sorter
    /// keeps them (`categories::Sorter::keep`). A message whose fingerprint
    /// changed since is looked at again; a deleted one's is forgotten with it.
    pub fn looks(&self) -> Result<Vec<(String, u64, crate::manage::categories::Content)>> {
        let db = self.read();
        let mut q = db.prepare("SELECT id, data FROM looks")?;
        let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            let (id, data) = row?;
            // One an older version wrote differently is looked at again.
            if let Ok((fingerprint, content)) = serde_json::from_str(&data) {
                out.push((id, fingerprint, content));
            }
        }
        Ok(out)
    }
    /// Keeps `looks` (see `looks`), in one write.
    pub fn save_looks(
        &self,
        looks: &[(String, u64, crate::manage::categories::Content)],
    ) -> Result<()> {
        if looks.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut q = tx.prepare("INSERT OR REPLACE INTO looks (id, data) SELECT ?1, ?2 WHERE EXISTS (SELECT 1 FROM messages WHERE id=?1)")?;
            for (id, fingerprint, content) in looks {
                q.execute(params![id, serde_json::to_string(&(fingerprint, content))?])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn save_draft(&self, d: &Draft) -> Result<()> {
        self.write().execute(
            "INSERT OR REPLACE INTO drafts VALUES (?1,?2,?3)",
            params![d.id, d.account, serde_json::to_string(d)?],
        )?;
        Ok(())
    }
    /// Saves a draft only if it is still here (not discarded meanwhile).
    /// Returns whether it was.
    pub fn update_draft(&self, d: &Draft) -> Result<bool> {
        let changed = self.write().execute(
            "UPDATE drafts SET account=?2, data=?3 WHERE id=?1",
            params![d.id, d.account, serde_json::to_string(d)?],
        )?;
        Ok(changed > 0)
    }
    pub fn drafts(&self, account: &str) -> Result<Vec<Draft>> {
        let db = self.read();
        let mut q = db.prepare("SELECT data FROM drafts WHERE account=?1 ORDER BY rowid DESC")?;
        q.query_map([account], |r| r.get::<_, String>(0))?
            .map(|r| Ok(serde_json::from_str(&r?)?))
            .collect()
    }
    /// Each draft's id and account, newest saved first (`account`'s alone,
    /// when given), until `f` returns false: read a row at a time without
    /// what the drafts say, so a list of them holds only its page.
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub fn each_draft_key(
        &self,
        account: Option<&str>,
        mut f: impl FnMut(&str, &str) -> bool,
    ) -> Result<()> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id, account FROM drafts WHERE ?1 IS NULL OR account=?1 ORDER BY rowid DESC",
        )?;
        let mut rows = q.query([account])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let account: String = row.get(1)?;
            if !f(&id, &account) {
                break;
            }
        }
        Ok(())
    }
    /// Drafts of every account that are scheduled to be sent (Send Later).
    pub fn scheduled_drafts(&self) -> Result<Vec<Draft>> {
        let db = self.read();
        let mut q = db.prepare("SELECT data FROM drafts WHERE data LIKE '%\"send_at\"%'")?;
        let drafts: Vec<Draft> = q
            .query_map([], |r| r.get::<_, String>(0))?
            .map(|r| Ok(serde_json::from_str(&r?)?))
            .collect::<Result<_>>()?;
        Ok(drafts.into_iter().filter(|d| d.send_at.is_some()).collect())
    }
    pub fn draft(&self, id: &str) -> Result<Option<Draft>> {
        use rusqlite::OptionalExtension;
        let data: Option<String> = self
            .read()
            .query_row("SELECT data FROM drafts WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        Ok(match data {
            Some(data) => Some(serde_json::from_str(&data)?),
            None => None,
        })
    }
    /// Deletes a draft, returning it as it was when deleted: a sync saving
    /// it at the same moment either finds it gone or is returned here.
    pub fn take_draft(&self, id: &str) -> Result<Option<Draft>> {
        use rusqlite::OptionalExtension;
        let data: Option<String> = self
            .write()
            .query_row("DELETE FROM drafts WHERE id=?1 RETURNING data", [id], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(match data {
            Some(data) => Some(serde_json::from_str(&data)?),
            None => None,
        })
    }
    pub fn delete_draft(&self, id: &str) -> Result<()> {
        self.db
            .lock()
            .unwrap()
            .execute("DELETE FROM drafts WHERE id=?1", [id])?;
        Ok(())
    }
    /// A number that changes whenever a preference may have: compared with
    /// one taken before, whether anything read from them must be read
    /// again. Costs no query.
    pub fn preference_revision(&self) -> u64 {
        self.preference_changes
            .load(std::sync::atomic::Ordering::Acquire)
            .wrapping_add(self.settings.revision())
            .wrapping_add(self.ui_state.revision())
    }
    /// What `preference_revision` is for preference `key`, but for the
    /// lists kept a row an item (`RECORD_KEYS`: contacts, events, tasks)
    /// raised only when one of those lists (or the sources) may have
    /// changed, not by every other preference written as mail syncs: a
    /// cache of a list parsed is kept by it. Costs no query.
    pub fn revision_of(&self, key: &str) -> u64 {
        if is_record_key(key) {
            self.records_revision()
        } else {
            self.preference_revision()
        }
    }
    /// A number that changes whenever a list kept a row an item
    /// (`RECORD_KEYS`), or the PIM sources, may have.
    pub fn records_revision(&self) -> u64 {
        self.record_changes
            .load(std::sync::atomic::Ordering::Acquire)
    }
    /// The file a preference is kept in, when it isn't the database.
    fn file_for(&self, key: &str) -> Option<&SettingsFile> {
        if settings_file::SETTINGS.contains(&key) {
            Some(&self.settings)
        } else if settings_file::STATE.contains(&key) {
            Some(&self.ui_state)
        } else {
            None
        }
    }
    pub fn preference(&self, key: &str) -> Option<String> {
        if let Some(file) = self.file_for(key) {
            if let Some(value) = file.get(key) {
                return Some(value);
            }
            // Not moved out of the database yet (its file couldn't be
            // written when the store opened).
            return self.database_preference(key);
        }
        if let Some(value) = self
            .prefs
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
        {
            return Some(value.clone());
        }
        self.database_preference(key)
    }
    /// Whether list preference `key` is kept a row an item (contacts,
    /// events, tasks), so `each_record_item` reads it.
    pub fn kept_as_rows(&self, key: &str) -> bool {
        if !is_record_key(key) || FIELD_KEYS.contains(&key) || self.file_for(key).is_some() {
            return false;
        }
        self.flush();
        let db = self.read();
        db.query_row("SELECT value FROM preferences WHERE key=?1", [key], |r| {
            r.get::<_, String>(0)
        })
        .is_ok_and(|v| v == ROWS)
    }
    /// How many items list preference `key` keeps a row an item, without
    /// reading them; `None` where it isn't kept so.
    pub fn record_count(&self, key: &str) -> Option<usize> {
        if !self.kept_as_rows(key) {
            return None;
        }
        let db = self.read();
        db.query_row("SELECT COUNT(*) FROM records WHERE key=?1", [key], |r| {
            r.get::<_, i64>(0)
        })
        .ok()
        .and_then(|n| usize::try_from(n).ok())
    }
    /// The items of list preference `key`, kept a row an item, given to
    /// `each` in order as their JSON text, one at a time: what `preference`
    /// gives as one list, without the list (a whole address book, photos
    /// and all) made whole. Gives nothing where `key` isn't kept so
    /// (`kept_as_rows`), and returns false.
    pub fn each_record_item(
        &self,
        key: &str,
        mut each: impl FnMut(&str) -> Result<()>,
    ) -> Result<bool> {
        if !self.kept_as_rows(key) {
            return Ok(false);
        }
        let db = self.read();
        let mut q = db.prepare_cached("SELECT data FROM records WHERE key=?1 ORDER BY pos")?;
        let mut rows = q.query([key])?;
        while let Some(row) = rows.next()? {
            each(row.get_ref(0)?.as_str()?)?;
        }
        Ok(true)
    }
    /// The addresses (`emails`) of the items of list preference `key` (a
    /// contacts source's cards), without reading the items: their photos
    /// and vCards stay in the database. For who's known to the person
    /// (`categories::Known`), read as mail arrives, also in iOS's
    /// extension, which a whole address book's cards would push past its
    /// memory.
    pub fn record_emails(&self, key: &str) -> Vec<String> {
        #[derive(serde::Deserialize)]
        struct Emails {
            #[serde(default)]
            emails: Vec<String>,
        }
        let parsed = |json: &str| {
            serde_json::from_str::<Vec<Emails>>(json)
                .map(|items| items.into_iter().flat_map(|i| i.emails).collect())
                .unwrap_or_default()
        };
        if let Some(value) = self
            .prefs
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(key)
        {
            return parsed(value);
        }
        let db = self.read();
        let Ok(value) = db.query_row("SELECT value FROM preferences WHERE key=?1", [key], |r| {
            r.get::<_, String>(0)
        }) else {
            return Vec::new();
        };
        if value != ROWS {
            return parsed(&value);
        }
        let emails = (|| -> rusqlite::Result<Vec<String>> {
            let mut q = db.prepare_cached(
                "SELECT e.value FROM records r, json_each(r.data, '$.emails') e
                 WHERE r.key=?1 AND e.type='text' ORDER BY r.pos, e.id",
            )?;
            q.query_map([key], |r| r.get::<_, String>(0))?.collect()
        })();
        emails.unwrap_or_default()
    }
    fn database_preference(&self, key: &str) -> Option<String> {
        let db = self.read();
        let value: String = db
            .query_row("SELECT value FROM preferences WHERE key=?1", [key], |r| {
                r.get(0)
            })
            .ok()?;
        if value == ROWS {
            return read_records(&db, key).ok();
        }
        if value == FIELDS {
            return read_fields(&db, key).ok();
        }
        Some(value)
    }
    /// Changes a preference kept in the database in one transaction, after
    /// any set to be written soon: `change` is given its value and returns
    /// the new one (`None` removes it) and what to answer. The writer's
    /// transactions begin by taking the database's write lock
    /// (`prepare_writer`), so another process's change between the read
    /// and the write can't be lost, as it could be by reading the
    /// preference and setting it again. For plain values only: not those
    /// kept in the settings files, nor lists kept as rows.
    pub fn update_preference<T>(
        &self,
        key: &str,
        change: impl FnOnce(Option<String>) -> (Option<String>, T),
    ) -> Result<T> {
        use rusqlite::OptionalExtension;
        anyhow::ensure!(
            self.file_for(key).is_none() && !is_record_key(key),
            "{key} isn't a preference kept as one value in the database"
        );
        self.flush();
        let db = self.write();
        let tx = db.unchecked_transaction()?;
        let current: Option<String> = tx
            .query_row("SELECT value FROM preferences WHERE key=?1", [key], |r| {
                r.get(0)
            })
            .optional()?;
        let (next, answer) = change(current.clone());
        if next != current {
            match &next {
                Some(value) => put_preference(&tx, key, value)?,
                None => {
                    tx.execute("DELETE FROM preferences WHERE key=?1", [key])?;
                }
            }
        }
        tx.commit()?;
        Ok(answer)
    }
    /// Writes a preference now, after any set to be written soon.
    pub fn set_preference(&self, key: &str, value: &str) -> Result<()> {
        if let Some(file) = self.file_for(key) {
            return file.set(key, value);
        }
        self.flush();
        let db = self.write();
        let tx = db.unchecked_transaction()?;
        put_preference(&tx, key, value)?;
        tx.commit()?;
        drop(db);
        if is_record_key(key) {
            // A list's rows changed; its preference may not have.
            self.preference_changes
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            self.record_changes
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        }
        Ok(())
    }
    /// Saves list preference `key` (one of `RECORD_KEYS`: a source's
    /// contacts, a calendar's events) from `items`, a row each, as
    /// `set_preference` would from their JSON: without the whole list as
    /// one JSON text, nor parsed again into a tree of values (a thousand
    /// contacts with photos made hundreds of MB of both), only one item's
    /// at a time.
    pub fn set_records<T: serde::Serialize>(&self, key: &str, items: &[T]) -> Result<()> {
        anyhow::ensure!(
            is_record_key(key) && !FIELD_KEYS.contains(&key) && self.file_for(key).is_none(),
            "{key} isn't a list kept a row an item"
        );
        self.flush();
        let db = self.write();
        let tx = db.unchecked_transaction()?;
        let mut seen = HashMap::new();
        let rows = items.iter().enumerate().map(|(pos, item)| {
            let value = serde_json::to_value(item)?;
            let pos = pos as i64;
            Ok((record_id(&value, pos, &mut seen), pos, value.to_string()))
        });
        put_records(&tx, key, rows)?;
        tx.execute(PUT_PREFERENCE, params![key, ROWS])?;
        tx.commit()?;
        drop(db);
        // A list's rows changed; its preference may not have.
        self.preference_changes
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        self.record_changes
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        Ok(())
    }
    /// Every preference kept in the database (not those in the settings
    /// and state files, `settings_file`), by key, after any set to be
    /// written soon: for backups (`backup`).
    pub fn database_preference_keys(&self) -> Result<Vec<String>> {
        self.flush();
        let db = self.read();
        let mut q = db.prepare("SELECT key FROM preferences ORDER BY key")?;
        let keys = q
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(keys
            .into_iter()
            .filter(|k| self.file_for(k).is_none())
            .collect())
    }
    /// Removes a preference, after any set to be written soon.
    pub fn remove_preference(&self, key: &str) -> Result<()> {
        if let Some(file) = self.file_for(key) {
            file.remove(key)?;
        }
        self.flush();
        self.write()
            .execute("DELETE FROM preferences WHERE key=?1", [key])?;
        Ok(())
    }
    /// Moves what the database still holds of the settings and window state
    /// into their files (once: from a version that kept them all in the
    /// database). What a file can't take stays, to be moved next time.
    fn move_preferences_out(&self) {
        for (file, keys) in [
            (&self.settings, settings_file::SETTINGS),
            (&self.ui_state, settings_file::STATE),
        ] {
            // (key in the database, key in the file): each key as it is,
            // and those a version before kept under another name.
            let names: Vec<(&str, &str)> = keys
                .iter()
                .map(|key| (*key, *key))
                .chain(
                    settings_file::RENAMED
                        .iter()
                        .copied()
                        .filter(|(_, new)| keys.contains(new)),
                )
                .collect();
            let found = (|| -> Result<Vec<(String, String, String)>> {
                let db = self.read();
                let mut q = db.prepare("SELECT value FROM preferences WHERE key=?1")?;
                let mut found: Vec<(String, String, String)> = Vec::new();
                for (old, new) in &names {
                    if let Some(value) = q.query_map([old], |r| r.get::<_, String>(0))?.next() {
                        found.push((old.to_string(), new.to_string(), value?));
                    }
                }
                Ok(found)
            })();
            let found = match found {
                Ok(found) if !found.is_empty() => found,
                Ok(_) => continue,
                Err(e) => {
                    eprintln!("Picacho: couldn't read the settings to move: {e:#}");
                    continue;
                }
            };
            // A value already in the file (set since) is kept, and a key's
            // own value over one under its older name.
            let mut missing: Vec<(String, String)> = Vec::new();
            for (_, new, value) in &found {
                if !file.contains(new) && !missing.iter().any(|(k, _)| k == new) {
                    missing.push((new.clone(), value.clone()));
                }
            }
            if let Err(e) = file.set_all(&missing) {
                eprintln!("Picacho: couldn't move the settings out of the database: {e:#}");
                continue;
            }
            let removed = (|| -> Result<()> {
                let db = self.write();
                let tx = db.unchecked_transaction()?;
                for (old, _, _) in &found {
                    tx.execute("DELETE FROM preferences WHERE key=?1", [old])?;
                }
                tx.commit()?;
                Ok(())
            })();
            if let Err(e) = removed {
                eprintln!("Picacho: couldn't remove the moved settings: {e:#}");
            }
        }
    }
    /// Keeps a row each for the lists a version before kept as one value.
    fn split_records(&self) -> Result<()> {
        let lists: Vec<(String, String)> = {
            let db = self.read();
            let mut q = db.prepare(
                "SELECT key, value FROM preferences WHERE substr(value,1,1) IN ('[', '{')",
            )?;
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .into_iter()
                .filter(|(key, _): &(String, String)| is_record_key(key))
                .collect()
        };
        if lists.is_empty() {
            return Ok(());
        }
        let db = self.write();
        let tx = db.unchecked_transaction()?;
        for (key, value) in &lists {
            put_preference(&tx, key, value)?;
        }
        tx.commit()?;
        Ok(())
    }
    /// Sets a preference without waiting for the cache, which a long
    /// synchronization can hold for a while: for the interface, which must
    /// not stall. It reads back at once and is written in the background;
    /// `preference_saved` with the returned ticket says how that went.
    pub fn set_preference_soon(&self, key: &str, value: &str) -> u64 {
        if let Some(file) = self.file_for(key) {
            // A small file of its own: written now, without waiting for
            // the cache.
            let result = file.set(key, value);
            let mut state = self.prefs.state.lock().unwrap_or_else(|e| e.into_inner());
            state.next_ticket += 1;
            let ticket = state.next_ticket;
            state.latest.insert(key.to_owned(), ticket);
            match result {
                Ok(()) => state.failed.remove(key),
                Err(e) => state.failed.insert(key.to_owned(), format!("{e:#}")),
            };
            return ticket;
        }
        let ticket = {
            let mut state = self.prefs.state.lock().unwrap_or_else(|e| e.into_inner());
            state.next_ticket += 1;
            let ticket = state.next_ticket;
            state.latest.insert(key.to_owned(), ticket);
            state.pending.insert(key.to_owned(), value.to_owned());
            ticket
        };
        // It reads back changed from now.
        self.preference_changes
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        if records_changed(key) {
            self.record_changes
                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        }
        let sent = self
            .pref_tx
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|tx| tx.send(()).is_ok());
        if !sent {
            // No writer: write it here instead.
            let value = self.prefs.state.lock().unwrap().pending.remove(key);
            if let Some(value) = value {
                let result = self.set_preference(key, &value);
                let mut state = self.prefs.state.lock().unwrap_or_else(|e| e.into_inner());
                match result {
                    Ok(()) => state.failed.remove(key),
                    Err(e) => state.failed.insert(key.to_owned(), format!("{e:#}")),
                };
                self.prefs.idle.notify_all();
            }
        }
        ticket
    }
    /// Waits until the preference set with `ticket` is written, and says
    /// whether it could be. A ticket since replaced by a newer value of the
    /// key answers `Ok` at once: the newer one's outcome is what counts.
    pub fn preference_saved(&self, key: &str, ticket: u64) -> Result<()> {
        let mut state = self.prefs.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if state.latest.get(key) != Some(&ticket) {
                return Ok(());
            }
            if !state.busy(key) {
                return match state.failed.get(key) {
                    Some(why) => Err(anyhow::anyhow!(t!(
                        "manage-store-couldnt-save-this-setting",
                        why = why
                    ))),
                    None => Ok(()),
                };
            }
            let (next, timeout) = self
                .prefs
                .idle
                .wait_timeout(state, BUSY_TIMEOUT)
                .unwrap_or_else(|e| e.into_inner());
            state = next;
            if timeout.timed_out() && state.busy(key) {
                anyhow::bail!(t!("manage-store-couldnt-save-this-setting-the-cache"));
            }
        }
    }
}
#[cfg(test)]
impl Store {
    /// Makes every later preference write fail, as a full disk would.
    pub fn fail_preference_writes_for_test(&self) {
        self.db
            .lock()
            .unwrap()
            .execute_batch("CREATE TRIGGER fail_pref BEFORE INSERT ON preferences BEGIN SELECT RAISE(ABORT,'disk full'); END;")
            .unwrap();
    }
}
/// What `Store::hold_all` holds.
struct HeldConnections<'a> {
    writer: MutexGuard<'a, Connection>,
    readers: Vec<MutexGuard<'a, Option<Connection>>>,
    prefs: MutexGuard<'a, Connection>,
}

/// Removes a database file and its journal, log and index, if there.
fn remove_database_files(file: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let mut name = file.as_os_str().to_owned();
        name.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(name));
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        // Closing the channel ends the writer once the queue is written.
        self.pref_tx
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(thread) = self
            .pref_thread
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
        {
            let _ = thread.join();
        }
    }
}
// Saved message sources.
//
// A source is saved compressed (raw deflate, about a quarter of its size)
// in the `source` column, leaving `raw` empty. `raw` holds a source as it
// was downloaded: saved by a build from before sources were compressed,
// including one run again after this one (it sees no source in `raw`, so
// downloads the message again). A row may then have both; `raw`, the
// later, is read. `pack_saved_sources` moves those into `source`.
//
// Builds of this change before the column was added kept the compressed
// source in `raw` behind `LEGACY_PACKED`; those still read, and are moved.
//
// Both columns are in `message_sources`, one row per downloaded message,
// not in `messages` (see `move_sources`); `messages.downloaded` says
// which have one.

/// A `messages` row's JSON with its text and HTML put back from
/// `message_bodies` (joined with `BODIES`), as the whole message reads.
const FULL_DATA: &str = "CASE WHEN b.body IS NULL AND b.html IS NULL THEN messages.data ELSE json_set(messages.data,'$.body',b.body,'$.html',b.html) END";
/// A row's JSON, text and HTML as their own columns, for `mail_and_text`:
/// the text read as it is, not escaped into the JSON (`FULL_DATA`) and
/// parsed out of it again.
const DATA_AND_TEXT: &str = "messages.data, b.body, b.html";
/// The message of a row selected as `DATA_AND_TEXT`.
fn mail_and_text(row: &rusqlite::Row<'_>) -> Result<Mail> {
    let mut mail: Mail = serde_json::from_str(row.get_ref(0)?.as_str()?)?;
    let (body, html): (Option<String>, Option<String>) = (row.get(1)?, row.get(2)?);
    // As `FULL_DATA`: the row's own JSON where it has no text row.
    if body.is_some() || html.is_some() {
        mail.body = body.into();
        mail.html = html.into();
    }
    Ok(mail)
}
/// `messages` rows' text and HTML, as `b`, for `FULL_DATA`. `USING`, so an
/// unqualified `id` still names the message's.
const BODIES: &str = "LEFT JOIN message_bodies b USING (id)";
/// An account's labels (`Store::labels`), from its labelled rows alone
/// (the `labeled` index, whose condition it repeats).
const LABELS: &str =
    "SELECT DISTINCT l.value FROM messages, json_each(json_extract(messages.data,'$.labels')) AS l
     WHERE messages.account=?1 AND json_extract(messages.data,'$.labels') IS NOT NULL
     ORDER BY l.value";
/// An account's (?1) unread mail in one folder (?2), by the `unread` index.
const INBOX_UNREAD: &str = "SELECT COUNT(*) FROM messages
     WHERE account=?1 AND folder=?2 AND json_extract(data,'$.unread')";
/// The senders of a mailbox's unread mail in a range of arrival times
/// (`Store::inbox_unread_senders`), from the `unread` index.
const INBOX_UNREAD_SENDERS: &str = "SELECT json_extract(data,'$.from') FROM messages
     WHERE account=?1 AND folder=?2 AND json_extract(data,'$.unread')
       AND date>?3 AND date<=?4
     ORDER BY date DESC LIMIT ?5";
/// A mailbox's newest unread messages (`Store::newest_unread`), from the
/// `unread` index in its order.
const NEWEST_UNREAD: &str = "SELECT data FROM messages
     WHERE account=?1 AND folder=?2 AND json_extract(data,'$.unread')
     ORDER BY date DESC LIMIT ?3";

/// The partial `starred` index (account, date) answers this, newest first.
const NEWEST_STARRED: &str = "SELECT data FROM messages
     WHERE account=?1 AND json_extract(data,'$.starred')
     ORDER BY date DESC LIMIT ?2";

/// Databases from before the `unread` index held each row's date have it
/// made again with it (by the schema's `CREATE INDEX IF NOT EXISTS`), once:
/// the newest unread mail is then found in it rather than by sorting every
/// unread message of the mailbox.
fn upgrade_unread_index(db: &Connection) -> Result<()> {
    use rusqlite::OptionalExtension;
    let sql: Option<String> = db
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type='index' AND name='unread' AND tbl_name='messages'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if sql.is_some_and(|sql| !sql.contains("date")) {
        db.execute_batch("DROP INDEX unread;")?;
    }
    Ok(())
}
/// The same, joined after another table (`SOURCES`), by `messages.id`.
const BODIES_ON: &str = "LEFT JOIN message_bodies b ON b.id=messages.id";
/// Saved sources' columns, in the order `unpack` and `unpack_head` take
/// them, of `message_sources` joined as `s` (`SOURCES`).
const SOURCE_COLUMNS: &str = "s.raw, s.source";
/// `messages` rows' saved sources, as `s`.
const SOURCES: &str = "LEFT JOIN message_sources s ON s.id=messages.id";
/// Saves message ?1's source, compressed (?2), if the message is cached.
const SAVE_SOURCE: &str =
    "INSERT INTO message_sources (id, raw, source) SELECT id, NULL, ?2 FROM messages WHERE id=?1
     ON CONFLICT(id) DO UPDATE SET raw=NULL, source=excluded.source";
/// The rows whose source has been downloaded.
const DOWNLOADED: &str = "downloaded<>0";
/// How far background downloads read a message (`Store::missing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefetch {
    /// Its whole source, attachments and all (Settings → Download
    /// attachments too). Messages whose text alone was read are downloaded
    /// whole as well.
    Whole,
    /// Its text alone (`Mail::partial`, with its body kept): attachments
    /// download when it is opened.
    Text,
}
impl Prefetch {
    /// The condition (`AND …`, on `messages`' columns) leaving out what
    /// needs no more downloading this way.
    fn skipped(self) -> &'static str {
        match self {
            Prefetch::Whole => "",
            Prefetch::Text => "AND NOT coalesce(json_extract(messages.data,'$.partial'),0)",
        }
    }
}

/// Values bound to a statement's numbered parameters from `start` on, as
/// a condition built for it names them.
struct Binds {
    start: usize,
    values: Vec<rusqlite::types::Value>,
}
impl Binds {
    fn new(start: usize) -> Self {
        Self {
            start,
            values: Vec::new(),
        }
    }
    /// `value` bound: its parameter, as the condition names it.
    fn bind(&mut self, value: impl Into<rusqlite::types::Value>) -> String {
        self.values.push(value.into());
        format!("?{}", self.start + self.values.len() - 1)
    }
    /// The folders `plan` has policies for, as `folder NOT IN (…) AND `;
    /// empty without any.
    fn other_folders(&mut self, plan: &Plan) -> String {
        if plan.folders.is_empty() {
            return String::new();
        }
        let listed: Vec<String> = plan
            .folders
            .iter()
            .map(|f| self.bind(f.folder.clone()))
            .collect();
        format!("folder NOT IN ({}) AND ", listed.join(","))
    }
}

/// The condition (on `messages`' columns, parameters from `start`) of
/// mail `plan` downloads ahead of time, less what needs no more
/// downloading as far as each folder's goes (`Prefetch::skipped`), with
/// the values it binds. None when nothing downloads ahead of time.
fn plan_condition(plan: &Plan, start: usize) -> Option<(String, Vec<rusqlite::types::Value>)> {
    plan_condition_counted(plan, start, true)
}

/// `plan_condition`; without `skipping`, of all the mail in range,
/// whatever was read of it.
fn plan_condition_counted(
    plan: &Plan,
    start: usize,
    skipping: bool,
) -> Option<(String, Vec<rusqlite::types::Value>)> {
    let mut binds = Binds::new(start);
    let reached = |binds: &mut Binds, reach: &Reach| {
        let skipped = if skipping {
            reach.prefetch.skipped()
        } else {
            ""
        };
        format!("date >= {} {skipped}", binds.bind(reach.since))
    };
    let mut parts = Vec::new();
    for f in &plan.folders {
        if let Some(reach) = &f.reach {
            let folder = binds.bind(f.folder.clone());
            let when = reached(&mut binds, reach);
            parts.push(format!("(folder={folder} AND {when})"));
        }
    }
    if let Some(reach) = &plan.default {
        let others = binds.other_folders(plan);
        let when = reached(&mut binds, reach);
        parts.push(format!("({others}{when})"));
    }
    if parts.is_empty() {
        return None;
    }
    Some((format!("({})", parts.join(" OR ")), binds.values))
}

/// The condition (parameters from `start`) of mail whose downloaded
/// contents `plan` lets go: older than its folder's range, where it says
/// to. None when it lets nothing go.
fn trim_condition(plan: &Plan, start: usize) -> Option<(String, Vec<rusqlite::types::Value>)> {
    let mut binds = Binds::new(start);
    let mut parts = Vec::new();
    for f in &plan.folders {
        if let Some(reach) = f.reach.filter(|r| f.trim && r.since > i64::MIN) {
            let folder = binds.bind(f.folder.clone());
            let since = binds.bind(reach.since);
            parts.push(format!("(folder={folder} AND date < {since})"));
        }
    }
    if let Some(reach) = plan
        .default
        .filter(|r| plan.default_trim && r.since > i64::MIN)
    {
        let others = binds.other_folders(plan);
        let since = binds.bind(reach.since);
        parts.push(format!("({others}date < {since})"));
    }
    if parts.is_empty() {
        return None;
    }
    Some((format!("({})", parts.join(" OR ")), binds.values))
}
/// How messages are read for parcels (see `Store::parcels`): what was
/// found by an earlier way is found again. Raise it whenever `parcels`
/// finds differently, or the Summary keeps the old findings.
const PARCEL_SCAN: i64 = 8;
/// How far back shipping mail known only by its headers is downloaded for
/// the Summary (mail whose subject says a delivery moved is downloaded
/// whatever its age).
const PARCEL_DOWNLOAD_DAYS: i64 = 365;

/// How messages are read for receipts (see `Store::receipts`): raise it
/// whenever `receipts::find` finds differently.
const RECEIPT_SCAN: i64 = 3;

/// What a look through mail for receipts found.
pub struct ReceiptScan {
    pub listed: Vec<crate::manage::receipts::Listed>,
    /// Receipts known only by their headers, newest first: (account,
    /// message id), to download so their totals can be read.
    pub to_download: Vec<(String, String)>,
    /// How many messages were looked at.
    pub scanned: usize,
}

/// A message's id, kept data and saved source (see `Store::source_rows`).
type SourceRow = (String, String, Option<Vec<u8>>, Option<Vec<u8>>);

/// What a look through mail for parcels found.
pub struct ParcelScan {
    pub tracked: Vec<crate::manage::parcels::Tracked>,
    /// Shipping mail known only by its headers, newest first: (account,
    /// message id).
    pub to_download: Vec<(String, String)>,
    /// How many messages were looked at.
    pub scanned: usize,
    /// Which messages were looked at, and which a parcel was found in.
    pub looked_at: HashSet<String>,
    pub with_parcels: HashSet<String>,
}

/// What `Store::parcels_in` found, added up over accounts: the parcels
/// with where each was seen, shipping mail to download (date, account,
/// message id), and the messages looked at.
#[derive(Default)]
struct ParcelsFound {
    found: Vec<(
        crate::manage::parcels::Parcel,
        crate::manage::parcels::Sighting,
    )>,
    to_download: Vec<(i64, String, String)>,
    scanned: usize,
    /// Whether the messages looked at are listed (`looked_at`,
    /// `with_parcels`): every message's id, which the widgets don't need.
    keep_ids: bool,
    looked_at: HashSet<String>,
    with_parcels: HashSet<String>,
}

impl ParcelsFound {
    /// One that lists the messages looked at.
    fn keeping_ids() -> Self {
        Self {
            keep_ids: true,
            ..Self::default()
        }
    }
}

/// See `Store::source_batch`.
pub struct SourceBatch<'a> {
    store: &'a Store,
    items: Vec<(String, Vec<u8>, Option<Mail>)>,
    bytes: usize,
}
impl SourceBatch<'_> {
    pub fn push(&mut self, id: &str, raw: Vec<u8>, row: Option<Mail>) -> Result<()> {
        self.bytes += raw.len();
        self.items.push((id.to_owned(), raw, row));
        if self.bytes >= SOURCE_BATCH_BYTES {
            self.flush()?;
        }
        Ok(())
    }
    /// Saves what is held.
    pub fn finish(mut self) -> Result<()> {
        self.flush()
    }
    fn flush(&mut self) -> Result<()> {
        let items = std::mem::take(&mut self.items);
        self.bytes = 0;
        let refs: Vec<(&str, &[u8], Option<Mail>)> = items
            .iter()
            .map(|(id, raw, row)| (id.as_str(), raw.as_slice(), row.clone()))
            .collect();
        self.store.save_raws(&refs)
    }
}
impl Drop for SourceBatch<'_> {
    fn drop(&mut self) {
        if !self.items.is_empty()
            && let Err(e) = self.flush()
        {
            eprintln!("Picacho: downloaded messages couldn't be saved: {e:#}");
        }
    }
}

/// What the widgets show of the mail (`Store::widget_scans`): its parcels,
/// receipts and trips, summed up.
#[derive(Clone, Default)]
pub struct WidgetScans {
    pub parcels: Vec<crate::manage::parcels::Tracked>,
    pub receipts: Vec<crate::manage::receipts::Listed>,
    pub trips: Vec<crate::manage::trips::Trip>,
}

/// What each message tells of parcels, receipts and trips, before they're
/// gathered (`Store::scan_findings`): each finding with the message it was
/// found in.
#[derive(Clone, Default)]
pub struct ScanFindings {
    pub parcels: Vec<(
        crate::manage::parcels::Parcel,
        crate::manage::parcels::Sighting,
    )>,
    pub receipts: Vec<(
        crate::manage::receipts::Receipt,
        crate::manage::parcels::Sighting,
    )>,
    pub trips: Vec<(
        crate::manage::trips::Segment,
        crate::manage::parcels::Sighting,
    )>,
}

/// What `Store::widget_scans` last summarized, and from what.
struct WidgetSummary {
    key: Vec<(String, i64)>,
    parcel_version: i64,
    hour: i64,
    scans: WidgetScans,
}
/// What `Store::widget_scans` found in an account's mail, and the
/// account's scan generation and the way of reading parcels then.
#[derive(Clone)]
struct WidgetScan {
    generation: i64,
    parcel_version: i64,
    parcels: Arc<
        Vec<(
            crate::manage::parcels::Parcel,
            crate::manage::parcels::Sighting,
        )>,
    >,
    receipts: Arc<
        Vec<(
            crate::manage::receipts::Receipt,
            crate::manage::parcels::Sighting,
        )>,
    >,
    trips: Arc<
        Vec<(
            crate::manage::trips::Segment,
            crate::manage::parcels::Sighting,
        )>,
    >,
}

/// What `Store::receipts_in` found, added up over accounts.
#[derive(Default)]
struct ReceiptsFound {
    found: Vec<(
        crate::manage::receipts::Receipt,
        crate::manage::parcels::Sighting,
    )>,
    to_download: Vec<(i64, String, String)>,
    scanned: usize,
}

impl ReceiptsFound {
    /// The receipts found, summed up, and the mail to download newest first.
    fn scan(self) -> ReceiptScan {
        let Self {
            found,
            mut to_download,
            scanned,
        } = self;
        to_download.sort_by_key(|a| std::cmp::Reverse(a.0));
        ReceiptScan {
            listed: crate::manage::receipts::summarize(found),
            to_download: to_download.into_iter().map(|(_, a, id)| (a, id)).collect(),
            scanned,
        }
    }
}

impl ParcelsFound {
    /// The parcels found, summed up, and the mail to download newest first.
    fn scan(self) -> ParcelScan {
        let Self {
            found,
            mut to_download,
            scanned,
            looked_at,
            with_parcels,
            ..
        } = self;
        to_download.sort_by_key(|a| std::cmp::Reverse(a.0));
        ParcelScan {
            tracked: crate::manage::parcels::summarize(found),
            to_download: to_download.into_iter().map(|(_, a, id)| (a, id)).collect(),
            scanned,
            looked_at,
            with_parcels,
        }
    }
}

/// What the Summary shows of the mail (`Store::summary_scan`).
pub struct SummaryScan {
    pub parcels: ParcelScan,
    pub receipts: ReceiptScan,
    pub trips: store_trips::TripScan,
}

/// A message as `Store::parcels` lists it, without its text.
/// A message of the Inbox, as the Summary's activity counts it
/// (`Store::inbox_activity`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityRow {
    pub date: i64,
    pub sender: String,
    pub from: String,
    pub unread: bool,
}

/// Inbox messages `inbox_activity` reads at most for one account.
const ACTIVITY_ROWS: usize = 5_000;

struct ScanRow {
    id: String,
    folder: String,
    remote: String,
    date: i64,
    subject: String,
    snippet: String,
    from: String,
    sender: String,
    message_id: String,
    /// Its text or source was downloaded.
    content: bool,
    /// What `parcel_scan`, `receipt_scan` and `trip_scan` kept of it.
    parcel: ScanKept,
    receipt: ScanKept,
    trip: ScanKept,
}

/// What a scan table kept of a message: whether its text had been
/// downloaded, the way it was read, and what was found (`None` where
/// nothing was).
type ScanKept = Option<(bool, i64, Option<String>)>;

/// Messages `Store::scan_account` lists at a time (in tests a few, so
/// their mailboxes take several pages).
const SCAN_PAGE: usize = if cfg!(test) { 2 } else { 2_000 };

impl ScanRow {
    /// Whether parcels, receipts and trips are looked for in it: not in
    /// Spam (sent, drafted and pending mail isn't listed).
    fn looked_through(&self) -> bool {
        !matches!(self.folder(), Folder::Sent | Folder::Drafts | Folder::Junk)
    }
    /// Its sender as "Name <address>".
    fn sender_line(&self) -> String {
        format!("{} <{}>", self.sender, self.from)
    }
    fn folder(&self) -> Folder {
        serde_json::from_value(serde_json::Value::String(self.folder.clone()))
            .unwrap_or(Folder::Other)
    }
    fn mailbox(&self) -> Mailbox {
        match self.folder() {
            Folder::Other => Mailbox::Remote(self.remote.clone()),
            f => Mailbox::Standard(f),
        }
    }
}

/// Downloaded messages read for parcels at a time (see `Store::parcels`).
const PARCEL_BATCH: usize = 400;
/// The tables what parcels, receipts and trips were found in each message
/// is kept in.
const SCAN_TABLES: [&str; 3] = ["parcel_scan", "receipt_scan", "trip_scan"];
/// The most saved data (kept JSON and compressed sources) read into one
/// batch of `Store::source_batches`: a count alone let 400 large
/// messages be held at once.
const SOURCE_BATCH_BYTES: usize = 32 * 1024 * 1024;
/// How long a batch of `Store::index_attachments` that reads pictures with
/// OCR goes on reading messages (one message may take up to
/// `attachment_text`'s OCR time on its own).
const OCR_BATCH_TIME: std::time::Duration = std::time::Duration::from_secs(20);
/// The most of a message's text the Summary's package search looks
/// through (`Store::parcel_search_texts`): a long newsletter's tail says
/// nothing of a parcel.
const PARCEL_SEARCH_TEXT: usize = 50_000;

/// `text`'s words (what whitespace separates), each once, in the order
/// they first come, one space apart. A word without whitespace is in
/// `text` exactly when it is in this.
fn distinct_words(text: &str) -> String {
    let mut seen = HashSet::new();
    let mut out = String::new();
    for word in text.split_whitespace() {
        if seen.insert(word) {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(word);
        }
    }
    out.shrink_to_fit();
    out
}

/// `f` of each of `items`, in order, on as many threads as there are
/// cores (up to 8), each a part of the list.
fn parallel_map<T: Send, U: Send>(items: Vec<T>, f: impl Fn(T) -> U + Sync) -> Vec<U> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    if threads < 2 || items.len() < 2 {
        return items.into_iter().map(f).collect();
    }
    let size = items.len().div_ceil(threads);
    let mut parts: Vec<Vec<T>> = Vec::new();
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        parts.push(items.by_ref().take(size).collect());
    }
    let f = &f;
    std::thread::scope(|scope| {
        let handles: Vec<_> = parts
            .into_iter()
            .map(|part| scope.spawn(move || part.into_iter().map(f).collect::<Vec<U>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// A downloaded message as it is read for parcels: its text, or else its
/// HTML's text, or else what its source holds (unless encrypted).
struct ParcelText {
    mail: Mail,
    /// Its HTML's text, when it has HTML and no text.
    converted: Option<String>,
}

impl ParcelText {
    fn of(mut mail: Mail, raw: Option<&[u8]>) -> Self {
        fill_from(&mut mail, raw);
        let converted = match (mail.body.as_ref(), mail.html.as_ref()) {
            (None, Some(html)) => Some(crate::sync::mime::html_to_text(html)),
            _ => None,
        };
        Self { mail, converted }
    }
    /// Its text, or its HTML's, or else its preview.
    fn text(&self) -> &str {
        self.mail
            .body
            .as_deref()
            .or(self.converted.as_deref())
            .unwrap_or(&self.mail.snippet)
    }
    /// The parcels in it.
    fn find(
        &self,
        model: Option<&crate::manage::local_ai::parcel::Confirmer>,
    ) -> Vec<crate::manage::parcels::Parcel> {
        let mail = &self.mail;
        let text = self.text();
        crate::manage::parcels::find_in_mail(
            &crate::manage::parcels::MailText {
                subject: &mail.subject,
                text,
                html: mail.html.as_deref(),
                sent: mail.date,
            },
            model,
        )
    }
}

/// Gives a message without its text or HTML kept those of its source
/// (unless encrypted).
fn fill_from(mail: &mut Mail, raw: Option<&[u8]>) {
    // An empty HTML kept is as good as none: some mail was cached with
    // one and nothing else.
    if mail.html.as_deref().is_some_and(str::is_empty) {
        mail.html = crate::manage::model::OptText::NONE;
    }
    if mail.body.is_none()
        && mail.html.is_none()
        && let Some(raw) = raw.filter(|raw| {
            !crate::manage::crypto::is_encrypted(raw)
                && !raw.windows(27).any(|w| w == b"-----BEGIN PGP MESSAGE-----")
        })
    {
        let mut a = Account::new(Provider::Imap);
        a.id = mail.account.to_string();
        if let Ok(parsed) = crate::sync::mime::parse_message(
            raw,
            &a,
            &mail.id,
            mail.folder,
            &mail.remote_folder,
            mail.uid,
        ) {
            mail.body = parsed.body;
            mail.html = parsed.html;
        }
    }
}
/// The rows whose source hasn't been. Written exactly as the `downloaded`
/// index has it, so that the download counts are read from the index.
const NOT_DOWNLOADED: &str = "downloaded=0";
/// A row's EMAILID, written exactly as the `email_id` index has it; queries
/// ask for it `<> ''`, the index's condition, so SQLite uses it.
const EMAIL_ID: &str = "json_extract(data,'$.email_id')";
/// A row's Gmail message id, written exactly as the `gmail` index has it.
/// Queries also ask for it `> 0`, the index's condition, so SQLite uses it.
const GMAIL_ID: &str = "json_extract(data,'$.gmail_id')";

/// Which rows a virtual mailbox (Starred, All Mail) gathers, as SQL with
/// the account `?1` and the mailbox's key `?2`; `None` for a real one.
fn virtual_rows(folder: Folder) -> Option<&'static str> {
    match folder {
        Folder::Starred => Some("(folder=?2 OR json_extract(data,'$.starred'))"),
        Folder::All => Some("(folder=?2 OR folder<>'drafts')"),
        _ => None,
    }
}
/// The rows a virtual mailbox lists (`query_messages`): `virtual_rows`,
/// and for Starred only those starred.
fn virtual_listed(folder: Folder) -> Option<&'static str> {
    match folder {
        // ?2 named, as every caller passes it; the condition alone is the
        // `starred` index's, so SQLite reads Starred from it.
        Folder::Starred => Some("(json_extract(data,'$.starred') AND ?2 IS NOT NULL)"),
        Folder::All => virtual_rows(folder),
        _ => None,
    }
}
/// What a virtual mailbox lists a message once by: its Message-ID, else its
/// id (as `query_messages` does).
const LISTED_ONCE: &str = "CASE WHEN json_extract(data,'$.message_id') <> '' THEN json_extract(data,'$.message_id') ELSE id END";
/// What earlier builds of this change put before a compressed source they
/// kept in `raw`. No downloaded message starts with a NUL.
const LEGACY_PACKED: &[u8] = b"\0PZ1";
/// No source is larger than a download may be (`large::MAX_DOWNLOAD` is
/// this): one that inflates past it is damaged. Before they agreed, a
/// message downloaded whole could be saved and then not read back.
pub(crate) const MAX_SOURCE: u64 = 200 * 1024 * 1024;
/// The most of a source the background scans (parcels, receipts, codes,
/// previews) inflate: a larger one is read by its cached text, as one
/// not downloaded is, rather than holding hundreds of megabytes on each
/// of several threads.
const MAX_SCAN_SOURCE: u64 = 2 * crate::sync::transport::MAX_MESSAGE as u64;
/// The most of a message's HTML read for its text by `readable_text`.
const MAX_TEXT_HTML: usize = 4 * 1024 * 1024;

/// A message source compressed, as it is saved in `source`.
fn pack(raw: &[u8]) -> Result<Vec<u8>> {
    use std::io::Write;
    let mut out = flate2::write::DeflateEncoder::new(
        Vec::with_capacity(raw.len() / 3),
        flate2::Compression::default(),
    );
    out.write_all(raw)?;
    Ok(out.finish()?)
}
/// A compressed source inflated: whole (an error past `limit` bytes), or
/// just its first `limit` bytes.
fn inflate(packed: &[u8], limit: u64, whole: bool) -> Result<Vec<u8>> {
    use std::io::Read;
    let capacity = packed
        .len()
        .saturating_mul(3)
        .min(usize::try_from(limit).unwrap_or(usize::MAX));
    let mut raw = Vec::with_capacity(capacity);
    flate2::read::DeflateDecoder::new(packed)
        .take(limit.saturating_add(u64::from(whole)))
        .read_to_end(&mut raw)
        .with_context(|| t!("manage-store-a-saved-message-source-is-damaged"))?;
    ensure!(
        !whole || raw.len() as u64 <= limit,
        t!(
            "manage-store-a-saved-message-source-is-damaged-2",
            limit = limit
        )
    );
    Ok(raw)
}
/// A row's saved source as it was downloaded, from its `SOURCE_COLUMNS`;
/// see `inflate` for `limit` and `whole`.
fn read_source(
    raw: Option<Vec<u8>>,
    source: Option<Vec<u8>>,
    limit: u64,
    whole: bool,
) -> Result<Option<Vec<u8>>> {
    Ok(match (raw, source) {
        // Kept as a file in the Maildir tree (`maildir`).
        (None, Some(source)) if crate::manage::maildir::is_ref(&source) => {
            Some(crate::manage::maildir::read(&source, limit, whole)?)
        }
        (Some(raw), _) => Some(match raw.strip_prefix(LEGACY_PACKED) {
            Some(packed) => inflate(packed, limit, whole)?,
            None if whole => raw,
            None => {
                let mut raw = raw;
                raw.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
                raw
            }
        }),
        (None, Some(source)) => Some(inflate(&source, limit, whole)?),
        (None, None) => None,
    })
}
/// A row's whole saved source, from its `SOURCE_COLUMNS`.
fn unpack(raw: Option<Vec<u8>>, source: Option<Vec<u8>>) -> Result<Option<Vec<u8>>> {
    read_source(raw, source, MAX_SOURCE, true)
}
/// A row's whole saved source for a background scan, or `None` when it
/// can't be read or is larger than `MAX_SCAN_SOURCE`.
fn unpack_scan(raw: Option<Vec<u8>>, source: Option<Vec<u8>>) -> Option<Vec<u8>> {
    read_source(raw, source, MAX_SCAN_SOURCE, true)
        .ok()
        .flatten()
}
/// The first `limit` bytes of a row's saved source (its headers come first).
fn unpack_head(
    raw: Option<Vec<u8>>,
    source: Option<Vec<u8>>,
    limit: u64,
) -> Result<Option<Vec<u8>>> {
    read_source(raw, source, limit, false)
}
/// Moves sources kept in `messages` (by builds from before
/// `message_sources`) into `message_sources`, in place of any there (the
/// one in `messages` is the later), a batch at a time. Each source is read
/// out first and its row emptied and marked `downloaded` in one write, so
/// the row, source and all, isn't written twice. Returns how many moved.
/// Whether `table` has a column `column`.
/// Rewrites `account`'s queued offline rows that name folder `old` to
/// name `new` (and message ids by `rekey`, where a folder's name is in
/// them): see `offline::rename_in_row`. Only rows whose text holds the old
/// name are read.
fn rewrite_queued(
    tx: &rusqlite::Transaction,
    account: &str,
    old: &str,
    new: &str,
    rekey: crate::manage::backend::offline::Rekey<'_>,
) -> Result<()> {
    if old.is_empty() || old == new {
        return Ok(());
    }
    // The name as it is written inside a JSON string.
    let quoted = serde_json::to_string(old)?;
    let inner = &quoted[1..quoted.len() - 1];
    let mut changed: Vec<(i64, String)> = Vec::new();
    {
        let mut q = tx.prepare(
            "SELECT seq, kind, data FROM offline_changes WHERE account=?1 AND instr(data, ?2)>0",
        )?;
        let mut rows = q.query(params![account, inner])?;
        while let Some(row) = rows.next()? {
            let (seq, kind, data): (i64, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
            if let Some(next) =
                crate::manage::backend::offline::rename_in_row(&kind, &data, old, new, rekey)
            {
                changed.push((seq, next));
            }
        }
    }
    for (seq, data) in changed {
        tx.execute(
            "UPDATE offline_changes SET data=?2 WHERE seq=?1",
            params![seq, data],
        )?;
    }
    Ok(())
}

fn has_column(db: &Connection, table: &str, column: &str) -> Result<bool> {
    let n: i64 = db.query_row(
        "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name=?2",
        params![table, column],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

/// A pragma's number. SQLCipher answers some (`page_size`, which it
/// reports as `cipher_page_size`) with text rather than an integer.
pub(crate) fn pragma_number(db: &Connection, name: &str) -> Result<i64> {
    use rusqlite::types::ValueRef;
    Ok(db.query_row(&format!("PRAGMA {name}"), [], |r| {
        Ok(match r.get_ref(0)? {
            ValueRef::Integer(n) => n,
            ValueRef::Text(t) => std::str::from_utf8(t)
                .ok()
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(0),
            _ => 0,
        })
    })?)
}

/// Drops the columns `messages` kept sources in before `message_sources`,
/// once `move_sources` has emptied them (SQLite writes the table again,
/// so this waits for the store to close). Whether it did.
fn drop_legacy_sources(db: &Connection) -> Result<bool> {
    if !has_column(db, "messages", "raw")? {
        return Ok(false);
    }
    let left: i64 = db.query_row(
        "SELECT COUNT(*) FROM messages WHERE raw IS NOT NULL OR source IS NOT NULL",
        [],
        |r| r.get(0),
    )?;
    if left > 0 {
        return Ok(false);
    }
    db.execute_batch(
        "BEGIN;
         DROP INDEX IF EXISTS legacy_sources;
         ALTER TABLE messages DROP COLUMN raw;
         ALTER TABLE messages DROP COLUMN source;
         COMMIT;",
    )
    .inspect_err(|_| {
        let _ = db.execute_batch("ROLLBACK;");
    })?;
    Ok(true)
}

fn move_sources(db: &mut Connection) -> Result<usize> {
    // As `pack_saved_sources`: a few large sources per batch at most.
    const BATCH_BYTES: usize = 16 * 1024 * 1024;
    let mut moved = 0;
    loop {
        let tx = db.transaction()?;
        let mut rows = Vec::new();
        {
            // Word for word the `legacy_sources` index's condition.
            let mut q = tx.prepare_cached(
                "SELECT id, raw, source FROM messages WHERE raw IS NOT NULL OR source IS NOT NULL LIMIT 50",
            )?;
            let mut found = q.query([])?;
            let mut bytes = 0;
            while bytes < BATCH_BYTES
                && let Some(r) = found.next()?
            {
                let (id, (raw, source)): (String, _) = (r.get(0)?, source_columns(r, 1)?);
                bytes += raw.as_ref().map_or(0, Vec::len) + source.as_ref().map_or(0, Vec::len);
                rows.push((id, raw, source));
            }
        }
        if rows.is_empty() {
            break;
        }
        for (id, raw, source) in &rows {
            tx.prepare_cached(
                "UPDATE messages SET raw=NULL, source=NULL, downloaded=1 WHERE id=?1",
            )?
            .execute([id])?;
            tx.prepare_cached(
                "INSERT INTO message_sources (id, raw, source) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET raw=excluded.raw, source=excluded.source",
            )?
            .execute(params![id, raw, source])?;
        }
        tx.commit()?;
        moved += rows.len();
    }
    Ok(moved)
}
/// Moves messages' text and HTML out of their rows' JSON into
/// `message_bodies` (see `Store::open`), a range of rows at a time, each in
/// one transaction. Returns how many rows had any.
fn move_bodies(db: &mut Connection) -> Result<usize> {
    const RANGE: i64 = 1000;
    let (first, last): (Option<i64>, Option<i64>) =
        db.query_row("SELECT min(rowid), max(rowid) FROM messages", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    let (Some(first), Some(last)) = (first, last) else {
        return Ok(0);
    };
    let has = "(json_type(data,'$.body') IS NOT NULL OR json_type(data,'$.html') IS NOT NULL)";
    let mut moved = 0;
    let mut from = first - 1;
    while from < last {
        let to = from + RANGE;
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO message_bodies (id, body, html)
                 SELECT id,
                        CASE WHEN json_type(data,'$.body')='text' THEN json_extract(data,'$.body') END,
                        CASE WHEN json_type(data,'$.html')='text' THEN json_extract(data,'$.html') END
                 FROM messages WHERE rowid>?1 AND rowid<=?2 AND (json_type(data,'$.body')='text' OR json_type(data,'$.html')='text')
                 ON CONFLICT(id) DO UPDATE SET body=excluded.body, html=excluded.html",
            params![from, to],
        )?;
        moved += tx.execute(
            &format!("UPDATE messages SET data=json_remove(data,'$.body','$.html') WHERE rowid>?1 AND rowid<=?2 AND {has}"),
            params![from, to],
        )?;
        tx.commit()?;
        from = to;
    }
    Ok(moved)
}
/// The source columns of a row read with `SOURCE_COLUMNS` from `first` on.
/// A saved source's two columns (`raw`, `source`), as read.
type SourceColumnsRead = (Option<Vec<u8>>, Option<Vec<u8>>);
fn source_columns(r: &rusqlite::Row<'_>, first: usize) -> rusqlite::Result<SourceColumnsRead> {
    Ok((r.get(first)?, r.get(first + 1)?))
}

/// Saves a preference, writing nothing when it already has that value
/// (every check saves its account's folder list, nearly always unchanged).
const PUT_PREFERENCE: &str = "INSERT INTO preferences VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value WHERE value IS NOT excluded.value";

/// What a list's preference holds while its items are kept a row each in
/// `records`.
const ROWS: &str = "@rows";

/// What an object's preference holds while each of its lists' items (and
/// each other field) is kept a row in `records`.
const FIELDS: &str = "@fields";

/// The lists kept a row each, by the key's name before any `@source`:
/// a source's contacts, a calendar's events (and a feed's), open tasks and
/// those done lately, and what apps wrote that a collection's account
/// can't keep (`dav_overlay`, by collection).
const RECORD_KEYS: [&str; 5] = [
    "contacts",
    "calendar_events",
    "calendar_tasks",
    "calendar_tasks_done",
    "dav_server_overlay",
];

/// Objects whose lists are kept a row an item: the keyring of other
/// people's OpenPGP keys (`public`, `found`…).
const FIELD_KEYS: [&str; 1] = ["openpgp:keys"];

fn is_record_key(key: &str) -> bool {
    let base = key.split('@').next().unwrap_or(key);
    RECORD_KEYS.contains(&base) || FIELD_KEYS.contains(&key)
}

/// Writes a preference with `db` (in a transaction): a list of
/// `RECORD_KEYS` as its rows, an object of `FIELD_KEYS` as its fields'
/// rows, else as its value.
fn put_preference(db: &Connection, key: &str, value: &str) -> Result<()> {
    let parsed = is_record_key(key)
        .then(|| serde_json::from_str::<serde_json::Value>(value).ok())
        .flatten();
    match parsed {
        Some(serde_json::Value::Array(items)) if !FIELD_KEYS.contains(&key) => {
            let mut seen = HashMap::new();
            let rows = items.iter().enumerate().map(|(pos, item)| {
                let pos = pos as i64;
                Ok((record_id(item, pos, &mut seen), pos, item.to_string()))
            });
            put_records(db, key, rows)?;
            db.execute(PUT_PREFERENCE, params![key, ROWS])?;
        }
        Some(serde_json::Value::Object(fields)) if FIELD_KEYS.contains(&key) => {
            put_records(db, key, field_rows(&fields).into_iter().map(Ok))?;
            db.execute(PUT_PREFERENCE, params![key, FIELDS])?;
        }
        _ => {
            db.execute(PUT_PREFERENCE, params![key, value])?;
        }
    }
    Ok(())
}

/// An object's rows: `a:<field>:<item>` for each item of a list field (in
/// its place), `v:<field>` for any other field.
fn field_rows(fields: &serde_json::Map<String, serde_json::Value>) -> Vec<(String, i64, String)> {
    use sha2::Digest as _;
    let mut rows = Vec::new();
    for (field, value) in fields {
        match value {
            serde_json::Value::Array(items) => {
                let mut seen = HashMap::new();
                for (pos, item) in items.iter().enumerate() {
                    let pos = pos as i64;
                    let id = match item.as_str() {
                        // An armored key or a fingerprint: named by its digest.
                        Some(text) => {
                            let digest = sha2::Sha256::digest(text.as_bytes());
                            let own: String =
                                digest[..12].iter().map(|b| format!("{b:02x}")).collect();
                            let n = seen.entry(own.clone()).or_insert(0usize);
                            let id = if *n == 0 { own } else { format!("{own}#{n}") };
                            *n += 1;
                            id
                        }
                        None => record_id(item, pos, &mut seen),
                    };
                    rows.push((format!("a:{field}:{id}"), pos, item.to_string()));
                }
            }
            other => rows.push((format!("v:{field}"), 0, other.to_string())),
        }
    }
    rows
}

/// Writes `rows` (id, place, JSON) as `key`'s, changing only those that
/// changed. Each row is compared with the one kept as it comes, so neither
/// all the rows written nor all those kept are in memory at once (only
/// their ids).
fn put_records(
    db: &Connection,
    key: &str,
    rows: impl IntoIterator<Item = Result<(String, i64, String)>>,
) -> Result<()> {
    use rusqlite::OptionalExtension as _;
    let mut existing: HashSet<String> = {
        let mut q = db.prepare_cached("SELECT id FROM records WHERE key=?1")?;
        q.query_map([key], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?
    };
    for row in rows {
        let (id, pos, data) = row?;
        let kept: Option<(i64, String)> = if existing.remove(&id) {
            db.prepare_cached("SELECT pos, data FROM records WHERE key=?1 AND id=?2")?
                .query_row(params![key, id], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?
        } else {
            None
        };
        match kept {
            Some((was, before)) if before == data => {
                if was != pos {
                    db.prepare_cached("UPDATE records SET pos=?3 WHERE key=?1 AND id=?2")?
                        .execute(params![key, id, pos])?;
                }
            }
            _ => {
                db.prepare_cached("INSERT OR REPLACE INTO records VALUES (?1, ?2, ?3, ?4)")?
                    .execute(params![key, id, pos, data])?;
            }
        }
    }
    for id in &existing {
        db.prepare_cached("DELETE FROM records WHERE key=?1 AND id=?2")?
            .execute(params![key, id])?;
    }
    Ok(())
}

/// An item's row id: its UID (an event's, or a stored event's), id, href or
/// fingerprint, numbered when it comes again (an event's other
/// occurrences); else its place.
fn record_id(item: &serde_json::Value, pos: i64, seen: &mut HashMap<String, usize>) -> String {
    let text = |v: Option<&serde_json::Value>| {
        v.and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let own = ["uid", "id", "href", "fingerprint"]
        .iter()
        .find_map(|k| text(item.get(k)))
        .or_else(|| text(item.get("event").and_then(|e| e.get("uid"))));
    match own {
        Some(own) => {
            let n = seen.entry(own.clone()).or_insert(0);
            let id = if *n == 0 { own } else { format!("{own}#{n}") };
            *n += 1;
            id
        }
        None => format!("@{pos}"),
    }
}

/// `key`'s rows, as the JSON object they were written from (its empty
/// lists left out).
fn read_fields(db: &Connection, key: &str) -> Result<String> {
    let mut q = db.prepare_cached("SELECT id, data FROM records WHERE key=?1 ORDER BY pos, id")?;
    let rows = q
        .query_map([key], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut object = serde_json::Map::new();
    for (id, data) in rows {
        let value: serde_json::Value = serde_json::from_str(&data)?;
        if let Some(field) = id.strip_prefix("v:") {
            object.insert(field.to_owned(), value);
        } else if let Some((field, _)) = id.strip_prefix("a:").and_then(|r| r.split_once(':')) {
            let list = object
                .entry(field.to_owned())
                .or_insert_with(|| serde_json::Value::Array(Vec::new()));
            if let serde_json::Value::Array(items) = list {
                items.push(value);
            }
        }
    }
    Ok(serde_json::Value::Object(object).to_string())
}

/// `key`'s rows, as the JSON list they were written from.
fn read_records(db: &Connection, key: &str) -> Result<String> {
    // Into one string as read, not each row's then all joined then
    // bracketed (three copies of the list at once).
    let mut q = db.prepare_cached("SELECT data FROM records WHERE key=?1 ORDER BY pos")?;
    let mut rows = q.query([key])?;
    let mut out = String::from("[");
    while let Some(row) = rows.next()? {
        if out.len() > 1 {
            out.push(',');
        }
        out.push_str(row.get_ref(0)?.as_str()?);
    }
    out.push(']');
    Ok(out)
}

/// The preference writer: writes whatever is pending each time it is told
/// there is something, until the store closes.
fn write_preferences(db: &Mutex<Connection>, queue: &PrefQueue, rx: mpsc::Receiver<()>) {
    let write = |batch: &HashMap<String, String>| -> Result<()> {
        let db = db.lock().unwrap_or_else(|e| e.into_inner());
        let _activity = WriteGuard::new();
        let db = db.unchecked_transaction()?;
        for (key, value) in batch {
            put_preference(&db, key, value)?;
        }
        db.commit()?;
        Ok(())
    };
    let mut open = true;
    while open {
        open = rx.recv().is_ok();
        // Anything queued meanwhile goes in the same transaction.
        while rx.try_recv().is_ok() {}
        let batch = {
            let mut state = queue.state.lock().unwrap_or_else(|e| e.into_inner());
            let batch = std::mem::take(&mut state.pending);
            state.writing = batch.clone();
            batch
        };
        let mut result = Ok(());
        if !batch.is_empty() {
            // Retried, as an older value must not come back on the next launch.
            for attempt in 0..3 {
                result = write(&batch);
                if result.is_ok() {
                    break;
                }
                if attempt < 2 {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
        }
        let mut state = queue.state.lock().unwrap_or_else(|e| e.into_inner());
        for key in batch.keys() {
            match &result {
                Ok(()) => state.failed.remove(key),
                Err(e) => state.failed.insert(key.clone(), format!("{e:#}")),
            };
        }
        state.writing.clear();
        // Waiters for a single key as well as for the whole queue.
        queue.idle.notify_all();
    }
}
// The service name predates the Picacho name; keep it so saved credentials
// stay readable.
pub(crate) const SECRET_SERVICE: &str = "com.pinal.native-mail";
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn secret_entry(id: &str) -> Result<keyring::Entry> {
    // Inside Flatpak: the Secret portal's keyring, not the host's whole
    // Secret Service (`portal_keyring`).
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if crate::manage::portal_keyring::sandboxed() {
        return Ok(keyring::Entry {
            inner: crate::manage::portal_keyring::entry(SECRET_SERVICE, id),
        });
    }
    keyring::Entry::new(SECRET_SERVICE, id)
        .with_context(|| t!("manage-store-cannot-access-the-system-keychain"))
}
/// iOS keeps credentials in the Keychain (Protected Data), in the access
/// group the app shares with its Notification Service Extension
/// (`keychain_share`); Android keeps them in the app's SharedPreferences,
/// encrypted with a key held by the Android Keystore. keyring's own Entry
/// has a default store on neither.
#[cfg(any(target_os = "ios", target_os = "android"))]
pub fn secret_entry(id: &str) -> Result<keyring_core::Entry> {
    static STORE: std::sync::LazyLock<std::result::Result<(), String>> =
        std::sync::LazyLock::new(|| {
            #[cfg(target_os = "ios")]
            let store = crate::manage::keychain_share::ios_store(
                crate::manage::keychain_share::access_group(),
            );
            // Needs ndk-context, which android-activity sets up before android_main.
            #[cfg(target_os = "android")]
            let store = android_native_keyring_store::Store::new();
            store
                .map(|store| keyring_core::set_default_store(store))
                .map_err(|e| e.to_string())
        });
    if let Err(e) = &*STORE {
        anyhow::bail!(t!(
            "manage-store-cannot-access-the-system-keychain-2",
            error = e
        ));
    }
    keyring_core::Entry::new(SECRET_SERVICE, id)
        .with_context(|| t!("manage-store-cannot-access-the-system-keychain"))
}
pub fn read_secret(id: &str) -> Result<Secret> {
    serde_json::from_str(
        &secret_entry(id)?
            .get_password()
            .with_context(|| t!("manage-store-the-keychain-entry-is-missing-locked"))?,
    )
    .with_context(|| t!("manage-store-saved-credentials-could-not-be-read"))
}
#[cfg(not(any(target_os = "ios", target_os = "android")))]
use keyring::Error as KeychainError;
#[cfg(any(target_os = "ios", target_os = "android"))]
use keyring_core::Error as KeychainError;
/// A keychain entry's text as stored, or `None` when there is none.
pub fn read_secret_text(id: &str) -> Result<Option<String>> {
    let Some(first) = read_one_secret(id)? else {
        return Ok(None);
    };
    // Kept in parts (see `write_secret_text`): the rest are `id#1`, `id#2`…
    let Some(parts) = first
        .strip_prefix(SPLIT)
        .and_then(|n| n.parse::<usize>().ok())
    else {
        return Ok(Some(first));
    };
    let mut text = String::new();
    for i in 1..=parts {
        text.push_str(
            &read_one_secret(&format!("{id}#{i}"))?
                .with_context(|| t!("manage-store-a-part-of-a-keychain-entry"))?,
        );
    }
    Ok(Some(text))
}
fn read_one_secret(id: &str) -> Result<Option<String>> {
    match secret_entry(id)?.get_password() {
        Ok(text) => Ok(Some(text)),
        Err(KeychainError::NoEntry) => Ok(None),
        Err(e) => {
            Err(anyhow::Error::new(e).context(t!("manage-store-the-keychain-entry-is-locked-or")))
        }
    }
}
/// What begins an entry kept in parts, followed by how many there are.
const SPLIT: &str = "\u{0}picacho-parts:";
/// The most text kept in one entry: Windows' Credential Manager takes at most
/// 2,560 bytes, stored as UTF-16 (two bytes each for ASCII), and the OpenPGP
/// keyring, with an RSA key and a few people's keys, is larger. Elsewhere
/// entries take far more, but parts work there too.
const PART: usize = 1200;
/// Saves text to a keychain entry, replacing what it had. Text too long for
/// one entry (see `PART`) is kept in several.
pub fn write_secret_text(id: &str, text: &str) -> Result<()> {
    let entry = |name: &str, value: &str| {
        secret_entry(name)?
            .set_password(value)
            .with_context(|| t!("manage-store-could-not-securely-save-to-the"))
    };
    if text.len() <= PART && !text.starts_with(SPLIT) {
        entry(id, text)?;
        // Parts of what was kept before, now unused.
        remove_parts_after(id, 0);
        return Ok(());
    }
    let mut parts = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut at = rest.len().min(PART);
        while !rest.is_char_boundary(at) {
            at -= 1;
        }
        parts.push(&rest[..at]);
        rest = &rest[at..];
    }
    // The parts first, then the entry naming them: a save cut short leaves
    // what was there before readable.
    for (i, part) in parts.iter().enumerate() {
        entry(&format!("{id}#{}", i + 1), part)?;
    }
    entry(id, &format!("{SPLIT}{}", parts.len()))?;
    remove_parts_after(id, parts.len());
    Ok(())
}
/// Removes `id`'s parts numbered past `kept`, until one is missing.
fn remove_parts_after(id: &str, kept: usize) {
    for i in kept + 1.. {
        let Ok(entry) = secret_entry(&format!("{id}#{i}")) else {
            return;
        };
        if entry.delete_credential().is_err() {
            return;
        }
    }
}
/// Removes a keychain entry; one that isn't there is already removed. With
/// it go the parts a long one was written in (`write_secret_text`): left,
/// they kept most of the secret (an OpenPGP keyring) in the keychain.
pub fn delete_secret(id: &str) -> Result<()> {
    match secret_entry(id)?.delete_credential() {
        Ok(()) | Err(KeychainError::NoEntry) => {
            remove_parts_after(id, 0);
            Ok(())
        }
        Err(e) => {
            Err(anyhow::Error::new(e).context(t!("manage-store-could-not-remove-a-keychain-entry")))
        }
    }
}
pub fn write_secret(id: &str, s: &Secret) -> Result<()> {
    secret_entry(id)?
        .set_password(&serde_json::to_string(s)?)
        .with_context(|| t!("manage-store-could-not-securely-save-credentials-to"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// iOS's Notification Service Extension opens the app's store beside
    /// it: what it writes is noticed by the app (`data_version`), which
    /// reads its lists again; and it leaves an encryption switch the app
    /// may be in the middle of alone.
    #[test]
    fn another_process_writes_are_noticed() -> Result<()> {
        let (p, app) = temp_store()?;
        let mut a = Account::new(Provider::Imap);
        a.email = "qa@example.com".into();
        app.save_account(&a)?;
        assert!(
            !app.refresh_after_outside_writes(),
            "the first look only notes"
        );
        let converting = p.join(vault::CONVERTING_FILE);
        std::fs::write(&converting, b"the app's switch")?;
        let extension = Store::open_secondary(&p)?;
        assert!(converting.exists());
        // Opening it may write (what a newer version adds): noticed or not.
        app.refresh_after_outside_writes();
        let before = app.list_revision(&a.id);
        assert!(!app.refresh_after_outside_writes());
        extension.set_preference("written-elsewhere", "1")?;
        assert!(app.refresh_after_outside_writes());
        assert_ne!(app.list_revision(&a.id), before);
        assert_eq!(app.preference("written-elsewhere").as_deref(), Some("1"));
        assert!(!app.refresh_after_outside_writes());
        drop(extension);
        drop(app);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// While the store is written, the process's write activity is on
    /// (iOS asks for background time then), and it ends a moment after
    /// writes stop, once for a burst of them.
    #[test]
    fn writes_keep_the_activity_on_until_they_stop() -> Result<()> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static BEGUN: AtomicUsize = AtomicUsize::new(0);
        static ENDED: AtomicUsize = AtomicUsize::new(0);
        struct Counting;
        impl WriteActivity for Counting {
            fn begin(&self) {
                BEGUN.fetch_add(1, Ordering::SeqCst);
            }
            fn end(&self) {
                ENDED.fetch_add(1, Ordering::SeqCst);
            }
        }
        set_write_activity(Box::new(Counting));
        let (p, store) = temp_store()?;
        for i in 0..20 {
            store.set_preference("burst", &i.to_string())?;
        }
        assert!(BEGUN.load(Ordering::SeqCst) >= 1);
        // Other tests write too: what matters is that it ends once they stop.
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let writing = WRITING.lock().unwrap();
            if !writing.begun && writing.count == 0 {
                break;
            }
            drop(writing);
            assert!(
                std::time::Instant::now() < deadline,
                "the activity never ended"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(ENDED.load(Ordering::SeqCst) >= 1);
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    fn temp_store() -> Result<(std::path::PathBuf, Store)> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        Ok((p, s))
    }

    /// A list read again shares the rows still as stored with the one it
    /// replaces, and reads only those that changed (or were changed in it).
    #[test]
    fn summary_rows_share_unchanged_rows() -> Result<()> {
        let (p, store) = temp_store()?;
        let mail = |id: &str, subject: &str, date: i64| Mail {
            id: id.into(),
            account: "a".into(),
            subject: subject.into(),
            date,
            ..Default::default()
        };
        store.save_messages(&[
            mail("1", "One", 3),
            mail("2", "Two", 2),
            mail("3", "Three", 1),
        ])?;
        let first = store.summary_rows("a", Folder::Inbox, &RowReuse::default())?;
        assert_eq!(first.len(), 3);
        assert!(first.iter().all(|r| r.source() != 0));
        // "2" changes in the store; "3" changes in the list (marked read
        // there, say): neither may be taken from the old list.
        store.save_messages(&[mail("2", "Two, edited", 2)])?;
        let mut old = first.clone();
        old[2].unread = true;
        assert_eq!(old[2].source(), 0, "a changed row forgets its source");
        assert!(
            !old[2].same_row(&first[2]),
            "and is a copy, not the shared row"
        );
        let again = store.summary_rows("a", Folder::Inbox, &RowReuse::new(&old))?;
        assert!(again[0].same_row(&first[0]), "unchanged: shared");
        assert!(!again[1].same_row(&first[1]));
        assert_eq!(again[1].subject, "Two, edited");
        assert!(!again[2].same_row(&old[2]) && !again[2].same_row(&first[2]));
        assert!(!again[2].unread, "as stored");
        // Bodies never come with rows, shared or not.
        assert!(again.iter().all(|r| r.body.is_none()));
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// One reading connection is opened with the store; another only while
    /// reads overlap, closed again by `shrink_memory`, and reads go on.
    #[test]
    fn extra_readers_open_as_reads_overlap_and_close_when_idle() -> Result<()> {
        let (p, store) = temp_store()?;
        let open = |s: &Store| {
            s.readers
                .iter()
                .filter(|r| r.lock().unwrap().is_some())
                .count()
        };
        assert_eq!(open(&store), 1);
        {
            let first = store.read();
            let second = store.read();
            let count = |db: &Connection| -> Result<i64> {
                Ok(db.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?)
            };
            assert_eq!(count(&first)?, 0);
            assert_eq!(count(&second)?, 0);
        }
        assert_eq!(open(&store), 2);
        store.shrink_memory();
        assert_eq!(open(&store), 1);
        store.save_messages(&[Mail {
            id: "1".into(),
            account: "a".into(),
            ..Default::default()
        }])?;
        assert_eq!(
            store
                .read()
                .query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0))?,
            1
        );
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// The lists kept a row an item (contacts, events, tasks) are cached
    /// by `records_revision`: other preferences written as mail syncs leave
    /// it be, and a change to a list, a list's removal or the sources
    /// raise it.
    #[test]
    fn records_revision_counts_only_the_lists() -> Result<()> {
        let (p, s) = temp_store()?;
        let items = vec![serde_json::json!({"uid": "1", "name": "Ana"})];
        s.set_records("contacts", &items)?;
        let before = s.records_revision();
        s.set_preference("dkim_selectors:example.org", "[\"s1\"]")?;
        let ticket = s.set_preference_soon("folders:a", "[]");
        assert!(s.preference_saved("folders:a", ticket).is_ok());
        assert_eq!(s.records_revision(), before, "not a list");
        assert_eq!(s.revision_of("contacts"), before);
        assert_ne!(s.revision_of("folders:a"), before);
        s.set_records("contacts", &[serde_json::json!({"uid": "1", "name": "Bo"})])?;
        let changed = s.records_revision();
        assert!(changed > before, "a list's rows changed");
        s.set_preference("contacts_sources", "[\"s1\"]")?;
        assert!(s.records_revision() > changed, "the sources changed");
        let changed = s.records_revision();
        s.remove_preference("contacts")?;
        assert!(s.records_revision() > changed, "a list removed");
        drop(s);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// An account's labels, and a model's vectors counted, are read from
    /// indexes of the rows that have them, not every row.
    #[test]
    fn labels_and_vector_counts_read_their_indexes() -> Result<()> {
        let (p, store) = temp_store()?;
        let mut labelled = Mail {
            id: "a:1".into(),
            account: "a".into(),
            ..Mail::default()
        };
        labelled.set_labels(vec!["Work".into(), "$Important".into()]);
        let plain = Mail {
            id: "a:2".into(),
            account: "a".into(),
            ..Mail::default()
        };
        store.save_messages(&[labelled, plain])?;
        assert_eq!(store.labels("a")?, ["$Important", "Work"]);
        let plan = |sql: &str, account: bool| -> Result<String> {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
            let rows = if account {
                q.query_map(["a"], |r| r.get::<_, String>(3))?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            } else {
                q.query_map([1], |r| r.get::<_, String>(3))?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            Ok(rows.join("; "))
        };
        let labels = plan(LABELS, true)?;
        assert!(labels.contains("INDEX labeled"), "{labels}");
        let counted = plan("SELECT COUNT(*) FROM message_vectors WHERE model=?1", false)?;
        assert!(counted.contains("message_vectors_model"), "{counted}");
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// A server conversation's folders, by the index, its account's alone.
    #[test]
    fn a_conversations_folders() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, account: &str, folder: &str, thread: &str| {
            let mut m = Mail {
                id: id.into(),
                account: account.into(),
                remote_folder: folder.into(),
                ..Mail::default()
            };
            m.set_thread_id(thread);
            m
        };
        store.save_messages(&[
            row("a:1", "a", "INBOX", "oid:T1"),
            row("a:2", "a", "Projects", "oid:T1"),
            row("a:3", "a", "Projects", "oid:T1"),
            row("a:4", "a", "Old", "oid:T2"),
            row("b:1", "b", "Elsewhere", "oid:T1"),
        ])?;
        let mut found = store.thread_folders("a", "oid:T1", 10)?;
        found.sort();
        assert_eq!(found, ["INBOX", "Projects"]);
        assert_eq!(store.thread_folders("a", "oid:T1", 1)?.len(), 1);
        assert!(store.thread_folders("a", "", 10)?.is_empty());
        let plan: String = store
            .read()
            .query_row(
                "EXPLAIN QUERY PLAN SELECT DISTINCT json_extract(data,'$.remote_folder') FROM messages WHERE account='a' AND json_extract(data,'$.thread_id')='oid:T1' AND json_extract(data,'$.thread_id') <> ''",
                [],
                |r| r.get(3),
            )?;
        assert!(
            plan.contains("COVERING INDEX server_thread_folders"),
            "{plan}"
        );
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// What may be in a message's conversation is looked up by indexes:
    /// its server thread, Message-IDs, and the account's dates.
    #[test]
    fn conversation_candidates_come_from_indexes() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, account: &str, subject: &str, date: i64, refs: &str, thread: &str| {
            let mut m = Mail {
                id: id.into(),
                account: account.into(),
                subject: subject.into(),
                message_id: format!("<{id}@x>"),
                date,
                ..Mail::default()
            };
            m.set_references(refs);
            m.set_thread_id(thread);
            m
        };
        store.save_messages(&[
            row("a0", "a", "Re: Plan", 10, "", ""),
            row("a1", "a", "Plan", 100, "", "gm:1"),
            row("a2", "a", "Other", 9_000, "", "gm:1"),
            row("a3", "a", "Re: x", 200, "<a1@x>", ""),
            row("a4", "a", "Re: Plan", 300, "", ""),
            row("a5", "a", "Re: x", 90_000_000, "<a1@x>", ""),
            row("b1", "b", "Re: Plan", 200, "<a1@x>", "gm:1"),
        ])?;
        let wanted = |subject: &str| subject.ends_with("Plan");
        let ids = |found: Vec<Mail>| {
            let mut ids: Vec<String> = found.into_iter().map(|m| m.id).collect();
            ids.sort();
            ids
        };
        // By thread (a2) and Message-ID (a1) at any date; by references
        // (a3, and a5 years later) and subject (a4) from `window` before
        // the oldest of them: a0 is before it, b1 another account's.
        let found = store.conversation_candidates(
            "a",
            "gm:1",
            &["<a1@x>".into()],
            9_000,
            50,
            &wanted,
            50,
        )?;
        assert_eq!(ids(found), ["a1", "a2", "a3", "a4", "a5"]);
        assert_eq!(
            ids(store.conversation_candidates(
                "a",
                "",
                &["a1@x".into()],
                100,
                50,
                &|_| false,
                50
            )?),
            ["a1", "a3", "a5"]
        );
        // From the message's own date where nothing older is found.
        assert_eq!(
            ids(store.conversation_candidates("a", "", &[], 300, 0, &wanted, 50)?),
            ["a4"]
        );
        assert_eq!(
            store
                .conversation_candidates("a", "gm:1", &[], 100, 1000, &wanted, 1)?
                .len(),
            1
        );
        let plan = |sql: &str| -> Result<String> {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
            let rows = q.query_map([], |r| r.get::<_, String>(3))?;
            Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?.join("; "))
        };
        let by_thread = plan(
            "SELECT id FROM messages WHERE account='a' AND json_extract(data,'$.thread_id')='gm:1' AND json_extract(data,'$.thread_id') <> ''",
        )?;
        assert!(by_thread.contains("server_thread_folders"), "{by_thread}");
        let by_id = plan(
            "SELECT id, account FROM messages WHERE json_extract(data,'$.message_id') IN ('a1@x', '<a1@x>')",
        )?;
        assert!(by_id.contains("INDEX message_id"), "{by_id}");
        let by_date =
            plan("SELECT id FROM messages WHERE account='a' AND date BETWEEN 0 AND 1000")?;
        assert!(
            by_date.contains("INDEX") && by_date.contains("date"),
            "{by_date}"
        );
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A mailbox's newest unread mail, newest first, its account's and
    /// mailbox's alone, from the `unread` index in its order (no sorting).
    #[test]
    fn newest_unread_comes_from_the_unread_index_by_date() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, account: &str, folder: Folder, date: i64, unread: bool| Mail {
            id: id.into(),
            account: account.into(),
            folder,
            date,
            unread,
            body: "text".into(),
            ..Mail::default()
        };
        let mut rows = vec![
            row("a:old", "a", Folder::Inbox, 10, true),
            row("a:mid", "a", Folder::Inbox, 20, true),
            row("a:archived", "a", Folder::Archive, 40, true),
            row("b:new", "b", Folder::Inbox, 50, true),
        ];
        // Much read mail newer than any unread.
        rows.extend(
            (0..50).map(|i| row(&format!("a:read{i}"), "a", Folder::Inbox, 100 + i, false)),
        );
        store.save_messages(&rows)?;
        let ids = |list: Vec<Mail>| list.into_iter().map(|m| m.id).collect::<Vec<_>>();
        assert_eq!(
            ids(store.newest_unread("a", Folder::Inbox, 5)?),
            ["a:mid", "a:old"]
        );
        assert_eq!(ids(store.newest_unread("a", Folder::Inbox, 1)?), ["a:mid"]);
        assert!(store.newest_unread("a", Folder::Inbox, 0)?.is_empty());
        assert!(store.newest_unread("nobody", Folder::Inbox, 5)?.is_empty());
        assert!(
            store
                .newest_unread("a", Folder::Inbox, 5)?
                .iter()
                .all(|m| m.body.is_none())
        );
        let plan: Vec<String> = {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {NEWEST_UNREAD}"))?;
            q.query_map(params!["a", "inbox", 5], |r| r.get(3))?
                .collect::<rusqlite::Result<_>>()?
        };
        let plan = plan.join("; ");
        assert!(
            plan.contains("INDEX unread (account=? AND folder=?)"),
            "{plan}"
        );
        assert!(!plan.contains("TEMP B-TREE"), "sorted by the index: {plan}");
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A database whose `unread` index was made before it held dates gets
    /// it made again with them, keeping what it finds.
    #[test]
    fn an_older_unread_index_is_made_again_with_dates() -> Result<()> {
        let (p, store) = temp_store()?;
        store.save_messages(&[Mail {
            id: "a:1".into(),
            account: "a".into(),
            folder: Folder::Inbox,
            unread: true,
            ..Mail::default()
        }])?;
        store.write().execute_batch(
            "DROP INDEX unread;
             CREATE INDEX unread ON messages(account, folder) WHERE json_extract(data,'$.unread');",
        )?;
        drop(store);
        let store = Store::open(&p)?;
        let sql: String = store.read().query_row(
            "SELECT sql FROM sqlite_master WHERE type='index' AND name='unread'",
            [],
            |r| r.get(0),
        )?;
        assert!(sql.contains("date DESC"), "{sql}");
        assert_eq!(store.inbox_unread("a")?, 1);
        assert_eq!(store.newest_unread("a", Folder::Inbox, 3)?.len(), 1);
        drop(store);
        // Opening it again leaves it be.
        let store = Store::open(&p)?;
        assert_eq!(store.inbox_unread("a")?, 1);
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// Unread inbox mail by account (the app icon's count), searched for in
    /// the `unread` partial index.
    #[test]
    fn inbox_unread_comes_from_the_unread_index() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, account: &str, folder: Folder, unread: bool| Mail {
            id: id.into(),
            account: account.into(),
            folder,
            unread,
            ..Mail::default()
        };
        store.save_messages(&[
            row("a:1", "a", Folder::Inbox, true),
            row("a:2", "a", Folder::Inbox, true),
            row("a:3", "a", Folder::Inbox, false),
            row("a:4", "a", Folder::Archive, true),
            row("b:1", "b", Folder::Inbox, true),
            row("c:1", "c", Folder::Sent, true),
        ])?;
        assert_eq!(store.inbox_unread("a")?, 2);
        assert_eq!(store.inbox_unread("b")?, 1);
        assert_eq!(store.inbox_unread("c")?, 0);
        assert_eq!(store.inbox_unread("nobody")?, 0);
        let plan: String = store.read().query_row(
            &format!("EXPLAIN QUERY PLAN {INBOX_UNREAD}"),
            params!["a", "inbox"],
            |r| r.get(3),
        )?;
        assert!(
            plan.contains("SEARCH messages USING INDEX unread (account=? AND folder=?)"),
            "{plan}"
        );
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// What scheduled delivery holds back from the counts: the senders of
    /// unread inbox mail in a range of arrival times, from a range of the
    /// `unread` index in its order.
    #[test]
    fn unread_inbox_senders_in_a_range_of_arrivals() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, from: &str, folder: Folder, unread: bool, date: i64| Mail {
            id: id.into(),
            account: "a".into(),
            from: from.into(),
            folder,
            unread,
            date,
            ..Mail::default()
        };
        store.save_messages(&[
            row("a:1", "old@x.example", Folder::Inbox, true, 100),
            row("a:2", "new@x.example", Folder::Inbox, true, 200),
            row("a:3", "newer@x.example", Folder::Inbox, true, 300),
            row("a:4", "read@x.example", Folder::Inbox, false, 250),
            row("a:5", "filed@x.example", Folder::Archive, true, 250),
            row("a:6", "future@x.example", Folder::Inbox, true, 900),
        ])?;
        assert_eq!(
            store.inbox_unread_senders("a", 100, 400, 10)?,
            ["newer@x.example", "new@x.example"]
        );
        assert_eq!(store.inbox_unread_senders("a", 100, 400, 1)?.len(), 1);
        assert!(store.inbox_unread_senders("a", 400, 100, 10)?.is_empty());
        assert!(store.inbox_unread_senders("a", 100, 400, 0)?.is_empty());
        assert!(store.inbox_unread_senders("b", 0, 1000, 10)?.is_empty());
        let plan: Vec<String> = {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {INBOX_UNREAD_SENDERS}"))?;
            q.query_map(params!["a", "inbox", 100, 400, 10], |r| r.get(3))?
                .collect::<rusqlite::Result<_>>()?
        };
        let plan = plan.join("; ");
        assert!(
            plan.contains("INDEX unread (account=? AND folder=? AND date>? AND date<?)"),
            "{plan}"
        );
        assert!(!plan.contains("TEMP B-TREE"), "sorted by the index: {plan}");
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A preference changed in one transaction: given what it was, set or
    /// removed, answering what the change says; settings kept in files
    /// and lists kept as rows aren't changed this way.
    #[test]
    fn a_preference_changed_in_one_transaction() -> Result<()> {
        let (p, store) = temp_store()?;
        let seen = store.update_preference("counter", |v| {
            let n: u32 = v.as_deref().and_then(|v| v.parse().ok()).unwrap_or(0);
            (Some((n + 1).to_string()), v)
        })?;
        assert_eq!(seen, None);
        store.set_preference_soon("counter", "41");
        // What was set to be written soon is written first, then changed.
        store.update_preference("counter", |v| {
            let n: u32 = v.as_deref().and_then(|v| v.parse().ok()).unwrap_or(0);
            (Some((n + 1).to_string()), ())
        })?;
        assert_eq!(store.preference("counter").as_deref(), Some("42"));
        let removed = store.update_preference("counter", |_| (None, true))?;
        assert!(removed && store.preference("counter").is_none());
        assert!(
            store.update_preference("theme", |v| (v, ())).is_err(),
            "a setting kept in the settings file"
        );
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A folder renamed or moved with those inside it: their rows follow
    /// in one transaction, other accounts' and folders' rows stay; and an
    /// account removed takes its JMAP subscriptions' list with it.
    #[test]
    fn remote_folders_rows_follow_renames() -> Result<()> {
        let (p, store) = temp_store()?;
        let row = |id: &str, account: &str, folder: &str| Mail {
            id: id.into(),
            account: account.into(),
            folder: Folder::Other,
            remote_folder: folder.into(),
            ..Mail::default()
        };
        store.save_messages(&[
            row("a:1", "a", "Work"),
            row("a:2", "a", "Work/Clients"),
            row("a:3", "a", "Workshop"),
            row("b:1", "b", "Work"),
        ])?;
        store.rename_remotes(
            "a",
            &[
                ("Work".into(), "Archive/Work".into()),
                ("Work/Clients".into(), "Archive/Work/Clients".into()),
            ],
        )?;
        let folder_of = |id: &str| store.message(id).unwrap().unwrap().remote_folder;
        assert_eq!(folder_of("a:1"), "Archive/Work");
        assert_eq!(folder_of("a:2"), "Archive/Work/Clients");
        assert_eq!(folder_of("a:3"), "Workshop");
        assert_eq!(folder_of("b:1"), "Work");
        store.rename_remotes("a", &[])?;
        store.set_preference("jmap_subscribed:a", "[[],\"q1\"]")?;
        store.remove_account("a")?;
        assert!(store.preference("jmap_subscribed:a").is_none());
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// Messages' text lives in `message_bodies`, not their rows' JSON: a
    /// flag changed rewrites a small row; whole messages read it back; it
    /// is searched; and a database from before has it moved over on open,
    /// still found by its words.
    #[test]
    fn message_text_is_kept_apart_from_its_row() -> Result<()> {
        let (p, store) = temp_store()?;
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let mut m = Mail {
            id: "a:1".into(),
            account: "a".into(),
            folder: Folder::Inbox,
            subject: "Hello".into(),
            body: "The quokka report is attached.".into(),
            html: "<p>The quokka report</p>".into(),
            date: 5,
            unread: true,
            ..Mail::default()
        };
        store.save_messages(std::slice::from_ref(&m))?;
        let data: String =
            store
                .read()
                .query_row("SELECT data FROM messages WHERE id='a:1'", [], |r| r.get(0))?;
        assert!(!data.contains("quokka"), "{data}");
        let read = store.message("a:1")?.unwrap();
        assert_eq!(
            (read.body.as_deref(), read.html.as_deref()),
            (m.body.as_deref(), m.html.as_deref())
        );
        assert!(store.summaries("a", Folder::Inbox)?[0].body.is_none());
        assert_eq!(
            store.search_texts(&words(&["quokka"]), &[], 10)?,
            vec!["a:1".to_string()]
        );
        // A flag: the text stays.
        m.unread = false;
        store.save_messages(std::slice::from_ref(&m))?;
        assert_eq!(store.message("a:1")?.unwrap().body, m.body);
        // The text changed: searched by its new words.
        m.body = "Now about wombats.".into();
        store.save_messages(std::slice::from_ref(&m))?;
        assert!(store.search_texts(&words(&["quokka"]), &[], 10)?.is_empty());
        assert_eq!(
            store.search_texts(&words(&["wombats"]), &[], 10)?,
            vec!["a:1".to_string()]
        );
        // As an older build kept it: the text in the row.
        store.write().execute_batch(
            "UPDATE messages SET data=json_set(data,'$.body','Kept in the row, a numbat.','$.html',NULL) WHERE id='a:1';
             DROP TABLE message_bodies;",
        )?;
        drop(store);
        let store = Store::open(&p)?;
        let data: String =
            store
                .read()
                .query_row("SELECT data FROM messages WHERE id='a:1'", [], |r| r.get(0))?;
        assert!(
            !data.contains("numbat") && !data.contains("\"body\""),
            "{data}"
        );
        assert_eq!(
            store.message("a:1")?.unwrap().body.as_deref(),
            Some("Kept in the row, a numbat.")
        );
        assert_eq!(
            store.search_texts(&words(&["wombats"]), &[], 10)?,
            vec!["a:1".to_string()]
        );
        // Gone with its message.
        store.delete_ids("a", &["a:1".to_string()])?;
        let left: i64 = store
            .read()
            .query_row("SELECT COUNT(*) FROM message_bodies", [], |r| r.get(0))?;
        assert_eq!(left, 0);
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// The Quick Filter's Body scope finds words in a message's text only:
    /// not in its subject or people, and every word, not some.
    #[test]
    fn body_text_matches_look_in_the_text_alone() -> Result<()> {
        let (p, store) = temp_store()?;
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let mail = |id: &str, subject: &str, body: &str| Mail {
            id: id.into(),
            account: "a".into(),
            folder: Folder::Inbox,
            from: "ana@example.com".into(),
            subject: subject.into(),
            body: body.into(),
            date: 5,
            ..Mail::default()
        };
        store.save_messages(&[
            mail("a:1", "Hello", "The quokka report is attached."),
            mail("a:2", "About the quokka", "Nothing to see."),
        ])?;
        let found = store.body_text_matches(&words(&["quokka"]), 10)?;
        assert_eq!(found, HashSet::from(["a:1".to_string()]));
        // Every word, each a prefix.
        assert_eq!(
            store.body_text_matches(&words(&["quok", "repo"]), 10)?,
            HashSet::from(["a:1".to_string()])
        );
        assert!(
            store
                .body_text_matches(&words(&["quokka", "wombat"]), 10)?
                .is_empty()
        );
        // Punctuation alone, or quotes, are no query and no error.
        assert!(
            store
                .body_text_matches(&words(&["\"", "*"]), 10)?
                .is_empty()
        );
        assert!(store.body_text_matches(&[], 10)?.is_empty());
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// Starred and All Mail are counted, and their unread found, by the
    /// database as they list (each message once, by its newest copy), not
    /// by reading every message.
    #[test]
    fn virtual_mailboxes_count_as_they_list() -> Result<()> {
        let (p, store) = temp_store()?;
        let mail =
            |id: &str, folder: Folder, message_id: &str, date: i64, unread: bool, starred: bool| {
                Mail {
                    id: id.into(),
                    account: id.split(':').next().unwrap_or_default().into(),
                    folder,
                    message_id: message_id.into(),
                    date,
                    unread,
                    starred,
                    subject: id.into(),
                    ..Mail::default()
                }
            };
        store.save_messages(&[
            // One message under two labels: its newer copy is read.
            mail("a:inbox:1", Folder::Inbox, "<1@x>", 10, true, true),
            mail("a:work:1", Folder::Archive, "<1@x>", 20, false, true),
            mail("a:inbox:2", Folder::Inbox, "<2@x>", 30, true, false),
            mail("a:inbox:3", Folder::Inbox, "", 40, true, true),
            mail("a:sent:4", Folder::Sent, "<4@x>", 50, false, false),
            mail("a:drafts:5", Folder::Drafts, "<5@x>", 60, true, true),
            mail("b:inbox:6", Folder::Inbox, "<6@x>", 70, true, true),
        ])?;
        for folder in [Folder::Starred, Folder::All] {
            let listed = store.summaries("a", folder)?;
            assert_eq!(
                store.count_messages("a", folder)?,
                listed.len(),
                "{folder:?}"
            );
            let mut unread: Vec<String> = listed
                .into_iter()
                .filter(|m| m.unread)
                .map(|m| m.id)
                .collect();
            unread.sort();
            assert_eq!(store.unread_ids("a", folder)?, unread, "{folder:?}");
        }
        assert_eq!(store.count_messages("a", Folder::Starred)?, 3);
        assert_eq!(store.count_messages("a", Folder::All)?, 4);
        assert_eq!(
            store.unread_ids("a", Folder::All)?,
            ["a:inbox:2", "a:inbox:3"]
        );
        assert_eq!(
            store.by_message_id("<2@x>")?.map(|m| m.id).as_deref(),
            Some("a:inbox:2")
        );
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// A virtual folder's unread count: each message once across the
    /// folders it looks in, by its newest copy, other accounts' and drafts
    /// left out.
    #[test]
    fn unread_in_counts_each_message_once() -> Result<()> {
        let (p, store) = temp_store()?;
        let mail =
            |id: &str, folder: Folder, remote: &str, message_id: &str, date: i64, unread: bool| {
                Mail {
                    id: id.into(),
                    account: id.split(':').next().unwrap_or_default().into(),
                    folder,
                    remote_folder: remote.into(),
                    message_id: message_id.into(),
                    date,
                    unread,
                    starred: id.ends_with("*"),
                    ..Mail::default()
                }
            };
        store.save_messages(&[
            // In the inbox and in Projects: one message.
            mail("a:inbox:1", Folder::Inbox, "INBOX", "<1@x>", 10, true),
            mail("a:projects:1", Folder::Other, "Projects", "<1@x>", 10, true),
            // Read in a newer copy: counted only where that copy isn't looked in.
            mail("a:inbox:2", Folder::Inbox, "INBOX", "<2@x>", 20, true),
            mail(
                "a:archive:2",
                Folder::Archive,
                "Archive",
                "<2@x>",
                30,
                false,
            ),
            mail("a:projects:3", Folder::Other, "Projects", "", 40, true),
            mail("a:sent:4*", Folder::Sent, "Sent", "<4@x>", 50, true),
            mail("a:drafts:5", Folder::Drafts, "Drafts", "<5@x>", 60, true),
            mail("b:inbox:6", Folder::Inbox, "INBOX", "<6@x>", 70, true),
        ])?;
        let projects = Mailbox::Remote("Projects".into());
        let inbox = Mailbox::Standard(Folder::Inbox);
        assert_eq!(store.unread_in("a", std::slice::from_ref(&inbox))?, 2);
        assert_eq!(
            store.unread_in("a", &[inbox.clone(), Folder::Archive.into()])?,
            1
        );
        assert_eq!(store.unread_in("a", std::slice::from_ref(&projects))?, 2);
        assert_eq!(
            store.unread_in("a", &[inbox.clone(), projects.clone(), projects.clone()])?,
            3
        );
        assert_eq!(store.unread_in("a", &[Folder::Starred.into()])?, 1);
        assert_eq!(
            store.unread_in("a", &[Folder::All.into(), inbox.clone()])?,
            3
        );
        assert_eq!(store.unread_in("a", &[Folder::Drafts.into()])?, 0);
        assert_eq!(store.unread_in("a", &[])?, 0);
        assert_eq!(store.unread_in("b", &[inbox])?, 1);
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// Whether any file in `dir` holds `needle` as it is.
    fn files_hold(dir: &Path, needle: &[u8]) -> Result<bool> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                if files_hold(&path, needle)? {
                    return Ok(true);
                }
                continue;
            }
            let bytes = std::fs::read(path)?;
            if bytes.windows(needle.len()).any(|w| w == needle) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Settings → Privacy: encrypting the database keeps everything in it
    /// (messages, their sources, the search index, preferences, drafts),
    /// leaves none of it readable in its files, opens again only with the
    /// key, and decrypting puts it back as it was and forgets the key.
    #[test]
    fn the_database_is_encrypted_and_decrypted_in_place() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let keys: Arc<vault::MemoryKeys> = Arc::default();
        let store = Store::open_with_keys(&p, keys.clone())?;
        let mail = |id: &str, body: &str| Mail {
            id: id.into(),
            account: "a".into(),
            folder: Folder::Inbox,
            subject: "Itinerary".into(),
            from: "ana@example.com".into(),
            body: body.into(),
            date: 1,
            ..Mail::default()
        };
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        store.save_messages(&[mail("1", "Meet at the zanzibarquay at noon")])?;
        store.save_raw(
            "1",
            b"From: ana@example.com\r\n\r\nMeet at the zanzibarquay at noon\r\n",
        )?;
        store.set_preference("secretpref", "pinecone-value")?;
        store.save_draft(&Draft {
            id: "d1".into(),
            account: "a".into(),
            ..Draft::default()
        })?;
        store.set_preference_soon("queued", "still-written");
        assert!(!store.encrypted());
        assert!(
            files_hold(&p, b"zanzibarquay")?,
            "a plain database holds its text as is"
        );

        store.set_encrypted(true)?;
        assert!(store.encrypted());
        assert!(vault::is_encrypted(&p.join(vault::DATABASE_FILE))?);
        assert!(!p.join(vault::CONVERTING_FILE).exists());
        // Everything is read as before, and written as before.
        assert_eq!(
            store
                .message("1")?
                .and_then(|m| m.body.into_option())
                .as_deref(),
            Some("Meet at the zanzibarquay at noon")
        );
        assert!(store.raw("1")?.is_some());
        assert_eq!(
            store.search_texts(&words(&["zanzibarquay"]), &[], 10)?,
            vec!["1".to_string()]
        );
        assert_eq!(
            store.preference("secretpref").as_deref(),
            Some("pinecone-value")
        );
        assert_eq!(store.preference("queued").as_deref(), Some("still-written"));
        assert!(
            store
                .drafts("a")
                .is_ok_and(|d| d.iter().any(|d| d.id == "d1"))
        );
        let before = store.list_revision("a");
        store.save_messages(&[mail("2", "A second note about the pinecone")])?;
        assert!(
            store.list_revision("a") > before,
            "lists still hear of changes"
        );
        store.set_preference_soon("later", "written-encrypted");
        store.flush();
        store.free_pages()?;
        drop(store);
        assert!(!files_hold(&p, b"zanzibarquay")?, "no file holds the text");
        assert!(!files_hold(&p, b"pinecone")?);
        assert!(!files_hold(&p, b"SQLite format 3")?);
        // Not without the key, nor with another.
        let missing = Store::open_with_keys(&p, Arc::new(vault::MemoryKeys::default()));
        assert_eq!(
            missing.err().as_ref().and_then(vault::key_problem),
            Some(vault::KeyProblem::Missing)
        );
        let other: Arc<vault::MemoryKeys> = Arc::default();
        let name = std::fs::read_to_string(p.join(vault::KEY_NAME_FILE))?;
        other.save(&name, &"ab".repeat(32))?;
        let wrong = Store::open_with_keys(&p, other);
        assert_eq!(
            wrong.err().as_ref().and_then(vault::key_problem),
            Some(vault::KeyProblem::Wrong)
        );
        assert!(
            Connection::open(p.join(vault::DATABASE_FILE))?
                .query_row("SELECT count(*) FROM sqlite_schema", [], |r| r
                    .get::<_, i64>(0))
                .is_err()
        );

        let store = Store::open_with_keys(&p, keys.clone())?;
        assert!(store.encrypted());
        assert_eq!(store.message("2")?.map(|m| m.id).as_deref(), Some("2"));
        assert_eq!(
            store.preference("later").as_deref(),
            Some("written-encrypted")
        );
        // Turning it on again changes nothing.
        store.set_encrypted(true)?;

        store.set_encrypted(false)?;
        // Switched twice in one session (on, then off again).
        store.set_encrypted(true)?;
        assert!(store.encrypted());
        store.set_encrypted(false)?;
        assert!(!store.encrypted());
        assert!(!vault::is_encrypted(&p.join(vault::DATABASE_FILE))?);
        assert_eq!(
            store.search_texts(&words(&["pinecone"]), &[], 10)?,
            vec!["2".to_string()]
        );
        let name = std::fs::read_to_string(p.join(vault::KEY_NAME_FILE))?;
        assert!(keys.load(&name)?.is_none(), "the key is forgotten");
        drop(store);
        // Plain again: opened without any key.
        let store = Store::open_with_keys(&p, Arc::new(vault::MemoryKeys::default()))?;
        assert_eq!(
            store.preference("secretpref").as_deref(),
            Some("pinecone-value")
        );
        let mode: String = store
            .read()
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
        assert_eq!(mode, "wal");
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// The drafts' files follow the database's encryption as a migration
    /// that lasts failures and crashes: a switch whose files couldn't all
    /// be converted reports it, keeps the old key, and asking again (the
    /// same switch) or opening the store again carries on; partial
    /// downloads (raw mail) never stay beside an encrypted database.
    #[test]
    fn draft_files_follow_the_encryption_through_failures_and_crashes() -> Result<()> {
        use crate::manage::sealed_files;
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let keys: Arc<vault::MemoryKeys> = Arc::default();
        let store = Store::open_with_keys(&p, keys.clone())?;
        let dir = p.join(sealed_files::DIR).join("d");
        std::fs::create_dir_all(&dir)?;
        let file = dir.join("budget.txt");
        std::fs::write(&file, b"Secret budget")?;
        let partials = p.join("partial-downloads");
        std::fs::create_dir_all(&partials)?;
        std::fs::write(partials.join("0123"), b"Subject: raw mail")?;
        store.set_encrypted(true)?;
        assert!(
            !files_hold(&p, b"Secret budget")?,
            "the draft's file is sealed"
        );
        assert!(
            !partials.join("0123").exists(),
            "plain partial downloads are gone"
        );
        assert!(!p.join(sealed_files::JOURNAL).exists());

        // Decrypting with a file no key here opens: an error, the database
        // decrypted, what could be opened opened, the old key kept.
        let stranger = dir.join("stranger.bin");
        std::fs::write(&stranger, b"PICACHO-SEALED1\n0123456789ab0123456789abcdef")?;
        assert!(store.set_encrypted(false).is_err());
        assert!(!store.encrypted());
        assert_eq!(std::fs::read(&file)?, b"Secret budget");
        let journal = std::fs::read_to_string(p.join(sealed_files::JOURNAL))?;
        let kept = journal.lines().nth(1).context("a key kept")?.to_owned();
        assert!(keys.load(&kept)?.is_some());
        // The same switch again doesn't return at once: it tries again.
        assert!(store.set_encrypted(false).is_err());
        std::fs::remove_file(&stranger)?;
        store.set_encrypted(false)?;
        assert!(!p.join(sealed_files::JOURNAL).exists());
        assert!(
            keys.load(&kept)?.is_none(),
            "forgotten once every file followed"
        );

        // A crash after the database was encrypted, before its files were:
        // opening the store again seals them.
        store.set_encrypted(true)?;
        drop(store);
        std::fs::write(&file, b"Secret budget")?;
        std::fs::write(
            p.join(sealed_files::JOURNAL),
            "picacho draft files migration 1\n",
        )?;
        std::fs::create_dir_all(&partials)?;
        std::fs::write(partials.join("0123"), b"Subject: raw mail")?;
        let store = Store::open_with_keys(&p, keys.clone())?;
        assert!(store.encrypted());
        assert!(!files_hold(&p, b"Secret budget")?, "sealed on opening");
        assert!(!p.join(sealed_files::JOURNAL).exists());
        assert!(
            !partials.join("0123").exists(),
            "plain partial downloads are gone on opening"
        );
        assert_eq!(sealed_files::read(&file)?, b"Secret budget");
        drop(store);
        sealed_files::set_key(&p, None);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// A database whose key is gone is moved aside, not deleted, and a new
    /// one opens in its place.
    #[test]
    fn an_unreadable_database_is_moved_aside_to_start_over() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let keys: Arc<vault::MemoryKeys> = Arc::default();
        let store = Store::open_with_keys(&p, keys.clone())?;
        store.set_preference("old", "yes")?;
        store.set_encrypted(true)?;
        drop(store);
        let none = Arc::new(vault::MemoryKeys::default());
        assert!(Store::open_with_keys(&p, none.clone()).is_err());
        let aside = vault::move_aside(&p)?;
        assert!(aside.exists() && vault::is_encrypted(&aside)?);
        let fresh = Store::open_with_keys(&p, none)?;
        assert!(!fresh.encrypted());
        assert_eq!(fresh.preference("old"), None);
        drop(fresh);
        // With its key, the file moved aside still opens.
        let back = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&back)?;
        std::fs::copy(&aside, back.join(vault::DATABASE_FILE))?;
        let mut name = aside.clone().into_os_string();
        name.push(".keychain");
        std::fs::copy(PathBuf::from(name), back.join(vault::KEY_NAME_FILE))?;
        let restored = Store::open_with_keys(&back, keys)?;
        assert_eq!(restored.preference("old").as_deref(), Some("yes"));
        drop(restored);
        std::fs::remove_dir_all(p)?;
        std::fs::remove_dir_all(back)?;
        Ok(())
    }

    /// A switch cut short by a crash leaves the database as it was: the
    /// half-written copy is removed when the store opens.
    #[test]
    fn a_copy_left_by_a_crash_is_removed() -> Result<()> {
        let (p, store) = temp_store()?;
        store.set_preference("kept", "yes")?;
        drop(store);
        std::fs::write(p.join(vault::CONVERTING_FILE), b"half a database")?;
        let store = Store::open_with_keys(&p, Arc::new(vault::MemoryKeys::default()))?;
        assert!(!p.join(vault::CONVERTING_FILE).exists());
        assert_eq!(store.preference("kept").as_deref(), Some("yes"));
        assert!(!store.encrypted());
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }

    /// RFC 3501 §6.3.5: a renamed folder keeps its UIDs, so its cache
    /// follows it (docs/design-mailboxid-renames.md's test plan): messages
    /// with their downloaded source, findings, sync state, drafts, offline
    /// changes (a move into the folder included), reading choices, thread
    /// ids and snoozes. Afterwards nothing names the old prefix, and mail
    /// of other folders, and of a folder whose name only starts the same,
    /// is untouched.
    #[test]
    fn renamed_folders_keep_their_cache() -> Result<()> {
        let (p, s) = temp_store()?;
        let (old, new) = ("Projects/2026", "Archive/2026");
        let mail = |remote: &str, uid: u32| {
            let mut m = demo_mail().remove(0);
            m.id = format!("demo:{remote}:7:{uid}");
            m.account = "demo".into();
            m.folder = Folder::Other;
            m.remote_folder = remote.into();
            m.uid = uid;
            m
        };
        let mut a = mail(old, 1);
        a.set_thread_id(format!("t:{old}:7:1"));
        let b = mail(old, 2);
        let neighbour = mail("Projects/2026-old", 1);
        let other = mail("INBOX", 3);
        s.save_messages(&[a.clone(), b.clone(), neighbour.clone(), other.clone()])?;
        s.save_raw(&a.id, b"From: a@example.com\r\n\r\nDownloaded.\r\n")?;
        let state = MailboxState {
            validity: 7,
            uid_next: 3,
            exists: 2,
            modseq: Some(9),
            days: 30,
            ..Default::default()
        };
        s.save_mailbox_state("demo", old, Some(&state))?;
        let sighting = format!(r#"[{{"mail_id":"{}"}}]"#, a.id);
        for table in ["parcel_scan", "receipt_scan", "trip_scan"] {
            s.write().execute(
                &format!("INSERT INTO {table} (id, account, state, version, data) VALUES (?1,'demo',1,1,?2)"),
                params![a.id, sighting],
            )?;
        }
        s.save_draft(&Draft {
            id: "d1".into(),
            account: "demo".into(),
            original: b.id.clone(),
            ..Draft::default()
        })?;
        let queued = |mails: Vec<Mail>, change| crate::manage::backend::offline::QueuedChange {
            mails,
            change,
            at: 1,
            seen: Vec::new(),
            email_state: None,
        };
        use crate::manage::backend::Change;
        s.queue_change(
            "demo",
            1,
            &serde_json::to_string(&queued(vec![a.clone()], Change::Read(true)))?,
        )?;
        s.queue_change(
            "demo",
            1,
            &serde_json::to_string(&queued(vec![other.clone()], Change::MoveTo(old.into())))?,
        )?;
        s.set_preference(
            &crate::manage::reading::message_key("demo", &b.id),
            "remote",
        )?;
        s.set_preference(
            &crate::manage::reading::charset_key("demo", &b.id),
            "windows-1251",
        )?;
        let snoozed = vec![crate::manage::backend::snooze::Snoozed {
            message_id: "<s@x>".into(),
            subject: "s".into(),
            sender: "x".into(),
            until: 1,
            folder: old.into(),
            ids: vec![],
            changed: 0,
            by_server: false,
        }];
        s.set_preference("snoozed:demo", &serde_json::to_string(&snoozed)?)?;

        s.rename_mailbox("demo", old, new)?;

        let a2 = format!("demo:{new}:7:1");
        let moved = s.message(&a2)?.expect("re-keyed");
        assert_eq!(
            (moved.remote_folder.as_str(), moved.mailbox()),
            (new, Mailbox::Remote(new.into()))
        );
        assert_eq!(moved.thread_id(), format!("t:{new}:7:1"));
        assert!(
            s.raw(&a2)?.is_some(),
            "the downloaded source stays: nothing to fetch again"
        );
        assert!(s.message(&format!("demo:{new}:7:2"))?.is_some());
        assert!(s.message(&neighbour.id)?.is_some() && s.message(&other.id)?.is_some());
        assert_eq!(s.mailbox_state("demo", new)?, Some(state));
        assert!(s.mailbox_state("demo", old)?.is_none());
        assert_eq!(s.drafts("demo")?[0].original, format!("demo:{new}:7:2"));
        let changes: Vec<String> = s
            .queued_changes("demo")?
            .into_iter()
            .map(|(_, d)| d)
            .collect();
        assert!(changes[0].contains(&a2), "{}", changes[0]);
        assert!(
            changes[1].contains(&format!("\"MoveTo\":\"{new}\"")),
            "{}",
            changes[1]
        );
        assert_eq!(
            s.preference(&crate::manage::reading::message_key(
                "demo",
                &format!("demo:{new}:7:2")
            ))
            .as_deref(),
            Some("remote")
        );
        assert_eq!(
            s.preference(&crate::manage::reading::charset_key(
                "demo",
                &format!("demo:{new}:7:2")
            ))
            .as_deref(),
            Some("windows-1251")
        );
        assert!(s.preference("snoozed:demo").unwrap().contains(new));
        // Nothing names the old prefix anywhere.
        let prefix = format!("demo:{old}:%");
        let db = s.read();
        for (table, column) in [
            ("messages", "id"),
            ("messages", "data"),
            ("parcel_scan", "id"),
            ("parcel_scan", "data"),
            ("receipt_scan", "id"),
            ("receipt_scan", "data"),
            ("trip_scan", "id"),
            ("trip_scan", "data"),
            ("drafts", "data"),
            ("offline_changes", "data"),
            ("preferences", "key"),
        ] {
            let n: i64 = db.query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE {column} LIKE ?1 OR {column} LIKE ?2"),
                params![prefix, format!("%\"{prefix}")],
                |r| r.get(0),
            )?;
            assert_eq!(n, 0, "{table}.{column} still names {old}");
        }
        drop(db);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Starred and All Mail are marked read in the cache without reading
    /// their mail whole; only the unread are listed for the server, and
    /// bodies stay.
    #[test]
    fn virtual_mailboxes_are_marked_read_in_place() -> Result<()> {
        let (p, s) = temp_store()?;
        let mut ms = demo_mail();
        for (i, m) in ms.iter_mut().enumerate() {
            m.unread = i % 2 == 0;
            m.starred = i < 3;
            m.folder = Folder::Inbox;
            m.body = Some(format!("body {i}")).into();
        }
        s.save_messages(&ms)?;
        let starred = s.unread_summaries("demo", Folder::Starred)?;
        assert!(
            starred
                .iter()
                .all(|m| m.unread && m.starred && m.body.is_none())
        );
        assert_eq!(
            starred.len(),
            ms.iter().filter(|m| m.unread && m.starred).count()
        );
        s.mark_mailbox_read("demo", Folder::Starred)?;
        for m in &ms {
            let now = s.message(&m.id)?.unwrap();
            assert_eq!(now.unread, m.unread && !m.starred, "{}", m.id);
            assert_eq!(now.body, m.body);
        }
        s.mark_mailbox_read("demo", Folder::All)?;
        assert!(s.unread_summaries("demo", Folder::All)?.is_empty());
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Sources are read in batches bounded by their size, not only their
    /// count, and every row comes once.
    #[test]
    fn source_batches_are_bounded_by_bytes() -> Result<()> {
        let (p, s) = temp_store()?;
        let ms = demo_mail();
        s.save_messages(&ms)?;
        // Incompressible, so each saved source is about this large.
        let size = SOURCE_BATCH_BYTES / 3 + 1;
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let noise: Vec<u8> = (0..size)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 24) as u8
            })
            .collect();
        for m in &ms {
            s.save_raw(&m.id, &noise)?;
        }
        let mut batches = Vec::new();
        s.source_batches(
            ms.iter().map(|m| m.id.as_str()).chain(["gone"]),
            PARCEL_BATCH,
            |rows| {
                batches.push(rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>());
                Ok(())
            },
        )?;
        assert!(batches.iter().all(|b| b.len() <= 3), "{batches:?}");
        let all: Vec<String> = batches.concat();
        assert_eq!(all, ms.iter().map(|m| m.id.clone()).collect::<Vec<_>>());
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Text read by an older reader is read again only where the
    /// message's attachments may now give more; the rest is marked as read
    /// by this one, noting pictures for OCR.
    #[test]
    fn attachment_text_read_by_an_older_reader() -> Result<()> {
        use crate::manage::attachment_text::READER;
        let (p, s) = temp_store()?;
        let raw = |name: &str, mime: &str, body: &str| {
            format!(
                "From: a@example.com\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: {mime}; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\n\r\n{body}\r\n--b--\r\n"
            )
        };
        let mut ms = demo_mail();
        ms.truncate(3);
        let listed = [
            ("q3.csv", "text/csv", "region,revenue"),
            ("old.rtf", "application/rtf", r"{\rtf1 Lease agreement}"),
            ("scan.png", "image/png", "x"),
        ];
        for (m, (name, mime, _)) in ms.iter_mut().zip(listed) {
            m.has_attachments = true;
            m.set_attachments(vec![Attachment {
                name: name.into(),
                mime: mime.into(),
                size: 10,
                part: 1,
                section: String::new(),
                encoding: String::new(),
            }]);
        }
        s.save_messages(&ms)?;
        for (m, (name, mime, body)) in ms.iter().zip(listed) {
            s.save_raw(&m.id, raw(name, mime, body).as_bytes())?;
        }
        while s.index_attachments(&mut String::new(), 10)? > 0 {}
        let row = |id: &str| -> Result<(String, i64, i64)> {
            Ok(s.read().query_row(
                "SELECT text, reader, ocr FROM message_attachment_text WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?)
        };
        assert_eq!(row(&ms[0].id)?.1, READER);
        assert!(row(&ms[1].id)?.0.contains("Lease agreement"));
        assert_eq!(row(&ms[2].id)?.2, 1, "a picture, not read without OCR");
        // As an older reader left them.
        s.write()
            .execute_batch("UPDATE message_attachment_text SET reader=0, ocr=0, text='stale'")?;
        let mut at = String::new();
        assert_eq!(s.index_attachments(&mut at, 10)?, 3);
        assert_eq!(s.index_attachments(&mut at, 10)?, 0);
        // A CSV is read the same: marked, not read again.
        assert_eq!(row(&ms[0].id)?, ("stale".to_string(), READER, 0));
        // Rich Text wasn't read before: read again.
        assert!(row(&ms[1].id)?.0.contains("Lease agreement"));
        assert_eq!(row(&ms[1].id)?.1, READER);
        // A picture: marked for OCR.
        assert_eq!(row(&ms[2].id)?, ("stale".to_string(), READER, 1));
        assert_eq!(s.index_attachments(&mut String::new(), 10)?, 0, "all read");
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Attachments' text is read a byte budget at a time, not `batch` whole
    /// sources, and a pass goes through the messages once.
    #[test]
    fn attachment_indexing_is_bounded_by_bytes() -> Result<()> {
        let (p, s) = temp_store()?;
        let mut ms = demo_mail();
        for m in &mut ms {
            m.has_attachments = true;
        }
        s.save_messages(&ms)?;
        let size = SOURCE_BATCH_BYTES / 3 + 1;
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let noise: Vec<u8> = (0..size)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 24) as u8
            })
            .collect();
        for m in &ms {
            s.save_raw(&m.id, &noise)?;
        }
        let mut at = String::new();
        let mut batches = Vec::new();
        loop {
            let n = s.index_attachments(&mut at, 100)?;
            if n == 0 {
                break;
            }
            batches.push(n);
        }
        assert!(batches.iter().all(|&n| (1..=3).contains(&n)), "{batches:?}");
        assert_eq!(batches.iter().sum::<usize>(), ms.len());
        assert_eq!(s.index_attachments(&mut String::new(), 100)?, 0);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// A source as large as a download may be reads back whole; background
    /// scans pass it over rather than inflating it.
    #[test]
    fn large_saved_sources_read_back() -> Result<()> {
        let (p, s) = temp_store()?;
        let ms = demo_mail();
        s.save_messages(&ms[..1])?;
        let raw = vec![b'a'; MAX_SCAN_SOURCE as usize + 1024];
        s.save_raw(&ms[0].id, &raw)?;
        assert_eq!(s.raw(&ms[0].id)?.map(|r| r.len()), Some(raw.len()));
        let (kept, source) = s.read().query_row(
            "SELECT raw, source FROM message_sources WHERE id=?1",
            [&ms[0].id],
            |r| source_columns(r, 0),
        )?;
        assert!(unpack_scan(kept, source).is_none());
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// The full-text index follows messages as they are saved, changed and
    /// deleted, and takes in messages cached before it.
    #[test]
    fn message_text_is_searchable_on_this_computer() -> Result<()> {
        let p = std::env::temp_dir().join(format!("picacho-fts-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        let mail = |id: &str, subject: &str, body: &str| Mail {
            id: id.into(),
            account: "a".into(),
            subject: subject.into(),
            from: "ana@example.com".into(),
            body: body.into(),
            date: 1,
            ..Mail::default()
        };
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let search = |w: &[&str]| store.search_texts(&words(w), &[], 10);
        // Text far past the start of a long message is found too.
        let long = format!("{}needle at the end", "filler words here ".repeat(10_000));
        store.save_messages(&[
            mail("1", "Lunch", "Shall we try the ramen place on Friday?"),
            mail("2", "Invoice", "Your invoice for October is attached."),
            mail("3", "Logs", &long),
        ])?;
        assert_eq!(search(&["ramen"])?, vec!["1".to_string()]);
        assert_eq!(search(&["octo"])?, vec!["2".to_string()]);
        assert_eq!(
            search(&["ana@example.com", "invoice"])?,
            vec!["2".to_string()]
        );
        assert_eq!(search(&["needle"])?, vec!["3".to_string()]);
        // A phrase, and words left out.
        assert_eq!(search(&["ramen place"])?, vec!["1".to_string()]);
        assert!(search(&["place ramen"])?.is_empty());
        assert_eq!(
            store.search_texts(&words(&["ana"]), &words(&["ramen", "needle"]), 10)?,
            vec!["2".to_string()]
        );
        // Nothing to look for, or only punctuation: nothing found, no error.
        assert!(search(&[])?.is_empty());
        assert!(search(&["\"*"])?.is_empty());
        // Changed text is found as it is now.
        store.save_messages(&[mail("1", "Lunch", "Pizza instead?")])?;
        assert!(search(&["ramen"])?.is_empty());
        assert_eq!(search(&["pizza"])?, vec!["1".to_string()]);
        store.delete_ids("a", &["1".to_string()])?;
        assert!(search(&["pizza"])?.is_empty());
        // Cached before the index: taken in by `index_texts`.
        store
            .write()
            .execute_batch("DELETE FROM message_text; DELETE FROM message_text_ids;")?;
        assert!(search(&["invoice"])?.is_empty());
        let mut at = String::new();
        assert_eq!(store.index_texts(&mut at, 1)?, 1);
        assert_eq!(store.index_texts(&mut at, 1)?, 1);
        assert_eq!(store.index_texts(&mut at, 1)?, 0);
        assert_eq!(store.index_texts(&mut String::new(), 100)?, 0, "all in it");
        assert_eq!(search(&["invoice"])?, vec!["2".to_string()]);
        // Attachments' text, once the message is downloaded.
        let raw = "From: ana@example.com\r\nSubject: Report\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n--b\r\nContent-Type: text/csv; name=\"q3.csv\"\r\nContent-Disposition: attachment; filename=\"q3.csv\"\r\n\r\nregion,revenue\r\nPatagonia,1200\r\n--b--\r\n";
        let mut report = mail("4", "Report", "See attached.");
        report.has_attachments = true;
        store.save_messages(&[report.clone()])?;
        assert!(search(&["patagonia"])?.is_empty());
        assert_eq!(
            store.index_attachments(&mut String::new(), 10)?,
            0,
            "not downloaded yet"
        );
        store.save_raw("4", raw.as_bytes())?;
        let mut at = String::new();
        assert_eq!(store.index_attachments(&mut at, 10)?, 1);
        assert_eq!(at, "4");
        assert_eq!(store.index_attachments(&mut at, 10)?, 0);
        assert_eq!(
            store.index_attachments(&mut String::new(), 10)?,
            0,
            "read once"
        );
        assert_eq!(search(&["patagonia"])?, vec!["4".to_string()]);
        assert_eq!(search(&["q3.csv"])?, vec!["4".to_string()]);
        // Kept when the message changes, gone with it.
        store.save_messages(&[Mail {
            subject: "Report (final)".into(),
            ..report
        }])?;
        assert_eq!(search(&["patagonia", "final"])?, vec!["4".to_string()]);
        store.delete_ids("a", &["4".to_string()])?;
        assert!(search(&["patagonia"])?.is_empty());
        drop(store);
        // An index from before attachments were indexed is made again.
        {
            let db = rusqlite::Connection::open(p.join("mail.sqlite3"))?;
            db.execute_batch(
                "DROP TABLE message_text; CREATE VIRTUAL TABLE message_text USING fts5(subject, people, body, content='', contentless_delete=1);",
            )?;
        }
        let store = Store::open(&p)?;
        assert!(store.index_texts(&mut String::new(), 100)? > 0);
        assert_eq!(
            store.search_texts(&words(&["invoice"]), &[], 10)?,
            vec!["2".to_string()]
        );
        drop(store);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Removing an account forgets its preferences, not other accounts'.
    #[test]
    fn removing_an_account_forgets_its_preferences() -> Result<()> {
        let (p, s) = temp_store()?;
        for id in ["gone", "gone2"] {
            for key in [
                "offline_changes",
                "draft_removals",
                "avatar",
                "traffic",
                "folder_order",
            ] {
                s.set_preference(&format!("{key}:{id}"), "x")?;
            }
            s.set_preference(&format!("jmap_state:{id}:inbox"), "x")?;
        }
        s.remove_account("gone")?;
        for key in [
            "offline_changes",
            "draft_removals",
            "avatar",
            "traffic",
            "folder_order",
        ] {
            assert_eq!(s.preference(&format!("{key}:gone")), None, "{key}");
            assert!(s.preference(&format!("{key}:gone2")).is_some(), "{key}");
        }
        assert_eq!(s.preference("jmap_state:gone:inbox"), None);
        assert!(s.preference("jmap_state:gone2:inbox").is_some());
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// RFC 8474 §5.1: copies with one EMAILID share a downloaded source,
    /// in the same account only, found through the `email_id` index.
    #[test]
    fn email_id_copies_share_downloaded_content() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let mut ms = demo_mail();
        for (m, id) in ms.iter_mut().zip(["M1", "M1", "M2", ""]) {
            m.set_email_id(id);
        }
        s.save_messages(&ms[..4])?;
        assert_eq!(s.email_raw("demo", "M1")?, None, "none downloaded yet");
        s.save_raw(&ms[0].id, b"one")?;
        assert_eq!(s.email_raw("demo", "M1")?, Some(b"one".to_vec()));
        assert_eq!(s.email_raw("demo", "M2")?, None);
        assert_eq!(s.email_raw("demo", "")?, None);
        assert_eq!(s.email_raw("other", "M1")?, None);
        let plan: Vec<String> = {
            let db = s.read();
            let mut q = db.prepare(&format!(
                "EXPLAIN QUERY PLAN SELECT {SOURCE_COLUMNS} FROM messages {SOURCES} WHERE account=?1 AND {DOWNLOADED} AND {EMAIL_ID} <> '' AND {EMAIL_ID}=?2 LIMIT 1"
            ))?;
            q.query_map(params!["demo", "M1"], |r| r.get::<_, String>(3))?
                .collect::<rusqlite::Result<_>>()?
        };
        assert!(
            plan.iter().any(|d| d.contains("INDEX email_id")),
            "{plan:?}"
        );
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    #[test]
    fn gmail_copies_share_downloaded_content() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let mut ms = demo_mail();
        // Two labels of one message, a second message, and one without an ID.
        for (m, gmail_id) in ms.iter_mut().zip([7, 7, 7, 8, 0]) {
            m.gmail_id = gmail_id;
        }
        s.save_messages(&ms[..5])?;
        s.save_raw(&ms[0].id, b"seven")?;
        assert_eq!(s.share_gmail_raw("demo")?, 2);
        assert_eq!(s.raw(&ms[1].id)?, Some(b"seven".to_vec()));
        assert_eq!(s.raw(&ms[2].id)?, Some(b"seven".to_vec()));
        assert_eq!(s.raw(&ms[3].id)?, None);
        assert_eq!(s.raw(&ms[4].id)?, None);
        // Other accounts never receive this one's content.
        assert_eq!(s.share_gmail_raw("other")?, 0);
        assert_eq!(s.share_gmail_raw("demo")?, 0);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    #[test]
    fn preferences_set_soon_read_back_at_once_and_reach_the_cache() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        // The writer is held, as a long synchronization would.
        let held = s.db.lock().unwrap();
        held.execute_batch("BEGIN IMMEDIATE;")?;
        // Kept in the database (unlike the settings, kept in a file).
        s.set_preference_soon("sidebar_tree", "oldest");
        s.set_preference_soon("sidebar_tree", "newest");
        assert_eq!(s.preference("sidebar_tree").as_deref(), Some("newest"));
        // Reading mail doesn't wait for the writer either.
        assert!(s.messages("demo", Folder::Inbox, 10)?.is_empty());
        held.execute_batch("COMMIT;")?;
        drop(held);
        s.flush();
        drop(s);
        let s = Store::open(&p)?;
        assert_eq!(s.preference("sidebar_tree").as_deref(), Some("newest"));
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    #[test]
    fn settings_and_window_state_move_to_files_of_their_own() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        // As a version that kept them in the database left them.
        let s = Store::open(&p)?;
        s.write().execute_batch(
            "INSERT INTO preferences VALUES ('theme','dark'), ('sidebar_width','260'), ('folders:a','[]'), ('theme-accent','#1f6f8b,#7cc4dc,#dde9ee,#22343b');",
        )?;
        drop(s);
        let s = Store::open(&p)?;
        assert_eq!(s.preference("theme").as_deref(), Some("dark"));
        assert_eq!(s.preference("sidebar_width").as_deref(), Some("260"));
        // Under its older name before.
        assert_eq!(
            s.preference("widget_accent").as_deref(),
            Some("#1f6f8b,#7cc4dc,#dde9ee,#22343b")
        );
        assert_eq!(s.database_preference("theme-accent"), None);
        let settings = std::fs::read_to_string(p.join(settings_file::SETTINGS_FILE))?;
        assert!(settings.contains("\"theme\": \"dark\""), "{settings}");
        let state = std::fs::read_to_string(p.join(settings_file::STATE_FILE))?;
        assert!(state.contains("\"sidebar_width\": 260"), "{state}");
        let left: i64 = s.read().query_row(
            "SELECT COUNT(*) FROM preferences WHERE key IN ('theme','sidebar_width')",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(left, 0, "moved out of the database");
        assert_eq!(
            s.preference("folders:a").as_deref(),
            Some("[]"),
            "the rest stays"
        );
        // Set and removed in the file, announced as any preference.
        let before = s.preference_revision();
        let ticket = s.set_preference_soon("theme", "light");
        assert!(s.preference_saved("theme", ticket).is_ok());
        assert!(s.preference_revision() > before);
        assert_eq!(s.preference("theme").as_deref(), Some("light"));
        s.remove_preference("theme")?;
        assert_eq!(s.preference("theme"), None);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// A list saved from its items (`set_records`) reads back as the same
    /// JSON would have saved it, and its addresses read without the cards.
    #[test]
    fn lists_saved_from_items_read_as_their_json_and_give_their_addresses() -> Result<()> {
        let (p, s) = temp_store()?;
        let cards = serde_json::json!([
            {"uid": "a", "name": "Ana", "emails": ["ana@x.org", "a2@x.org"], "photo": "data:image/png;base64,AAAA"},
            {"uid": "b", "name": "Bo", "emails": []},
            {"uid": "c", "name": "Cy", "emails": ["cy@y.org"]},
        ]);
        let items = cards.as_array().unwrap().clone();
        s.set_records("contacts@s1", &items)?;
        let read: serde_json::Value = serde_json::from_str(&s.preference("contacts@s1").unwrap())?;
        assert_eq!(read, cards);
        assert_eq!(
            s.record_emails("contacts@s1"),
            ["ana@x.org", "a2@x.org", "cy@y.org"]
        );
        // Saved again with one changed: the others' rows aren't written.
        let ana_before: String = s.read().query_row(
            "SELECT data FROM records WHERE key='contacts@s1' AND id='a'",
            [],
            |r| r.get(0),
        )?;
        let mut items = items;
        items[2]["emails"] = serde_json::json!(["cy@z.org"]);
        items.remove(1);
        s.set_records("contacts@s1", &items)?;
        let ana_after: String = s.read().query_row(
            "SELECT data FROM records WHERE key='contacts@s1' AND id='a'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(ana_before, ana_after);
        assert_eq!(
            s.record_emails("contacts@s1"),
            ["ana@x.org", "a2@x.org", "cy@z.org"]
        );
        // As one value (set before lists were split), and not set at all.
        s.write().execute(
            "INSERT INTO preferences VALUES ('contacts@old', ?1)",
            [r#"[{"uid":"d","emails":["d@x.org"],"vcard":"BEGIN:VCARD"}]"#],
        )?;
        assert_eq!(s.record_emails("contacts@old"), ["d@x.org"]);
        assert!(s.record_emails("contacts@none").is_empty());
        assert!(s.set_records("theme", &items).is_err());
        drop(s);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    /// A mailbox gone through a batch at a time gives every message once,
    /// oldest first, even as what was given is removed.
    #[test]
    fn summaries_come_a_batch_at_a_time_oldest_first() -> Result<()> {
        let (p, s) = temp_store()?;
        let mails: Vec<Mail> = (0..7)
            .map(|i| Mail {
                id: format!("a:{i}"),
                account: "a".into(),
                // Two share a date: told apart by id.
                date: 1000 + (i / 2) as i64,
                ..Mail::default()
            })
            .collect();
        s.save_messages(&mails)?;
        let mut seen = Vec::new();
        let mut batches = 0;
        s.each_summary_batch("a", Folder::Inbox, 3, |batch| {
            assert!(batch.len() <= 3);
            batches += 1;
            seen.extend(batch.iter().map(|m| m.id.clone()));
            for m in &batch {
                s.forget_mail(&m.id)?;
            }
            Ok(())
        })?;
        assert_eq!(seen, (0..7).map(|i| format!("a:{i}")).collect::<Vec<_>>());
        assert_eq!(batches, 3);
        drop(s);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    #[test]
    fn distinct_words_find_what_the_text_does() {
        let text = "your parcel rb123 is on its way\nyour parcel  will arrive";
        let words = distinct_words(text);
        assert_eq!(words, "your parcel rb123 is on its way will arrive");
        for w in ["parcel", "rb1", "s", "way", "arrive", "ur"] {
            assert_eq!(words.contains(w), text.contains(w), "{w}");
        }
    }

    #[test]
    fn lists_are_kept_a_row_each_and_written_only_where_they_changed() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        // As a version that kept the list as one value left it.
        s.write().execute(
            "INSERT INTO preferences VALUES ('contacts@s1', ?1)",
            [r#"[{"uid":"a","name":"Ana"},{"uid":"b","name":"Bo"}]"#],
        )?;
        drop(s);
        let s = Store::open(&p)?;
        let rows = |s: &Store| -> Result<Vec<(String, i64, String)>> {
            let db = s.read();
            let mut q = db.prepare(
                "SELECT id, pos, data FROM records WHERE key='contacts@s1' ORDER BY pos",
            )?;
            Ok(q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<rusqlite::Result<_>>()?)
        };
        assert_eq!(rows(&s)?.len(), 2);
        let read = |s: &Store| -> serde_json::Value {
            serde_json::from_str(&s.preference("contacts@s1").unwrap()).unwrap()
        };
        assert_eq!(
            read(&s),
            serde_json::json!([{"uid":"a","name":"Ana"},{"uid":"b","name":"Bo"}])
        );
        // One card changed, one added at the front: Ana's row isn't written.
        let ana_before: String = s.read().query_row(
            "SELECT data FROM records WHERE key='contacts@s1' AND id='a'",
            [],
            |r| r.get(0),
        )?;
        s.set_preference(
            "contacts@s1",
            r#"[{"uid":"c","name":"Cy"},{"uid":"a","name":"Ana"},{"uid":"b","name":"Bob"}]"#,
        )?;
        assert_eq!(
            read(&s),
            serde_json::json!([{"uid":"c","name":"Cy"},{"uid":"a","name":"Ana"},{"uid":"b","name":"Bob"}])
        );
        let after = rows(&s)?;
        assert_eq!(after[1], ("a".into(), 1, ana_before));
        // Items with one UID (an event's occurrences) and none.
        s.set_preference("calendar_events", r#"[{"uid":"e"},{"uid":"e"},{"x":1}]"#)?;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&s.preference("calendar_events").unwrap())?,
            serde_json::json!([{"uid":"e"},{"uid":"e"},{"x":1}])
        );
        // A keyring: each key a row, the object read back whole.
        let ring = r#"{"public":["KEY-A","KEY-B"],"found":["fp1"],"verified":[]}"#;
        s.set_preference("openpgp:keys", ring)?;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&s.preference("openpgp:keys").unwrap())?,
            serde_json::json!({"public":["KEY-A","KEY-B"],"found":["fp1"]})
        );
        let keys: i64 = s.read().query_row(
            "SELECT COUNT(*) FROM records WHERE key='openpgp:keys'",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(keys, 3);
        s.remove_preference("openpgp:keys")?;
        // An empty list, and removing it.
        s.set_preference("contacts@s1", "[]")?;
        assert_eq!(s.preference("contacts@s1").as_deref(), Some("[]"));
        s.remove_preference("calendar_events")?;
        assert_eq!(s.preference("calendar_events"), None);
        let left: i64 = s
            .read()
            .query_row("SELECT COUNT(*) FROM records", [], |r| r.get(0))?;
        assert_eq!(left, 0);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    #[test]
    fn preferences_that_cannot_be_saved_say_why() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        s.set_preference("sidebar_tree", "newest")?;
        let ok = s.set_preference_soon("collapsed_accounts", "dark");
        assert!(s.preference_saved("collapsed_accounts", ok).is_ok());
        s.fail_preference_writes_for_test();
        let older = s.set_preference_soon("sidebar_tree", "oldest");
        let newer = s.set_preference_soon("sidebar_tree", "oldest");
        let e = s.preference_saved("sidebar_tree", newer).unwrap_err();
        assert!(
            format!("{e:#}").contains("Couldn't save this setting"),
            "{e:#}"
        );
        // Only the latest change of a key reports, so a failure shows once.
        assert!(s.preference_saved("sidebar_tree", older).is_ok());
        // The value saved before is what reads back.
        assert_eq!(s.preference("sidebar_tree").as_deref(), Some("newest"));
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    #[test]
    fn all_mail_lists_every_folder_once_without_drafts() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let mail = |id: &str, folder: Folder, remote: &str, message_id: &str, date: i64| Mail {
            id: id.into(),
            account: "a".into(),
            folder,
            remote_folder: remote.into(),
            message_id: message_id.into(),
            date,
            ..Mail::default()
        };
        s.save_messages(&[
            mail("a:INBOX:1:1", Folder::Inbox, "INBOX", "<1@x>", 5),
            mail("a:Sent:1:1", Folder::Sent, "Sent", "<2@x>", 4),
            mail("a:Trash:1:1", Folder::Trash, "Trash", "<3@x>", 3),
            mail("a:Projects:1:1", Folder::Other, "Projects", "<4@x>", 2),
            // The same message under another label is listed once.
            mail("a:All:1:1", Folder::Archive, "[Gmail]/All Mail", "<1@x>", 5),
            mail("a:Drafts:1:1", Folder::Drafts, "Drafts", "<5@x>", 6),
            Mail {
                account: "b".into(),
                ..mail("b:INBOX:1:1", Folder::Inbox, "INBOX", "<6@x>", 7)
            },
        ])?;
        let all = s.summaries("a", Folder::All)?;
        let ids: Vec<&str> = all.iter().map(|m| m.message_id.as_str()).collect();
        assert_eq!(ids, ["<1@x>", "<2@x>", "<3@x>", "<4@x>"]);
        // Each keeps its real place, so its actions apply where it is.
        assert_eq!(all[2].folder, Folder::Trash);
        assert_eq!(s.messages("a", Folder::All, 2)?.len(), 2);
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
    /// Background downloads leave out what they've read as far as they go:
    /// text read alone (`partial`) unless attachments download too, and
    /// mail listed with attachments where the text isn't read apart.
    #[test]
    fn missing_mail_is_what_the_prefetch_still_reads() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let mut ms = demo_mail();
        ms.truncate(3);
        for m in &mut ms {
            m.has_attachments = false;
            m.partial = false;
            m.body = crate::manage::model::OptText::NONE;
        }
        ms[0].partial = true;
        ms[0].body = "Text read alone".into();
        ms[1].has_attachments = true;
        s.save_messages(&ms)?;
        let ids = |prefetch| -> Result<Vec<String>> {
            let mut ids: Vec<String> = s
                .missing("demo", 1 << 20, 100, i64::MIN, prefetch)?
                .into_iter()
                .map(|m| m.id)
                .collect();
            ids.sort();
            Ok(ids)
        };
        let mut all: Vec<String> = ms.iter().map(|m| m.id.clone()).collect();
        all.sort();
        assert_eq!(ids(Prefetch::Whole)?, all);
        let mut text = vec![ms[1].id.clone(), ms[2].id.clone()];
        text.sort();
        assert_eq!(ids(Prefetch::Text)?, text);
        let counts = |prefetch| s.download_counts(1 << 20, &[("demo".into(), i64::MIN, prefetch)]);
        assert_eq!(counts(Prefetch::Whole)?, (3, 3));
        assert_eq!(counts(Prefetch::Text)?, (3, 2));
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }
    /// Each folder downloads as far as its policy says, others as their
    /// account does; what falls out of a trimmed range lets go of its
    /// source, starred mail and drafts aside.
    #[test]
    fn folders_policies_plan_downloads_and_trimming() -> Result<()> {
        use crate::manage::offline_policy::{FolderReach, Plan, Reach};
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let now = 1_000_000_000;
        let day = 86_400;
        let mail = |id: &str, folder: Folder, remote: &str, age: i64, starred: bool| Mail {
            id: id.into(),
            account: "demo".into(),
            folder,
            remote_folder: remote.into(),
            uid: 1,
            date: now - age * day,
            starred,
            size: 100,
            message_id: format!("<{id}@x>"),
            ..Mail::default()
        };
        let ms = vec![
            mail("in-new", Folder::Inbox, "INBOX", 1, false),
            mail("in-old", Folder::Inbox, "INBOX", 60, false),
            mail("in-old-star", Folder::Inbox, "INBOX", 60, true),
            mail("arch-old", Folder::Archive, "Archive", 400, false),
            mail("news-new", Folder::Other, "News", 1, false),
        ];
        s.save_messages(&ms)?;
        let news = Mailbox::Remote("News".into()).key();
        assert_eq!(ms[4].mailbox().key(), news);
        let whole = |since| {
            Some(Reach {
                since,
                prefetch: Prefetch::Whole,
            })
        };
        // The account keeps a month; Archive all of it; News nothing.
        let mut plan = Plan {
            default: whole(now - 30 * day),
            default_trim: false,
            folders: vec![
                FolderReach {
                    folder: "archive".into(),
                    reach: whole(i64::MIN),
                    trim: false,
                },
                FolderReach {
                    folder: news.clone(),
                    reach: None,
                    trim: false,
                },
            ],
        };
        let mut ids: Vec<String> = s
            .missing_planned("demo", 1 << 20, 100, &plan)?
            .into_iter()
            .map(|m| m.id)
            .collect();
        ids.sort();
        assert_eq!(ids, ["arch-old", "in-new"]);
        assert_eq!(
            s.download_counts_planned(1 << 20, &[("demo".into(), plan.clone())])?,
            (2, 2)
        );
        // Nothing downloads ahead of time: nothing is missing.
        let none = Plan::default();
        assert!(s.missing_planned("demo", 1 << 20, 100, &none)?.is_empty());
        assert_eq!(
            s.download_counts_planned(1 << 20, &[("demo".into(), none)])?,
            (0, 0)
        );

        // Everything downloaded, then the account's month kept to.
        for m in &ms {
            s.save_raw(&m.id, format!("Subject: {}\r\n\r\nbody", m.id).as_bytes())?;
        }
        assert_eq!(
            s.trim_sources("demo", &plan, true, 100)?,
            0,
            "nothing trims yet"
        );
        plan.default_trim = true;
        assert_eq!(s.trim_sources("demo", &plan, true, 100)?, 1);
        assert!(!s.has_raw("in-old")?, "out of range: let go");
        assert!(s.has_raw("in-old-star")?, "starred: kept");
        assert!(s.has_raw("arch-old")?, "its folder keeps everything");
        assert!(s.has_raw("in-new")? && s.has_raw("news-new")?);
        // Let go, it isn't wanted again.
        assert!(
            s.missing_planned("demo", 1 << 20, 100, &plan)?
                .iter()
                .all(|m| m.id != "in-old")
        );
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }
    #[test]
    fn cache_roundtrip_and_account_isolation() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        let mut ms = demo_mail();
        s.save_messages(&ms)?;
        assert_eq!(s.messages("demo", Folder::Inbox, 300)?.len(), 10);
        assert!(s.messages("other", Folder::Inbox, 300)?.is_empty());
        ms[0].unread = false;
        s.save_messages(&ms[..1])?;
        s.save_raw(&ms[0].id, b"raw")?;
        assert_eq!(s.raw(&ms[0].id)?, Some(b"raw".to_vec()));
        assert_eq!(s.messages("demo", Folder::Starred, 300)?.len(), 2);
        let everything = [("demo".to_owned(), i64::MIN, Prefetch::Whole)];
        assert_eq!(s.download_counts(1 << 20, &everything)?, (10, 9));
        assert_eq!(
            s.missing("demo", 1 << 20, 100, i64::MIN, Prefetch::Whole)?
                .len(),
            9
        );
        // Only mail inside an account's offline range downloads ahead.
        let newest = ms.iter().map(|m| m.date).max().unwrap();
        let recent = [("demo".to_owned(), newest, Prefetch::Whole)];
        assert!(s.download_counts(1 << 20, &recent)?.0 < 10);
        assert!(
            s.missing("demo", 1 << 20, 100, newest, Prefetch::Whole)?
                .len()
                < 9
        );
        assert_eq!(s.download_counts(1 << 20, &[])?, (0, 0));
        assert_eq!(s.unread_counts()?[&("demo".into(), "inbox".into())], 2);
        let mut other = ms[1].clone();
        other.id = "remote-1".into();
        other.folder = Folder::Other;
        other.remote_folder = "Projects/2026".into();
        s.save_messages(&[other])?;
        let remote = Mailbox::Remote("Projects/2026".into());
        assert_eq!(s.messages("demo", &remote, 300)?.len(), 1);
        assert_eq!(s.messages("demo", Folder::Inbox, 300)?.len(), 10);
        let folders = vec![RemoteFolder {
            name: "Projects/2026".into(),
            label: "2026".into(),
            depth: 1,
            nestable: true,
            subscribed: None,
        }];
        s.save_folders("demo", &folders)?;
        assert_eq!(s.folders("demo"), folders);
        s.reconcile("demo", Folder::Inbox, &[ms[0].id.clone()])?;
        assert_eq!(s.messages("demo", Folder::Inbox, 300)?.len(), 1);
        let d = Draft {
            id: "draft".into(),
            account: "demo".into(),
            body: "unsent".into(),
            ..Default::default()
        };
        s.save_draft(&d)?;
        assert_eq!(s.drafts("demo")?[0].body, "unsent");
        s.delete_draft("draft")?;
        let reading = crate::manage::reading::message_key("demo", "demo-0");
        let other_reading = crate::manage::reading::message_key("other", "demo-0");
        s.set_preference(&reading, "{}")?;
        s.set_preference(&other_reading, "{}")?;
        s.set_preference("reading_defaults", "{}")?;
        let charset = crate::manage::reading::charset_key("demo", "demo-0");
        s.set_preference(&charset, "koi8-r")?;
        s.remove_account("demo")?;
        assert!(s.preference(&reading).is_none());
        assert!(s.preference(&charset).is_none());
        assert!(s.preference(&other_reading).is_some());
        assert!(s.preference("reading_defaults").is_some());
        drop(s);
        std::fs::remove_dir_all(p)?;
        Ok(())
    }
}

/// A cached message's state as the server reports it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagUpdate {
    pub uid: u32,
    pub unread: bool,
    pub starred: bool,
    /// Its labels, when the server said (`None` leaves them as they were).
    pub labels: Option<Vec<String>>,
    pub answered: bool,
    pub forwarded: bool,
    pub mdn_sent: bool,
    /// Pinned to the top of its mailbox (`$Pinned`).
    pub pinned: bool,
}
/// A server mailbox as of its last synchronization: enough to ask only for
/// what changed since (new UIDs, CONDSTORE flag changes, removals).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MailboxState {
    pub validity: u32,
    pub uid_next: u32,
    pub exists: u32,
    #[serde(default)]
    pub modseq: Option<u64>,
    /// The account's sync window (days) these results used.
    pub days: u32,
    /// RFC 8474 §4.1: the mailbox's MAILBOXID, where the server has
    /// OBJECTID; how a rename made elsewhere is recognized.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mailbox_id: String,
}
/// Inputs validated before a mailbox snapshot is committed.
pub struct MailboxSnapshot<'a> {
    pub account: &'a str,
    pub mailbox: &'a Mailbox,
    pub remote: &'a str,
    pub validity: u32,
    pub ids: &'a [String],
    pub starred_only: bool,
}
/// What the full-text index takes of a message row (`data`): its subject,
/// the people on it, its whole text (or its preview where the text isn't
/// downloaded), and its attachments' text where it was read
/// (`message_attachment_text`).
const TEXT_COLUMNS: &str = "coalesce(json_extract(data,'$.subject'),''), coalesce(json_extract(data,'$.sender'),'')||' '||coalesce(json_extract(data,'$.from'),'')||' '||coalesce(json_extract(data,'$.to'),'')||' '||coalesce(json_extract(data,'$.cc'),''), coalesce((SELECT b.body FROM message_bodies b WHERE b.id=messages.id), json_extract(data,'$.snippet'), ''), coalesce((SELECT text FROM message_attachment_text a WHERE a.id=messages.id),'')";
/// The same, of a trigger's NEW row.
/// The most of a From, sender name, To or Cc read for telling who the
/// person corresponds with (`recent_senders`, `recent_recipients`): a
/// header longer than this lists more people than are counted anyway.
const ADDRESSING_CHARS: usize = 8_192;

/// The preference saying how far filling `first_heard` from the messages
/// already kept has come (the last message id done); none once done.
const FIRST_HEARD_FILL: &str = "first_heard_fill";

/// The statement adding senders to `first_heard` from `select` (rows of
/// account, address, date; `{address}` in it stands for the sender's
/// address in the row `row`), the earliest date kept.
fn heard_sql(row: &str, select: &str) -> String {
    format!(
        "INSERT INTO first_heard (account, address, date) {}
         ON CONFLICT(account, address) DO UPDATE SET date = min(date, excluded.date);",
        select.replace("{address}", &sender_address_sql(row))
    )
}

/// SQL for the address a message (the row `row`) is from: inside the
/// last `<…>` of its From, lowercase; empty where it has none.
fn sender_address_sql(row: &str) -> String {
    let from = format!("coalesce(json_extract({row}.data,'$.from'),'')");
    // After the last '<': the classic rtrim of every other character.
    let after = format!("substr({from}, length(rtrim({from}, replace({from}, '<', ''))) + 1)");
    format!(
        "lower(CASE WHEN instr({from}, '<') > 0 AND instr({after}, '>') > 1
           THEN substr({after}, 1, instr({after}, '>') - 1) ELSE '' END)"
    )
}

const TEXT_COLUMNS_NEW: &str = "coalesce(json_extract(NEW.data,'$.subject'),''), coalesce(json_extract(NEW.data,'$.sender'),'')||' '||coalesce(json_extract(NEW.data,'$.from'),'')||' '||coalesce(json_extract(NEW.data,'$.to'),'')||' '||coalesce(json_extract(NEW.data,'$.cc'),''), coalesce((SELECT b.body FROM message_bodies b WHERE b.id=NEW.id), json_extract(NEW.data,'$.snippet'), ''), coalesce((SELECT text FROM message_attachment_text a WHERE a.id=NEW.id),'')";

/// The preference that turns the system's search on (`system_search`).
pub const SYSTEM_SEARCH_PREFERENCE: &str = "system_search";
/// Set with it where the system's search is given copies of messages
/// (Spotlight, Windows Search), which the store then queues.
pub const SYSTEM_SEARCH_PUSH_PREFERENCE: &str = "system_search_push";
/// Whether messages are queued for the system's search, for the triggers
/// (word for word `SYSTEM_SEARCH_PUSH_PREFERENCE` set to "true").
const SYSTEM_SEARCH_ON: &str =
    "(SELECT value FROM preferences WHERE key='system_search_push')='true'";
/// The longest text of a message given to the system's search, in characters.
#[cfg_attr(target_os = "ios", allow(dead_code))]
const SYSTEM_SEARCH_TEXT: i64 = 32 * 1024;

/// What the system's search now has of a queued message: its id, its
/// place in the queue, and what it is listed as (account, name), if anything.
pub type SystemSearchDone = (String, i64, Option<(String, String)>);
/// A message as the system's search is given it (`Store::system_search_items`).
#[cfg_attr(target_os = "ios", allow(dead_code))]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SystemSearchMessage {
    pub account: String,
    /// Its mailbox's key (`Mailbox::key`).
    pub mailbox: String,
    pub date: i64,
    pub subject: String,
    pub from: String,
    pub sender: String,
    pub to: String,
    pub cc: String,
    /// Its text (or preview, when not downloaded), at most `SYSTEM_SEARCH_TEXT`.
    pub text: String,
    pub message_id: String,
}

/// A message as `SystemSearchMessage`, by id (?1), with at most ?2
/// characters of its text.
const SYSTEM_SEARCH_MESSAGE: &str = "SELECT account, folder, date,
   coalesce(json_extract(data,'$.subject'),''), coalesce(json_extract(data,'$.from'),''),
   coalesce(json_extract(data,'$.sender'),''), coalesce(json_extract(data,'$.to'),''),
   coalesce(json_extract(data,'$.cc'),''),
   substr(coalesce((SELECT b.body FROM message_bodies b WHERE b.id=messages.id), json_extract(data,'$.snippet'), ''), 1, ?2),
   coalesce(json_extract(data,'$.message_id'),'')
 FROM messages WHERE id=?1";

fn system_search_message(r: &rusqlite::Row<'_>) -> rusqlite::Result<SystemSearchMessage> {
    Ok(SystemSearchMessage {
        account: r.get(0)?,
        mailbox: r.get(1)?,
        date: r.get(2)?,
        subject: r.get(3)?,
        from: r.get(4)?,
        sender: r.get(5)?,
        to: r.get(6)?,
        cc: r.get(7)?,
        text: r.get(8)?,
        message_id: r.get(9)?,
    })
}

/// A message queued for the system's search: what it is now, and what
/// the system's search was given of it before.
#[cfg_attr(target_os = "ios", allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemSearchItem {
    pub id: String,
    /// Its place in the queue, for `Store::system_search_done`.
    pub queued: i64,
    /// The message now; `None` once it is gone.
    pub now: Option<SystemSearchMessage>,
    /// What it was listed as: its account and the name it was given.
    pub listed: Option<(String, String)>,
}

/// `DOWNLOADED`, of the row named `m`.
const DOWNLOADED_M: &str = "m.downloaded<>0";

/// Puts message `id` in the full-text index as it is now, in place of what
/// the index had of it.
fn index_text(tx: &rusqlite::Transaction<'_>, id: &str) -> Result<()> {
    let mut forget = tx.prepare_cached(
        "DELETE FROM message_text WHERE rowid=(SELECT rid FROM message_text_ids WHERE id=?1)",
    )?;
    forget.execute([id])?;
    let mut add = tx.prepare_cached(&format!(
        "INSERT INTO message_text(subject, people, body, attachments) SELECT {TEXT_COLUMNS} FROM messages WHERE id=?1"
    ))?;
    if add.execute([id])? == 0 {
        tx.execute("DELETE FROM message_text_ids WHERE id=?1", [id])?;
        return Ok(());
    }
    let mut link = tx.prepare_cached("INSERT OR REPLACE INTO message_text_ids VALUES (?1, ?2)")?;
    link.execute(params![id, tx.last_insert_rowid()])?;
    Ok(())
}

/// An FTS5 query for messages with every one of `words` and none of
/// `without`: each a phrase (quoted, so that nothing in it is taken as
/// FTS5's syntax), whose last word may be the start of one. None without
/// any word to look for: FTS5's NOT needs something to take away from.
fn fts_query(words: &[String], without: &[String]) -> Option<String> {
    let phrase = |w: &String| -> Option<String> {
        // Only what the tokenizer would keep counts: a phrase of nothing
        // but punctuation matches nothing, and `""*` is an error.
        w.chars()
            .any(char::is_alphanumeric)
            .then(|| format!("\"{}\"*", w.replace('"', "\"\"")))
    };
    let words: Vec<String> = words.iter().filter_map(phrase).collect();
    if words.is_empty() {
        return None;
    }
    let mut query = words.join(" AND ");
    for w in without.iter().filter_map(phrase) {
        query.push_str(" NOT ");
        query.push_str(&w);
    }
    Some(query)
}

/// A full-text query finding each of `words` (as `fts_query` does) in
/// one `column` of the index only.
fn fts_column_query(column: &str, words: &[String]) -> Option<String> {
    let words: Vec<String> = words
        .iter()
        .filter_map(|w| fts_query(std::slice::from_ref(w), &[]))
        .map(|phrase| format!("{column} : {phrase}"))
        .collect();
    (!words.is_empty()).then(|| words.join(" AND "))
}

/// Changes message `id`'s data where `change` says it changed something:
/// its JSON alone, read and written without its text and HTML (which stay
/// in `message_bodies`, neither joined nor written again). A message not
/// cached is passed over.
fn change_data(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    change: impl FnOnce(&mut Mail) -> bool,
) -> Result<()> {
    use rusqlite::OptionalExtension;
    let data: Option<String> = tx
        .prepare_cached("SELECT data FROM messages WHERE id=?1")?
        .query_row([id], |r| r.get(0))
        .optional()?;
    let Some(data) = data else {
        return Ok(());
    };
    let mut mail: Mail = serde_json::from_str(&data)?;
    if !change(&mut mail) {
        return Ok(());
    }
    tx.prepare_cached(
        "UPDATE messages SET data=json_remove(?2,'$.body','$.html') WHERE id=?1 AND data IS NOT json_remove(?2,'$.body','$.html')",
    )?
    .execute(params![id, mail.metadata_json()?])?;
    Ok(())
}

fn write_messages(tx: &rusqlite::Transaction<'_>, messages: &[Mail]) -> Result<()> {
    // Compiled once per connection, not once per message. The text and HTML
    // go to `message_bodies`, written only where they changed, and first
    // (see `Store::open`); the row's JSON is kept without them.
    let mut q = tx.prepare_cached("INSERT INTO messages(id,account,folder,date,data) VALUES (?1,?2,?3,?4,json_remove(?5,'$.body','$.html')) ON CONFLICT(id) DO UPDATE SET folder=excluded.folder,date=excluded.date,data=excluded.data WHERE folder IS NOT excluded.folder OR date IS NOT excluded.date OR data IS NOT excluded.data")?;
    let mut text = tx.prepare_cached("INSERT INTO message_bodies(id,body,html) VALUES (?1,?2,?3) ON CONFLICT(id) DO UPDATE SET body=excluded.body,html=excluded.html WHERE body IS NOT excluded.body OR html IS NOT excluded.html")?;
    let mut no_text = tx.prepare_cached("DELETE FROM message_bodies WHERE id=?1")?;
    for m in messages {
        if m.body.is_none() && m.html.is_none() {
            no_text.execute([&m.id])?;
        } else {
            text.execute(params![m.id, m.body, m.html])?;
        }
        q.execute(params![
            m.id,
            m.account,
            m.mailbox().key(),
            m.date,
            // Without the text, written above: `json_remove` still gives
            // the row SQLite's form of the JSON, as rows always had.
            m.metadata_json()?
        ])?;
    }
    Ok(())
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    use crate::sync::transport::parse_message;

    /// A message with a large, very compressible source, saved without it.
    fn big_source(store: &Store, a: &Account, i: usize) -> Result<(String, Vec<u8>)> {
        let mut raw =
            format!("Subject: Hi {i}\r\nList-Unsubscribe: <https://x/u>\r\n\r\n").into_bytes();
        raw.extend(b"The same paragraph, again and again. ".repeat(20_000));
        let id = format!("{}:{i}", a.id);
        let mut m = parse_message(&raw, a, &id, Folder::Inbox, "INBOX", i as u32)?;
        m.gmail_id = 100 + i as u64;
        m.list_unsubscribe.clear();
        store.save_messages(std::slice::from_ref(&m))?;
        Ok((id, raw))
    }
    /// Keeps ?2 in message ?1's `raw`, as builds from before compressed
    /// sources did.
    const KEEP_RAW: &str = "INSERT INTO message_sources (id, raw) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET raw=excluded.raw";
    fn columns(store: &Store, id: &str) -> Result<SourceColumnsRead> {
        Ok(store.read().query_row(
            "SELECT raw, source FROM message_sources WHERE id=?1",
            [id],
            |r| source_columns(r, 0),
        )?)
    }

    /// Sources are saved compressed in `source` and read back as
    /// downloaded. Ones kept in `raw` (by older builds, as downloaded, or
    /// by earlier builds of this change, compressed) still read, until the
    /// one-time pass moves them, giving the freed space back.
    #[test]
    fn sources_are_kept_compressed_and_read_back_whole() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-packed-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let a = Account::new(Provider::Gmail);
        let mut saved = Vec::new();
        for i in 0..6 {
            saved.push(big_source(&store, &a, i)?);
        }
        // Saved now: compressed, and read back as it was.
        let (id, raw) = &saved[0];
        store.save_raw(id, raw)?;
        let (kept, source) = columns(&store, id)?;
        assert!(kept.is_none());
        assert!(source.unwrap().len() < raw.len() / 10);
        assert_eq!(store.raw(id)?.as_ref(), Some(raw));
        assert_eq!(store.gmail_raw(&a.id, 100)?.as_ref(), Some(raw));
        // Kept in `raw` before: as downloaded, or compressed behind the
        // earlier marker. Both still read.
        for (i, (id, raw)) in saved.iter().enumerate().skip(1) {
            let kept = if i % 2 == 0 {
                [LEGACY_PACKED, &pack(raw)?].concat()
            } else {
                raw.clone()
            };
            store.write().execute(KEEP_RAW, params![id, kept])?;
        }
        for (id, raw) in &saved {
            assert_eq!(store.raw(id)?.as_ref(), Some(raw));
        }
        // Headers are read from every kind.
        assert_eq!(store.backfill_subscriptions()?, 6);
        store
            .write()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        let before = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        assert_eq!(store.pack_saved_sources()?, 5);
        for (id, raw) in &saved {
            let (kept, source) = columns(&store, id)?;
            assert!(kept.is_none() && source.is_some(), "moved into `source`");
            assert_eq!(store.raw(id)?.as_ref(), Some(raw));
        }
        let mode: i64 = store
            .read()
            .query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
        assert_eq!(mode, 2, "a new database frees pages as it goes");
        // The three kept as downloaded, some 740 KB each, are given back
        // but for their compressed copies (the text kept in `data` stays).
        let after = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        assert!(before - after > 2_000_000, "{before} -> {after}");
        assert_eq!(store.pack_saved_sources()?, 0, "once");
        assert!(!store.compact_on_quit()?, "nothing to rebuild");
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A database from before `message_sources` has its sources moved out
    /// of `messages` when opened: still read, counted as downloaded, and
    /// gone with their message or following its new id. Then changing a
    /// message's flags writes its small row, not its source again.
    #[test]
    fn sources_move_out_of_messages_and_flags_leave_them() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-sources-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path)?;
        let ms = demo_mail();
        {
            // As builds from before kept sources: in the message's row.
            let old = Connection::open(path.join("mail.sqlite3"))?;
            old.execute_batch(
                "PRAGMA journal_mode=WAL; CREATE TABLE messages (id TEXT PRIMARY KEY, account TEXT NOT NULL, folder TEXT NOT NULL, date INTEGER NOT NULL, data TEXT NOT NULL, raw BLOB, source BLOB);",
            )?;
            for (i, m) in ms.iter().take(3).enumerate() {
                let source = (i < 2)
                    .then(|| pack(format!("Subject: {i}\r\n\r\nbody").as_bytes()))
                    .transpose()?;
                old.execute(
                    "INSERT INTO messages VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)",
                    params![
                        m.id,
                        m.account,
                        m.mailbox().key(),
                        m.date,
                        serde_json::to_string(m)?,
                        source
                    ],
                )?;
            }
        }
        let store = Store::open(&path)?;
        let left: i64 = store.read().query_row(
            "SELECT COUNT(*) FROM messages WHERE raw IS NOT NULL OR source IS NOT NULL",
            [],
            |r| r.get(0),
        )?;
        assert_eq!(left, 0);
        assert_eq!(
            store.raw(&ms[0].id)?,
            Some(b"Subject: 0\r\n\r\nbody".to_vec())
        );
        assert!(store.has_raw(&ms[1].id)? && !store.has_raw(&ms[2].id)?);
        // The emptied columns go as the store closes, and opening again
        // neither needs nor adds them.
        drop_legacy_sources(&store.db.lock().unwrap())?;
        assert!(!has_column(&store.read(), "messages", "raw")?);
        assert!(!has_column(&store.read(), "messages", "source")?);
        drop(store);
        let store = Store::open(&path)?;
        assert!(!has_column(&store.read(), "messages", "raw")?);
        assert!(!has_column(&store.read(), "messages", "source")?);
        assert_eq!(
            store.raw(&ms[0].id)?,
            Some(b"Subject: 0\r\n\r\nbody".to_vec())
        );
        assert_eq!(store.downloaded_ids(&ms[0].account, "")?.len(), 2);
        // Renamed and deleted rows take their sources along.
        store
            .write()
            .execute("UPDATE messages SET id='renamed' WHERE id=?1", [&ms[1].id])?;
        assert!(store.has_raw("renamed")? && store.raw(&ms[1].id)?.is_none());
        store
            .write()
            .execute("DELETE FROM messages WHERE id='renamed'", [])?;
        let sources: i64 =
            store
                .read()
                .query_row("SELECT COUNT(*) FROM message_sources", [], |r| r.get(0))?;
        assert_eq!(sources, 1);
        // A large source, then its message marked read: the log grows by
        // pages of the row, not the source's megabytes.
        let big: Vec<u8> = (0..4_000_000u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
            .collect();
        store.save_raw(&ms[0].id, &big)?;
        store
            .write()
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        let wal = path.join("mail.sqlite3-wal");
        store.write().execute(
            "UPDATE messages SET data=json_set(data,'$.unread',json(CASE WHEN json_extract(data,'$.unread') THEN 'false' ELSE 'true' END)) WHERE id=?1",
            [&ms[0].id],
        )?;
        let grew = std::fs::metadata(&wal)?.len();
        assert!(grew < 1_000_000, "the log grew by {grew} bytes");
        assert_eq!(store.raw(&ms[0].id)?, Some(big));
        drop(store);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A damaged source is an error, not a shorter message; one inflating
    /// past the largest a download may be is damaged. Reading only the
    /// headers stops early and is no error.
    #[test]
    fn damaged_sources_are_errors_not_short_messages() -> Result<()> {
        assert!(unpack(None, Some(b"not deflate at all".to_vec())).is_err());
        let large = pack(&vec![b'a'; 4096])?;
        assert!(inflate(&large, 4095, true).is_err(), "past the limit");
        assert_eq!(inflate(&large, 4096, true)?.len(), 4096);
        assert_eq!(
            unpack_head(None, Some(large.clone()), 100)?.map(|h| h.len()),
            Some(100)
        );
        assert_eq!(
            unpack_head(Some(vec![b'b'; 300]), None, 100)?.map(|h| h.len()),
            Some(100)
        );
        let legacy = [LEGACY_PACKED, &large].concat();
        assert_eq!(unpack(Some(legacy), None)?.map(|s| s.len()), Some(4096));
        Ok(())
    }

    /// A database made before free pages were given back keeps the space
    /// compressed sources freed, until the rebuild at quitting gives it
    /// back and switches it to giving pages back as it goes. Not while
    /// another write holds the cache, and only once.
    #[test]
    fn an_older_database_is_compacted_once_at_quitting() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-compact-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path)?;
        // Made as earlier builds made it: without incremental vacuum.
        Connection::open(path.join("mail.sqlite3"))?.execute_batch(
            "PRAGMA journal_mode=WAL; CREATE TABLE messages (id TEXT PRIMARY KEY, account TEXT NOT NULL, folder TEXT NOT NULL, date INTEGER NOT NULL, data TEXT NOT NULL, raw BLOB);",
        )?;
        let store = Store::open(&path)?;
        let a = Account::new(Provider::Imap);
        for i in 0..30 {
            let (id, raw) = big_source(&store, &a, i)?;
            store.write().execute(KEEP_RAW, params![id, raw])?;
        }
        assert_eq!(store.pack_saved_sources()?, 30);
        // Read where the rebuild ran: a reader connection may still report
        // the database's mode as it found it.
        let pragma = |name: &str| -> Result<i64> { pragma_number(&store.db.lock().unwrap(), name) };
        assert_eq!(pragma("auto_vacuum")?, 0);
        let free = pragma("freelist_count")?;
        assert!(
            free * pragma("page_size")? > 16 * 1024 * 1024,
            "{free} pages free"
        );
        {
            let _writing = store.write();
            assert!(!store.compact_on_quit()?, "another write holds the cache");
        }
        let before = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        assert!(store.compact_on_quit()?);
        assert_eq!(pragma("auto_vacuum")?, 2);
        assert_eq!(pragma("freelist_count")?, 0);
        let after = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        // The pages the moved sources freed are given back (what's kept,
        // the text and its full-text index, stays).
        let freed = (free * pragma("page_size")?) as u64;
        assert!(
            before.saturating_sub(after) >= freed * 3 / 4,
            "{before} -> {after}, {freed} free"
        );
        assert!(!store.compact_on_quit()?, "once");
        assert_eq!(
            store.raw(&format!("{}:7", a.id))?.map(|s| s.len()),
            Some(big_source_len(7))
        );
        // Mail deleted later, in a database that gives pages back when
        // asked: they are given back at quitting too.
        let noise = |i: u32| -> Vec<u8> {
            let mut x = 0x9E37_79B9u32 ^ i;
            (0..1_000_000)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    x as u8
                })
                .collect()
        };
        for i in 0..30u32 {
            store.save_raw(&format!("{}:{i}", a.id), &noise(i))?;
        }
        store.write().execute("DELETE FROM messages", [])?;
        let before = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        assert!(store.compact_on_quit()?);
        assert_eq!(pragma("freelist_count")?, 0);
        let after = std::fs::metadata(path.join("mail.sqlite3"))?.len();
        assert!(after < before / 2, "{before} -> {after}");
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }
    fn big_source_len(i: usize) -> usize {
        format!("Subject: Hi {i}\r\nList-Unsubscribe: <https://x/u>\r\n\r\n").len() + 37 * 20_000
    }

    /// Saving what is already saved (each check's folder list and mailbox
    /// state) writes nothing to the disk; a change is still saved.
    #[test]
    fn unchanged_saves_write_nothing() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-noop-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let state = MailboxState {
            validity: 1,
            uid_next: 9,
            exists: 8,
            modseq: Some(3),
            days: 0,
            ..Default::default()
        };
        store.set_preference("folders:a", "[]")?;
        store.save_mailbox_state("a", "INBOX", Some(&state))?;
        let wal = path.join("mail.sqlite3-wal");
        let before = std::fs::metadata(&wal)?.len();
        for _ in 0..50 {
            store.set_preference("folders:a", "[]")?;
            store.save_mailbox_state("a", "INBOX", Some(&state))?;
        }
        assert_eq!(std::fs::metadata(&wal)?.len(), before, "nothing written");
        store.set_preference("folders:a", "[1]")?;
        let next = MailboxState {
            uid_next: 10,
            ..state
        };
        store.save_mailbox_state("a", "INBOX", Some(&next))?;
        assert_eq!(store.preference("folders:a").as_deref(), Some("[1]"));
        assert_eq!(
            store.mailbox_state("a", "INBOX")?.map(|s| s.uid_next),
            Some(10)
        );
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// The most frequent counts read their partial indexes, rather than
    /// every message's JSON: their WHERE must match the indexes' exactly.
    #[test]
    fn frequent_counts_use_their_indexes() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-plans-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let plan = |sql: &str| -> Result<String> {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
            let rows: Vec<String> = q
                .query_map([], |r| r.get(3))?
                .collect::<rusqlite::Result<_>>()?;
            Ok(rows.join("; "))
        };
        for (sql, index) in [
            ("SELECT account, folder, COUNT(*) FROM messages WHERE json_extract(data,'$.unread') GROUP BY account, folder", "unread"),
            ("SELECT data FROM messages WHERE account='a' AND json_extract(data,'$.list_unsubscribe') IS NOT NULL", "subscribed"),
            // Who the person corresponds with (`recent_senders`): a
            // folder's latest along the index, without sorting.
            ("SELECT data FROM messages WHERE account='a' AND folder='inbox' ORDER BY date DESC LIMIT 5", "mailbox"),
            (format!("SELECT COUNT(*), COALESCE(SUM({NOT_DOWNLOADED}),0) FROM messages WHERE account='a' AND date >= 0 AND json_extract(data,'$.size') <= 9").as_str(), "COVERING INDEX downloaded"),
            (format!("SELECT data FROM messages WHERE account='a' AND {NOT_DOWNLOADED} AND date >= 0 AND json_extract(data,'$.size') <= 9 ORDER BY date DESC, id DESC LIMIT 5").as_str(), "INDEX pending"),
        ] {
            let plan = plan(sql)?;
            let index = if index.contains("INDEX") { index.to_owned() } else { format!("INDEX {index}") };
            assert!(plan.contains(&index), "{sql}: {plan}");
        }
        // The queries themselves, as the store runs them, still answer.
        store.unread_counts()?;
        store.subscriptions(&["a".into()])?;
        store.recent_senders("a", Folder::Inbox, 5)?;
        store.recent_recipients("a", 5)?;
        let plan_sorted = plan(
            "SELECT data FROM messages WHERE account='a' AND folder='inbox' ORDER BY date DESC LIMIT 5",
        )?;
        assert!(!plan_sorted.contains("TEMP B-TREE"), "{plan_sorted}");
        for prefetch in [Prefetch::Whole, Prefetch::Text] {
            store.download_counts(9, &[("a".into(), 0, prefetch)])?;
            store.missing("a", 9, 5, 0, prefetch)?;
            let skipped = prefetch.skipped();
            let sql = format!(
                "SELECT data FROM messages WHERE account='a' AND {NOT_DOWNLOADED} AND date >= 0 AND json_extract(data,'$.size') <= 9 {skipped} ORDER BY date DESC, id DESC LIMIT 5"
            );
            assert!(plan(&sql)?.contains("INDEX pending"), "{sql}");
        }
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Mail downloaded without its List-Unsubscribe kept (Proton's, before)
    /// gets it from its saved source, for the accounts asked about only.
    #[test]
    fn subscriptions_are_found_in_saved_sources_of_the_accounts_asked() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-backfill-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let raw = b"From: News <news@shop.example>\r\nSubject: Sale\r\nList-Unsubscribe: <https://shop.example/u>\r\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n\r\nBody";
        let accounts = [
            Account::new(Provider::Proton),
            Account::new(Provider::Proton),
        ];
        for a in &accounts {
            let id = format!("{}:1", a.id);
            let mut m = parse_message(raw, a, &id, Folder::Inbox, "INBOX", 1)?;
            // As the download used to save it: without the header.
            m.list_unsubscribe.clear();
            m.one_click = false;
            store.save_messages(std::slice::from_ref(&m))?;
            store.save_raw(&id, raw)?;
        }
        assert!(store.subscriptions(&[accounts[0].id.clone()])?.is_empty());
        assert_eq!(
            store.backfill_subscriptions_in(&[accounts[0].id.clone()])?,
            1
        );
        let found = store.subscriptions(&[accounts[0].id.clone()])?;
        assert_eq!(found.len(), 1);
        assert!(found[0].one_click);
        assert!(
            store.subscriptions(&[accounts[1].id.clone()])?.is_empty(),
            "not asked about"
        );
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Lists are rebuilt only when what they show changed: saving mail as
    /// it already is (a check with no news) keeps the revision; new mail,
    /// a changed flag, a removal or a rolled-back write moves it on.
    /// Writes elsewhere (raw sources, preferences, another account's mail)
    /// don't.
    #[test]
    fn list_revision_follows_changes_to_listed_mail() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-revision-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let a = Account::new(Provider::Imap);
        let id = format!("{}:INBOX:1:7", a.id);
        let mail = parse_message(
            b"Subject: Hi\r\n\r\nBody",
            &a,
            &id,
            Folder::Inbox,
            "INBOX",
            7,
        )?;
        let other = Account::new(Provider::Imap);
        let other_id = format!("{}:INBOX:1:1", other.id);
        let other_mail = parse_message(
            b"Subject: Other\r\n\r\nBody",
            &other,
            &other_id,
            Folder::Inbox,
            "INBOX",
            1,
        )?;
        store.save_messages(std::slice::from_ref(&other_mail))?;
        let other_revision = store.list_revision(&other.id);
        assert!(other_revision > 0);
        let start = store.list_revision(&a.id);
        store.save_messages(std::slice::from_ref(&mail))?;
        let saved = store.list_revision(&a.id);
        assert!(saved > start, "new mail");
        assert_eq!(
            store.list_revision(&other.id),
            other_revision,
            "another account's mail"
        );
        store.save_messages(std::slice::from_ref(&mail))?;
        assert_eq!(store.list_revision(&a.id), saved, "the same mail again");
        store.save_raw(&id, b"Subject: Hi\r\n\r\nBody")?;
        store.set_preference("x", "y")?;
        assert_eq!(store.list_revision(&a.id), saved, "not what lists show");
        let read = Mail {
            unread: !mail.unread,
            ..mail.clone()
        };
        store.save_messages(std::slice::from_ref(&read))?;
        let flagged = store.list_revision(&a.id);
        assert!(flagged > saved, "a changed flag");
        assert_eq!(
            store.summaries(&a.id, Folder::Inbox)?[0].unread,
            read.unread
        );
        store.delete_ids(&a.id, std::slice::from_ref(&id))?;
        let deleted = store.list_revision(&a.id);
        assert!(deleted > flagged, "a removal");
        // A failed write may have changed rows before it rolled back.
        store.write().execute_batch("CREATE TRIGGER fail_insert AFTER INSERT ON messages BEGIN SELECT RAISE(ABORT,'fixture'); END;")?;
        assert!(store.save_messages(std::slice::from_ref(&mail)).is_err());
        assert!(store.list_revision(&a.id) > deleted, "a rolled-back write");
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    #[test]
    fn failed_snapshot_transaction_restores_removed_messages_and_raw_data() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-atomic-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let a = Account::new(Provider::Imap);
        let remote = "受信箱:Projects";
        let mailbox = Mailbox::Remote(remote.into());
        let old_id = format!("{}:{remote}:42:7", a.id);
        let old = parse_message(
            b"Subject: Old\r\n\r\nOld body",
            &a,
            &old_id,
            Folder::Other,
            remote,
            7,
        )?;
        store.save_download(&old, b"original raw")?;
        let id = format!("{}:{remote}:43:9", a.id);
        let next = parse_message(
            b"Subject: New\r\n\r\nNew body",
            &a,
            &id,
            Folder::Other,
            remote,
            9,
        )?;
        let ids = vec![id];
        let snapshot = MailboxSnapshot {
            account: &a.id,
            mailbox: &mailbox,
            remote,
            validity: 43,
            ids: &ids,
            starred_only: false,
        };
        store.db.lock().unwrap().execute_batch("CREATE TRIGGER fail_insert BEFORE INSERT ON messages BEGIN SELECT RAISE(ABORT,'fixture write failure'); END;")?;
        assert!(
            store
                .apply_snapshot(&snapshot, std::slice::from_ref(&next))
                .is_err()
        );
        assert_eq!(store.raw(&old_id)?.unwrap(), b"original raw");
        assert!(store.message(&old_id)?.is_some());
        store
            .db
            .lock()
            .unwrap()
            .execute_batch("DROP TRIGGER fail_insert;")?;
        store.apply_snapshot(&snapshot, &[next])?;
        assert!(store.message(&old_id)?.is_none());
        assert_eq!(store.messages(&a.id, mailbox, 300)?.len(), 1);
        drop(store);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }
    #[test]
    fn failed_raw_write_never_commits_a_pop3_download_identity() -> Result<()> {
        let path =
            std::env::temp_dir().join(format!("picacho-pop-atomic-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        let a = Account::new(Provider::Pop3);
        let mail = parse_message(
            b"Subject: Test\r\n\r\nbody",
            &a,
            "pop-id",
            Folder::Inbox,
            "INBOX",
            1,
        )?;
        store.db.lock().unwrap().execute_batch("CREATE TRIGGER fail_raw BEFORE INSERT ON message_sources BEGIN SELECT RAISE(ABORT,'fixture write failure'); END;")?;
        assert!(store.save_download(&mail, b"raw").is_err());
        assert!(store.message(&mail.id)?.is_none());
        drop(store);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }
}

#[cfg(test)]
mod first_heard_tests {
    use super::*;

    /// RFC 7293: when mail from a sender first came, kept as mail is saved,
    /// and filled once for a database from before.
    #[test]
    fn senders_are_known_from_their_first_mail() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("picacho-heard-{}", uuid::Uuid::new_v4()));
        let mail = |id: &str, folder: Folder, from: &str, date: i64| Mail {
            id: id.into(),
            account: "a".into(),
            folder,
            from: from.into(),
            date,
            ..Default::default()
        };
        {
            let store = Store::open(&dir)?;
            store.save_messages(&[
                mail("1", Folder::Inbox, "Ana <Ana@Example.com>", 300),
                mail("2", Folder::Inbox, "Ana <ana@example.com>", 200),
                mail("3", Folder::Archive, "\"Bo <boss>\" <bo@example.org>", 500),
                // Your own sent mail isn't hearing from anyone.
                mail("4", Folder::Sent, "Me <cy@example.net>", 100),
                // Without angle brackets, as the search before it.
                mail("5", Folder::Inbox, "dee@example.net", 100),
                mail("6", Folder::Inbox, "Undated <ed@example.net>", 0),
            ])?;
            assert_eq!(store.first_heard_from("a", "ANA@example.com")?, Some(200));
            assert_eq!(store.first_heard_from("a", "bo@example.org")?, Some(500));
            assert_eq!(store.first_heard_from("a", "cy@example.net")?, None);
            assert_eq!(store.first_heard_from("a", "dee@example.net")?, None);
            assert_eq!(store.first_heard_from("a", "ed@example.net")?, None);
            assert_eq!(store.first_heard_from("b", "ana@example.com")?, None);
            // Moved, or redated: still the earliest.
            store.save_messages(&[mail("3", Folder::Inbox, "Bo <bo@example.org>", 400)])?;
            assert_eq!(store.first_heard_from("a", "bo@example.org")?, Some(400));
            store.save_messages(&[mail("4", Folder::Inbox, "Me <cy@example.net>", 100)])?;
            assert_eq!(store.first_heard_from("a", "cy@example.net")?, Some(100));
            // Filled for a new store: nothing to do.
            assert_eq!(store.fill_first_heard(100)?, 6);
            assert_eq!(store.fill_first_heard(100)?, 0);
            // A database from before has none kept: filled a batch at a
            // time in the background, from where the last batch ended.
            store.flush();
            store.write().execute_batch(
                "DROP TRIGGER first_heard_insert; DROP TRIGGER first_heard_update; DROP TABLE first_heard;",
            )?;
        }
        let store = Store::open(&dir)?;
        assert_eq!(store.first_heard_from("a", "ana@example.com")?, None);
        let mut looked = 0;
        loop {
            let n = store.fill_first_heard(4)?;
            if n == 0 {
                break;
            }
            looked += n;
        }
        assert_eq!(looked, 6);
        assert_eq!(store.fill_first_heard(4)?, 0);
        assert_eq!(store.first_heard_from("a", "ana@example.com")?, Some(200));
        assert_eq!(store.first_heard_from("a", "bo@example.org")?, Some(400));
        store.remove_account("a")?;
        assert_eq!(store.first_heard_from("a", "ana@example.com")?, None);
        drop(store);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
