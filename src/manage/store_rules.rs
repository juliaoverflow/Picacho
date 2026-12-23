//! The store's side of the rules' actions beyond the server's marks and
//! moves (`manage::rule_effects`):
//!
//! - `rule_effects`: what a rule did once and must not do again (a forward
//!   of one message to one address, a copy of it, a command run for it, an
//!   automatic reply to one sender this week), by key, with when. The
//!   window and the background monitor share it, so neither does it twice;
//!   claiming a key is one statement, so two processes can't both win.
//!   Rows older than `KEEP_SECONDS` are pruned as new ones are claimed.
//! - `rule_sent_pending`: what rules applied after sending still have to
//!   do to the copy in Sent once it is listed here (mark, label, move,
//!   copy or delete it), by Message-ID. Bounded per account.
use super::*;
use rusqlite::OptionalExtension as _;

/// How long a done action is remembered: long enough that Apply Rules
/// Now on old mail doesn't forward it again.
const KEEP_SECONDS: i64 = 400 * 86_400;
/// The most waiting after-sending actions kept for one account; past it,
/// the oldest go.
const MAX_PENDING: i64 = 500;

/// After-sending actions waiting for the sent copy to be listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingSent {
    pub message_id: String,
    /// When the message was sent (seconds since the epoch).
    pub created: i64,
    /// How many times it was looked for.
    pub tries: i64,
    /// What to do (JSON, `rule_effects::SentWork`).
    pub data: String,
}

