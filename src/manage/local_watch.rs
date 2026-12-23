//! Watching Local Folders' tree for what other apps change in it: mbsync,
//! isync or offlineimap syncing a Maildir tree chosen as Local Folders'
//! location, mutt or notmuch marking mail, a file manager moving folders.
//!
//! On desktops and Android the system says when anything in the tree
//! changes (inotify, FSEvents, ReadDirectoryChangesW through `notify`,
//! never following links); a change is noted, and taken (`TreeWatch::take_settled`) once
//! the tree has been quiet for `QUIET` (a sync writes many files at once),
//! or `MOST_WAIT` after the first change however busy it stays. Changes in
//! Maildir's `tmp` (deliveries not yet finished) and to hidden files (sync
//! tools' state) are passed over.
//!
//! The system's watching can be unavailable (too many directories for its
//! limits, a network disk, iOS, where `notify` isn't used) or can miss
//! changes (network disks again): `TreeWatch::poll` compares the tree's
//! directories' times (`local_folders::tree_stamp`) with the last look, a
//! bounded walk, which the window runs every `POLL_EVERY` (`POLL_ALONE`
//! without the system's watching), off its thread.
//!
//! What a change leads to is the window's: it reads the folders again
//! (`MailApp::local_watch_tick`), and the index (`Store::local_index`)
//! re-reads only files whose size or time changed.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use web_time::Instant;

/// How long the tree stays unchanged before a change is taken.
pub const QUIET: Duration = Duration::from_millis(1500);
/// How long after the first change it's taken, however busy the tree stays.
pub const MOST_WAIT: Duration = Duration::from_secs(10);
/// How often the tree's directories are compared while the system watches
/// too (it may miss changes on network disks).
pub const POLL_EVERY: Duration = Duration::from_secs(60);
/// How often they're compared without the system's watching.
pub const POLL_ALONE: Duration = Duration::from_secs(5);
/// A poll is run at most once in this many times the last one took, so a
/// tree of thousands of folders isn't walked over and over.
const POLL_SHARE: u32 = 20;

/// Hidden names in a tree that are never mail folders: sync tools' state
/// (mbsync's `.mbsyncstate*`, `.uidvalidity`, isync's map), Dovecot's
/// index files, notmuch's database, version control, Picacho's marker.
const NOT_FOLDERS: &[&str] = &[
    ".mbsyncstate",
    ".uidvalidity",
    ".isyncuidmap",
    ".dovecot",
    ".subscriptions",
    ".notmuch",
    ".git",
    ".picacho-local-folders",
    ".offlineimap",
];

/// Whether a change at `path` (inside the tree at `root`) may change what
/// Local Folders lists, whatever the layout: not in a `tmp` directory (a
/// delivery still being written), nor sync tools' state and other hidden
/// files (`NOT_FOLDERS`, and any hidden file but a folder at the top,
/// which in a Maildir++ tree is how folders are named), nor anything
/// inside them.
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub fn relevant(root: &Path, path: &Path) -> bool {
    let inside = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<String> = inside
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    for (i, name) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        // A hidden name is a Maildir++ folder only at the top; deeper down
        // it's another app's file or directory.
        if name.starts_with('.') && (i > 0 || NOT_FOLDERS.iter().any(|n| name.starts_with(n))) {
            return false;
        }
        // `tmp` as a Maildir's (with something inside it), not a folder's
        // name: names are checked never to be `tmp` (`check_name`).
        if name == "tmp" && !last {
            return false;
        }
    }
    true
}

/// Changes noted, and when.
#[derive(Debug)]
struct Noted {
    since: Instant,
    pending: AtomicBool,
    /// When the first and the last change were noted, in milliseconds
    /// after `since`.
    first: AtomicU64,
    last: AtomicU64,
}

impl Noted {
    fn new() -> Self {
        Self {
            since: Instant::now(),
            pending: AtomicBool::new(false),
            first: AtomicU64::new(0),
            last: AtomicU64::new(0),
        }
    }
    fn millis(&self, at: Instant) -> u64 {
        u64::try_from(at.saturating_duration_since(self.since).as_millis()).unwrap_or(u64::MAX)
    }
    fn note(&self, at: Instant) {
        let now = self.millis(at);
        self.last.store(now, Ordering::SeqCst);
        if !self.pending.swap(true, Ordering::SeqCst) {
            self.first.store(now, Ordering::SeqCst);
        }
    }
    fn take_settled(&self, at: Instant) -> bool {
        if !self.pending.load(Ordering::SeqCst) {
            return false;
        }
        let now = self.millis(at);
        let quiet =
            now.saturating_sub(self.last.load(Ordering::SeqCst)) >= QUIET.as_millis() as u64;
        let waited =
            now.saturating_sub(self.first.load(Ordering::SeqCst)) >= MOST_WAIT.as_millis() as u64;
        (quiet || waited) && self.pending.swap(false, Ordering::SeqCst)
    }
}

