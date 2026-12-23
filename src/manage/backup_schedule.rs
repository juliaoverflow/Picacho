//! Backups made on their own, daily or weekly, always encrypted: a backup
//! of the settings and accounts (`backup`), or a full archive of the
//! profile (`profile_archive`), into a folder (on a phone: the app's
//! Documents on an iPhone or iPad, a folder chosen with Android's document
//! picker) or the cloud storage set up for large attachments (any of them,
//! in its folder's `Backups`), keeping the newest few.
//!
//! The passphrase they're sealed with is kept in the keychain (`SECRET`),
//! so they're made unattended; restoring one needs it typed. The schedule
//! and how it last went are this computer's (`backup::NOT_BACKED_UP`):
//! another computer restoring a backup sets up its own.
//!
//! The window and the background process each look now and then
//! (`start_if_due`); whichever finds one due makes it on a thread of its
//! own, so a long archive never holds up checking mail. The one making it
//! holds a lock file in the data directory (`Claim`), made new so only one
//! process can and kept fresh every minute, so the other leaves it be, and
//! takes over once it's gone quiet (a process that quit).
use super::profile_archive::{ArchiveOptions, ArchiveProgress, SEALED_EXTENSION};
use super::*;
use crate::manage::composing::{CloudKind, CloudStorage};
use std::sync::Mutex;

/// The schedule (`Schedule`, JSON).
pub const PREFERENCE: &str = "backup_schedule";
/// How the last backup went (`Status`, JSON).
pub const STATE: &str = "backup_schedule_state";
/// The keychain entry with the passphrase backups are sealed with.
pub const SECRET: &str = "backup-schedule";
/// A backup that failed is tried again after this long.
const RETRY: i64 = 60 * 60;
/// A backup is made this much before its time comes round, so one made
/// at a slightly different time each day doesn't skip a day.
const SLACK: i64 = 30 * 60;
/// How often the one making a backup says it still is, and how long
/// without a word before another may start.
const HEARTBEAT: std::time::Duration = std::time::Duration::from_secs(60);
const QUIET: i64 = 5 * 60;
/// The folder under the data directory a backup bound for the cloud is
/// written in before it's uploaded (sealed already).
const STAGING: &str = "backup-staging";

/// How often backups are made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frequency {
    #[default]
    Off,
    Daily,
    Weekly,
}

impl Frequency {
    pub const ALL: [Frequency; 3] = [Frequency::Off, Frequency::Daily, Frequency::Weekly];
    pub fn label(self) -> &'static str {
        match self {
            Frequency::Off => t!("manage-backup-schedule-off"),
            Frequency::Daily => t!("manage-backup-schedule-daily"),
            Frequency::Weekly => t!("manage-backup-schedule-weekly"),
        }
    }
    /// Seconds between backups; `None` when off.
    pub fn period(self) -> Option<i64> {
        match self {
            Frequency::Off => None,
            Frequency::Daily => Some(86_400),
            Frequency::Weekly => Some(7 * 86_400),
        }
    }
}

/// What each backup holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// The settings and accounts (`backup`).
    #[default]
    Settings,
    /// Everything: all mail, calendars, contacts, notes and the settings
    /// (`profile_archive`).
    Everything,
}

impl What {
    pub const ALL: [What; 2] = [What::Settings, What::Everything];
    pub fn label(self) -> &'static str {
        match self {
            What::Settings => t!("manage-backup-schedule-settings"),
            What::Everything => t!("manage-backup-schedule-everything"),
        }
    }
    /// What its files are named by, and their extension.
    fn prefix(self) -> &'static str {
        match self {
            What::Settings => "Picacho Backup ",
            What::Everything => "Picacho Archive ",
        }
    }
    fn extension(self) -> &'static str {
        match self {
            What::Settings => EXTENSION,
            What::Everything => SEALED_EXTENSION,
        }
    }
}

/// Where backups go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    /// A folder on this computer (or one it syncs, or a drive).
    #[default]
    Folder,
    /// The cloud storage set up for large attachments.
    Cloud,
}

