//! Pin to Top: a few messages anchored above newer mail in their folder,
//! apart from stars (a starred message isn't pinned, nor the other way).
//!
//! A pin belongs to the folder it's made in, and is kept where the
//! account's mail is:
//!
//! - IMAP: the `$Pinned` keyword (`sync::imap::PINNED_KEYWORD`), set with
//!   `UID STORE`, kept per mailbox as keywords are. Where a mailbox won't
//!   take it (read-only, no `w` right, PERMANENTFLAGS without `\*`), the
//!   pin is kept on this computer instead (`Backend::change_remote`).
//! - JMAP: the `$pinned` keyword.
//! - Microsoft Graph and Exchange (EWS): Exchange's own pin, as Outlook
//!   pins (PR_RENEW_TIME in 4500, `sync::graph::PIN_PROPERTY`), so pins
//!   made in Outlook show here and the other way.
//! - Pinal's zero-access mail: its flags' `$Pinned`.
//! - POP3, the Gmail API and Proton, which have nowhere to keep one: the
//!   store's `message_pins`, on this computer only.
//!
//! A folder holds `MOST_PER_FOLDER` pins at most; how many is a setting
//! (`Organizing::pin_limit`, from `LEAST_PER_FOLDER`). Pinning past it is
//! refused (`FolderFull`), and a folder pinned past it elsewhere shows only
//! that many on top (`display::organize`). Moving a message unpins it
//! (`Change::apply`, and each server's move); pinned mail stays in the
//! cache past the account's sync window (`backend::search`).
use crate::manage::backend::{Backend, Change};
use crate::manage::model::{Account, Mail, Provider};
use crate::manage::store::Store;
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, HashMap};

/// The fewest pins a folder may be set to hold.
pub const LEAST_PER_FOLDER: usize = 2;
/// The most pins a folder holds.
pub const MOST_PER_FOLDER: usize = 5;

/// A pin refused: its folder holds its most already.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFull {
    pub most: usize,
}
impl std::fmt::Display for FolderFull {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!("pins-folder-full", most = self.most))
    }
}
impl std::error::Error for FolderFull {}

/// Whether `a`'s server keeps its pins (else this computer does).
pub fn server_keeps(a: &Account) -> bool {
    a.imap() || a.provider == Provider::Jmap || a.graph() || a.ews() || a.zero_access()
}

/// `most` as a folder's limit: within `LEAST_PER_FOLDER` and
/// `MOST_PER_FOLDER`.
pub fn limit(most: usize) -> usize {
    most.clamp(LEAST_PER_FOLDER, MOST_PER_FOLDER)
}

/// Pins kept on this computer (`Store::local_pins`): each pinned row's id
/// with the folder it was pinned in, looked up as the list is drawn; and
/// the store's `pins_revision` they were read at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalPins {
    pins: HashMap<String, String>,
    revision: u64,
}
impl LocalPins {
    /// What the store keeps; none where it can't be read.
    pub fn load(store: &Store) -> Self {
        // Before reading: a change made meanwhile reads them again.
        let revision = crate::manage::store::pins_revision();
        match store.local_pins() {
            Ok(pins) => Self { pins, revision },
            Err(e) => {
                eprintln!("Picacho: couldn't read pinned mail: {e:#}");
                Self::default()
            }
        }
    }
    /// Whether the store's pins changed since these were read.
    pub fn stale(&self) -> bool {
        crate::manage::store::pins_revision() != self.revision
    }
    pub fn is_empty(&self) -> bool {
        self.pins.is_empty()
    }
    /// Whether `m` is pinned here, in the folder it's in.
    pub fn contains(&self, m: &Mail) -> bool {
        !self.pins.is_empty()
            && self
                .pins
                .get(&m.id)
                .is_some_and(|folder| *folder == m.mailbox().key())
    }
    /// Pins (`on`) or unpins `m` here, as the store will once told
    /// (`Store::set_local_pins`), so the list shows it at once.
    pub fn set(&mut self, m: &Mail, on: bool) {
        if on {
            self.pins.insert(m.id.clone(), m.mailbox().key());
        } else {
            self.pins.remove(&m.id);
        }
    }
    /// Forgets the pin of row `id`, which moved out of its folder.
    pub fn forget(&mut self, id: &str) {
        self.pins.remove(id);
    }
    pub fn has(&self, id: &str) -> bool {
        self.pins.contains_key(id)
    }
}

