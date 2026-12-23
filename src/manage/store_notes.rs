//! The store's side of the person's own notes (`backend::message_notes`,
//! `backend::journal`):
//!
//! - `message_notes`: notes on single messages, by account and the
//!   message's key (its Message-ID), each with when it last changed, shared
//!   with the account's other computers as a list (`backend::shared`);
//!   `message_notes_gone`, the ones removed lately, so another computer's
//!   older copy doesn't bring them back.
//! - `message_note_cache`: the notes an IMAP server keeps on its messages
//!   itself (ANNOTATE), as last read, to show while it can't be reached.
//! - `journal_notebooks` and `journal_notes`: the Notes view's notebooks
//!   (on this computer, or calendars on a CalDAV server that take journal
//!   entries) and their notes, each with whether it still has to be
//!   written to its server (`JournalState`).
//!
//! Every lookup is by primary key or an index; lists are bounded.
use super::*;
use rusqlite::OptionalExtension as _;

/// The most notes the Notes view lists at once (the newest).
pub const MOST_JOURNAL_NOTES: usize = 10_000;

/// Bumped by every change to the Notes view's tables, so what was read of
/// them is known to be current without reading them again (one counter
/// for every store a process opens: at worst, a needless read).
static JOURNAL_REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn journal_changed() {
    JOURNAL_REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The Notes view's tables' revision (`JOURNAL_REVISION`).
pub fn journal_revision() -> u64 {
    JOURNAL_REVISION.load(std::sync::atomic::Ordering::Relaxed)
}

/// Where a note of the Notes view stands with its server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalState {
    /// As the server has it (or kept on this computer only).
    Clean = 0,
    /// Changed here: to be written to its server.
    Dirty = 1,
    /// Deleted here: to be removed from its server, then forgotten.
    Deleted = 2,
}

impl JournalState {
    fn of(n: i64) -> Self {
        match n {
            1 => Self::Dirty,
            2 => Self::Deleted,
            _ => Self::Clean,
        }
    }
}

/// A note of the Notes view as kept: its notebook, UID, state, and data
/// (JSON, `backend::journal::UserNote`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalRow {
    pub notebook: String,
    pub uid: String,
    pub state: JournalState,
    pub data: String,
}

