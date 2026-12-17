//! Stars on Tuta mail, kept at Tuta: Tuta has no starred state, so a star
//! is a label named `Starred` in the mailbox the mail is in (the account's
//! own, or one shared with it, whose labels its members share). One of
//! that name already there is taken as it is, else it's made with the
//! first star. Tuta's own apps show it as a label, and every device sees
//! the same stars.
//!
//! Until this device has handed Tuta the stars it kept before of a
//! mailbox's mail (`migrate_tuta_stars`, once per mailbox), its stars stay
//! as they are here, so none are lost to a label made on another device.
//!
//! Pins aren't Tuta's at all: they're Picacho's own, shared with the
//! account's other devices through its Picacho folder (`pins::PINS_LIST`).
use super::*;
use crate::sync::tuta::{self, Session};
use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

/// The label stars are kept in.
pub(super) const STARRED: &str = "Starred";
/// The most stars kept here before that are handed to Tuta, a mailbox.
const MIGRATE_MOST: usize = 5_000;

/// A mailbox of the account: `None` for its own, else a shared one's mail
/// group.
type Group = Option<String>;

/// Set once this device handed Tuta the stars of the account's mailbox
/// `group`.
fn migrated_key(account: &str, group: Option<&str>) -> String {
    match group {
        None => format!("tuta_stars_at_tuta:{account}"),
        Some(g) => format!("tuta_stars_at_tuta:{account}:{g}"),
    }
}
/// Mailboxes known to be migrated (their keys), so a row doesn't read the
/// database.
static MIGRATED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// The `Starred` label of mailbox `group`, where it has one. A shared
/// mailbox's labels are listed inside its folder (`<name>/Starred`).
pub(super) fn starred_label<'a>(
    folders: &'a [tuta::Folder],
    group: Option<&str>,
) -> Option<&'a tuta::Folder> {
    folders.iter().find(|f| {
        if f.exclusive() || f.shared.as_deref() != group {
            return false;
        }
        match group {
            None => f.path.eq_ignore_ascii_case(STARRED),
            Some(_) => {
                f.depth == 1
                    && f.path
                        .rsplit_once('/')
                        .is_some_and(|(_, l)| l.eq_ignore_ascii_case(STARRED))
            }
        }
    })
}

/// The mailbox `m` is in: the account's own (`None`), or the shared one of
/// the folder it's listed in. A folder not listed (gone meanwhile) is
/// taken as the account's.
pub(super) fn mailbox_of(folders: &[tuta::Folder], m: &Mail) -> Group {
    match m.mailbox() {
        Mailbox::Standard(_) => None,
        Mailbox::Remote(name) => folders
            .iter()
            .find(|f| f.exclusive() && f.path == name)
            .and_then(|f| f.shared.clone()),
    }
}

/// The mailboxes `folders` holds: the account's own, then each shared one.
fn groups(folders: &[tuta::Folder]) -> Vec<Group> {
    let mut out: Vec<Group> = vec![None];
    for f in folders {
        if f.shared.is_some() && !out.contains(&f.shared) {
            out.push(f.shared.clone());
        }
    }
    out
}

/// Whether mail set `set` (one of a mail's) is a `Starred` label.
pub(super) fn is_star(label: Option<&tuta::Folder>, set: &safe_email_bridge::ids::IdTuple) -> bool {
    label.is_some_and(|l| l.id.element_id == set.element_id)
}

impl Backend {
    /// Whether the stars of account `a`'s mailbox `group` are read from
    /// its `Starred` label: it has one, and this device handed it the
    /// stars kept before.
    pub(super) fn stars_at_tuta(
        &self,
        a: &Account,
        folders: &[tuta::Folder],
        group: Option<&str>,
    ) -> bool {
        if starred_label(folders, group).is_none() {
            return false;
        }
        let key = migrated_key(&a.id, group);
        if MIGRATED.lock().unwrap().contains(&key) {
            return true;
        }
        let done = self.store.preference(&key).is_some();
        if done {
            MIGRATED.lock().unwrap().insert(key);
        }
        done
    }
    /// Hands Tuta the stars this device kept of each of account `a`'s
    /// mailboxes with a `Starred` label (at most `MIGRATE_MOST` each);
    /// then the label is what stars are. A failure is tried again with the
    /// next sync.
    pub(super) fn migrate_tuta_stars(&self, a: &Account, s: &Session, folders: &[tuta::Folder]) {
        let pending: Vec<Group> = groups(folders)
            .into_iter()
            .filter(|g| {
                starred_label(folders, g.as_deref()).is_some()
                    && !self.stars_at_tuta(a, folders, g.as_deref())
            })
            .collect();
        if pending.is_empty() {
            return;
        }
        let starred = match self.store.newest(&a.id, Folder::Starred, MIGRATE_MOST) {
            Ok(rows) => rows,
            Err(e) => {
                eprintln!("Picacho: Tuta stars weren't read here: {e:#}");
                return;
            }
        };
        for group in pending {
            let Some(label) = starred_label(folders, group.as_deref()) else {
                continue;
            };
            let ids: Vec<_> = starred
                .iter()
                .filter(|m| mailbox_of(folders, m) == group)
                .filter_map(|m| super::tuta::tuta_id(a, m))
                .collect();
            if !ids.is_empty()
                && let Err(e) = s.label(&label.id, &ids, true)
            {
                eprintln!("Picacho: Tuta stars weren't handed to Tuta: {e:#}");
                continue;
            }
            let key = migrated_key(&a.id, group.as_deref());
            if self.store.set_preference(&key, "1").is_ok() {
                MIGRATED.lock().unwrap().insert(key);
            }
        }
    }
    /// Stars (`on`) or unstars `current` at Tuta: the `Starred` label of
    /// each mail's mailbox, made with its first star. Where Tuta won't
    /// make the label (a plan without labels), that mailbox's stars stay
    /// here.
    pub(super) fn star_tuta(
        &self,
        a: &Account,
        s: &Session,
        current: &[Mail],
        on: bool,
    ) -> Result<()> {
        let folders = s.folders();
        let mut by_group: Vec<(Group, Vec<safe_email_bridge::ids::IdTuple>)> = Vec::new();
        for m in current {
            let Some(id) = super::tuta::tuta_id(a, m) else {
                continue;
            };
            let group = mailbox_of(&folders, m);
            match by_group.iter_mut().find(|(g, _)| *g == group) {
                Some((_, ids)) => ids.push(id),
                None => by_group.push((group, vec![id])),
            }
        }
        for (group, ids) in by_group {
            let label = match starred_label(&s.folders(), group.as_deref()) {
                Some(l) => l.id.clone(),
                None if !on => continue,
                None => {
                    if let Err(e) = s.create_label_in(group.as_deref(), STARRED) {
                        eprintln!(
                            "Picacho: Tuta's Starred label wasn't made; stars stay here: {e:#}"
                        );
                        continue;
                    }
                    s.reload_folders()?;
                    let folders = s.folders();
                    // The stars kept here go with it, this change's too.
                    self.migrate_tuta_stars(a, s, &folders);
                    starred_label(&folders, group.as_deref())
                        .map(|l| l.id.clone())
                        .with_context(|| {
                            t!("manage-tuta-the-folder-no-longer-exists-at", name = STARRED)
                        })?
                }
            };
            s.label(&label, &ids, on)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tuta_stars_tests.rs"]
mod tests;