/// The schedule, as Settings → Backup & Sync sets it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Schedule {
    pub frequency: Frequency,
    pub contents: What,
    pub destination: Destination,
    /// The folder, with `Destination::Folder`: a path, or on Android the
    /// document picker's URI (`is_document_folder`); empty for
    /// `default_folder`.
    pub folder: String,
    /// What the folder is shown as, where it isn't a path (Android's).
    pub folder_label: String,
    /// Puts the passwords, tokens and keys in each backup.
    pub credentials: bool,
    /// How many backups of the kind made are kept; 0 keeps them all.
    pub keep: u32,
    /// The shortcuts file and the themes folder (`ExtraFiles`), as the
    /// window knows them, for backups the background process makes.
    pub shortcuts: String,
    pub themes: String,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            frequency: Frequency::Off,
            contents: What::Settings,
            destination: Destination::Folder,
            folder: String::new(),
            folder_label: String::new(),
            credentials: false,
            keep: 7,
            shortcuts: String::new(),
            themes: String::new(),
        }
    }
}

impl Schedule {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    pub fn save(&self, store: &Store) -> Result<()> {
        store.set_preference(PREFERENCE, &serde_json::to_string(self)?)
    }
    fn files(&self) -> ExtraFiles {
        let path = |s: &str| Some(PathBuf::from(s)).filter(|p| p.is_absolute());
        ExtraFiles {
            shortcuts: path(&self.shortcuts),
            themes: path(&self.themes),
        }
    }
}

/// How the last backup went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    /// When the last backup was made (Unix seconds; 0: never).
    pub last_ok: i64,
    /// When one was last tried.
    pub last_try: i64,
    /// Why the last try failed; empty when it worked.
    pub error: String,
    /// The file last made, and where.
    pub last_name: String,
    pub last_place: String,
}

impl Status {
    pub fn load(store: &Store) -> Self {
        store
            .preference(STATE)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    fn save(&self, store: &Store) -> Result<()> {
        store.set_preference(STATE, &serde_json::to_string(self)?)
    }
}

/// Whether a passphrase for backups is in the keychain.
pub fn has_passphrase() -> bool {
    store::read_secret_text(SECRET)
        .ok()
        .flatten()
        .is_some_and(|p| !p.is_empty())
}

/// Keeps `passphrase` in the keychain for backups (none forgets it).
pub fn set_passphrase(passphrase: Option<&str>) -> Result<()> {
    match passphrase {
        Some(p) => {
            ensure!(
                p.chars().count() >= MIN_PASSPHRASE,
                t!("manage-backup-passphrase-too-short", min = MIN_PASSPHRASE)
            );
            store::write_secret_text(SECRET, p)
        }
        None => store::delete_secret(SECRET),
    }
}

/// Whether a backup is due at `now`.
pub fn due(schedule: &Schedule, status: &Status, now: i64) -> bool {
    let Some(period) = schedule.frequency.period() else {
        return false;
    };
    // The last try failed: tried again after a while, not at every look.
    if status.last_try > status.last_ok && now - status.last_try < RETRY {
        return false;
    }
    now - status.last_ok >= period - SLACK
}

/// A backup's file name: its kind and when it was made (in this
/// computer's time, so they sort by it).
pub fn file_name(contents: What, at: chrono::DateTime<chrono::Local>) -> String {
    format!(
        "{}{}.{}",
        contents.prefix(),
        at.format("%Y-%m-%d %H%M%S"),
        contents.extension()
    )
}

/// Whether `name` is the name of a backup of this kind Picacho made.
fn is_backup(name: &str, contents: What) -> bool {
    name.strip_prefix(contents.prefix())
        .and_then(|rest| rest.strip_suffix(&format!(".{}", contents.extension())))
        .is_some_and(|stamp| {
            chrono::NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d %H%M%S").is_ok()
        })
}

/// Of `names`, the backups of this kind beyond the newest `keep` (none
/// with 0): those to delete.
pub fn beyond(names: &[String], contents: What, keep: u32) -> Vec<String> {
    if keep == 0 {
        return Vec::new();
    }
    let mut ours: Vec<&String> = names.iter().filter(|n| is_backup(n, contents)).collect();
    ours.sort();
    ours.reverse();
    ours.into_iter().skip(keep as usize).cloned().collect()
}

/// Whether `name` is a backup's file left half-written (by a process that
/// quit while writing it).
fn is_leftover(name: &str) -> bool {
    let name = name.strip_prefix('.').unwrap_or(name);
    let Some(rest) = name
        .strip_prefix(What::Settings.prefix())
        .or_else(|| name.strip_prefix(What::Everything.prefix()))
    else {
        return false;
    };
    // Only a scheduled backup's: its time in its name, as `file_name`
    // writes it (not an archive saved by hand beside them).
    rest.ends_with(".partial")
        && rest.get(..17).is_some_and(|stamp| {
            chrono::NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d %H%M%S").is_ok()
        })
        && rest[17..].starts_with('.')
}

/// The cloud storage backups go to: the one set up for large attachments,
/// where this device can use it.
fn cloud_storage(store: &Store) -> Result<CloudStorage> {
    let storage = store
        .preference(crate::manage::composing::PREFERENCE)
        .and_then(|j| serde_json::from_str::<crate::manage::composing::ComposeOptions>(&j).ok())
        .map(|o| o.cloud)
        .unwrap_or_default();
    ensure!(storage.configured(), t!("manage-backup-schedule-no-cloud"));
    ensure!(
        cloud_keeps_backups(storage.kind),
        t!("manage-backup-schedule-cloud-unsupported")
    );
    Ok(storage)
}

/// Whether backups can go to storage of this kind from this device: every
/// kind set up keeps them (iCloud Drive only on Apple's systems).
pub fn cloud_keeps_backups(kind: CloudKind) -> bool {
    kind != CloudKind::None && kind.available_here()
}

/// The folder backups go in when none was chosen: on an iPhone or iPad,
/// the app's own Documents (Files › On My iPhone › Picacho › Backups);
/// elsewhere one has to be chosen.
pub fn default_folder() -> Option<PathBuf> {
    #[cfg(target_os = "ios")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|h| h.is_absolute())
            .map(|h| h.join("Documents").join("Backups"))
    }
    #[cfg(not(target_os = "ios"))]
    {
        None
    }
}

