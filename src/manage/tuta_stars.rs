//! Stars on Tuta mail, kept at Tuta: Tuta has no starred state, so a star
//! is the account's label named `Starred` (one of that name already there
//! is taken as it is, else it's made with the first star). Tuta's own apps
//! show it as a label, and every device sees the same stars.
//!
//! Until this device has handed Tuta the stars it kept before
//! (`migrate_tuta_stars`, once per account), its stars stay as they are
//! here, so none are lost to a label made on another device. Mail in a
//! mailbox shared with the account keeps its stars on this device: the
//! label is the account's own mailbox's.
//!
//! Pins aren't Tuta's at all: they're Picacho's own, shared with the
//! account's other devices through its Picacho folder (`pins::PINS_LIST`).
use super::*;
use crate::sync::tuta::{self, Session};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// The label stars are kept in.
pub(super) const STARRED: &str = "Starred";
/// The most stars kept here before that are handed to Tuta.
const MIGRATE_MOST: usize = 5_000;

/// Set once this device handed Tuta the account's stars.
fn migrated_key(account: &str) -> String {
    format!("tuta_stars_at_tuta:{account}")
}
/// Accounts known to be migrated, so a row doesn't read the database.
static MIGRATED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// The account's own `Starred` label, where it has one.
pub(super) fn starred_label(folders: &[tuta::Folder]) -> Option<&tuta::Folder> {
    folders
        .iter()
        .find(|f| !f.exclusive() && f.shared.is_none() && f.path.eq_ignore_ascii_case(STARRED))
}

/// Whether `m` is in the account's own mailbox (not one shared with it).
pub(super) fn in_own_mailbox(folders: &[tuta::Folder], m: &Mail) -> bool {
    match m.mailbox() {
        Mailbox::Standard(_) => true,
        Mailbox::Remote(name) => folders
            .iter()
            .find(|f| f.exclusive() && f.path == name)
            .is_none_or(|f| f.shared.is_none()),
    }
}

/// Whether mail set `set` (one of a mail's) is the `Starred` label.
pub(super) fn is_star(label: Option<&tuta::Folder>, set: &safe_email_bridge::ids::IdTuple) -> bool {
    label.is_some_and(|l| l.id.element_id == set.element_id)
}

impl Backend {
    /// Whether account `a`'s stars are read from Tuta's label: it has one,
    /// and this device handed it the stars kept before.
    pub(super) fn stars_at_tuta(&self, a: &Account, folders: &[tuta::Folder]) -> bool {
        if starred_label(folders).is_none() {
            return false;
        }
        if MIGRATED.lock().unwrap().contains(&a.id) {
            return true;
        }
        let done = self.store.preference(&migrated_key(&a.id)).is_some();
        if done {
            MIGRATED.lock().unwrap().insert(a.id.clone());
        }
        done
    }
    /// Hands Tuta the stars this device kept of account `a`'s own mailbox
    /// (at most `MIGRATE_MOST`), once its `Starred` label exists; then the
    /// label is what stars are. A failure is tried again with the next
    /// sync.
    pub(super) fn migrate_tuta_stars(&self, a: &Account, s: &Session, folders: &[tuta::Folder]) {
        let Some(label) = starred_label(folders) else {
            return;
        };
        if self.stars_at_tuta(a, folders) {
            return;
        }
        let starred = match self.store.newest(&a.id, Folder::Starred, MIGRATE_MOST) {
            Ok(rows) => rows,
            Err(e) => {
                eprintln!("Picacho: Tuta stars weren't read here: {e:#}");
                return;
            }
        };
        let ids: Vec<_> = starred
            .iter()
            .filter(|m| in_own_mailbox(folders, m))
            .filter_map(|m| super::tuta::tuta_id(a, m))
            .collect();
        if !ids.is_empty()
            && let Err(e) = s.label(&label.id, &ids, true)
        {
            eprintln!("Picacho: Tuta stars weren't handed to Tuta: {e:#}");
            return;
        }
        if self.store.set_preference(&migrated_key(&a.id), "1").is_ok() {
            MIGRATED.lock().unwrap().insert(a.id.clone());
        }
    }
    /// Stars (`on`) or unstars `current` at Tuta: the `Starred` label on
    /// the account's own mailbox's mail, made with the first star. Where
    /// Tuta won't make the label (a plan without labels), stars stay here.
    pub(super) fn star_tuta(
        &self,
        a: &Account,
        s: &Session,
        current: &[Mail],
        on: bool,
    ) -> Result<()> {
        let folders = s.folders();
        let ids: Vec<_> = current
            .iter()
            .filter(|m| in_own_mailbox(&folders, m))
            .filter_map(|m| super::tuta::tuta_id(a, m))
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let label = match starred_label(&folders) {
            Some(l) => l.id.clone(),
            None if !on => return Ok(()),
            None => {
                if let Err(e) = s.create_label(STARRED) {
                    eprintln!("Picacho: Tuta's Starred label wasn't made; stars stay here: {e:#}");
                    return Ok(());
                }
                s.reload_folders()?;
                let folders = s.folders();
                // The stars kept here go with it, this change's too.
                self.migrate_tuta_stars(a, s, &folders);
                starred_label(&folders)
                    .map(|l| l.id.clone())
                    .with_context(|| {
                        t!("manage-tuta-the-folder-no-longer-exists-at", name = STARRED)
                    })?
            }
        };
        s.label(&label, &ids, on)
    }
}

#[cfg(test)]
#[path = "tuta_stars_tests.rs"]
mod tests;
