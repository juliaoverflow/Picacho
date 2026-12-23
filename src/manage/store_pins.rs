//! The store's side of pinned mail and of conversations split or merged by
//! hand (`manage::pins`, `manage::threading`):
//!
//! - Pins a server keeps are in each message's row (`Mail::pinned`, the
//!   JSON's `pinned`), found by the partial index `pinned`.
//! - `shared_pins`: pins kept by Picacho rather than the server, for mail
//!   whose server can't keep them (POP3, the Gmail API, Proton, an IMAP
//!   mailbox that refuses new keywords): by account, the folder the message
//!   was pinned in (`Mailbox::key`) and its Message-ID, so they're the same
//!   on every computer of the account and shared through its server as a
//!   list (`pins::PINS_LIST`), with `shared_pins_gone`, the ones unpinned
//!   lately. Each resolves to the rows cached in that folder with that
//!   Message-ID as it's read (`local_pins`, by the `message_id` index).
//! - `message_pins`: pins of messages without a Message-ID, which can't be
//!   shared: by account, folder and row id; triggers drop one when its row
//!   goes or leaves that folder.
//!
//! A pin belongs to its folder: moving a message unpins it
//! (`Backend::change_many`), and folder renames carry pins along
//! (`carry_pins_renamed`, `carry_pins_moved`).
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
pub const MOST_KEY_BYTES: usize = 998;
/// The longest folder key a pin is kept under.
pub const MOST_FOLDER_BYTES: usize = 2048;

/// Held while pins kept here are changed, and while the shared list of
/// them is read, merged and written back (`pins::PINS_LIST`), so neither
/// writes over the other.
pub static PINS_GUARD: Mutex<()> = Mutex::new(());

/// Pins kept here, and unpinned lately, of one account: (folder,
/// Message-ID, when in milliseconds since the epoch).
pub type SharedPinRows = Vec<(String, String, i64)>;

