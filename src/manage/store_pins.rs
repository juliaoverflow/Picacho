//! The store's side of pinned mail and of conversations split or merged by
//! hand (`manage::pins`, `manage::threading`):
//!
//! - Pins a server keeps are in each message's row (`Mail::pinned`, the
//!   JSON's `pinned`), found by the partial index `pinned`.
//! - `message_pins`: pins kept on this computer only, for mail whose server
//!   can't keep them (POP3, the Gmail API, Proton, an IMAP mailbox that
//!   refuses new keywords): by account, the folder the message was pinned
//!   in (`Mailbox::key`) and its row's id. A pin belongs to its folder:
//!   triggers drop it when its row goes or leaves that folder, and folder
//!   renames carry it along (`carry_pins_renamed`).
//! - `thread_overrides`: conversations split or merged by hand, by account
//!   and the message's key (its Message-ID, else its row's id), each naming
//!   the manual conversation it belongs to (`threading::MANUAL`). Kept only
//!   here, never sent anywhere.
//!
//! Every lookup is by primary key or an index; lists are bounded.
use super::*;

/// The most pins kept on this computer, across accounts and folders: each
/// folder holds a few (`pins::MOST_PER_FOLDER`), so this is only reached by
/// a damaged or hand-edited database, never by use.
pub const MOST_LOCAL_PINS: usize = 10_000;
/// The most pins of older builds adopted (`adopt_legacy_pins`), and the
/// most rows each one's Message-ID is looked up in: a preference synced or
/// edited by hand never has thousands of rows read.
const MOST_LEGACY_PINS: usize = 1_000;
const MOST_COPIES: usize = 20;
/// The most conversation overrides one account keeps.
pub const MOST_THREAD_OVERRIDES: usize = 20_000;
/// The most overrides read at once, across accounts.
const MOST_OVERRIDES_READ: usize = 100_000;
/// The longest key or conversation name kept: a Message-ID is at most a
/// header line (RFC 5322 §2.1.1's 998 characters).
const MOST_KEY_BYTES: usize = 998;

/// Bumped by every change made to `message_pins` here, so what was read of
/// it is known to be current without reading it again (one counter for
/// every store a process opens: at worst, a needless read). Pins dropped
/// by the triggers aren't counted: their rows are gone from that folder.
static PINS_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn pins_changed() {
    PINS_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// `message_pins`' revision (`PINS_REVISION`).
pub fn pins_revision() -> u64 {
    PINS_REVISION.load(std::sync::atomic::Ordering::Relaxed)
}

/// One conversation override as kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadOverrideRow {
    pub account: String,
    /// `threading::KIND_MESSAGE_ID` or `threading::KIND_ROW`.
    pub kind: u8,
    pub key: String,
    pub group: String,
}

