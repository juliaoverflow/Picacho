//! The store's side of idempotency keys (`automation::replays`): the
//! `automation_replays` table, a row per key whose change was done, with
//! the request's digest and the answer given, until it expires
//! (`REPLAY_FOR`). A child of `store` (for its connections), kept beside
//! the rest of what programs may ask.
//!
//! It's what lets a retry reach another process than the first answer
//! did (the command line answering itself is a process of its own each
//! time; the window it hands over to is another) and still not be done
//! twice. Local to this computer (never in settings sync), in the same
//! database as the mail (encrypted with it). Kept to the newest
//! `REPLAYS_KEPT`, and to `REPLAYS_KEPT_BYTES` together, in the transaction
//! that adds one; expired rows go then too.
use super::*;
use crate::manage::automation::{REPLAYS_KEPT, REPLAYS_KEPT_BYTES};

impl Store {
    /// Makes the table and its index, as the store opens.
    pub(super) fn open_replays(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS automation_replays (key TEXT PRIMARY KEY, digest BLOB NOT NULL, created INTEGER NOT NULL, expires INTEGER NOT NULL, reply TEXT NOT NULL);
             -- The oldest first, when the table is kept to its bounds.
             CREATE INDEX IF NOT EXISTS automation_replays_created ON automation_replays(created);",
        )?;
        Ok(())
    }

    /// Keeps `reply` (JSON) for `key`, given with a request of `digest`,
    /// until `expires` (Unix seconds); then forgets what expired by `now`,
    /// past `REPLAYS_KEPT` rows, and the oldest while the rows hold more
    /// than `REPLAYS_KEPT_BYTES`, the new one always kept.
    pub fn save_replay(
        &self,
        key: &str,
        digest: &[u8; 32],
        now: i64,
        expires: i64,
        reply: &str,
    ) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.prepare_cached(
            "INSERT OR REPLACE INTO automation_replays (key, digest, created, expires, reply) VALUES (?1,?2,?3,?4,?5)",
        )?
        .execute(rusqlite::params![key, &digest[..], now, expires, reply])?;
        tx.prepare_cached("DELETE FROM automation_replays WHERE expires <= ?1")?
            .execute([now])?;
        tx.prepare_cached(
            "DELETE FROM automation_replays WHERE key IN
               (SELECT key FROM automation_replays ORDER BY created DESC, rowid DESC LIMIT -1 OFFSET ?1)",
        )?
        .execute([REPLAYS_KEPT as i64])?;
        loop {
            let (bytes, rows): (i64, i64) = tx
                .prepare_cached(
                    "SELECT COALESCE(SUM(length(reply)), 0), COUNT(*) FROM automation_replays",
                )?
                .query_row([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            if bytes <= REPLAYS_KEPT_BYTES as i64 || rows <= 1 {
                break;
            }
            tx.prepare_cached(
                "DELETE FROM automation_replays WHERE key =
                   (SELECT key FROM automation_replays WHERE key <> ?1 ORDER BY created, rowid LIMIT 1)",
            )?
            .execute([key])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The digest and answer kept for `key`, unless it expired by `now`.
    pub fn replay_entry(&self, key: &str, now: i64) -> Result<Option<(Vec<u8>, String)>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .read()
            .prepare_cached(
                "SELECT digest, reply FROM automation_replays WHERE key=?1 AND expires > ?2",
            )?
            .query_row(rusqlite::params![key, now], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?)
    }
}
