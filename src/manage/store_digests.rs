//! The store's side of the daily digest (`summarize::digest`): the
//! `digests` table, one row per digest (its scope, an account's id or ""
//! for every inbox, its day and period), holding when it was claimed and
//! built, whether it stays in memory, and the digest itself as JSON.
//!
//! A digest built from encrypted mail is kept in memory only: its row
//! holds no `data`, only that it was built (so it isn't built and
//! announced again, by this process or another). Claiming a row
//! (`claim_digest`) is how one builder, of the window and the background,
//! gets to build a digest that's due; a claim left by a process that ended
//! part way lapses after `CLAIM_SECS`. Rows older than `digest::DAYS_KEPT`
//! days go whenever one is kept. Bounded: a digest is at most
//! `DIGEST_BYTES` of JSON, scopes at most `SCOPE_BYTES`.
//!
//! And what the parcel and receipt extractors found in messages already
//! (`parcel_scan`, `receipt_scan`), read by message id for the digest's
//! template lines without reading any mail again (`scanned`).
use super::*;
use crate::manage::parcels::Parcel;
use crate::manage::receipts::Receipt;
use rusqlite::OptionalExtension as _;

/// A digest's JSON kept at most, in bytes.
pub const DIGEST_BYTES: usize = 256 * 1024;
/// A digest's scope (an account id) kept at most, in bytes.
const SCOPE_BYTES: usize = 512;
/// A claim on a digest not built within this long lapses (its builder
/// ended part way), in seconds.
const CLAIM_SECS: i64 = 15 * 60;
/// Message ids looked up for one digest at most.
const SCANNED_IDS: usize = 2_000;

/// What the extractors found in messages, by id: their parcels, and the
/// receipt each is.
pub type Scanned = (HashMap<String, Vec<Parcel>>, HashMap<String, Receipt>);

/// A digest as kept: its row, and its JSON where it's kept on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigestRow {
    pub scope: String,
    /// Its day, "YYYY-MM-DD".
    pub day: String,
    /// Its period's id (`digest::Period::id`).
    pub period: String,
    /// When it was built (Unix seconds).
    pub built: i64,
    /// Built from encrypted mail: kept in memory only, `data` empty.
    pub memory_only: bool,
    pub data: Option<String>,
}

/// Whether a row's identity is one to keep: a scope within bounds, a day
/// as "YYYY-MM-DD" and a period's id.
fn valid_id(scope: &str, day: &str, period: &str) -> bool {
    scope.len() <= SCOPE_BYTES
        && day.len() == 10
        && day.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
        && matches!(period, "yesterday" | "today")
}