impl Backend {
    /// Pins `mails` of `a` to the top of their folders (`pin`) or unpins
    /// them: at their server where it keeps pins, else on this computer.
    /// Refused with `FolderFull` where a folder would hold more than `most`
    /// (`limit`) pinned messages. Offline, a pin the server keeps shows at
    /// once and reaches it with the next connection, as other changes do.
    pub fn set_pinned(&self, a: &Account, mails: &[Mail], pin: bool, most: usize) -> Result<()> {
        ensure!(
            mails.iter().all(|m| m.account == a.id),
            t!("manage-backend-message-belongs-to-another-account")
        );
        let mails: Vec<Mail> = mails.iter().filter(|m| !m.pending).cloned().collect();
        if mails.is_empty() {
            return Ok(());
        }
        if pin {
            let most = limit(most);
            let mut by_folder: BTreeMap<String, Vec<&Mail>> = BTreeMap::new();
            for m in &mails {
                by_folder.entry(m.mailbox().key()).or_default().push(m);
            }
            for (folder, adding) in by_folder {
                let pinned =
                    self.store
                        .pinned_in_folder(&a.id, &folder, most + adding.len() + 1)?;
                let new = adding.iter().filter(|m| !pinned.contains(&m.id)).count();
                if pinned.len() + new > most {
                    return Err(FolderFull { most }.into());
                }
            }
        }
        if server_keeps(a) {
            self.change_many(a, &mails, Change::Pin(pin))?;
            // A pin kept here before (by an earlier build, or while the
            // mailbox refused keywords) goes with the server's.
            if !pin {
                self.store.set_local_pins(&mails, false)?;
            }
            Ok(())
        } else {
            self.store.set_local_pins(&mails, pin)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::model::Folder;

    fn backend() -> (Backend, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!("picacho-pin-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path).unwrap();
        (Backend::new(std::sync::Arc::new(store)), path)
    }

    /// Where the server keeps pins, and where this computer does.
    #[test]
    fn pins_go_where_the_account_keeps_them() {
        let mut a = Account::new(Provider::Imap);
        assert!(server_keeps(&a));
        a.provider = Provider::Jmap;
        assert!(server_keeps(&a));
        a.provider = Provider::Ews;
        assert!(server_keeps(&a));
        for local in [Provider::Pop3, Provider::Proton] {
            a.provider = local;
            assert!(!server_keeps(&a), "{local:?}");
        }
        let mut gmail = Account::new(Provider::Gmail);
        gmail.api = true;
        assert!(!server_keeps(&gmail));
        let mut outlook = Account::new(Provider::Outlook);
        outlook.api = true;
        assert!(server_keeps(&outlook));
        assert_eq!((limit(0), limit(3), limit(99)), (2, 3, 5));
    }

    /// A POP3 inbox keeps its pins here, up to the folder's limit;
    /// unpinning makes room again.
    #[test]
    fn a_folder_holds_its_limit() {
        let (b, path) = backend();
        let mut a = Account::new(Provider::Pop3);
        a.id = "p".into();
        let rows: Vec<Mail> = (1..=4)
            .map(|i| Mail {
                id: format!("p:{i}"),
                account: "p".into(),
                folder: Folder::Inbox,
                remote_folder: "INBOX".into(),
                date: i,
                ..Mail::default()
            })
            .collect();
        b.store.save_messages(&rows).unwrap();
        b.set_pinned(&a, &rows[..2], true, 2).unwrap();
        // Pinned again: no more than before.
        b.set_pinned(&a, &rows[..1], true, 2).unwrap();
        let full = b.set_pinned(&a, &rows[2..3], true, 2).unwrap_err();
        assert_eq!(
            full.downcast_ref::<FolderFull>(),
            Some(&FolderFull { most: 2 })
        );
        b.set_pinned(&a, &rows[..1], false, 2).unwrap();
        b.set_pinned(&a, &rows[2..3], true, 2).unwrap();
        let pins = LocalPins::load(&b.store);
        assert!(!pins.contains(&rows[0]));
        assert!(pins.contains(&rows[1]) && pins.contains(&rows[2]));
        // Another account's mail isn't this one's to pin.
        let mut other = rows[3].clone();
        other.account = "q".into();
        assert!(b.set_pinned(&a, &[other], true, 5).is_err());
        drop(b);
        let _ = std::fs::remove_dir_all(path);
    }
}
