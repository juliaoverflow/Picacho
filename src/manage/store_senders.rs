//! The store's side of senders' pictures (`sender_pictures`): a row a key
//! in `sender_pictures`, its JSON and when it was written: what was found
//! for each address (`a:<address>`), each domain's icon (`d:<domain>`),
//! and the sources resting after failing (`r:<source>`, until when).
//! Bounded: past `MOST_SENDER_ROWS`, the oldest go.
use super::*;

/// The most rows kept.
pub const MOST_SENDER_ROWS: usize = 10_000;

impl Store {
    pub(super) fn open_senders(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS sender_pictures (key TEXT PRIMARY KEY, data TEXT NOT NULL, at INTEGER NOT NULL) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS sender_pictures_at ON sender_pictures(at);",
        )?;
        Ok(())
    }

    pub fn sender_row(&self, key: &str) -> Option<String> {
        let db = self.read();
        let mut q = db
            .prepare_cached("SELECT data FROM sender_pictures WHERE key=?1")
            .ok()?;
        q.query_row([key], |r| r.get(0)).ok()
    }

    /// Writes a row; returns those let go to stay within bounds, for their
    /// files to go too.
    pub fn set_sender_row(&self, key: &str, data: &str, at: i64) -> Result<Vec<String>> {
        let db = self.write();
        db.prepare_cached(
            "INSERT OR REPLACE INTO sender_pictures (key, data, at) VALUES (?1, ?2, ?3)",
        )?
        .execute(params![key, data, at])?;
        let count: i64 = db.query_row("SELECT count(*) FROM sender_pictures", [], |r| r.get(0))?;
        if count as usize <= MOST_SENDER_ROWS {
            return Ok(Vec::new());
        }
        let over = count - (MOST_SENDER_ROWS / 2) as i64;
        let gone: Vec<String> = db
            .prepare_cached(
                "DELETE FROM sender_pictures WHERE key IN (SELECT key FROM sender_pictures WHERE key<>?1 ORDER BY at LIMIT ?2) RETURNING data",
            )?
            .query_map(params![key, over], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(gone)
    }

    /// Every row whose key starts with `prefix` (`a:`, `d:`, `r:`): (key
    /// without it, data).
    pub fn sender_rows(&self, prefix: &str) -> Vec<(String, String)> {
        let db = self.read();
        let Ok(mut q) = db.prepare_cached(
            "SELECT key, data FROM sender_pictures WHERE key >= ?1 AND key < ?2 LIMIT ?3",
        ) else {
            return Vec::new();
        };
        let end = format!("{}\u{10FFFF}", prefix);
        let rows = q.query_map(params![prefix, end, MOST_SENDER_ROWS as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        });
        rows.map(|rows| {
            rows.filter_map(|r| r.ok())
                .map(|(k, d)| (k[prefix.len()..].to_owned(), d))
                .collect()
        })
        .unwrap_or_default()
    }

    /// Removes the rows whose keys start with `prefix` (all with `""`).
    pub fn clear_sender_rows(&self, prefix: &str) -> Result<()> {
        let end = format!("{}\u{10FFFF}", prefix);
        self.write().execute(
            "DELETE FROM sender_pictures WHERE key >= ?1 AND key < ?2",
            params![prefix, end],
        )?;
        Ok(())
    }

    pub fn remove_sender_row(&self, key: &str) -> Result<()> {
        self.write()
            .execute("DELETE FROM sender_pictures WHERE key=?1", [key])?;
        Ok(())
    }
}
