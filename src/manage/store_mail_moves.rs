//! The store's side of moving mail between accounts (`mail_move.rs`): the
//! `mail_moves` table, one row per source account holding the move as
//! JSON (what `Backend` writes; the store doesn't read it), and
//! `mail_move_keys`, what each source folder's messages were copied as
//! (their Message-ID, or a digest of their headers), so a move that
//! stopped takes up where it was and copies nothing twice; and
//! `mail_move_done`, the messages handled of sources without UIDs.
//!
//! Not preferences, so never backed up. Cleared with the source account.
use super::*;
use rusqlite::OptionalExtension as _;

/// A move's JSON kept at most, in bytes.
const MOVE_BYTES: usize = 4 * 1024 * 1024;
/// A key or a folder name kept at most, in bytes.
pub const MAIL_MOVE_KEY_BYTES: usize = 1_000;

impl Store {
    /// Every move kept: (source account, its JSON).
    pub fn mail_moves(&self) -> Result<Vec<(String, String)>> {
        let db = self.read();
        let mut rows = db.prepare("SELECT account, data FROM mail_moves ORDER BY account")?;
        let found = rows
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
        Ok(found
            .into_iter()
            .filter(|(_, data)| data.len() <= MOVE_BYTES)
            .collect())
    }

    /// The move out of `account`, if one is kept.
    pub fn mail_move(&self, account: &str) -> Result<Option<String>> {
        Ok(self
            .read()
            .query_row(
                "SELECT data FROM mail_moves WHERE account=?1",
                [account],
                |r| r.get(0),
            )
            .optional()?
            .filter(|data: &String| data.len() <= MOVE_BYTES))
    }

    /// Keeps the move out of `account` as `data`, in place of what was.
    pub fn save_mail_move(&self, account: &str, data: &str) -> Result<()> {
        ensure!(data.len() <= MOVE_BYTES, "move too large to keep");
        self.write().execute(
            "INSERT OR REPLACE INTO mail_moves (account, data) VALUES (?1, ?2)",
            params![account, data],
        )?;
        Ok(())
    }

    /// Forgets the move out of `account` and what it copied.
    pub fn forget_mail_move(&self, account: &str) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute("DELETE FROM mail_moves WHERE account=?1", [account])?;
        tx.execute("DELETE FROM mail_move_keys WHERE account=?1", [account])?;
        tx.execute("DELETE FROM mail_move_done WHERE account=?1", [account])?;
        tx.commit()?;
        Ok(())
    }

    /// Notes that the messages `keys` of `account`'s folder `folder` were
    /// copied.
    pub fn note_mail_move_keys(&self, account: &str, folder: &str, keys: &[String]) -> Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut insert = tx.prepare_cached(
                "INSERT OR IGNORE INTO mail_move_keys (account, folder, key) VALUES (?1, ?2, ?3)",
            )?;
            for key in keys.iter().filter(|k| k.len() <= MAIL_MOVE_KEY_BYTES) {
                insert.execute(params![account, folder, key])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Notes that the messages `ids` of `account`'s folder `folder` were
    /// handled (for sources without UIDs, whose ids are their own).
    pub fn note_mail_move_done(&self, account: &str, folder: &str, ids: &[String]) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut insert = tx.prepare_cached(
                "INSERT OR IGNORE INTO mail_move_done (account, folder, id) VALUES (?1, ?2, ?3)",
            )?;
            for id in ids.iter().filter(|i| i.len() <= MAIL_MOVE_KEY_BYTES) {
                insert.execute(params![account, folder, id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The messages of `account`'s folder `folder` handled already.
    pub fn mail_move_done(
        &self,
        account: &str,
        folder: &str,
    ) -> Result<std::collections::HashSet<String>> {
        let db = self.read();
        let ids = db
            .prepare("SELECT id FROM mail_move_done WHERE account=?1 AND folder=?2")?
            .query_map(params![account, folder], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }

    /// What the move out of `account` copied: from `folder`, or from any.
    pub fn mail_move_keys(
        &self,
        account: &str,
        folder: Option<&str>,
    ) -> Result<std::collections::HashSet<String>> {
        let db = self.read();
        let keys = match folder {
            Some(folder) => db
                .prepare("SELECT key FROM mail_move_keys WHERE account=?1 AND folder=?2")?
                .query_map(params![account, folder], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?,
            None => db
                .prepare("SELECT key FROM mail_move_keys WHERE account=?1")?
                .query_map([account], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?,
        };
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_and_their_keys_are_kept_and_forgotten_together() -> Result<()> {
        let path = crate::sys::temp_dir().join(format!("pinal-moves-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path)?;
        store.save_mail_move("a", "{\"x\":1}")?;
        store.save_mail_move("a", "{\"x\":2}")?;
        store.save_mail_move("b", "{}")?;
        assert_eq!(store.mail_move("a")?.as_deref(), Some("{\"x\":2}"));
        assert_eq!(store.mail_moves()?.len(), 2);
        store.note_mail_move_keys("a", "INBOX", &["m:1".into(), "m:2".into()])?;
        store.note_mail_move_keys("a", "Work", &["m:2".into(), "m:3".into()])?;
        store.note_mail_move_keys("b", "INBOX", &["m:9".into()])?;
        assert_eq!(store.mail_move_keys("a", Some("INBOX"))?.len(), 2);
        assert_eq!(store.mail_move_keys("a", None)?.len(), 3);
        store.note_mail_move_done("a", "f", &["1".into(), "2".into()])?;
        assert_eq!(store.mail_move_done("a", "f")?.len(), 2);
        store.forget_mail_move("a")?;
        assert!(store.mail_move_done("a", "f")?.is_empty());
        assert_eq!(store.mail_move("a")?, None);
        assert!(store.mail_move_keys("a", None)?.is_empty());
        assert_eq!(store.mail_move_keys("b", None)?.len(), 1);
        // The source account's removal takes its move along.
        store.remove_account("b")?;
        assert!(store.mail_moves()?.is_empty());
        assert!(store.mail_move_keys("b", None)?.is_empty());
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(&path);
        Ok(())
    }
}