impl Store {
    /// Makes the tables, as the store opens.
    pub(super) fn open_notes(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS message_notes (account TEXT NOT NULL, key TEXT NOT NULL, text TEXT NOT NULL, changed INTEGER NOT NULL, PRIMARY KEY (account, key)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS message_notes_gone (account TEXT NOT NULL, key TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (account, key)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS message_notes_gone_at ON message_notes_gone(at);
             CREATE TABLE IF NOT EXISTS message_note_cache (account TEXT NOT NULL, key TEXT NOT NULL, text TEXT NOT NULL, PRIMARY KEY (account, key)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS journal_notebooks (id TEXT PRIMARY KEY, source TEXT NOT NULL, data TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS journal_notes (notebook TEXT NOT NULL, uid TEXT NOT NULL, modified INTEGER NOT NULL, state INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY (notebook, uid)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS journal_notes_modified ON journal_notes(modified DESC);
             CREATE INDEX IF NOT EXISTS journal_notes_waiting ON journal_notes(notebook) WHERE state<>0;",
        )?;
        Ok(())
    }

    // Notes on messages.

    /// The note on `account`'s message `key`, with when it changed.
    pub fn message_note_entry(&self, account: &str, key: &str) -> Option<(String, i64)> {
        self.read()
            .query_row(
                "SELECT text, changed FROM message_notes WHERE account=?1 AND key=?2",
                params![account, key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .ok()
            .flatten()
    }
    /// Every note on `account`'s messages: (key, text, changed).
    pub fn message_note_entries(&self, account: &str) -> Vec<(String, String, i64)> {
        let db = self.read();
        let Ok(mut q) =
            db.prepare_cached("SELECT key, text, changed FROM message_notes WHERE account=?1")
        else {
            return Vec::new();
        };
        q.query_map([account], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default()
    }
    /// The keys of `account`'s messages with notes (not removals waiting
    /// to reach a server).
    pub fn message_note_keys(&self, account: &str) -> HashSet<String> {
        let db = self.read();
        let Ok(mut q) =
            db.prepare_cached("SELECT key FROM message_notes WHERE account=?1 AND text<>''")
        else {
            return HashSet::new();
        };
        let mut keys: HashSet<String> = q
            .query_map([account], |r| r.get(0))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default();
        drop(q);
        if let Ok(mut q) = db.prepare_cached("SELECT key FROM message_note_cache WHERE account=?1")
        {
            keys.extend(
                q.query_map([account], |r| r.get::<_, String>(0))
                    .map(|rows| rows.filter_map(|r| r.ok()).collect::<Vec<_>>())
                    .unwrap_or_default(),
            );
        }
        keys
    }
    /// The notes on `account`'s messages removed lately: (key, when).
    pub fn message_notes_gone(&self, account: &str) -> Vec<(String, i64)> {
        let db = self.read();
        let Ok(mut q) =
            db.prepare_cached("SELECT key, at FROM message_notes_gone WHERE account=?1")
        else {
            return Vec::new();
        };
        q.query_map([account], |r| Ok((r.get(0)?, r.get(1)?)))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default()
    }
    /// How much `account`'s notes take as shared (octets of keys and text),
    /// and how many there are.
    pub fn message_notes_size(&self, account: &str) -> (usize, usize) {
        self.read()
            .query_row(
                "SELECT COALESCE(SUM(length(CAST(key AS BLOB)) + length(CAST(text AS BLOB))), 0), COUNT(*) FROM message_notes WHERE account=?1",
                [account],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
            )
            .map(|(a, b)| (a.max(0) as usize, b.max(0) as usize))
            .unwrap_or_default()
    }
    /// Sets (or, `None`, removes) the note on `account`'s message `key`,
    /// dated `now` (milliseconds); a removal is remembered as gone, and
    /// removals older than `forget_before` are forgotten.
    pub fn set_message_note_entry(
        &self,
        account: &str,
        key: &str,
        text: Option<&str>,
        now: i64,
        forget_before: i64,
    ) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        match text {
            Some(text) => {
                tx.execute(
                    "INSERT INTO message_notes (account, key, text, changed) VALUES (?1, ?2, ?3, ?4)
                       ON CONFLICT(account, key) DO UPDATE SET text=excluded.text, changed=excluded.changed",
                    params![account, key, text, now],
                )?;
                tx.execute(
                    "DELETE FROM message_notes_gone WHERE account=?1 AND key=?2",
                    params![account, key],
                )?;
            }
            None => {
                let had = tx.execute(
                    "DELETE FROM message_notes WHERE account=?1 AND key=?2",
                    params![account, key],
                )?;
                if had > 0 {
                    tx.execute(
                        "INSERT INTO message_notes_gone (account, key, at) VALUES (?1, ?2, ?3)
                           ON CONFLICT(account, key) DO UPDATE SET at=excluded.at",
                        params![account, key, now],
                    )?;
                }
            }
        }
        tx.execute(
            "DELETE FROM message_notes_gone WHERE at < ?1",
            [forget_before],
        )?;
        tx.commit()?;
        Ok(())
    }
    /// Replaces `account`'s notes and removals with a list merged with
    /// another computer's: only what differs is written.
    pub fn replace_message_notes(
        &self,
        account: &str,
        entries: &[(String, String, i64)],
        gone: &[(String, i64)],
    ) -> Result<()> {
        let before: HashMap<String, (String, i64)> = self
            .message_note_entries(account)
            .into_iter()
            .map(|(k, t, c)| (k, (t, c)))
            .collect();
        let gone_before: HashMap<String, i64> =
            self.message_notes_gone(account).into_iter().collect();
        let mut db = self.write();
        let tx = db.transaction()?;
        let wanted: HashSet<&str> = entries.iter().map(|(k, _, _)| k.as_str()).collect();
        for key in before.keys().filter(|k| !wanted.contains(k.as_str())) {
            tx.execute(
                "DELETE FROM message_notes WHERE account=?1 AND key=?2",
                params![account, key],
            )?;
        }
        for (key, text, changed) in entries {
            if before.get(key) != Some(&(text.clone(), *changed)) {
                tx.execute(
                    "INSERT INTO message_notes (account, key, text, changed) VALUES (?1, ?2, ?3, ?4)
                       ON CONFLICT(account, key) DO UPDATE SET text=excluded.text, changed=excluded.changed",
                    params![account, key, text, changed],
                )?;
            }
        }
        let wanted: HashSet<&str> = gone.iter().map(|(k, _)| k.as_str()).collect();
        for key in gone_before.keys().filter(|k| !wanted.contains(k.as_str())) {
            tx.execute(
                "DELETE FROM message_notes_gone WHERE account=?1 AND key=?2",
                params![account, key],
            )?;
        }
        for (key, at) in gone {
            if gone_before.get(key) != Some(at) {
                tx.execute(
                    "INSERT INTO message_notes_gone (account, key, at) VALUES (?1, ?2, ?3)
                       ON CONFLICT(account, key) DO UPDATE SET at=excluded.at",
                    params![account, key, at],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    /// The note an IMAP server keeps on `account`'s message `key`, as last
    /// read.
    pub fn cached_message_note(&self, account: &str, key: &str) -> Option<String> {
        self.read()
            .query_row(
                "SELECT text FROM message_note_cache WHERE account=?1 AND key=?2",
                params![account, key],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
    }
    /// Keeps (or, `None`, forgets) what an IMAP server's note on
    /// `account`'s message `key` says.
    pub fn cache_message_note(&self, account: &str, key: &str, text: Option<&str>) -> Result<()> {
        let db = self.write();
        match text {
            Some(text) => db.execute(
                "INSERT INTO message_note_cache (account, key, text) VALUES (?1, ?2, ?3)
                   ON CONFLICT(account, key) DO UPDATE SET text=excluded.text",
                params![account, key, text],
            )?,
            None => db.execute(
                "DELETE FROM message_note_cache WHERE account=?1 AND key=?2",
                params![account, key],
            )?,
        };
        Ok(())
    }

    // The Notes view.

    /// Every notebook kept: (id, source, data).
    pub fn journal_notebooks(&self) -> Vec<(String, String, String)> {
        let db = self.read();
        let Ok(mut q) = db.prepare_cached("SELECT id, source, data FROM journal_notebooks") else {
            return Vec::new();
        };
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default()
    }
    /// Keeps notebook `id` of `source` as `data`.
    pub fn save_journal_notebook(&self, id: &str, source: &str, data: &str) -> Result<()> {
        self.write().execute(
            "INSERT INTO journal_notebooks (id, source, data) VALUES (?1, ?2, ?3)
               ON CONFLICT(id) DO UPDATE SET source=excluded.source, data=excluded.data",
            params![id, source, data],
        )?;
        journal_changed();
        Ok(())
    }
    /// Forgets notebook `id` and its notes.
    pub fn remove_journal_notebook(&self, id: &str) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute("DELETE FROM journal_notes WHERE notebook=?1", [id])?;
        tx.execute("DELETE FROM journal_notebooks WHERE id=?1", [id])?;
        tx.commit()?;
        journal_changed();
        Ok(())
    }
    /// The notes not deleted, in `notebook` or every one, newest first, at
    /// most `MOST_JOURNAL_NOTES`.
    pub fn journal_notes(&self, notebook: Option<&str>) -> Vec<JournalRow> {
        let db = self.read();
        let row = |r: &rusqlite::Row| {
            Ok(JournalRow {
                notebook: r.get(0)?,
                uid: r.get(1)?,
                state: JournalState::of(r.get(2)?),
                data: r.get(3)?,
            })
        };
        let most = MOST_JOURNAL_NOTES as i64;
        let rows = match notebook {
            Some(nb) => db
                .prepare_cached(
                    "SELECT notebook, uid, state, data FROM journal_notes WHERE notebook=?1 AND state<>2 ORDER BY modified DESC LIMIT ?2",
                )
                .and_then(|mut q| {
                    q.query_map(params![nb, most], row)
                        .map(|rows| rows.filter_map(|r| r.ok()).collect::<Vec<_>>())
                }),
            None => db
                .prepare_cached(
                    "SELECT notebook, uid, state, data FROM journal_notes WHERE state<>2 ORDER BY modified DESC LIMIT ?1",
                )
                .and_then(|mut q| {
                    q.query_map([most], row)
                        .map(|rows| rows.filter_map(|r| r.ok()).collect::<Vec<_>>())
                }),
        };
        rows.unwrap_or_default()
    }
    /// Every note of `notebook`, deleted ones too (for syncing it).
    pub fn journal_notes_all(&self, notebook: &str) -> Vec<JournalRow> {
        let db = self.read();
        let Ok(mut q) = db.prepare_cached(
            "SELECT notebook, uid, state, data FROM journal_notes WHERE notebook=?1",
        ) else {
            return Vec::new();
        };
        q.query_map([notebook], |r| {
            Ok(JournalRow {
                notebook: r.get(0)?,
                uid: r.get(1)?,
                state: JournalState::of(r.get(2)?),
                data: r.get(3)?,
            })
        })
        .map(|rows| rows.filter_map(|r| r.ok()).collect())
        .unwrap_or_default()
    }
    /// The notes of `notebook` waiting to be written to (or removed from)
    /// its server.
    pub fn journal_waiting(&self, notebook: &str) -> Vec<JournalRow> {
        let db = self.read();
        let Ok(mut q) = db.prepare_cached(
            "SELECT notebook, uid, state, data FROM journal_notes WHERE notebook=?1 AND state<>0",
        ) else {
            return Vec::new();
        };
        q.query_map([notebook], |r| {
            Ok(JournalRow {
                notebook: r.get(0)?,
                uid: r.get(1)?,
                state: JournalState::of(r.get(2)?),
                data: r.get(3)?,
            })
        })
        .map(|rows| rows.filter_map(|r| r.ok()).collect())
        .unwrap_or_default()
    }
    /// Note `uid` of `notebook`, deleted or not.
    pub fn journal_note(&self, notebook: &str, uid: &str) -> Option<JournalRow> {
        self.read()
            .query_row(
                "SELECT notebook, uid, state, data FROM journal_notes WHERE notebook=?1 AND uid=?2",
                params![notebook, uid],
                |r| {
                    Ok(JournalRow {
                        notebook: r.get(0)?,
                        uid: r.get(1)?,
                        state: JournalState::of(r.get(2)?),
                        data: r.get(3)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }
    /// Keeps note `uid` of `notebook`.
    pub fn save_journal_note(
        &self,
        notebook: &str,
        uid: &str,
        modified: i64,
        state: JournalState,
        data: &str,
    ) -> Result<()> {
        self.write().execute(
            "INSERT INTO journal_notes (notebook, uid, modified, state, data) VALUES (?1, ?2, ?3, ?4, ?5)
               ON CONFLICT(notebook, uid) DO UPDATE SET modified=excluded.modified, state=excluded.state, data=excluded.data",
            params![notebook, uid, modified, state as i64, data],
        )?;
        journal_changed();
        Ok(())
    }
    /// Forgets note `uid` of `notebook`.
    pub fn remove_journal_note(&self, notebook: &str, uid: &str) -> Result<()> {
        self.write().execute(
            "DELETE FROM journal_notes WHERE notebook=?1 AND uid=?2",
            params![notebook, uid],
        )?;
        journal_changed();
        Ok(())
    }
    /// Applies what reading a notebook from its server found, at once:
    /// `upserts` (uid, modified, data) written as clean, `removed` UIDs
    /// forgotten. Notes changed here meanwhile (not clean) are left alone.
    pub fn apply_journal_read(
        &self,
        notebook: &str,
        upserts: &[(String, i64, String)],
        removed: &[String],
    ) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        for uid in removed {
            tx.execute(
                "DELETE FROM journal_notes WHERE notebook=?1 AND uid=?2 AND state=0",
                params![notebook, uid],
            )?;
        }
        for (uid, modified, data) in upserts {
            tx.execute(
                "INSERT INTO journal_notes (notebook, uid, modified, state, data) VALUES (?1, ?2, ?3, 0, ?4)
                   ON CONFLICT(notebook, uid) DO UPDATE SET modified=excluded.modified, data=excluded.data WHERE state=0",
                params![notebook, uid, modified, data],
            )?;
        }
        tx.commit()?;
        journal_changed();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Store, std::path::PathBuf) {
        let path =
            crate::sys::temp_dir().join(format!("picacho-notes-{}.db", uuid::Uuid::new_v4()));
        (Store::open(&path).unwrap(), path)
    }

    #[test]
    fn message_notes_set_remove_and_merge() -> Result<()> {
        let (s, path) = store();
        s.set_message_note_entry("a", "<m1@x>", Some("Call Bo"), 10, 0)?;
        s.set_message_note_entry("a", "<m2@x>", Some("Pay"), 11, 0)?;
        s.set_message_note_entry("b", "<m1@x>", Some("Other account"), 12, 0)?;
        assert_eq!(
            s.message_note_entry("a", "<m1@x>"),
            Some(("Call Bo".into(), 10))
        );
        assert_eq!(s.message_notes_size("a").1, 2);
        s.set_message_note_entry("a", "<m2@x>", None, 20, 0)?;
        assert_eq!(s.message_notes_gone("a"), [("<m2@x>".to_owned(), 20)]);
        assert!(s.message_note_keys("a").contains("<m1@x>"));
        assert!(!s.message_note_keys("a").contains("<m2@x>"));
        // Old removals are forgotten as new changes are made.
        s.set_message_note_entry("a", "<m3@x>", Some("x"), 30, 25)?;
        assert!(s.message_notes_gone("a").is_empty());
        s.replace_message_notes(
            "a",
            &[("<m3@x>".into(), "y".into(), 40)],
            &[("<m1@x>".into(), 41)],
        )?;
        assert_eq!(
            s.message_note_entries("a"),
            [("<m3@x>".to_owned(), "y".to_owned(), 40)]
        );
        assert_eq!(s.message_notes_gone("a"), [("<m1@x>".to_owned(), 41)]);
        assert_eq!(s.message_note_entries("b").len(), 1);
        s.cache_message_note("a", "<m9@x>", Some("server's"))?;
        assert_eq!(
            s.cached_message_note("a", "<m9@x>").as_deref(),
            Some("server's")
        );
        assert!(s.message_note_keys("a").contains("<m9@x>"));
        s.cache_message_note("a", "<m9@x>", None)?;
        assert_eq!(s.cached_message_note("a", "<m9@x>"), None);
        s.remove_account("a")?;
        assert!(s.message_note_entries("a").is_empty());
        assert!(s.message_notes_gone("a").is_empty());
        drop(s);
        let _ = crate::sys::fs::remove_file(path);
        Ok(())
    }

    #[test]
    fn journal_notes_keep_what_changed_here_over_a_read() -> Result<()> {
        let (s, path) = store();
        s.save_journal_notebook("local:1", "local", "{}")?;
        s.save_journal_note("local:1", "u1", 5, JournalState::Clean, "{\"a\":1}")?;
        s.save_journal_note("local:1", "u2", 9, JournalState::Dirty, "{\"a\":2}")?;
        s.save_journal_note("local:1", "u3", 7, JournalState::Deleted, "{}")?;
        let listed: Vec<String> = s.journal_notes(None).into_iter().map(|r| r.uid).collect();
        assert_eq!(listed, ["u2", "u1"], "newest first, deleted ones hidden");
        assert_eq!(s.journal_waiting("local:1").len(), 2);
        s.apply_journal_read(
            "local:1",
            &[
                ("u1".into(), 6, "{\"server\":1}".into()),
                ("u2".into(), 6, "{\"server\":2}".into()),
                ("u4".into(), 1, "{}".into()),
            ],
            &["u3".into()],
        )?;
        assert_eq!(
            s.journal_note("local:1", "u1").unwrap().data,
            "{\"server\":1}"
        );
        // Changed here: kept until written.
        assert_eq!(s.journal_note("local:1", "u2").unwrap().data, "{\"a\":2}");
        assert_eq!(
            s.journal_note("local:1", "u3").unwrap().state,
            JournalState::Deleted
        );
        assert!(s.journal_note("local:1", "u4").is_some());
        s.remove_journal_notebook("local:1")?;
        assert!(s.journal_notes_all("local:1").is_empty());
        assert!(s.journal_notebooks().is_empty());
        drop(s);
        let _ = crate::sys::fs::remove_file(path);
        Ok(())
    }
}