/// The system's watching of the tree, where there is any.
#[cfg(not(target_os = "ios"))]
type Native = notify::RecommendedWatcher;
#[cfg(target_os = "ios")]
type Native = ();

/// One tree watched.
pub struct TreeWatch {
    root: PathBuf,
    noted: std::sync::Arc<Noted>,
    /// Kept for as long as the watch: dropped, the system stops watching.
    native: Option<Native>,
    /// The tree's last digest (`tree_stamp`), once polled.
    stamp: Mutex<Option<u64>>,
    /// How long the last poll took, in milliseconds.
    took: AtomicU64,
}

impl std::fmt::Debug for TreeWatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeWatch")
            .field("root", &self.root)
            .field("native", &self.native.is_some())
            .finish()
    }
}

impl TreeWatch {
    /// Starts watching the tree at `root`: by the system where it can,
    /// and in any case with a first digest to poll against. Blocking (the
    /// system's watching walks the tree): call it off the window's thread.
    pub fn start(root: &Path) -> Self {
        let noted = std::sync::Arc::new(Noted::new());
        let native = native(root, noted.clone());
        let watch = Self {
            root: root.to_path_buf(),
            noted,
            native,
            stamp: Mutex::new(None),
            took: AtomicU64::new(0),
        };
        watch.poll();
        watch
    }

    /// The tree watched.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether the system tells of changes (else only polling sees them).
    pub fn native(&self) -> bool {
        self.native.is_some()
    }

    /// How often `poll` is worth running: `POLL_EVERY` while the system
    /// watches too, else `POLL_ALONE`; and never more often than
    /// `POLL_SHARE` times what the last poll took.
    pub fn poll_every(&self) -> Duration {
        let base = if self.native() {
            POLL_EVERY
        } else {
            POLL_ALONE
        };
        let took = Duration::from_millis(self.took.load(Ordering::Relaxed));
        base.max(took.saturating_mul(POLL_SHARE))
    }

    /// Notes a change now.
    pub fn note(&self) {
        self.noted.note(Instant::now());
    }

    /// Whether a change was noted and the tree has settled since (`QUIET`,
    /// or `MOST_WAIT` after the first): true once per such change.
    pub fn take_settled(&self) -> bool {
        self.noted.take_settled(Instant::now())
    }

    /// Whether a change was noted and not yet taken.
    #[cfg(test)]
    pub fn pending(&self) -> bool {
        self.noted.pending.load(Ordering::SeqCst)
    }

    /// Forgets changes noted so far: the folders are being read again
    /// anyway (Picacho's own changes, the page opening).
    pub fn forget(&self) {
        self.noted.pending.store(false, Ordering::SeqCst);
    }

    /// Compares the tree's digest with the last one, noting a change when
    /// they differ. Returns whether it changed. Blocking (a walk of the
    /// tree's directories, `tree_stamp`): off the window's thread.
    pub fn poll(&self) -> bool {
        let started = Instant::now();
        let now = super::backend::local_folders::tree_stamp(&self.root);
        self.took.store(
            u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
        let mut stamp = self.stamp.lock().unwrap_or_else(|e| e.into_inner());
        let changed = stamp.is_some_and(|before| before != now);
        *stamp = Some(now);
        drop(stamp);
        if changed {
            self.note();
        }
        changed
    }
}

/// The system's watching of `root`, telling `noted` of relevant changes;
/// `None` where it can't watch it.
#[cfg(not(target_os = "ios"))]
fn native(root: &Path, noted: std::sync::Arc<Noted>) -> Option<Native> {
    use notify::{EventKind, RecursiveMode, Watcher as _};
    let within = root.to_path_buf();
    let handler = move |event: notify::Result<notify::Event>| {
        let Ok(event) = event else {
            // An overflowing queue or a watch lost: something may have
            // changed unseen.
            noted.note(Instant::now());
            return;
        };
        if matches!(event.kind, EventKind::Access(_)) {
            return;
        }
        if event.need_rescan() || event.paths.iter().any(|p| relevant(&within, p)) {
            noted.note(Instant::now());
        }
    };
    let config = notify::Config::default().with_follow_symlinks(false);
    let mut watcher = notify::RecommendedWatcher::new(handler, config).ok()?;
    match watcher.watch(root, RecursiveMode::Recursive) {
        Ok(()) => Some(watcher),
        Err(e) => {
            eprintln!(
                "Picacho: Local Folders' changes are looked for every {} seconds: {e}",
                POLL_ALONE.as_secs()
            );
            None
        }
    }
}

#[cfg(target_os = "ios")]
fn native(_root: &Path, _noted: std::sync::Arc<Noted>) -> Option<Native> {
    None
}

#[cfg(test)]
#[path = "local_watch_tests.rs"]
mod tests;