/// Whether `folder` names a folder chosen with Android's document picker
/// (a `content://` URI it gave lasting access to), not a path.
pub fn is_document_folder(folder: &str) -> bool {
    folder.trim().starts_with("content://")
}

/// The backup being made in this process (one at a time).
static MAKING: Mutex<bool> = Mutex::new(false);

/// The file in the data directory that says a backup is being made: made
/// new by the one making it (so only one process can), written again every
/// minute while it does, and removed when done. One left quiet longer than
/// `QUIET` is a process that quit, and is taken over.
const LOCK: &str = "backup-schedule.lock";

/// This process's claim on making the backup (`LOCK`), kept fresh while
/// held and given up when dropped.
struct Claim {
    path: PathBuf,
    stop: Arc<AtomicBool>,
}

/// Whether the lock at `path` has gone quiet (or can't be read).
fn quiet(path: &Path) -> bool {
    crate::sys::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_none_or(|age| age.as_secs() as i64 >= QUIET)
}

/// Whether some process (this one or another) is making a backup now.
pub fn making_anywhere(store: &Store) -> bool {
    making() || {
        let path = store.path.join(LOCK);
        path.exists() && !quiet(&path)
    }
}

impl Claim {
    /// Claims making the backup, unless another process is making one.
    fn take(dir: &Path) -> Option<Self> {
        let path = dir.join(LOCK);
        for _ in 0..2 {
            match crate::sys::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    use std::io::Write as _;
                    let _ = write!(file, "{}", std::process::id());
                    return Some(Self::hold(path));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if !quiet(&path) {
                        return None;
                    }
                    // Taken over: moved aside first, so of two processes
                    // finding it quiet at once only one moves it, and one
                    // moved fresh (just made by the other) is put back.
                    let aside = dir.join(format!("{LOCK}.{}", uuid::Uuid::new_v4().simple()));
                    if crate::sys::fs::rename(&path, &aside).is_err() {
                        return None;
                    }
                    if !quiet(&aside) {
                        let _ = crate::sys::fs::rename(&aside, &path);
                        return None;
                    }
                    let _ = crate::sys::fs::remove_file(&aside);
                }
                Err(_) => return None,
            }
        }
        None
    }

    /// Keeps the lock at `path` fresh, a minute at a time, until dropped.
    fn hold(path: PathBuf) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (thread_stop, thread_path) = (stop.clone(), path.clone());
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-backup-heartbeat".into())
            .spawn(move || {
                let step = std::time::Duration::from_millis(500);
                let mut waited = std::time::Duration::ZERO;
                while !thread_stop.load(Ordering::Relaxed) {
                    crate::sys::thread::sleep(step);
                    waited += step;
                    if waited >= HEARTBEAT && !thread_stop.load(Ordering::Relaxed) {
                        waited = std::time::Duration::ZERO;
                        let _ = crate::sys::fs::write(&thread_path, std::process::id().to_string());
                    }
                }
            });
        Self { path, stop }
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = crate::sys::fs::remove_file(&self.path);
    }
}