impl Store {
    /// Makes the tables, as the store opens.
    pub(super) fn open_rules(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS rule_effects (key TEXT PRIMARY KEY, at INTEGER NOT NULL) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS rule_effects_at ON rule_effects(at);
             CREATE TABLE IF NOT EXISTS rule_sent_pending (account TEXT NOT NULL, message_id TEXT NOT NULL, created INTEGER NOT NULL, tries INTEGER NOT NULL DEFAULT 0, data TEXT NOT NULL, PRIMARY KEY (account, message_id)) WITHOUT ROWID;",
        )?;
        Ok(())
    }

    /// Claims `key` for an action done at `now`: true when nobody had (do
    /// it), false when it was done before (don't). With `again_after`, a
    /// claim older than that many seconds is taken over (an automatic
    /// reply to the same sender a week later).
    pub fn claim_rule_effect(&self, key: &str, now: i64, again_after: Option<i64>) -> Result<bool> {
        let db = self.write();
        let changed = match again_after {
            None => db.execute(
                "INSERT OR IGNORE INTO rule_effects (key, at) VALUES (?1, ?2)",
                params![key, now],
            )?,
            Some(after) => db.execute(
                "INSERT INTO rule_effects (key, at) VALUES (?1, ?2)
                   ON CONFLICT(key) DO UPDATE SET at = excluded.at WHERE at <= ?3",
                params![key, now, now - after],
            )?,
        };
        if changed > 0 {
            // Indexed: nothing to do costs one lookup.
            db.execute(
                "DELETE FROM rule_effects WHERE at < ?1",
                [now - KEEP_SECONDS],
            )?;
        }
        Ok(changed > 0)
    }

    /// Gives back a claim whose action couldn't be done, so it can be
    /// tried again.
    pub fn release_rule_effect(&self, key: &str) -> Result<()> {
        self.write()
            .execute("DELETE FROM rule_effects WHERE key = ?1", [key])?;
        Ok(())
    }

    /// How many actions whose keys start with `prefix` were done since
    /// `since` (a key range, then the time).
    pub fn rule_effects_since(&self, prefix: &str, since: i64) -> Result<u64> {
        // The keys just past every key with this prefix.
        let mut end = prefix.to_owned();
        end.push(char::MAX);
        let n: i64 = self.read().query_row(
            "SELECT COUNT(*) FROM rule_effects WHERE key >= ?1 AND key < ?2 AND at >= ?3",
            params![prefix, end, since],
            |r| r.get(0),
        )?;
        Ok(n.max(0) as u64)
    }

    /// Keeps after-sending work for `account`'s message `message_id`,
    /// replacing any kept for it.
    pub fn add_pending_sent(
        &self,
        account: &str,
        message_id: &str,
        data: &str,
        now: i64,
    ) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO rule_sent_pending (account, message_id, created, tries, data) VALUES (?1, ?2, ?3, 0, ?4)",
            params![account, message_id, now, data],
        )?;
        tx.execute(
            "DELETE FROM rule_sent_pending WHERE account = ?1 AND message_id IN (
               SELECT message_id FROM rule_sent_pending WHERE account = ?1
               ORDER BY created DESC LIMIT -1 OFFSET ?2)",
            params![account, MAX_PENDING],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Whether `account` has after-sending work waiting (one lookup: asked
    /// after every sync).
    pub fn has_pending_sent(&self, account: &str) -> Result<bool> {
        Ok(self
            .read()
            .query_row(
                "SELECT 1 FROM rule_sent_pending WHERE account = ?1 LIMIT 1",
                [account],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// Whether work waits for `account`'s message `message_id`.
    pub fn is_pending_sent(&self, account: &str, message_id: &str) -> Result<bool> {
        Ok(self
            .read()
            .query_row(
                "SELECT 1 FROM rule_sent_pending WHERE account = ?1 AND message_id = ?2",
                params![account, message_id],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// `account`'s waiting after-sending work, oldest first, at most `limit`.
    pub fn pending_sent(&self, account: &str, limit: usize) -> Result<Vec<PendingSent>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT message_id, created, tries, data FROM rule_sent_pending WHERE account = ?1 ORDER BY created LIMIT ?2",
        )?;
        let rows = q.query_map(params![account, limit as i64], |r| {
            Ok(PendingSent {
                message_id: r.get(0)?,
                created: r.get(1)?,
                tries: r.get(2)?,
                data: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Takes the work kept for `message_id`: true for the one caller that
    /// gets it (and does it).
    pub fn take_pending_sent(&self, account: &str, message_id: &str) -> Result<bool> {
        Ok(self.write().execute(
            "DELETE FROM rule_sent_pending WHERE account = ?1 AND message_id = ?2",
            params![account, message_id],
        )? > 0)
    }

    /// Counts one more look for `message_id`'s copy that didn't find it.
    pub fn bump_pending_sent(&self, account: &str, message_id: &str) -> Result<()> {
        self.write().execute(
            "UPDATE rule_sent_pending SET tries = tries + 1 WHERE account = ?1 AND message_id = ?2",
            params![account, message_id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Store, std::path::PathBuf) {
        let p = crate::sys::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        (Store::open(&p).unwrap(), p)
    }

    #[test]
    fn effects_are_claimed_once_and_again_after_a_while() -> Result<()> {
        let (s, p) = store();
        assert!(s.claim_rule_effect("send:a:1", 100, None)?);
        assert!(!s.claim_rule_effect("send:a:1", 200, None)?, "done once");
        s.release_rule_effect("send:a:1")?;
        assert!(s.claim_rule_effect("send:a:1", 300, None)?, "given back");
        // A week apart.
        assert!(s.claim_rule_effect("reply:a:x", 1_000, Some(500))?);
        assert!(!s.claim_rule_effect("reply:a:x", 1_200, Some(500))?);
        assert!(s.claim_rule_effect("reply:a:x", 1_600, Some(500))?);
        assert_eq!(s.rule_effects_since("send:a:", 0)?, 1);
        assert_eq!(s.rule_effects_since("send:a:", 301)?, 0);
        assert_eq!(s.rule_effects_since("send:b:", 0)?, 0);
        // Long ago: pruned as others are claimed.
        assert!(s.claim_rule_effect("copy:a:1", 1_600 + KEEP_SECONDS + 1, None)?);
        assert_eq!(s.rule_effects_since("send:", 0)?, 0);
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(p);
        Ok(())
    }

    #[test]
    fn pending_sent_work_is_taken_once_and_bounded() -> Result<()> {
        let (s, p) = store();
        assert!(!s.has_pending_sent("a")?);
        s.add_pending_sent("a", "<1@x>", "{}", 10)?;
        s.add_pending_sent("a", "<2@x>", "{}", 20)?;
        assert!(s.has_pending_sent("a")?);
        assert!(!s.has_pending_sent("b")?);
        assert!(s.is_pending_sent("a", "<2@x>")?);
        assert!(!s.is_pending_sent("b", "<2@x>")?);
        s.bump_pending_sent("a", "<1@x>")?;
        let all = s.pending_sent("a", 10)?;
        assert_eq!(all.len(), 2);
        assert_eq!((all[0].message_id.as_str(), all[0].tries), ("<1@x>", 1));
        assert!(s.take_pending_sent("a", "<1@x>")?);
        assert!(!s.take_pending_sent("a", "<1@x>")?, "taken once");
        for i in 0..(MAX_PENDING + 5) {
            s.add_pending_sent("a", &format!("<m{i}@x>"), "{}", 100 + i)?;
        }
        let kept = s.pending_sent("a", 10_000)?;
        assert_eq!(kept.len() as i64, MAX_PENDING);
        assert!(kept.iter().all(|k| k.message_id != "<2@x>"), "oldest go");
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(p);
        Ok(())
    }
}
