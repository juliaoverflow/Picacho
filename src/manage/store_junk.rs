//! The store's side of the junk filter (`manage::junk`): what it has
//! learned, as token counts, and which messages it was taught.
//!
//! - `junk_meta`: one row, the salt token hashes are made with and how many
//!   messages were taught each way.
//! - `junk_tokens`: each token's (salted hash's) counts in junk and in good
//!   mail, and the day it was last seen, by which the oldest are pruned.
//! - `junk_trained`: each message taught (by `junk::key`), which way, and
//!   its tokens, so teaching it the other way, or forgetting it, takes back
//!   exactly what it added.
//!
//! - `junk_forgotten`: messages (by Message-ID's key) whose lesson was
//!   taken back, and when (milliseconds, so a lesson taken back the
//!   second it was taught is still later), and `*` for when everything
//!   was: so Settings
//!   Sync (`settings_sync`) tells a lesson forgotten from one never shared.
//!
//! All of it is bounded: tokens past `MAX_TOKEN_ROWS`, taught messages
//! past `MAX_TRAINED` and forgotten ones past `MAX_FORGOTTEN` are pruned,
//! oldest first.
use super::*;
use crate::manage::junk::bayes::{MAX_TOKENS, Totals};
use rusqlite::OptionalExtension as _;

/// The most tokens kept; past it, those seen once and longest ago go
/// first, then the longest unseen, down to `PRUNE_TO`.
const MAX_TOKEN_ROWS: i64 = 250_000;
const PRUNE_TO: i64 = 200_000;
/// The most taught messages remembered (each with its tokens). Older ones
/// stay counted; they just can't be taken back.
const MAX_TRAINED: i64 = 5_000;
/// The most forgotten lessons remembered.
const MAX_FORGOTTEN: i64 = 5_000;
/// `junk_forgotten`'s key for "everything was forgotten".
const FORGOT_ALL: &str = "*";

/// Whether a lesson's key names its message by Message-ID (`junk::key`'s
/// `m:`): the same on every computer, unlike a hash of its account's.
pub fn portable_lesson(key: &str) -> bool {
    key.starts_with("m:") && key.len() > 2
}

/// What the junk filter knows, for Settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JunkStats {
    pub totals: Totals,
    /// Distinct tokens kept.
    pub tokens: u64,
}

/// A message to teach: its key (`junk::key`), which way, and its tokens'
/// hashes (at most `MAX_TOKENS`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    pub key: String,
    pub spam: bool,
    pub tokens: Vec<i64>,
}

fn pack(tokens: &[i64]) -> Vec<u8> {
    tokens
        .iter()
        .take(MAX_TOKENS)
        .flat_map(|t| t.to_le_bytes())
        .collect()
}

fn unpack(blob: &[u8]) -> Vec<i64> {
    blob.as_chunks::<8>()
        .0
        .iter()
        .take(MAX_TOKENS)
        .map(|c| i64::from_le_bytes(*c))
        .collect()
}

/// Today, in days since 1970: when tokens were last seen.
fn today() -> i64 {
    chrono::Utc::now().timestamp().div_euclid(86_400)
}

/// Adds `delta` (+1 or -1) to each token's count on one side, in `tx`.
/// Counts never go below 0; tokens left with none either way go.
fn count(tx: &rusqlite::Transaction<'_>, tokens: &[i64], spam: bool, delta: i64) -> Result<()> {
    let day = today();
    if delta > 0 {
        let mut up = tx.prepare_cached(if spam {
            "INSERT INTO junk_tokens (hash, spam, ham, seen) VALUES (?1, ?2, 0, ?3)
               ON CONFLICT(hash) DO UPDATE SET spam = spam + excluded.spam, seen = excluded.seen"
        } else {
            "INSERT INTO junk_tokens (hash, spam, ham, seen) VALUES (?1, 0, ?2, ?3)
               ON CONFLICT(hash) DO UPDATE SET ham = ham + excluded.ham, seen = excluded.seen"
        })?;
        for t in tokens {
            up.execute(params![t, delta, day])?;
        }
    } else {
        let mut down = tx.prepare_cached(if spam {
            "UPDATE junk_tokens SET spam = max(0, spam + ?2) WHERE hash = ?1"
        } else {
            "UPDATE junk_tokens SET ham = max(0, ham + ?2) WHERE hash = ?1"
        })?;
        let mut gone = tx
            .prepare_cached("DELETE FROM junk_tokens WHERE hash = ?1 AND spam <= 0 AND ham <= 0")?;
        for t in tokens {
            down.execute(params![t, delta])?;
            gone.execute(params![t])?;
        }
    }
    let total = if spam {
        "UPDATE junk_meta SET spam = max(0, spam + ?1) WHERE id = 1"
    } else {
        "UPDATE junk_meta SET ham = max(0, ham + ?1) WHERE id = 1"
    };
    tx.prepare_cached(total)?.execute([delta])?;
    Ok(())
}