/// Whether this process is making a backup now.
pub fn making() -> bool {
    *MAKING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts a backup on a thread of its own where one is due and none is
/// being made (here or by another process). `cancel` stops it (the
/// process going away); `done` is told how it went. Returns whether one
/// started.
pub fn start_if_due(
    backend: Arc<Backend>,
    cancel: Arc<AtomicBool>,
    done: impl FnOnce(Result<Status>) + Send + 'static,
) -> bool {
    let schedule = Schedule::load(&backend.store);
    let status = Status::load(&backend.store);
    let now = chrono::Utc::now().timestamp();
    if !due(&schedule, &status, now) || cancel.load(Ordering::Relaxed) {
        return false;
    }
    start(backend, cancel, done)
}

/// Starts a backup now on a thread of its own (Back Up Now), unless one
/// is being made already. Returns whether it started.
pub fn start(
    backend: Arc<Backend>,
    cancel: Arc<AtomicBool>,
    done: impl FnOnce(Result<Status>) + Send + 'static,
) -> bool {
    let claim = {
        let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        if *making {
            return false;
        }
        let Some(claim) = Claim::take(&backend.store.path) else {
            return false;
        };
        *making = true;
        claim
    };
    let spawned = crate::sys::thread::Builder::new()
        .name("picacho-backup".into())
        .spawn(move || {
            let result = run(
                &backend,
                &cancel,
                || store::read_secret_text(SECRET),
                |storage| backend.cloud_sharer(storage, None),
            );
            drop(claim);
            *MAKING.lock().unwrap_or_else(|e| e.into_inner()) = false;
            done(result);
        });
    if spawned.is_err() {
        *MAKING.lock().unwrap_or_else(|e| e.into_inner()) = false;
        return false;
    }
    true
}

/// Makes a backup as scheduled now, noting how it went (`Status`). The
/// passphrase comes from `passphrase` (the keychain), and the cloud storage
/// from `cloud` (`Backend::cloud_sharer`): tests give their own.
fn run<'a>(
    backend: &'a Backend,
    cancel: &AtomicBool,
    passphrase: impl FnOnce() -> Result<Option<String>>,
    cloud: impl FnOnce(&CloudStorage) -> Result<Sharer<'a>>,
) -> Result<Status> {
    let schedule = Schedule::load(&backend.store);
    let now = chrono::Utc::now().timestamp();
    let made = make(backend, &schedule, cancel, passphrase, cloud);
    let mut status = Status::load(&backend.store);
    status.last_try = now;
    match &made {
        Ok((name, place)) => {
            status.last_ok = now;
            status.error.clear();
            status.last_name = name.clone();
            status.last_place = place.clone();
        }
        Err(e) => status.error = format!("{e:#}"),
    }
    status.save(&backend.store)?;
    made.map(|_| status)
}

use crate::manage::outgoing::Sharer;

