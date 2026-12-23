//! Where the store lives on iOS: in the App Group container Picacho shares
//! with its extensions, so the Notification Service Extension can check
//! the account a push named with the same store (`apns_push`), as Android's
//! push receiver does in its own process.
//!
//! Earlier versions kept it in the app's own container: it moves over
//! (one rename: both containers are on the same volume) the first time
//! this version launches. An encrypted store stays in, or moves back to,
//! the app's own container: iOS takes a file locked in a shared container
//! while the app is suspended for a lock that could block another process,
//! unless it can tell an SQLite database in WAL mode, which it can't once
//! the database's header is encrypted; it would then end the app each time
//! it left the screen. Instant notifications aren't offered for an
//! encrypted store (the extension can't open it there).
//!
//! Only the app moves the store, before it opens it; the extension only
//! opens it where it already is (`shared_store`).
use crate::manage::vault::{self, DATABASE_FILE};
use std::path::{Path, PathBuf};

/// The data directory inside a container (the app's own, or the group's).
pub fn data_dir_in(container: &Path) -> PathBuf {
    container.join("Library/Application Support/picacho")
}

fn has_store(dir: &Path) -> bool {
    dir.join(DATABASE_FILE).is_file()
}

/// Whether the store in `dir` is encrypted. One that can't be read is
/// taken for encrypted: it isn't moved, nor opened by the extension.
pub fn encrypted(dir: &Path) -> bool {
    vault::is_encrypted(&dir.join(DATABASE_FILE)).unwrap_or(true)
}

/// Moves the data directory `from` to `to` (which holds no store): what
/// is at `to` already (an empty folder, or files without a store) is put
/// aside rather than removed. False if it couldn't be moved; nothing is
/// lost then.
fn move_dir(from: &Path, to: &Path) -> bool {
    if let Some(parent) = to.parent()
        && let Err(e) = crate::sys::fs::create_dir_all(parent)
    {
        eprintln!("Picacho: couldn't make {}: {e}", parent.display());
        return false;
    }
    if to.exists() {
        let empty = crate::sys::fs::read_dir(to).is_ok_and(|mut d| d.next().is_none());
        let cleared = if empty {
            crate::sys::fs::remove_dir(to).is_ok()
        } else {
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let mut aside = to.as_os_str().to_owned();
            aside.push(format!(".before-move-{stamp}"));
            crate::sys::fs::rename(to, PathBuf::from(aside)).is_ok()
        };
        if !cleared {
            eprintln!(
                "Picacho: couldn't clear {} to move the store there",
                to.display()
            );
            return false;
        }
    }
    match crate::sys::fs::rename(from, to) {
        Ok(()) => true,
        Err(e) => {
            eprintln!(
                "Picacho: couldn't move the store from {} to {}: {e}",
                from.display(),
                to.display()
            );
            false
        }
    }
}

/// The data directory to open, moving the store where it belongs first:
/// `private` is the app's own (`data_dir_in` its container), `shared` the
/// App Group's, if there is one.
pub fn place(private: &Path, shared: Option<&Path>) -> PathBuf {
    let Some(shared) = shared else {
        return private.to_owned();
    };
    match (has_store(private), has_store(shared)) {
        (_, true) if !encrypted(shared) => shared.to_owned(),
        // Encrypted in the shared container: back to the app's own.
        (false, true) => {
            if move_dir(shared, private) {
                private.to_owned()
            } else {
                shared.to_owned()
            }
        }
        // Encrypted in both (a move back that couldn't finish): the
        // shared one is the one used last.
        (true, true) => shared.to_owned(),
        (true, false) if !encrypted(private) => {
            if move_dir(private, shared) {
                shared.to_owned()
            } else {
                private.to_owned()
            }
        }
        (true, false) => private.to_owned(),
        // A new store: made where the extension finds it.
        (false, false) => shared.to_owned(),
    }
}

/// The store the extension opens: the shared container's, if it is there
/// and not encrypted.
pub fn shared_store(shared: &Path) -> Option<PathBuf> {
    (has_store(shared) && !encrypted(shared)).then(|| shared.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dirs {
        root: PathBuf,
    }
    impl Drop for Dirs {
        fn drop(&mut self) {
            let _ = crate::sys::fs::remove_dir_all(&self.root);
        }
    }
    fn dirs() -> (Dirs, PathBuf, PathBuf) {
        let root = crate::sys::temp_dir().join(format!("picacho-group-{}", uuid::Uuid::new_v4()));
        let private = data_dir_in(&root.join("app"));
        let shared = data_dir_in(&root.join("group"));
        (Dirs { root }, private, shared)
    }
    fn store(dir: &Path, encrypted: bool) {
        crate::sys::fs::create_dir_all(dir).unwrap();
        let header: &[u8] = if encrypted {
            b"\x8f\x13random-bytes-here"
        } else {
            b"SQLite format 3\0rest"
        };
        crate::sys::fs::write(dir.join(DATABASE_FILE), header).unwrap();
        crate::sys::fs::write(dir.join("attachment"), b"kept").unwrap();
    }

    #[test]
    fn a_plain_store_moves_into_the_group() {
        let (_d, private, shared) = dirs();
        store(&private, false);
        assert_eq!(place(&private, Some(&shared)), shared);
        assert!(has_store(&shared) && shared.join("attachment").is_file());
        assert!(!private.exists());
        assert_eq!(shared_store(&shared), Some(shared.clone()));
        // Already there: stays.
        assert_eq!(place(&private, Some(&shared)), shared);
    }

    #[test]
    fn an_encrypted_store_stays_or_goes_back() {
        let (_d, private, shared) = dirs();
        store(&private, true);
        assert_eq!(place(&private, Some(&shared)), private);
        assert!(!has_store(&shared));
        // Encrypted while in the group: moved back.
        crate::sys::fs::remove_dir_all(&private).unwrap();
        store(&shared, true);
        assert_eq!(place(&private, Some(&shared)), private);
        assert!(has_store(&private) && !has_store(&shared));
        assert_eq!(shared_store(&shared), None);
    }

    #[test]
    fn new_stores_go_to_the_group_and_leftovers_are_kept() {
        let (_d, private, shared) = dirs();
        assert_eq!(place(&private, Some(&shared)), shared);
        assert_eq!(place(&private, None), private);
        // Something already where the store moves to is put aside.
        store(&private, false);
        crate::sys::fs::create_dir_all(&shared).unwrap();
        crate::sys::fs::write(shared.join("stray"), b"x").unwrap();
        assert_eq!(place(&private, Some(&shared)), shared);
        assert!(has_store(&shared));
        let parent = shared.parent().unwrap();
        assert!(crate::sys::fs::read_dir(parent).unwrap().any(|e| {
            e.unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".before-move-")
        }));
    }
}
