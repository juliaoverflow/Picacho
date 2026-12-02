//! The store's side of the summary cache (`summarize::cache`): the
//! `summaries` table, one row per message, thread or digest, model and
//! language (`key`, a SHA-256 digest of them), holding what was summarized
//! (`fingerprint`, a digest of the text the model read: a row whose mail
//! changed is a miss), who wrote it and the summary.
//!
//! Never asked to keep a summary of encrypted mail (`summarize::cache`
//! keeps those in memory). Bounded: past `MAX_ROWS` rows the least
//! recently used go, down to `PRUNE_TO`; a summary is at most
//! `summarize::output::SUMMARY_BYTES`.
//!
//! And the threads waiting to be summarized as mail arrives
//! (`summarize::ahead`): the `summary_queue` table, one row per thread
//! (`key`), holding only its account and its messages' store ids (no
//! text, so encrypted mail's threads wait here too), how often writing it
//! failed and when it was noted. At most `QUEUED` rows, the oldest noted
//! going first; rows read back are checked (`queued_row`), and one that
//! doesn't check out is dropped.
use super::*;
use rusqlite::OptionalExtension as _;

/// Threads waiting to be summarized at most.
pub const QUEUED: usize = 64;
/// A thread's messages kept waiting at most (`summarize::sources`'s
/// `THREAD_READS`).
const QUEUED_IDS: usize = crate::manage::summarize::sources::THREAD_READS;
/// A store id or a queue key kept at most, in bytes.
const ID_BYTES: usize = 512;

/// A thread waiting to be summarized (`summarize::ahead`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedSummary {
    /// The thread, in its account (`summarize::ahead::thread_key`).
    pub key: String,
    pub account: String,
    /// Its messages read, by store id, oldest first.
    pub ids: Vec<String>,
    /// How often writing it failed.
    pub tries: u32,
    /// When it was noted, in milliseconds since 1970 (the latest note
    /// wins: newest first).
    pub noted: i64,
}

/// A queue row as read back, or `None` where it doesn't check out (too
/// long, not a list of ids, too many of them).
fn queued_row(
    key: String,
    account: String,
    ids: &str,
    tries: i64,
    noted: i64,
) -> Option<QueuedSummary> {
    if key.len() > ID_BYTES
        || account.len() > ACCOUNT_BYTES
        || ids.len() > QUEUED_IDS * (ID_BYTES + 4)
    {
        return None;
    }
    let ids: Vec<String> = serde_json::from_str(ids).ok()?;
    if ids.is_empty()
        || ids.len() > QUEUED_IDS
        || ids.iter().any(|i| i.is_empty() || i.len() > ID_BYTES)
    {
        return None;
    }
    Some(QueuedSummary {
        key,
        account,
        ids,
        tries: u32::try_from(tries.max(0)).unwrap_or(u32::MAX),
        noted,
    })
}

/// The most summaries kept (each well under 4 KB).
const MAX_ROWS: i64 = 5_000;
/// Where pruning stops.
const PRUNE_TO: i64 = 4_000;
/// A row read is marked used again only once this long has passed, so
/// reading isn't a write each time.
const TOUCH_SECS: i64 = 6 * 3_600;
/// An account id kept at most, in bytes.
const ACCOUNT_BYTES: usize = 512;
/// A service's id kept at most, in bytes.
const SERVICE_BYTES: usize = 32;