/// Where a backup goes once written, and where the older ones are.
enum Place<'a> {
    /// A folder on this device: written there directly.
    Dir(PathBuf),
    /// A folder chosen with Android's document picker.
    #[cfg(target_os = "android")]
    Document(crate::android::SaveFolder),
    /// The cloud storage, in its folder's `Backups`.
    Cloud {
        sharer: Box<Sharer<'a>>,
        folder: Vec<String>,
    },
}

impl Place<'_> {
    /// Puts the backup written at `local` there as `name` (`Dir`'s are
    /// written in place).
    fn put(&self, local: &Path, name: &str) -> Result<()> {
        match self {
            Place::Dir(_) => Ok(()),
            #[cfg(target_os = "android")]
            Place::Document(folder) => {
                let document = folder.new_file(name)?;
                if let Err(e) = document.write_from(local) {
                    document.discard();
                    return Err(e);
                }
                Ok(())
            }
            Place::Cloud { sharer, folder } => sharer.put_backup(local, folder, name),
        }
    }
    fn list(&self) -> Result<Vec<String>> {
        match self {
            Place::Dir(dir) => Ok(crate::sys::fs::read_dir(dir)?
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()),
            #[cfg(target_os = "android")]
            Place::Document(folder) => Ok(folder.file_names()),
            Place::Cloud { sharer, folder } => sharer.list_backups(folder),
        }
    }
    fn delete(&self, name: &str) -> Result<()> {
        match self {
            Place::Dir(dir) => match crate::sys::fs::remove_file(dir.join(name)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
                _ => Ok(()),
            },
            #[cfg(target_os = "android")]
            Place::Document(folder) => {
                if let Some(document) = folder.existing_file(name) {
                    document.discard();
                }
                Ok(())
            }
            Place::Cloud { sharer, folder } => sharer.remove_backup(folder, name),
        }
    }
    /// Deletes the backups of this kind beyond the newest `keep`.
    fn prune(&self, contents: What, keep: u32) {
        match self.list() {
            Ok(names) => {
                for old in beyond(&names, contents, keep) {
                    if let Err(e) = self.delete(&old) {
                        eprintln!("Picacho: couldn't remove an old backup ({old}): {e:#}");
                    }
                }
            }
            Err(e) => eprintln!("Picacho: couldn't list the backups kept: {e:#}"),
        }
    }
}

