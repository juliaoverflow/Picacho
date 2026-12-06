//! The store's side of undoing what programs triaged
//! (`automation::triage`): the `automation_undo` table, a row per triage
//! command that changed something, by its token, until it expires
//! (`UNDO_FOR`). A child of `store` (for its connections), kept beside the
//! rest of what programs may ask.
//!
//! Local to this computer (never in settings sync), in the same database
//! as the mail (encrypted with it). A row holds what putting it back
//! needs: the messages' rows as they were before a move, their ids for a
//! mark or a snooze. Kept to the newest `UNDO_KEPT`, and to
//! `UNDO_KEPT_BYTES` together, in the transaction that adds one; expired
//! rows go then too.
use super::*;
use crate::manage::automation::{UNDO_KEPT, UNDO_KEPT_BYTES};

impl Store {
    /// Makes the table and its index, as the store opens.
    pub(super) fn open_undo(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS automation_undo (token TEXT PRIMARY KEY, created INTEGER NOT NULL, expires INTEGER NOT NULL, data TEXT NOT NULL);
             -- The oldest first, when the table is kept to its bounds.
             CREATE INDEX IF NOT EXISTS automation_undo_created ON automation_undo(created);",
        )?;
        Ok(())
    }

    /// Keeps `data` (JSON) under `token` until `expires` (Unix seconds),
    /// then forgets what expired by `now`, past `UNDO_KEPT` rows, and the
    /// oldest while the rows hold more than `UNDO_KEPT_BYTES`, the new one
    /// always kept.
    pub fn save_undo(&self, token: &str, now: i64, expires: i64, data: &str) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.prepare_cached(
            "INSERT OR REPLACE INTO automation_undo (token, created, expires, data) VALUES (?1,?2,?3,?4)",
        )?
        .execute(rusqlite::params![token, now, expires, data])?;
        tx.prepare_cached("DELETE FROM automation_undo WHERE expires <= ?1")?
            .execute([now])?;
        tx.prepare_cached(
            "DELETE FROM automation_undo WHERE token IN
               (SELECT token FROM automation_undo ORDER BY created DESC, rowid DESC LIMIT -1 OFFSET ?1)",
        )?
        .execute([UNDO_KEPT as i64])?;
        // The oldest go while the rest are too large together.
        loop {
            let (bytes, rows): (i64, i64) = tx
                .prepare_cached(
                    "SELECT COALESCE(SUM(length(data)), 0), COUNT(*) FROM automation_undo",
                )?
                .query_row([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            if bytes <= UNDO_KEPT_BYTES as i64 || rows <= 1 {
                break;
            }
            tx.prepare_cached(
                "DELETE FROM automation_undo WHERE token =
                   (SELECT token FROM automation_undo WHERE token <> ?1 ORDER BY created, rowid LIMIT 1)",
            )?
            .execute([token])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// What is kept under `token`, unless it expired by `now`.
    pub fn undo_entry(&self, token: &str, now: i64) -> Result<Option<String>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .prepare_cached("SELECT data FROM automation_undo WHERE token=?1 AND expires > ?2")?
            .query_row(rusqlite::params![token, now], |r| r.get(0))
            .optional()?)
    }

    /// Replaces what is kept under `token` (what is still to be put back),
    /// leaving when it expires as it was.
    pub fn update_undo(&self, token: &str, data: &str) -> Result<()> {
        self.write()
            .prepare_cached("UPDATE automation_undo SET data=?2 WHERE token=?1")?
            .execute(rusqlite::params![token, data])?;
        Ok(())
    }

    /// Forgets what is kept under `token`.
    pub fn remove_undo(&self, token: &str) -> Result<()> {
        self.write()
            .prepare_cached("DELETE FROM automation_undo WHERE token=?1")?
            .execute([token])?;
        Ok(())
    }
}
