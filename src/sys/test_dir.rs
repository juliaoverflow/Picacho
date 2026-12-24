//! Where tests keep their files: one folder for each run of the tests,
//! `pt-<process>` in the system's temporary folder, removed when the run
//! ends. Tests make more than a thousand folders a run and few remove
//! theirs, which once filled a `/tmp` kept in memory.
//!
//! A run that's killed can't remove its own, so the next one does: beside
//! each folder is a file its run holds locked, and one that can be locked
//! is a run that's over.
use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

struct Run {
    dir: PathBuf,
    /// Locked until the process ends, however it does.
    _lock: File,
}

static RUN: OnceLock<Run> = OnceLock::new();

// In every platform's C library, which std links.
unsafe extern "C" {
    fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
}

pub fn dir() -> PathBuf {
    let run = RUN.get_or_init(|| {
        let parent = std::env::temp_dir();
        sweep(&parent);
        let run = begin(&parent, &format!("pt-{}", std::process::id()));
        // SAFETY: a plain function that doesn't unwind (`remove` panics
        // nowhere, and a panic would only abort a process that's ending).
        unsafe { atexit(end) };
        run
    });
    run.dir.clone()
}

/// The name is short: a Unix socket's path holds 104 bytes on macOS.
fn begin(parent: &Path, name: &str) -> Run {
    let lock = File::create(parent.join(format!("{name}.lock"))).unwrap();
    lock.lock().unwrap();
    let dir = parent.join(name);
    // A run before had the same process number, and couldn't be swept.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    Run { dir, _lock: lock }
}

extern "C" fn end() {
    if let Some(run) = RUN.get() {
        remove(&run.dir);
    }
}

/// Removes a run's folder, then its lock: without the folder gone, the lock
/// stays for the next run to find.
fn remove(dir: &Path) {
    // Threads a test left behind may still be writing.
    for _ in 0..5 {
        match fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => {
                let _ = fs::remove_file(dir.with_extension("lock"));
                return;
            }
        }
    }
}

/// Removes what runs that are over left in `parent`.
fn sweep(parent: &Path) {
    for entry in fs::read_dir(parent).into_iter().flatten().flatten() {
        let path = entry.path();
        let ours = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("pt-")?.strip_suffix(".lock"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !ours {
            continue;
        }
        let Ok(lock) = File::open(&path) else {
            continue;
        };
        match lock.try_lock() {
            Ok(()) => remove(&path.with_extension("")),
            Err(TryLockError::WouldBlock | TryLockError::Error(_)) => {}
        }
    }
}

#[test]
fn only_runs_that_are_over_are_swept() {
    let parent = dir().join("sweep");
    fs::create_dir_all(&parent).unwrap();
    let running = begin(&parent, "pt-1");
    let over = begin(&parent, "pt-2");
    let left = over.dir.clone();
    fs::write(left.join("mail.sqlite3"), "x").unwrap();
    drop(over);
    // Neither a run's lock nor anyone else's folder.
    for other in ["pt-notes.lock", "pt-.lock", "3.lock"] {
        fs::write(parent.join(other), "").unwrap();
    }
    fs::create_dir(parent.join("pt-3")).unwrap();
    sweep(&parent);
    assert!(running.dir.exists() && parent.join("pt-1.lock").exists());
    assert!(!left.exists() && !parent.join("pt-2.lock").exists());
    for other in ["pt-notes.lock", "pt-.lock", "3.lock", "pt-3"] {
        assert!(parent.join(other).exists(), "{other}");
    }
}