impl Store {
    /// Makes the junk filter's tables, and its salt once, as the store opens.
    pub(super) fn open_junk(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS junk_meta (id INTEGER PRIMARY KEY CHECK (id = 1), salt BLOB NOT NULL, spam INTEGER NOT NULL DEFAULT 0, ham INTEGER NOT NULL DEFAULT 0);
             INSERT OR IGNORE INTO junk_meta (id, salt) VALUES (1, randomblob(16));
             CREATE TABLE IF NOT EXISTS junk_tokens (hash INTEGER PRIMARY KEY, spam INTEGER NOT NULL, ham INTEGER NOT NULL, seen INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS junk_tokens_seen ON junk_tokens(seen);
             CREATE TABLE IF NOT EXISTS junk_trained (key TEXT PRIMARY KEY, spam INTEGER NOT NULL, at INTEGER NOT NULL, tokens BLOB NOT NULL);
             CREATE INDEX IF NOT EXISTS junk_trained_at ON junk_trained(at);
             CREATE TABLE IF NOT EXISTS junk_forgotten (key TEXT PRIMARY KEY, at INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS junk_forgotten_at ON junk_forgotten(at);",
        )?;
        Ok(())
    }

    /// The salt token hashes are made with (`junk::bayes::hash`).
    pub fn junk_salt(&self) -> Result<Vec<u8>> {
        let salt: Option<Vec<u8>> = self
            .read()
            .query_row("SELECT salt FROM junk_meta WHERE id = 1", [], |r| r.get(0))
            .optional()?;
        match salt {
            Some(salt) if !salt.is_empty() => Ok(salt),
            // A database another process opened before the tables existed.
            _ => {
                self.open_junk()?;
                Ok(self
                    .read()
                    .query_row("SELECT salt FROM junk_meta WHERE id = 1", [], |r| r.get(0))?)
            }
        }
    }

    /// How many messages were taught each way.
    pub fn junk_totals(&self) -> Result<Totals> {
        let totals = self
            .read()
            .query_row("SELECT spam, ham FROM junk_meta WHERE id = 1", [], |r| {
                Ok(Totals {
                    spam: r.get::<_, i64>(0)?.max(0) as u64,
                    ham: r.get::<_, i64>(1)?.max(0) as u64,
                })
            })
            .optional()?;
        Ok(totals.unwrap_or_default())
    }

    /// What the filter knows, for Settings.
    pub fn junk_stats(&self) -> Result<JunkStats> {
        let totals = self.junk_totals()?;
        let tokens: i64 = self
            .read()
            .query_row("SELECT count(*) FROM junk_tokens", [], |r| r.get(0))
            .optional()?
            .unwrap_or(0);
        Ok(JunkStats {
            totals,
            tokens: tokens.max(0) as u64,
        })
    }

    /// Each token's counts, `(spam, ham)`, in order; (0, 0) for one never
    /// seen. One indexed lookup each, on a reading connection.
    pub fn junk_counts(&self, tokens: &[i64]) -> Result<Vec<(u64, u64)>> {
        let db = self.read();
        let mut q = db.prepare_cached("SELECT spam, ham FROM junk_tokens WHERE hash = ?1")?;
        tokens
            .iter()
            .take(MAX_TOKENS)
            .map(|t| {
                Ok(q.query_row([t], |r| {
                    Ok((
                        r.get::<_, i64>(0)?.max(0) as u64,
                        r.get::<_, i64>(1)?.max(0) as u64,
                    ))
                })
                .optional()?
                .unwrap_or((0, 0)))
            })
            .collect()
    }

    /// Which way each of `keys` was taught (`true` junk), where it was.
    pub fn junk_taught(&self, keys: &[String]) -> Result<HashMap<String, bool>> {
        let db = self.read();
        let mut q = db.prepare_cached("SELECT spam FROM junk_trained WHERE key = ?1")?;
        let mut out = HashMap::new();
        for key in keys {
            if let Some(spam) = q.query_row([key], |r| r.get::<_, bool>(0)).optional()? {
                out.insert(key.clone(), spam);
            }
        }
        Ok(out)
    }

    /// Teaches each lesson, in one transaction: a message taught the same
    /// way already is left; one taught the other way has that taken back
    /// first. Returns how many changed what the filter knows.
    pub fn junk_learn(&self, lessons: &[Lesson]) -> Result<usize> {
        if lessons.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut changed = 0;
        let now = chrono::Utc::now().timestamp();
        {
            let mut before =
                tx.prepare_cached("SELECT spam, tokens FROM junk_trained WHERE key = ?1")?;
            for lesson in lessons {
                if lesson.key.is_empty() || lesson.tokens.is_empty() {
                    continue;
                }
                let old: Option<(bool, Vec<u8>)> = before
                    .query_row([&lesson.key], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()?;
                match old {
                    Some((spam, _)) if spam == lesson.spam => continue,
                    Some((spam, blob)) => count(&tx, &unpack(&blob), spam, -1)?,
                    None => {}
                }
                let tokens: Vec<i64> = lesson.tokens.iter().take(MAX_TOKENS).copied().collect();
                count(&tx, &tokens, lesson.spam, 1)?;
                tx.prepare_cached(
                    "INSERT OR REPLACE INTO junk_trained (key, spam, at, tokens) VALUES (?1, ?2, ?3, ?4)",
                )?
                .execute(params![lesson.key, lesson.spam, now, pack(&tokens)])?;
                // Taught again: no longer forgotten.
                tx.prepare_cached("DELETE FROM junk_forgotten WHERE key = ?1")?
                    .execute([&lesson.key])?;
                changed += 1;
            }
        }
        if changed > 0 {
            prune(&tx)?;
        }
        tx.commit()?;
        Ok(changed)
    }

    /// Forgets the messages `keys` were taught as, taking back what each
    /// added. Returns how many were.
    pub fn junk_forget(&self, keys: &[String]) -> Result<usize> {
        if keys.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut forgotten = 0;
        let now = chrono::Utc::now().timestamp_millis();
        {
            let mut before =
                tx.prepare_cached("SELECT spam, tokens FROM junk_trained WHERE key = ?1")?;
            for key in keys {
                let old: Option<(bool, Vec<u8>)> = before
                    .query_row([key], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()?;
                if let Some((spam, blob)) = old {
                    count(&tx, &unpack(&blob), spam, -1)?;
                    tx.prepare_cached("DELETE FROM junk_trained WHERE key = ?1")?
                        .execute([key])?;
                    if portable_lesson(key) {
                        tx.prepare_cached(
                            "INSERT OR REPLACE INTO junk_forgotten (key, at) VALUES (?1, ?2)",
                        )?
                        .execute(params![key, now])?;
                    }
                    forgotten += 1;
                }
            }
        }
        if forgotten > 0 {
            prune_forgotten(&tx)?;
        }
        tx.commit()?;
        Ok(forgotten)
    }

    /// Forgets everything the filter learned. The salt stays.
    pub fn junk_reset(&self) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute_batch(
            "DELETE FROM junk_tokens;
             DELETE FROM junk_trained;
             DELETE FROM junk_forgotten;
             UPDATE junk_meta SET spam = 0, ham = 0 WHERE id = 1;",
        )?;
        tx.execute(
            "INSERT OR REPLACE INTO junk_forgotten (key, at) VALUES (?1, ?2)",
            params![FORGOT_ALL, chrono::Utc::now().timestamp_millis()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The newest `limit` lessons whose messages are named by Message-ID
    /// (`portable_lesson`): each key, whether it was junk, and when it was
    /// taught (seconds). Newest first, by the `at` index.
    pub fn junk_portable_lessons(&self, limit: usize) -> Result<Vec<(String, bool, i64)>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT key, spam, at FROM junk_trained WHERE key > 'm:' AND key < 'm;' ORDER BY at DESC LIMIT ?1",
        )?;
        let rows = q
            .query_map([limit as i64], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, bool>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The lessons taken back after `since` (by key, when, in
    /// milliseconds: by the `at` index, as what was taken back before a
    /// lesson can't undo it), and when everything was last forgotten (0:
    /// never).
    pub fn junk_forgotten(&self, since: i64) -> Result<(HashMap<String, i64>, i64)> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT key, at FROM junk_forgotten WHERE at > ?1 AND key != ?2 ORDER BY at DESC LIMIT ?3",
        )?;
        let keys = q
            .query_map(params![since, FORGOT_ALL, MAX_FORGOTTEN], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?
            .collect::<rusqlite::Result<HashMap<_, _>>>()?;
        let all: i64 = db
            .prepare_cached("SELECT at FROM junk_forgotten WHERE key = ?1")?
            .query_row([FORGOT_ALL], |r| r.get(0))
            .optional()?
            .unwrap_or(0);
        Ok((keys, all))
    }
}

/// Keeps `junk_forgotten` within `MAX_FORGOTTEN`, oldest first (but for
/// when everything was forgotten).
fn prune_forgotten(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    let n: i64 = tx.query_row("SELECT count(*) FROM junk_forgotten", [], |r| r.get(0))?;
    if n > MAX_FORGOTTEN {
        tx.execute(
            "DELETE FROM junk_forgotten WHERE key IN (SELECT key FROM junk_forgotten WHERE key != ?1 ORDER BY at LIMIT ?2)",
            params![FORGOT_ALL, n - MAX_FORGOTTEN],
        )?;
    }
    Ok(())
}

/// Keeps the tables within bounds, in `tx`: the oldest taught messages'
/// records past `MAX_TRAINED`, and tokens past `MAX_TOKEN_ROWS` (those
/// seen once first, then the longest unseen).
fn prune(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    let trained: i64 = tx.query_row("SELECT count(*) FROM junk_trained", [], |r| r.get(0))?;
    if trained > MAX_TRAINED {
        tx.execute(
            "DELETE FROM junk_trained WHERE key IN (SELECT key FROM junk_trained ORDER BY at LIMIT ?1)",
            [trained - MAX_TRAINED],
        )?;
    }
    let tokens: i64 = tx.query_row("SELECT count(*) FROM junk_tokens", [], |r| r.get(0))?;
    if tokens > MAX_TOKEN_ROWS {
        let excess = tokens - PRUNE_TO;
        let removed = tx.execute(
            "DELETE FROM junk_tokens WHERE hash IN (SELECT hash FROM junk_tokens WHERE spam + ham <= 1 ORDER BY seen LIMIT ?1)",
            [excess],
        )? as i64;
        if removed < excess {
            tx.execute(
                "DELETE FROM junk_tokens WHERE hash IN (SELECT hash FROM junk_tokens ORDER BY seen LIMIT ?1)",
                [excess - removed],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::vault::MemoryKeys;

    /// A store in a folder of its own, removed when dropped.
    struct Temp(PathBuf, Option<Store>);
    impl std::ops::Deref for Temp {
        type Target = Store;
        fn deref(&self) -> &Store {
            self.1.as_ref().unwrap()
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            drop(self.1.take());
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }
    fn store() -> Temp {
        let dir = crate::sys::temp_dir().join(format!("picacho-junk-{}", uuid::Uuid::new_v4()));
        let store = Store::open_with_keys(&dir, Arc::new(MemoryKeys::default())).unwrap();
        Temp(dir, Some(store))
    }

    #[test]
    fn learns_retrains_and_forgets() {
        let s = store();
        assert!(!s.junk_salt().unwrap().is_empty());
        let lesson = |key: &str, spam, tokens: &[i64]| Lesson {
            key: key.into(),
            spam,
            tokens: tokens.to_vec(),
        };
        assert_eq!(
            s.junk_learn(&[lesson("a", true, &[1, 2, 3]), lesson("b", false, &[3, 4])])
                .unwrap(),
            2
        );
        assert_eq!(s.junk_totals().unwrap(), Totals { spam: 1, ham: 1 });
        assert_eq!(
            s.junk_counts(&[1, 3, 4, 9]).unwrap(),
            vec![(1, 0), (1, 1), (0, 1), (0, 0)]
        );
        // The same again changes nothing.
        assert_eq!(s.junk_learn(&[lesson("a", true, &[1, 2, 3])]).unwrap(), 0);
        // The other way: what it added is taken back first, whatever
        // tokens it has now.
        assert_eq!(s.junk_learn(&[lesson("a", false, &[1, 5])]).unwrap(), 1);
        assert_eq!(s.junk_totals().unwrap(), Totals { spam: 0, ham: 2 });
        assert_eq!(
            s.junk_counts(&[1, 2, 3, 5]).unwrap(),
            vec![(0, 1), (0, 0), (0, 1), (0, 1)]
        );
        assert_eq!(
            s.junk_taught(&["a".into(), "b".into(), "c".into()])
                .unwrap(),
            HashMap::from([("a".to_owned(), false), ("b".to_owned(), false)])
        );
        assert_eq!(s.junk_forget(&["a".into(), "zzz".into()]).unwrap(), 1);
        assert_eq!(s.junk_totals().unwrap(), Totals { spam: 0, ham: 1 });
        // Tokens with no counts left are gone.
        assert_eq!(s.junk_stats().unwrap().tokens, 2);
        s.junk_reset().unwrap();
        assert_eq!(s.junk_stats().unwrap(), JunkStats::default());
    }

    #[test]
    fn token_lists_are_bounded() {
        let s = store();
        let many: Vec<i64> = (0..(MAX_TOKENS as i64 * 3)).collect();
        s.junk_learn(&[Lesson {
            key: "k".into(),
            spam: true,
            tokens: many,
        }])
        .unwrap();
        assert_eq!(s.junk_stats().unwrap().tokens, MAX_TOKENS as u64);
        assert_eq!(unpack(&pack(&[7, -1, i64::MAX])), vec![7, -1, i64::MAX]);
        // A torn blob reads as far as it is whole.
        assert_eq!(unpack(&[1, 0, 0, 0, 0, 0, 0, 0, 9]), vec![1]);
    }
}