impl Store {
    /// The summary kept under `key`, and the id of the service that wrote
    /// it, if what it summarized had `fingerprint`.
    pub fn cached_summary(
        &self,
        key: &[u8; 32],
        fingerprint: &[u8; 32],
    ) -> Result<Option<(String, String)>> {
        let now = chrono::Utc::now().timestamp();
        let row: Option<(Vec<u8>, String, String, i64)> = self
            .read()
            .query_row(
                "SELECT fingerprint, service, summary, used FROM summaries WHERE key=?1",
                [&key[..]],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let Some((kept, service, summary, used)) = row else {
            return Ok(None);
        };
        if kept.as_slice() != fingerprint {
            return Ok(None);
        }
        if now - used >= TOUCH_SECS {
            self.write().execute(
                "UPDATE summaries SET used=?2 WHERE key=?1",
                params![&key[..], now],
            )?;
        }
        Ok(Some((summary, service)))
    }

    /// The summary kept under `key`, and the id of the service that wrote
    /// it, whatever it summarized: for the daily digest, which reads
    /// threads' summaries without reading their mail again (the key names
    /// the thread's latest message).
    pub fn kept_summary(&self, key: &[u8; 32]) -> Result<Option<(String, String)>> {
        Ok(self
            .read()
            .query_row(
                "SELECT summary, service FROM summaries WHERE key=?1",
                [&key[..]],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .filter(|(summary, service): &(String, String)| {
                summary.len() <= crate::manage::summarize::output::SUMMARY_BYTES
                    && service.len() <= SERVICE_BYTES
            }))
    }

    /// Whether a summary is kept under `key`, whatever it summarized.
    pub fn has_summary(&self, key: &[u8; 32]) -> Result<bool> {
        Ok(self
            .read()
            .query_row("SELECT 1 FROM summaries WHERE key=?1", [&key[..]], |_| {
                Ok(())
            })
            .optional()?
            .is_some())
    }

    /// Keeps `summary` (by `service`, of `account`'s mail that had
    /// `fingerprint`) under `key`, in place of what was there; prunes the
    /// least recently used past `MAX_ROWS`.
    pub fn keep_summary(
        &self,
        key: &[u8; 32],
        account: &str,
        fingerprint: &[u8; 32],
        service: &str,
        summary: &str,
    ) -> Result<()> {
        ensure!(
            summary.len() <= crate::manage::summarize::output::SUMMARY_BYTES
                && account.len() <= ACCOUNT_BYTES
                && service.len() <= SERVICE_BYTES,
            "summary too large to keep"
        );
        let now = chrono::Utc::now().timestamp();
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO summaries (key, account, fingerprint, service, summary, used) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![&key[..], account, &fingerprint[..], service, summary, now],
        )?;
        let rows: i64 = tx.query_row("SELECT COUNT(*) FROM summaries", [], |r| r.get(0))?;
        if rows > MAX_ROWS {
            tx.execute(
                "DELETE FROM summaries WHERE key IN (SELECT key FROM summaries ORDER BY used LIMIT ?1)",
                [rows - PRUNE_TO],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Forgets the summaries kept under `keys` (chunks' summaries, once
    /// their thread's is written).
    pub fn forget_summary_keys(&self, keys: &[[u8; 32]]) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut delete = tx.prepare_cached("DELETE FROM summaries WHERE key=?1")?;
            for key in keys {
                delete.execute([&key[..]])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Forgets the summaries kept, the threads waiting to be summarized
    /// and the digests made of them: `account`'s, or everyone's.
    pub fn forget_summaries(&self, account: Option<&str>) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        for table in ["summaries", "summary_queue"] {
            match account {
                Some(account) => {
                    tx.execute(&format!("DELETE FROM {table} WHERE account=?1"), [account])?
                }
                None => tx.execute(&format!("DELETE FROM {table}"), [])?,
            };
        }
        // The digests made of them, with every inbox's (which held
        // `account`'s mail).
        match account {
            Some(account) => tx.execute(
                "DELETE FROM digests WHERE account=?1 OR account=''",
                [account],
            )?,
            None => tx.execute("DELETE FROM digests", [])?,
        };
        tx.commit()?;
        Ok(())
    }

    /// Notes `account`'s thread `key` (its messages' store ids `ids`,
    /// oldest first) as waiting to be summarized, in place of what it was
    /// waiting with (a thread with a new message waits as it is now, its
    /// failures forgotten). Past `QUEUED` threads the oldest noted go.
    pub fn queue_summary(
        &self,
        key: &str,
        account: &str,
        ids: &[String],
        noted: i64,
    ) -> Result<()> {
        ensure!(
            !key.is_empty()
                && key.len() <= ID_BYTES
                && account.len() <= ACCOUNT_BYTES
                && !ids.is_empty()
                && ids.len() <= QUEUED_IDS
                && ids.iter().all(|i| !i.is_empty() && i.len() <= ID_BYTES),
            "thread too large to wait for its summary"
        );
        let ids = serde_json::to_string(ids)?;
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO summary_queue (key, account, ids, tries, noted) VALUES (?1, ?2, ?3, 0, ?4)",
            params![key, account, ids, noted],
        )?;
        tx.execute(
            "DELETE FROM summary_queue WHERE key NOT IN (SELECT key FROM summary_queue ORDER BY noted DESC LIMIT ?1)",
            [QUEUED as i64],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The threads waiting to be summarized, newest noted first. Rows that
    /// don't check out are dropped.
    pub fn queued_summaries(&self) -> Result<Vec<QueuedSummary>> {
        let rows: Vec<(String, String, String, i64, i64)> = {
            let db = self.read();
            let mut statement = db.prepare_cached(
                "SELECT key, account, ids, tries, noted FROM summary_queue ORDER BY noted DESC LIMIT ?1",
            )?;
            statement
                .query_map([QUEUED as i64], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                })?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut out = Vec::with_capacity(rows.len());
        let mut damaged = Vec::new();
        for (key, account, ids, tries, noted) in rows {
            match queued_row(key.clone(), account, &ids, tries, noted) {
                Some(row) => out.push(row),
                None => damaged.push(key),
            }
        }
        if !damaged.is_empty() {
            let mut db = self.write();
            let tx = db.transaction()?;
            for key in damaged {
                tx.execute("DELETE FROM summary_queue WHERE key=?1", [key])?;
            }
            tx.commit()?;
        }
        Ok(out)
    }

    /// Takes thread `key` off the queue, as it was noted at `noted` (noted
    /// again since, with a new message, it stays).
    pub fn unqueue_summary(&self, key: &str, noted: i64) -> Result<()> {
        self.write().execute(
            "DELETE FROM summary_queue WHERE key=?1 AND noted=?2",
            params![key, noted],
        )?;
        Ok(())
    }

    /// Counts a failure to summarize thread `key` as noted at `noted`;
    /// past `limit` failures it is taken off the queue. Whether it stays.
    pub fn summary_failed(&self, key: &str, noted: i64, limit: u32) -> Result<bool> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE summary_queue SET tries=tries+1 WHERE key=?1 AND noted=?2",
            params![key, noted],
        )?;
        let removed = tx.execute(
            "DELETE FROM summary_queue WHERE key=?1 AND noted=?2 AND tries>?3",
            params![key, noted, limit],
        )?;
        tx.commit()?;
        Ok(removed == 0)
    }

    /// Forgets every thread waiting to be summarized (summaries as mail
    /// arrives turned off).
    pub fn forget_summary_queue(&self) -> Result<()> {
        self.write().execute("DELETE FROM summary_queue", [])?;
        Ok(())
    }

    /// How many summaries are kept (for Settings).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn summaries_kept(&self) -> Result<u64> {
        let n: i64 = self
            .read()
            .query_row("SELECT COUNT(*) FROM summaries", [], |r| r.get(0))?;
        Ok(n.max(0) as u64)
    }
}

#[cfg(test)]
#[path = "store_summaries_tests.rs"]
mod tests;