impl Store {
    /// Makes the tables, indexes and triggers, as the store opens.
    pub(super) fn open_pins(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE INDEX IF NOT EXISTS pinned ON messages(account, folder) WHERE json_extract(data,'$.pinned');
             CREATE TABLE IF NOT EXISTS message_pins (account TEXT NOT NULL, folder TEXT NOT NULL, id TEXT NOT NULL, pinned INTEGER NOT NULL, PRIMARY KEY (account, folder, id)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS message_pins_id ON message_pins(id);
             CREATE TRIGGER IF NOT EXISTS message_pins_gone AFTER DELETE ON messages BEGIN
               DELETE FROM message_pins WHERE id=old.id;
             END;
             CREATE TRIGGER IF NOT EXISTS message_pins_moved AFTER UPDATE OF id, folder ON messages
               WHEN old.id IS NOT new.id OR old.folder IS NOT new.folder BEGIN
               DELETE FROM message_pins WHERE id=old.id AND folder=old.folder;
             END;
             CREATE TABLE IF NOT EXISTS thread_overrides (account TEXT NOT NULL, kind INTEGER NOT NULL, key TEXT NOT NULL, grp TEXT NOT NULL, made INTEGER NOT NULL, PRIMARY KEY (account, kind, key)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS thread_overrides_group ON thread_overrides(account, grp);",
        )?;
        Ok(())
    }

    // Pins.

    /// Pins kept on this computer: each pinned row's id, with the folder
    /// (`Mailbox::key`) it was pinned in. Only rows still cached in that
    /// folder; at most `MOST_LOCAL_PINS`.
    pub fn local_pins(&self) -> Result<HashMap<String, String>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT p.id, p.folder FROM message_pins p JOIN messages m ON m.id=p.id AND m.folder=p.folder LIMIT ?1",
        )?;
        let rows = q.query_map([MOST_LOCAL_PINS as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Pins (`on`) or unpins `mails` on this computer only, each in the
    /// folder it's in now. Pinning past `MOST_LOCAL_PINS` is refused.
    pub fn set_local_pins(&self, mails: &[Mail], on: bool) -> Result<()> {
        if mails.is_empty() {
            return Ok(());
        }
        let now = chrono::Utc::now().timestamp();
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut pin = tx.prepare_cached(
                "INSERT INTO message_pins(account, folder, id, pinned) VALUES (?1,?2,?3,?4) ON CONFLICT DO NOTHING",
            )?;
            let mut unpin =
                tx.prepare_cached("DELETE FROM message_pins WHERE account=?1 AND id=?2")?;
            for m in mails {
                if on {
                    pin.execute(params![m.account, m.mailbox().key(), m.id, now])?;
                } else {
                    unpin.execute(params![m.account, m.id])?;
                }
            }
        }
        if on {
            let kept: i64 = tx.query_row("SELECT COUNT(*) FROM message_pins", [], |r| r.get(0))?;
            ensure!(
                usize::try_from(kept).unwrap_or(usize::MAX) <= MOST_LOCAL_PINS,
                t!("pins-too-many-kept")
            );
        }
        tx.commit()?;
        pins_changed();
        Ok(())
    }
    /// The ids of `account`'s messages pinned in `folder` (`Mailbox::key`),
    /// whether their server or this computer keeps the pin: those still
    /// cached there, at most `most`.
    pub fn pinned_in_folder(
        &self,
        account: &str,
        folder: &str,
        most: usize,
    ) -> Result<Vec<String>> {
        let db = self.read();
        // The first part's WHERE matches the `pinned` index's word for word.
        let mut q = db.prepare_cached(
            "SELECT id FROM messages WHERE account=?1 AND folder=?2 AND json_extract(data,'$.pinned')
             UNION
             SELECT p.id FROM message_pins p JOIN messages m ON m.id=p.id AND m.folder=p.folder WHERE p.account=?1 AND p.folder=?2
             LIMIT ?3",
        )?;
        let rows = q.query_map(params![account, folder, most as i64], |r| r.get(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Pins kept by builds before pins were kept per folder (the
    /// preference's `pinned`, by `organize::mail_key`: a Message-ID or a
    /// row's id) become pins kept on this computer, in each folder that has
    /// such a message, at most `per_folder` in a folder (counting those
    /// already pinned there). How many were pinned.
    pub fn adopt_legacy_pins(&self, keys: &[String], per_folder: usize) -> Result<usize> {
        let mut found: Vec<(String, String, String)> = Vec::new();
        {
            let db = self.read();
            let mut by_message_id = db.prepare_cached(
                "SELECT id, account, folder FROM messages WHERE json_extract(data,'$.message_id')=?1 LIMIT ?2",
            )?;
            let mut by_id =
                db.prepare_cached("SELECT id, account, folder FROM messages WHERE id=?1")?;
            for key in keys.iter().take(MOST_LEGACY_PINS) {
                if key.is_empty() || key.len() > MOST_KEY_BYTES {
                    continue;
                }
                let read = |r: &rusqlite::Row<'_>| Ok((r.get(0)?, r.get(1)?, r.get(2)?));
                let mut rows: Vec<(String, String, String)> = by_message_id
                    .query_map(params![key, MOST_COPIES as i64], read)?
                    .collect::<rusqlite::Result<_>>()?;
                if rows.is_empty() {
                    rows = by_id
                        .query_map([key], read)?
                        .collect::<rusqlite::Result<_>>()?;
                }
                found.extend(rows);
            }
        }
        let mut pinned = 0;
        let mut counts: HashMap<(String, String), usize> = HashMap::new();
        let now = chrono::Utc::now().timestamp();
        for (id, account, folder) in found {
            let count = match counts.entry((account.clone(), folder.clone())) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let already = self.pinned_in_folder(&account, &folder, per_folder + 1)?;
                    e.insert(already.len())
                }
            };
            if *count >= per_folder {
                continue;
            }
            let added = self.write().execute(
                "INSERT INTO message_pins(account, folder, id, pinned) VALUES (?1,?2,?3,?4) ON CONFLICT DO NOTHING",
                params![account, folder, id, now],
            )?;
            if added > 0 {
                *count += 1;
                pinned += 1;
            }
        }
        if pinned > 0 {
            pins_changed();
        }
        Ok(pinned)
    }

    // Conversations split or merged by hand.

    /// Every conversation override, at most `MOST_OVERRIDES_READ`.
    pub fn thread_override_rows(&self) -> Result<Vec<ThreadOverrideRow>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT account, kind, key, grp FROM thread_overrides ORDER BY made DESC LIMIT ?1",
        )?;
        let rows = q.query_map([MOST_OVERRIDES_READ as i64], |r| {
            Ok(ThreadOverrideRow {
                account: r.get(0)?,
                kind: r.get(1)?,
                key: r.get(2)?,
                group: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Puts `keys` ((kind, key) of `account`'s messages) in the manual
    /// conversation `group`, and the messages of the manual conversations
    /// `absorbed` with them: one transaction, refused past
    /// `MOST_THREAD_OVERRIDES` for the account.
    pub fn save_thread_overrides(
        &self,
        account: &str,
        group: &str,
        keys: &[(u8, String)],
        absorbed: &[String],
    ) -> Result<()> {
        ensure!(
            !account.is_empty() && !group.is_empty() && group.len() <= MOST_KEY_BYTES,
            t!("threading-cant-change-conversation")
        );
        let now = chrono::Utc::now().timestamp();
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut absorb = tx.prepare_cached(
                "UPDATE thread_overrides SET grp=?3, made=?4 WHERE account=?1 AND grp=?2",
            )?;
            for old in absorbed.iter().filter(|g| *g != group) {
                absorb.execute(params![account, old, group, now])?;
            }
            let mut put = tx.prepare_cached(
                "INSERT INTO thread_overrides(account, kind, key, grp, made) VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT(account, kind, key) DO UPDATE SET grp=excluded.grp, made=excluded.made",
            )?;
            for (kind, key) in keys {
                if key.is_empty() || key.len() > MOST_KEY_BYTES {
                    continue;
                }
                put.execute(params![account, kind, key, group, now])?;
            }
        }
        let kept: i64 = tx.query_row(
            "SELECT COUNT(*) FROM thread_overrides WHERE account=?1",
            [account],
            |r| r.get(0),
        )?;
        ensure!(
            usize::try_from(kept).unwrap_or(usize::MAX) <= MOST_THREAD_OVERRIDES,
            t!("threading-too-many-overrides")
        );
        tx.commit()?;
        Ok(())
    }
    /// Forgets the manual conversation `group` of `account`: its messages
    /// are grouped as their headers and server say again. How many
    /// messages it held.
    pub fn forget_thread_group(&self, account: &str, group: &str) -> Result<usize> {
        Ok(self.write().execute(
            "DELETE FROM thread_overrides WHERE account=?1 AND grp=?2",
            params![account, group],
        )?)
    }
}

/// Carries the pins kept here of `account`'s folder `old` renamed `new`
/// (rows' ids `account:old:…` becoming `account:new:…`, an IMAP rename),
/// before the rows themselves are rewritten, so the triggers that drop a
/// pin whose row leaves its folder leave these alone.
pub(super) fn carry_pins_renamed(
    tx: &rusqlite::Transaction<'_>,
    account: &str,
    old: &str,
    new: &str,
) -> Result<()> {
    let from = format!("{account}:{old}:");
    let to = format!("{account}:{new}:");
    let end = format!("{from}\u{10FFFF}");
    tx.execute(
        "UPDATE OR REPLACE message_pins SET id=?3 || substr(id, length(?2)+1), folder=CASE WHEN folder=?5 THEN ?6 ELSE folder END WHERE account=?1 AND id >= ?2 AND id < ?4",
        params![
            account,
            from,
            to,
            end,
            Mailbox::Remote(old.to_owned()).key(),
            Mailbox::Remote(new.to_owned()).key()
        ],
    )?;
    pins_changed();
    Ok(())
}

/// Carries the pins kept here of `account`'s folder `old` moved or
/// renamed to `new`, its rows keeping their ids (JMAP, the APIs), before
/// the rows are moved.
pub(super) fn carry_pins_moved(
    tx: &rusqlite::Transaction<'_>,
    account: &str,
    old: &str,
    new: &str,
) -> Result<()> {
    tx.execute(
        "UPDATE OR REPLACE message_pins SET folder=?3 WHERE account=?1 AND folder=?2",
        params![
            account,
            Mailbox::Remote(old.to_owned()).key(),
            Mailbox::Remote(new.to_owned()).key()
        ],
    )?;
    pins_changed();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Store, PathBuf) {
        let path = std::env::temp_dir().join(format!("picacho-pins-{}", uuid::Uuid::new_v4()));
        (Store::open(&path).unwrap(), path)
    }
    fn row(id: &str, remote: &str, message_id: &str) -> Mail {
        Mail {
            id: id.into(),
            account: "a".into(),
            folder: Folder::Other,
            remote_folder: remote.into(),
            message_id: message_id.into(),
            date: 1_700_000_000,
            ..Mail::default()
        }
    }

    /// Pins the server keeps and pins kept here both count in their folder,
    /// each once; a pin kept here goes with its row, and when the row
    /// leaves the folder.
    #[test]
    fn pins_belong_to_their_folder() -> Result<()> {
        let (s, path) = store();
        let mut on_server = row("a:Work:1:1", "Work", "<1@x>");
        on_server.set_pinned(true);
        let here = row("a:Work:1:2", "Work", "<2@x>");
        let other = row("a:Home:1:3", "Home", "<3@x>");
        s.save_messages(&[on_server.clone(), here.clone(), other.clone()])?;
        s.set_local_pins(&[here.clone(), other.clone(), on_server.clone()], true)?;
        let work = Mailbox::Remote("Work".into()).key();
        let mut ids = s.pinned_in_folder("a", &work, 10)?;
        ids.sort();
        assert_eq!(ids, ["a:Work:1:1", "a:Work:1:2"]);
        assert_eq!(s.local_pins()?.len(), 3);
        // Moved out of Home (its row keeps its id, as JMAP's do).
        let mut moved = other.clone();
        moved.remote_folder = "Work".into();
        s.save_messages(&[moved])?;
        assert!(!s.local_pins()?.contains_key("a:Home:1:3"));
        // Gone from the cache.
        s.delete_ids("a", &["a:Work:1:2".to_owned()])?;
        assert_eq!(s.pinned_in_folder("a", &work, 10)?, ["a:Work:1:1"]);
        // Unpinned here.
        s.set_local_pins(&[on_server], false)?;
        assert!(s.local_pins()?.is_empty());
        drop(s);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A folder renamed keeps the pins of its messages, under their new ids.
    #[test]
    fn pins_follow_renamed_folders() -> Result<()> {
        let (s, path) = store();
        let m = row("a:Old:1:1", "Old", "<1@x>");
        s.save_messages(std::slice::from_ref(&m))?;
        s.set_local_pins(std::slice::from_ref(&m), true)?;
        s.rename_mailbox("a", "Old", "New")?;
        let pins = s.local_pins()?;
        assert_eq!(
            pins.get("a:New:1:1"),
            Some(&Mailbox::Remote("New".into()).key())
        );
        s.rename_remotes("a", &[("New".into(), "Newer".into())])?;
        assert_eq!(
            s.local_pins()?.get("a:New:1:1"),
            Some(&Mailbox::Remote("Newer".into()).key())
        );
        drop(s);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Pinned mail past the sync window stays; other old mail goes.
    #[test]
    fn pinned_mail_outlives_the_sync_window() -> Result<()> {
        let (s, path) = store();
        let mut old_pinned = row("a:INBOX:1:1", "INBOX", "<1@x>");
        old_pinned.folder = Folder::Inbox;
        old_pinned.set_pinned(true);
        let mut old = row("a:INBOX:1:2", "INBOX", "<2@x>");
        old.folder = Folder::Inbox;
        s.save_messages(&[old_pinned, old])?;
        let mailbox = Mailbox::Standard(Folder::Inbox);
        s.apply_changes(
            &mailbox,
            "a",
            "a:INBOX:1:",
            &[],
            &[],
            &[],
            Some(1_800_000_000),
        )?;
        assert!(s.message("a:INBOX:1:1")?.is_some());
        assert!(s.message("a:INBOX:1:2")?.is_none());
        drop(s);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Pins of older builds become pins kept here, no more than a folder
    /// takes.
    #[test]
    fn legacy_pins_are_adopted_within_the_limit() -> Result<()> {
        let (s, path) = store();
        let rows: Vec<Mail> = (1..=4)
            .map(|i| row(&format!("a:Work:1:{i}"), "Work", &format!("<{i}@x>")))
            .collect();
        s.save_messages(&rows)?;
        let keys: Vec<String> = ["<1@x>", "<2@x>", "a:Work:1:3", "<4@x>", "<gone@x>"]
            .iter()
            .map(|k| k.to_string())
            .collect();
        assert_eq!(s.adopt_legacy_pins(&keys, 3)?, 3);
        assert_eq!(s.local_pins()?.len(), 3);
        // Again: nothing more.
        assert_eq!(s.adopt_legacy_pins(&keys, 3)?, 0);
        drop(s);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Overrides are saved, absorbed into another conversation, and
    /// forgotten by conversation; an account keeps a bounded number.
    #[test]
    fn thread_overrides_are_kept_by_conversation() -> Result<()> {
        let (s, path) = store();
        s.save_thread_overrides(
            "a",
            "manual:1",
            &[(0, "1@x".into()), (0, "2@x".into())],
            &[],
        )?;
        s.save_thread_overrides(
            "a",
            "manual:2",
            &[(1, "a:row".into())],
            &["manual:1".into()],
        )?;
        let mut rows = s.thread_override_rows()?;
        rows.sort_by(|a, b| a.key.cmp(&b.key));
        assert!(rows.iter().all(|r| r.group == "manual:2"), "{rows:?}");
        assert_eq!(rows.len(), 3);
        assert_eq!(s.forget_thread_group("a", "manual:2")?, 3);
        assert!(s.thread_override_rows()?.is_empty());
        let many: Vec<(u8, String)> = (0..=MOST_THREAD_OVERRIDES)
            .map(|i| (0, format!("{i}@x")))
            .collect();
        assert!(
            s.save_thread_overrides("a", "manual:3", &many, &[])
                .is_err()
        );
        assert!(s.thread_override_rows()?.is_empty(), "rolled back");
        s.remove_account("a")?;
        drop(s);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }
}