/// Makes the backup: returns its name and where it went.
fn make<'a>(
    backend: &'a Backend,
    schedule: &Schedule,
    cancel: &AtomicBool,
    passphrase: impl FnOnce() -> Result<Option<String>>,
    cloud: impl FnOnce(&CloudStorage) -> Result<Sharer<'a>>,
) -> Result<(String, String)> {
    let passphrase = Zeroizing::new(
        passphrase()?
            .filter(|p| !p.is_empty())
            .with_context(|| t!("manage-backup-schedule-needs-passphrase"))?,
    );
    let name = file_name(schedule.contents, chrono::Local::now());
    let stopped = || -> Result<()> {
        ensure!(
            !cancel.load(Ordering::Relaxed),
            t!("manage-archive-the-export-was-stopped")
        );
        Ok(())
    };
    let write = |path: &Path| -> Result<()> {
        let files = schedule.files();
        match schedule.contents {
            What::Settings => {
                stopped()?;
                backend
                    .export_backup(
                        path,
                        &ExportOptions {
                            passphrase: Some(passphrase.clone()),
                            credentials: schedule.credentials,
                        },
                        &files,
                    )
                    .map(drop)
            }
            What::Everything => backend
                .export_archive(
                    path,
                    &ArchiveOptions {
                        passphrase: Some(passphrase.clone()),
                        credentials: schedule.credentials,
                    },
                    &files,
                    &ArchiveProgress::default(),
                    cancel,
                )
                .map(drop),
        }
    };
    // A folder on this device is written in directly.
    let folder = schedule.folder.trim();
    if schedule.destination == Destination::Folder && !is_document_folder(folder) {
        let dir = if folder.is_empty() {
            default_folder()
        } else {
            Some(PathBuf::from(folder))
        }
        .filter(|d| d.is_absolute())
        .with_context(|| t!("manage-backup-schedule-choose-folder"))?;
        crate::sys::fs::create_dir_all(&dir)
            .with_context(|| t!("manage-backup-schedule-folder-unwritable"))?;
        remove_leftovers(&dir);
        write(&dir.join(&name))?;
        let place = Place::Dir(dir.clone());
        place.prune(schedule.contents, schedule.keep);
        return Ok((name, dir.display().to_string()));
    }
    // Elsewhere: written (sealed) in the data directory first, then put
    // there and removed here.
    let storage = match schedule.destination {
        Destination::Cloud => Some(cloud_storage(&backend.store)?),
        Destination::Folder => None,
    };
    let staging = backend.store.path.join(STAGING);
    crate::manage::paths::create_private(&staging)?;
    // Any backup left here by a process that quit before it was put where
    // it goes is gone: a new one is made.
    if let Ok(entries) = crate::sys::fs::read_dir(&staging) {
        for e in entries.flatten() {
            let _ = crate::sys::fs::remove_file(e.path());
        }
    }
    let local = staging.join(&name);
    let done = (|| -> Result<String> {
        write(&local)?;
        stopped()?;
        // Signed in to only now: a long archive may outlast a token.
        let (place, shown) = match &storage {
            Some(storage) => {
                let shown = storage.host_label(|id| {
                    backend
                        .store
                        .accounts()
                        .ok()?
                        .into_iter()
                        .find(|a| a.id == id)
                        .map(|a| a.email)
                });
                (
                    Place::Cloud {
                        sharer: Box::new(cloud(storage)?),
                        folder: crate::manage::cloud::backup_folder(&storage.folder),
                    },
                    shown,
                )
            }
            None => document_place(schedule)?,
        };
        place.put(&local, &name)?;
        place.prune(schedule.contents, schedule.keep);
        Ok(shown)
    })();
    let _ = crate::sys::fs::remove_file(&local);
    done.map(|shown| (name, shown))
}

/// The Android folder the schedule names, and how it's shown.
#[cfg(target_os = "android")]
fn document_place(schedule: &Schedule) -> Result<(Place<'static>, String)> {
    let folder = crate::android::SaveFolder::from_uri(schedule.folder.trim());
    let shown = if schedule.folder_label.trim().is_empty() {
        folder.name().unwrap_or_default()
    } else {
        schedule.folder_label.clone()
    };
    Ok((Place::Document(folder), shown))
}

/// A document folder can only be chosen on Android.
#[cfg(not(target_os = "android"))]
fn document_place(_: &Schedule) -> Result<(Place<'static>, String)> {
    bail!(t!("manage-backup-schedule-choose-folder"))
}