impl Store {
    /// Claims the digest of `scope`, `day` and `period` to build at `now`
    /// (Unix seconds): whether this caller is to build it. Not where it was
    /// built already (`rebuild` aside) or another claimed it within
    /// `CLAIM_SECS`.
    pub fn claim_digest(
        &self,
        scope: &str,
        day: &str,
        period: &str,
        now: i64,
        rebuild: bool,
    ) -> Result<bool> {
        ensure!(valid_id(scope, day, period), "not a digest");
        let mut db = self.write();
        let tx = db.transaction()?;
        let row: Option<(i64, i64)> = tx
            .query_row(
                "SELECT claimed, built FROM digests WHERE account=?1 AND day=?2 AND period=?3",
                params![scope, day, period],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let take = match row {
            None => true,
            Some((claimed, built)) if built > 0 => rebuild && lapsed_or_done(claimed, built, now),
            Some((claimed, _)) => now - claimed >= CLAIM_SECS || claimed > now,
        };
        if take {
            tx.execute(
                "INSERT INTO digests (account, day, period, claimed, built, memory_only, data) VALUES (?1, ?2, ?3, ?4, 0, 0, NULL)
                 ON CONFLICT (account, day, period) DO UPDATE SET claimed=?4",
                params![scope, day, period, now],
            )?;
        }
        tx.commit()?;
        Ok(take)
    }

    /// Lets go of a claim whose build failed, so the next look (or the
    /// person) tries again at once: a digest never built goes, one built
    /// before stays as it was.
    pub fn release_digest(&self, scope: &str, day: &str, period: &str) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "DELETE FROM digests WHERE account=?1 AND day=?2 AND period=?3 AND built=0",
            params![scope, day, period],
        )?;
        tx.execute(
            "UPDATE digests SET claimed=built WHERE account=?1 AND day=?2 AND period=?3 AND built>0",
            params![scope, day, period],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Keeps a digest built at `built`: its JSON `data`, or none where it
    /// stays in memory (`memory_only`). Rows of days before `oldest`
    /// ("YYYY-MM-DD") go.
    pub fn keep_digest(&self, row: &DigestRow, oldest: &str) -> Result<()> {
        ensure!(
            valid_id(&row.scope, &row.day, &row.period)
                && row.data.as_ref().is_none_or(|d| d.len() <= DIGEST_BYTES)
                && !(row.memory_only && row.data.is_some()),
            "digest too large to keep"
        );
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.execute(
            "INSERT INTO digests (account, day, period, claimed, built, memory_only, data) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)
             ON CONFLICT (account, day, period) DO UPDATE SET built=?4, memory_only=?5, data=?6",
            params![
                row.scope,
                row.day,
                row.period,
                row.built,
                i64::from(row.memory_only),
                row.data
            ],
        )?;
        tx.execute("DELETE FROM digests WHERE day < ?1", [oldest])?;
        tx.commit()?;
        Ok(())
    }

    /// The digests built, of days from `oldest` ("YYYY-MM-DD") on, newest
    /// first. Rows that don't check out are left out.
    pub fn digests(&self, oldest: &str) -> Result<Vec<DigestRow>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT account, day, period, built, memory_only, data FROM digests WHERE day >= ?1 AND built > 0 ORDER BY day DESC, built DESC LIMIT 256",
        )?;
        let rows = q
            .query_map([oldest], |r| {
                Ok(DigestRow {
                    scope: r.get(0)?,
                    day: r.get(1)?,
                    period: r.get(2)?,
                    built: r.get(3)?,
                    memory_only: r.get::<_, i64>(4)? != 0,
                    data: r.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows
            .into_iter()
            .filter(|r| {
                valid_id(&r.scope, &r.day, &r.period)
                    && r.data.as_ref().is_none_or(|d| d.len() <= DIGEST_BYTES)
            })
            .collect())
    }

    /// Whether the digest of `scope`, `day` and `period` was built, or is
    /// claimed by a builder now.
    pub fn digest_taken(&self, scope: &str, day: &str, period: &str, now: i64) -> Result<bool> {
        let row: Option<(i64, i64)> = self
            .read()
            .query_row(
                "SELECT claimed, built FROM digests WHERE account=?1 AND day=?2 AND period=?3",
                params![scope, day, period],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        Ok(row.is_some_and(|(claimed, built)| {
            built > 0 || (now - claimed < CLAIM_SECS && claimed <= now)
        }))
    }

    /// What the parcel and receipt extractors found in messages `ids`
    /// before (`parcels`, `receipts`): their parcels and receipts, by id,
    /// for those looked at. Nothing is read but the kept results; rows
    /// that don't parse are left out.
    pub fn scanned(&self, ids: &[String]) -> Result<Scanned> {
        let mut parcels = HashMap::new();
        let mut receipts = HashMap::new();
        let db = self.read();
        let mut p = db.prepare_cached("SELECT data FROM parcel_scan WHERE id=?1")?;
        let mut r = db.prepare_cached("SELECT data FROM receipt_scan WHERE id=?1")?;
        for id in ids.iter().take(SCANNED_IDS) {
            let found: Option<String> = p.query_row([id], |row| row.get(0)).optional()?;
            if let Some(list) = found
                .filter(|d| d.len() <= DIGEST_BYTES)
                .and_then(|d| serde_json::from_str::<Vec<Parcel>>(&d).ok())
            {
                parcels.insert(id.clone(), list);
            }
            let found: Option<String> = r.query_row([id], |row| row.get(0)).optional()?;
            if let Some(receipt) = found
                .filter(|d| d.len() <= DIGEST_BYTES)
                .and_then(|d| serde_json::from_str::<Option<Receipt>>(&d).ok())
                .flatten()
            {
                receipts.insert(id.clone(), receipt);
            }
        }
        Ok((parcels, receipts))
    }

    /// Forgets the digests kept: those of `account` and those of every
    /// inbox (which held its mail), or all of them.
    pub fn forget_digests(&self, account: Option<&str>) -> Result<()> {
        match account {
            Some(account) => self.write().execute(
                "DELETE FROM digests WHERE account=?1 OR account=''",
                [account],
            )?,
            None => self.write().execute("DELETE FROM digests", [])?,
        };
        Ok(())
    }
}

/// Whether a digest built at `built` and claimed at `claimed` may be
/// built again at `now`: its last build finished (no claim newer than it
/// waits), or that claim lapsed.
fn lapsed_or_done(claimed: i64, built: i64, now: i64) -> bool {
    claimed <= built || now - claimed >= CLAIM_SECS || claimed > now
}

#[cfg(test)]
#[path = "store_digests_tests.rs"]
mod tests;