/// Bumped by every change made to `message_pins` here, so what was read of
/// it is known to be current without reading it again (one counter for
/// every store a process opens: at worst, a needless read). Pins dropped
/// by the triggers aren't counted: their rows are gone from that folder.
static PINS_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(super) fn pins_changed() {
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
             CREATE TABLE IF NOT EXISTS shared_pins (account TEXT NOT NULL, folder TEXT NOT NULL, message_id TEXT NOT NULL, changed INTEGER NOT NULL, PRIMARY KEY (account, folder, message_id)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS shared_pins_gone (account TEXT NOT NULL, folder TEXT NOT NULL, message_id TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (account, folder, message_id)) WITHOUT ROWID;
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
        // Each shared pin's rows found by the `message_id` index.
        let mut q = db.prepare_cached(
            "SELECT p.id, p.folder FROM message_pins p JOIN messages m ON m.id=p.id AND m.folder=p.folder
             UNION ALL
             SELECT m.id, p.folder FROM shared_pins p JOIN messages m ON json_extract(m.data,'$.message_id')=p.message_id AND m.account=p.account AND m.folder=p.folder
             LIMIT ?1",
        )?;
        let rows = q.query_map([MOST_LOCAL_PINS as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
    /// Pins (`on`) or unpins `mails` on this computer only, each in the
    /// folder it's in now. Pinning past `MOST_LOCAL_PINS` is refused.
    /// A message is pinned by its Message-ID (shared with the account's
    /// other computers), or by its row where it has none.
    pub fn set_local_pins(&self, mails: &[Mail], on: bool) -> Result<()> {
        if mails.is_empty() {
            return Ok(());
        }
        let _held = PINS_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let now = crate::manage::backend::shared::now_ms();
        let forget_before = now - crate::manage::backend::shared::GONE_FOR_MS;
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut changed = 0;
        {
            let mut pin_row = tx.prepare_cached(
                "INSERT INTO message_pins(account, folder, id, pinned) VALUES (?1,?2,?3,?4) ON CONFLICT DO NOTHING",
            )?;
            let mut unpin_row =
                tx.prepare_cached("DELETE FROM message_pins WHERE account=?1 AND id=?2")?;
            let mut pin = tx.prepare_cached(
                "INSERT INTO shared_pins(account, folder, message_id, changed) VALUES (?1,?2,?3,?4) ON CONFLICT DO NOTHING",
            )?;
            let mut unpin = tx.prepare_cached(
                "DELETE FROM shared_pins WHERE account=?1 AND folder=?2 AND message_id=?3",
            )?;
            let mut not_gone = tx.prepare_cached(
                "DELETE FROM shared_pins_gone WHERE account=?1 AND folder=?2 AND message_id=?3",
            )?;
            let mut gone = tx.prepare_cached(
                "INSERT INTO shared_pins_gone(account, folder, message_id, at) VALUES (?1,?2,?3,?4)
                 ON CONFLICT(account, folder, message_id) DO UPDATE SET at=excluded.at",
            )?;
            for m in mails {
                let folder = m.mailbox().key();
                let message_id = m.message_id.as_str();
                let shared = !message_id.trim().is_empty()
                    && message_id.len() <= MOST_KEY_BYTES
                    && folder.len() <= MOST_FOLDER_BYTES;
                match (on, shared) {
                    (true, true) => {
                        changed += pin.execute(params![m.account, folder, message_id, now])?;
                        not_gone.execute(params![m.account, folder, message_id])?;
                    }
                    (true, false) => {
                        changed += pin_row.execute(params![m.account, folder, m.id, now / 1000])?;
                    }
                    (false, _) => {
                        changed += unpin_row.execute(params![m.account, m.id])?;
                        if shared {
                            let had = unpin.execute(params![m.account, folder, message_id])?;
                            if had > 0 {
                                gone.execute(params![m.account, folder, message_id, now])?;
                            }
                            changed += had;
                        }
                    }
                }
            }
        }
        if changed == 0 {
            return Ok(());
        }
        if on {
            let kept: i64 = tx.query_row(
                "SELECT (SELECT COUNT(*) FROM message_pins) + (SELECT COUNT(*) FROM shared_pins)",
                [],
                |r| r.get(0),
            )?;
            ensure!(
                usize::try_from(kept).unwrap_or(usize::MAX) <= MOST_LOCAL_PINS,
                t!("pins-too-many-kept")
            );
        }
        tx.execute(
            "DELETE FROM shared_pins_gone WHERE at < ?1",
            [forget_before],
        )?;
        tx.commit()?;
        pins_changed();
        Ok(())
    }
    /// `account`'s pins kept here by Message-ID, and those unpinned lately,
    /// at most `MOST_LOCAL_PINS` of each: what's shared.
    pub fn shared_pins(&self, account: &str) -> Result<(SharedPinRows, SharedPinRows)> {
        let db = self.read();
        let read = |sql: &str| -> Result<SharedPinRows> {
            let mut q = db.prepare_cached(sql)?;
            let rows = q.query_map(params![account, MOST_LOCAL_PINS as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?;
            Ok(rows.collect::<rusqlite::Result<_>>()?)
        };
        Ok((
            read("SELECT folder, message_id, changed FROM shared_pins WHERE account=?1 LIMIT ?2")?,
            read("SELECT folder, message_id, at FROM shared_pins_gone WHERE account=?1 LIMIT ?2")?,
        ))
    }
    /// Makes `account`'s pins kept here by Message-ID, and those unpinned
    /// lately, `entries` and `gone` (the list merged with another
    /// computer's). The caller holds `PINS_GUARD`.
    pub fn replace_shared_pins(
        &self,
        account: &str,
        entries: &[(String, String, i64)],
        gone: &[(String, String, i64)],
    ) -> Result<()> {
        let (before, gone_before) = self.shared_pins(account)?;
        if before.len() == entries.len()
            && gone_before.len() == gone.len()
            && {
                let a: HashSet<&(String, String, i64)> = before.iter().collect();
                entries.iter().all(|e| a.contains(e))
            }
            && {
                let a: HashSet<&(String, String, i64)> = gone_before.iter().collect();
                gone.iter().all(|e| a.contains(e))
            }
        {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute("DELETE FROM shared_pins WHERE account=?1", [account])?;
        tx.execute("DELETE FROM shared_pins_gone WHERE account=?1", [account])?;
        {
            let mut put = tx.prepare_cached(
                "INSERT OR REPLACE INTO shared_pins(account, folder, message_id, changed) VALUES (?1,?2,?3,?4)",
            )?;
            for (folder, message_id, changed) in entries.iter().take(MOST_LOCAL_PINS) {
                put.execute(params![account, folder, message_id, changed])?;
            }
            let mut put = tx.prepare_cached(
                "INSERT OR REPLACE INTO shared_pins_gone(account, folder, message_id, at) VALUES (?1,?2,?3,?4)",
            )?;
            for (folder, message_id, at) in gone.iter().take(MOST_LOCAL_PINS) {
                put.execute(params![account, folder, message_id, at])?;
            }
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
             UNION
             SELECT m.id FROM shared_pins p JOIN messages m ON json_extract(m.data,'$.message_id')=p.message_id AND m.account=p.account AND m.folder=p.folder WHERE p.account=?1 AND p.folder=?2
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
        let mut found: Vec<(String, String, String, String)> = Vec::new();
        {
            let db = self.read();
            let mut by_message_id = db.prepare_cached(
                "SELECT id, account, folder, json_extract(data,'$.message_id') FROM messages WHERE json_extract(data,'$.message_id')=?1 LIMIT ?2",
            )?;
            let mut by_id = db.prepare_cached(
                "SELECT id, account, folder, coalesce(json_extract(data,'$.message_id'),'') FROM messages WHERE id=?1",
            )?;
            for key in keys.iter().take(MOST_LEGACY_PINS) {
                if key.is_empty() || key.len() > MOST_KEY_BYTES {
                    continue;
                }
                let read = |r: &rusqlite::Row<'_>| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?));
                let mut rows: Vec<(String, String, String, String)> = by_message_id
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
        let mut adopted: Vec<Mail> = Vec::new();
        let mut counts: HashMap<(String, String), usize> = HashMap::new();
        for (id, account, folder, message_id) in found {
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
            let Some(m) = self.message(&id)? else {
                continue;
            };
            // Copies of one message in one folder are pinned once.
            if adopted.iter().any(|x| {
                x.account == account
                    && x.mailbox() == m.mailbox()
                    && (x.id == m.id || (!message_id.is_empty() && x.message_id == message_id))
            }) {
                continue;
            }
            *count += 1;
            adopted.push(m);
        }
        let pinned = adopted.len();
        self.set_local_pins(&adopted, true)?;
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
    tx.execute(
        "UPDATE OR REPLACE shared_pins SET folder=?3 WHERE account=?1 AND folder=?2",
        params![
            account,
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
    tx.execute(
        "UPDATE OR REPLACE shared_pins SET folder=?3 WHERE account=?1 AND folder=?2",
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
        let path = crate::sys::temp_dir().join(format!("picacho-pins-{}", uuid::Uuid::new_v4()));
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
        let _ = crate::sys::fs::remove_dir_all(path);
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
        let _ = crate::sys::fs::remove_dir_all(path);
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
        let _ = crate::sys::fs::remove_dir_all(path);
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
        let _ = crate::sys::fs::remove_dir_all(path);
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
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }
}