/// Removes backups' files left half-written in `dir`.
fn remove_leftovers(dir: &Path) {
    let Ok(entries) = crate::sys::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        if e.file_name().to_str().is_some_and(is_leftover)
            && e.file_type().is_ok_and(|t| t.is_file())
        {
            let _ = crate::sys::fs::remove_file(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backups_fall_due_on_their_schedule() {
        let mut s = Schedule::default();
        let day = 86_400;
        let mut status = Status::default();
        assert!(!due(&s, &status, 10 * day), "off");
        s.frequency = Frequency::Daily;
        assert!(due(&s, &status, 10 * day), "never made");
        status.last_ok = 10 * day;
        status.last_try = 10 * day;
        assert!(!due(&s, &status, 10 * day + 3600));
        assert!(due(&s, &status, 11 * day - 60), "a little early is on time");
        s.frequency = Frequency::Weekly;
        assert!(!due(&s, &status, 12 * day));
        assert!(due(&s, &status, 17 * day));
        // Failed: tried again an hour later, not at every look.
        status.last_try = 17 * day;
        assert!(!due(&s, &status, 17 * day + 60));
        assert!(due(&s, &status, 17 * day + RETRY));
    }

    #[test]
    fn only_picachos_own_backups_beyond_those_kept_are_removed() {
        use chrono::TimeZone as _;
        let at = |d: u32| {
            chrono::Local
                .with_ymd_and_hms(2026, 3, d, 9, 30, 0)
                .unwrap()
        };
        let name = file_name(What::Settings, at(4));
        assert_eq!(name, "Picacho Backup 2026-03-04 093000.picacho-backup");
        let mut names: Vec<String> = (1..=5).map(|d| file_name(What::Settings, at(d))).collect();
        names.push(file_name(What::Everything, at(1)));
        names.push("Picacho Backup mine.picacho-backup".into());
        names.push("notes.txt".into());
        assert_eq!(
            beyond(&names, What::Settings, 3),
            [
                file_name(What::Settings, at(2)),
                file_name(What::Settings, at(1))
            ]
        );
        assert!(beyond(&names, What::Settings, 0).is_empty());
        assert!(beyond(&names, What::Everything, 1).is_empty());
        assert!(is_leftover(
            ".Picacho Backup 2026-03-04 093000.picacho-backup.ab12.partial"
        ));
        assert!(is_leftover(
            "Picacho Archive 2026-03-04 093000.ab12.partial"
        ));
        assert!(!is_leftover("Thesis.ab12.partial"));
        assert!(
            !is_leftover("Picacho Archive 2026-03-04.ab12.partial"),
            "saved by hand"
        );
    }

    /// A scheduled backup goes in its folder sealed, says how it went, and
    /// keeps only the newest.
    #[test]
    fn a_scheduled_backup_is_made_into_its_folder() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-schedule-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path.join("data"))?));
        b.store.set_preference("theme", "dark")?;
        let folder = path.join("backups");
        crate::sys::fs::create_dir_all(&folder)?;
        crate::sys::fs::write(
            folder.join("Picacho Backup 2000-01-01 000000.picacho-backup"),
            "old",
        )?;
        crate::sys::fs::write(
            folder.join("Picacho Backup 2000-01-01 000000.picacho-backup.1.partial"),
            "x",
        )?;
        crate::sys::fs::write(folder.join("mine.txt"), "kept")?;
        let schedule = Schedule {
            frequency: Frequency::Daily,
            folder: folder.display().to_string(),
            keep: 1,
            ..Schedule::default()
        };
        schedule.save(&b.store)?;
        let stop = AtomicBool::new(false);
        // No passphrase: nothing is made, and why is kept.
        assert!(run(&b, &stop, || Ok(None), no_cloud).is_err());
        let status = Status::load(&b.store);
        assert_eq!(status.last_ok, 0);
        assert_eq!(status.error, t!("manage-backup-schedule-needs-passphrase"));
        assert!(!due(&schedule, &status, status.last_try + 60));

        let status = run(&b, &stop, || Ok(Some("correct horse".into())), no_cloud)?;
        assert!(status.error.is_empty());
        assert_eq!(status.last_ok, status.last_try);
        let mut names: Vec<String> = crate::sys::fs::read_dir(&folder)?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, [status.last_name.clone(), "mine.txt".into()]);
        let bytes = crate::sys::fs::read(folder.join(&status.last_name))?;
        assert!(is_sealed(&bytes)?);
        let contents = read(&bytes, Some("correct horse"))?;
        assert_eq!(
            contents.settings.get("theme").map(String::as_str),
            Some("dark")
        );
        assert!(!due(&schedule, &status, status.last_ok + 60));
        // The schedule itself isn't in backups.
        assert!(
            !contents
                .preferences
                .keys()
                .any(|k| k.starts_with("backup_schedule"))
        );
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }

    fn no_cloud<'a>(_: &CloudStorage) -> Result<Sharer<'a>> {
        bail!("no cloud in this test")
    }

    /// Only one backup is made at a time, across processes: the lock is
    /// made new, kept while held, and one gone quiet is taken over.
    #[test]
    fn one_backup_at_a_time() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-lock-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let first = Claim::take(&dir).expect("free");
        assert!(Claim::take(&dir).is_none(), "held");
        drop(first);
        assert!(!dir.join(LOCK).exists());
        // Left by a process that quit long ago: taken over.
        crate::sys::fs::write(dir.join(LOCK), "1")?;
        let old = web_time::SystemTime::now() - std::time::Duration::from_secs(QUIET as u64 + 60);
        crate::sys::fs::File::options()
            .write(true)
            .open(dir.join(LOCK))?
            .set_modified(old)?;
        let taken = Claim::take(&dir).expect("quiet lock taken over");
        assert!(Claim::take(&dir).is_none());
        drop(taken);
        assert_eq!(
            crate::sys::fs::read_dir(&dir)?.count(),
            0,
            "nothing left aside"
        );
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    /// A scheduled backup bound for the cloud is written sealed, uploaded
    /// into the storage's `Backups` folder, older ones there deleted beyond
    /// those kept, and nothing is left behind here.
    #[test]
    fn a_scheduled_backup_goes_to_the_cloud() -> Result<()> {
        use crate::manage::composing::{ComposeOptions, PREFERENCE as COMPOSE};
        let path = crate::sys::temp_dir().join(format!("picacho-cloud-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path.join("data"))?));
        // A bucket holding two older backups, someone's file, and what's
        // put in it.
        let objects = Arc::new(Mutex::new(vec![
            "Mail/Backups/Picacho Backup 2000-01-01 000000.picacho-backup".to_owned(),
            "Mail/Backups/Picacho Backup 2000-01-02 000000.picacho-backup".to_owned(),
            "Mail/Backups/notes.txt".to_owned(),
        ]));
        let kept = objects.clone();
        let (base, seen) = crate::manage::outgoing::test_server(move |method, path, _| {
            let key = |p: &str| {
                percent_encoding::percent_decode_str(p.trim_start_matches("/bucket/"))
                    .decode_utf8_lossy()
                    .into_owned()
            };
            match method {
                "PUT" => {
                    kept.lock().unwrap().push(key(path));
                    ("200 OK".into(), "ETag: \"e\"\r\n".into(), String::new())
                }
                "DELETE" => {
                    let gone = key(path);
                    kept.lock().unwrap().retain(|k| *k != gone);
                    ("204 No Content".into(), String::new(), String::new())
                }
                _ => {
                    let listed: String = kept
                        .lock()
                        .unwrap()
                        .iter()
                        .map(|k| format!("<Contents><Key>{k}</Key></Contents>"))
                        .collect();
                    (
                        "200 OK".into(),
                        String::new(),
                        format!(
                            "<ListBucketResult><IsTruncated>false</IsTruncated>{listed}</ListBucketResult>"
                        ),
                    )
                }
            }
        });
        let storage = CloudStorage {
            kind: CloudKind::S3,
            url: base.clone(),
            user: "AKIDEXAMPLE".into(),
            bucket: "bucket".into(),
            folder: "Mail".into(),
            ..CloudStorage::default()
        };
        let options = ComposeOptions {
            cloud: storage.clone(),
            ..ComposeOptions::default()
        };
        b.store
            .set_preference(COMPOSE, &serde_json::to_string(&options)?)?;
        Schedule {
            frequency: Frequency::Weekly,
            destination: Destination::Cloud,
            keep: 2,
            ..Schedule::default()
        }
        .save(&b.store)?;
        let stop = AtomicBool::new(false);
        let status = run(
            &b,
            &stop,
            || Ok(Some("correct horse".into())),
            |s| {
                Ok(Sharer::S3(crate::manage::cloud::s3::S3::new(
                    s,
                    "secret",
                    native_tls::TlsConnector::new()?,
                )?))
            },
        )?;
        assert!(status.error.is_empty(), "{}", status.error);
        let mut left = objects.lock().unwrap().clone();
        left.sort();
        assert_eq!(
            left,
            [
                "Mail/Backups/Picacho Backup 2000-01-02 000000.picacho-backup".to_owned(),
                format!("Mail/Backups/{}", status.last_name),
                "Mail/Backups/notes.txt".to_owned(),
            ]
        );
        let seen = seen.lock().unwrap().clone();
        assert!(seen.iter().any(|r| r.starts_with("PUT ")), "{seen:?}");
        // The copy written here first is gone.
        let staging = b.store.path.join(STAGING);
        assert_eq!(crate::sys::fs::read_dir(&staging)?.count(), 0);
        drop(b);
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }
}
