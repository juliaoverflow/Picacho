//! The store's side of Settings → Developer → Sync Diagnostics (`manage::diagnostics`):
//!
//! - `sync_runs`: each account's recent syncs and sends, a row each: what
//!   was synced (`kind`, `scope`), over which protocol, when, how long it
//!   took, and whether it worked or the error it ended with (cut short).
//!   Kept to the newest `RUNS_KEPT` per account, and beyond them the
//!   newest `FAILURES_KEPT` failures, so a last error isn't pushed out by a
//!   morning of quiet checks.
//! - `server_observations`: what Picacho's connections last learned of
//!   each server (`sync::health`): a TLS handshake per server (`kind`
//!   `tls`, by host and port), and what each server says it can do
//!   (`server`, by protocol, server and the account that heard it), as
//!   JSON. Kept to the newest `OBSERVATIONS_KEPT` of each kind.
//!
//! Both are written by whichever process syncs (the window, the background
//! process), so the window shows what the background learned. Neither
//! holds a credential, a token or mail: errors are the app's own messages
//! (as shown in its status line), and the observations are what servers
//! tell anyone who connects. They are local to this computer (never in
//! settings sync), live in the same database as the mail (encrypted with
//! it), and go with their account. Every query is by primary key or index.
use super::*;
use crate::sync::health::{Handshake, Server};

/// The newest runs kept per account.
pub const RUNS_KEPT: usize = 50;
/// Failures kept per account beyond those.
pub const FAILURES_KEPT: usize = 10;
/// The most observations kept of each kind.
pub const OBSERVATIONS_KEPT: usize = 256;
/// The longest error kept with a run.
pub const MOST_ERROR: usize = 1000;
/// The longest scope kept (a folder's name).
const MOST_SCOPE: usize = 256;

/// One sync or send of an account, as recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncRun {
    pub account: String,
    /// `sync`, `send` or `drafts`.
    pub kind: String,
    /// The protocol it went over (`sync::health::Protocol::label`).
    pub protocol: String,
    /// What was synced: a folder (`Mailbox::key`), or empty.
    pub scope: String,
    /// When it started (Unix seconds).
    pub started: i64,
    pub millis: u64,
    pub ok: bool,
    /// Why it failed, cut to `MOST_ERROR` characters.
    pub error: Option<String>,
    /// It failed once and was tried again (a transient error).
    pub retried: bool,
    /// How many messages it listed or sent, where that is known.
    pub count: Option<u64>,
}

fn run_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SyncRun> {
    Ok(SyncRun {
        account: r.get(0)?,
        kind: r.get(1)?,
        protocol: r.get(2)?,
        scope: r.get(3)?,
        started: r.get(4)?,
        millis: r.get::<_, i64>(5)?.max(0) as u64,
        ok: r.get::<_, i64>(6)? != 0,
        error: r.get(7)?,
        retried: r.get::<_, i64>(8)? != 0,
        count: r.get::<_, Option<i64>>(9)?.map(|n| n.max(0) as u64),
    })
}
const RUN_COLUMNS: &str =
    "account, kind, protocol, scope, started, millis, ok, error, retried, count";

/// `text` cut to `most` characters.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => text[..end].to_owned(),
        None => text.to_owned(),
    }
}

impl Store {
    /// Makes the tables and indexes, as the store opens.
    pub(super) fn open_diagnostics(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS sync_runs (seq INTEGER PRIMARY KEY AUTOINCREMENT, account TEXT NOT NULL, kind TEXT NOT NULL, protocol TEXT NOT NULL, scope TEXT NOT NULL, started INTEGER NOT NULL, millis INTEGER NOT NULL, ok INTEGER NOT NULL, error TEXT, retried INTEGER NOT NULL DEFAULT 0, count INTEGER);
             -- An account's newest runs, and its newest failures (pruning).
             CREATE INDEX IF NOT EXISTS sync_runs_account ON sync_runs(account, seq);
             CREATE INDEX IF NOT EXISTS sync_runs_failures ON sync_runs(account, ok, seq);
             CREATE TABLE IF NOT EXISTS server_observations (kind TEXT NOT NULL, key TEXT NOT NULL, account TEXT NOT NULL, seen INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY (kind, key)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS server_observations_seen ON server_observations(kind, seen);
             CREATE INDEX IF NOT EXISTS server_observations_account ON server_observations(account);",
        )?;
        Ok(())
    }

    /// Records a run, with the observations made since the last save, in
    /// one transaction; then keeps only the newest of each.
    pub fn record_sync_run(
        &self,
        run: &SyncRun,
        handshakes: &[Handshake],
        servers: &[Server],
    ) -> Result<()> {
        let mut db = self.write();
        let tx = db.transaction()?;
        tx.prepare_cached(&format!(
            "INSERT INTO sync_runs ({RUN_COLUMNS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)"
        ))?
        .execute(rusqlite::params![
            run.account,
            run.kind,
            run.protocol,
            cut(&run.scope, MOST_SCOPE),
            run.started,
            i64::try_from(run.millis).unwrap_or(i64::MAX),
            run.ok,
            run.error.as_deref().map(|e| cut(e, MOST_ERROR)),
            run.retried,
            run.count.map(|n| i64::try_from(n).unwrap_or(i64::MAX)),
        ])?;
        // Past the newest RUNS_KEPT, only the newest FAILURES_KEPT
        // failures stay.
        tx.prepare_cached(
            "DELETE FROM sync_runs WHERE account=?1
               AND seq < (SELECT seq FROM sync_runs WHERE account=?1 ORDER BY seq DESC LIMIT 1 OFFSET ?2)
               AND NOT (ok=0 AND seq >= coalesce((SELECT seq FROM sync_runs WHERE account=?1 AND ok=0 ORDER BY seq DESC LIMIT 1 OFFSET ?3), 0))",
        )?
        .execute(rusqlite::params![
            run.account,
            (RUNS_KEPT - 1) as i64,
            (FAILURES_KEPT - 1) as i64
        ])?;
        save_observations(&tx, handshakes, servers)?;
        tx.commit()?;
        Ok(())
    }

    /// Saves observations made outside a recorded run.
    pub fn save_observations(&self, handshakes: &[Handshake], servers: &[Server]) -> Result<()> {
        if handshakes.is_empty() && servers.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        save_observations(&tx, handshakes, servers)?;
        tx.commit()?;
        Ok(())
    }

    /// An account's newest runs, newest first, at most `most`.
    pub fn sync_runs(&self, account: &str, most: usize) -> Result<Vec<SyncRun>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT {RUN_COLUMNS} FROM sync_runs WHERE account=?1 ORDER BY seq DESC LIMIT ?2"
        ))?;
        let rows = q
            .query_map(
                rusqlite::params![account, most.min(RUNS_KEPT + FAILURES_KEPT) as i64],
                run_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Every observation kept, newest first: handshakes and servers. Ones
    /// that don't read (from a newer version, or damaged) are left out.
    pub fn observations(&self) -> Result<(Vec<Handshake>, Vec<Server>)> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT data FROM server_observations WHERE kind=?1 ORDER BY seen DESC LIMIT ?2",
        )?;
        let mut read = |kind: &str| -> rusqlite::Result<Vec<String>> {
            q.query_map(rusqlite::params![kind, OBSERVATIONS_KEPT as i64], |r| {
                r.get(0)
            })?
            .collect()
        };
        let handshakes = read("tls")?
            .iter()
            .filter_map(|json| serde_json::from_str(json).ok())
            .collect();
        let servers = read("server")?
            .iter()
            .filter_map(|json| serde_json::from_str(json).ok())
            .collect();
        Ok((handshakes, servers))
    }

    /// Forgets everything recorded here: runs and observations.
    pub fn clear_diagnostics(&self) -> Result<()> {
        self.write()
            .execute_batch("DELETE FROM sync_runs; DELETE FROM server_observations;")?;
        Ok(())
    }
}

/// Writes observations within `tx`, keeping only the newest of each kind.
fn save_observations(
    tx: &rusqlite::Transaction<'_>,
    handshakes: &[Handshake],
    servers: &[Server],
) -> Result<()> {
    if handshakes.is_empty() && servers.is_empty() {
        return Ok(());
    }
    let mut put = tx.prepare_cached(
        "INSERT INTO server_observations (kind, key, account, seen, data) VALUES (?1,?2,?3,?4,?5)
         ON CONFLICT(kind, key) DO UPDATE SET account=excluded.account, seen=excluded.seen, data=excluded.data
         WHERE excluded.seen >= server_observations.seen",
    )?;
    for h in handshakes {
        put.execute(rusqlite::params![
            "tls",
            h.key(),
            "",
            h.at,
            serde_json::to_string(h)?
        ])?;
    }
    for s in servers {
        put.execute(rusqlite::params![
            "server",
            s.key(),
            s.account,
            s.at,
            serde_json::to_string(s)?
        ])?;
    }
    let mut prune = tx.prepare_cached(
        "DELETE FROM server_observations WHERE kind=?1 AND key NOT IN
           (SELECT key FROM server_observations WHERE kind=?1 ORDER BY seen DESC, key LIMIT ?2)",
    )?;
    for kind in ["tls", "server"] {
        prune.execute(rusqlite::params![kind, OBSERVATIONS_KEPT as i64])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::health::{Protocol, Server};
    use crate::sync::trust::Upgrade;

    fn store() -> (Store, std::path::PathBuf) {
        let dir = crate::sys::temp_dir().join(format!("picacho-diag-{}", uuid::Uuid::new_v4()));
        (Store::open(&dir).unwrap(), dir)
    }

    fn run(account: &str, ok: bool, started: i64) -> SyncRun {
        SyncRun {
            account: account.into(),
            kind: "sync".into(),
            protocol: "IMAP".into(),
            scope: "inbox".into(),
            started,
            millis: 120,
            ok,
            error: (!ok).then(|| format!("failure {started}")),
            retried: false,
            count: Some(3),
        }
    }

    #[test]
    fn runs_keep_the_newest_and_the_last_failures() {
        let (store, dir) = store();
        // Failures early on, then a long quiet stretch.
        for i in 0..15 {
            store
                .record_sync_run(&run("a", false, i), &[], &[])
                .unwrap();
        }
        for i in 15..200 {
            store.record_sync_run(&run("a", true, i), &[], &[]).unwrap();
        }
        store.record_sync_run(&run("b", true, 1), &[], &[]).unwrap();
        let runs = store.sync_runs("a", 1000).unwrap();
        assert_eq!(runs.len(), RUNS_KEPT + FAILURES_KEPT);
        assert_eq!(runs[0].started, 199);
        let failures: Vec<i64> = runs.iter().filter(|r| !r.ok).map(|r| r.started).collect();
        assert_eq!(failures, (5..15).rev().collect::<Vec<_>>());
        assert_eq!(failures.len(), FAILURES_KEPT);
        assert_eq!(runs.iter().filter(|r| r.ok).count(), RUNS_KEPT);
        assert_eq!(store.sync_runs("b", 10).unwrap().len(), 1);
        assert_eq!(store.sync_runs("a", 5).unwrap().len(), 5);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn errors_are_cut_short() {
        let (store, dir) = store();
        let mut long = run("a", false, 1);
        long.error = Some("é".repeat(MOST_ERROR * 3));
        store.record_sync_run(&long, &[], &[]).unwrap();
        let kept = store.sync_runs("a", 1).unwrap();
        assert_eq!(kept[0].error.as_ref().unwrap().chars().count(), MOST_ERROR);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn observations_are_kept_newest_bounded_and_forgotten_with_their_account() {
        let (store, dir) = store();
        let handshake = |host: &str, at: i64| Handshake {
            host: host.into(),
            port: 993,
            upgrade: Upgrade::None,
            version: Some("TLS 1.3".into()),
            cipher: None,
            certificate: None,
            exception: false,
            client_certificate: false,
            pinned: false,
            millis: Some(10),
            error: None,
            at,
        };
        let mut server = Server::new(
            Protocol::Imap,
            "imap.example.com",
            993,
            ["IMAP4rev1"],
            ["PLAIN"],
        );
        server.account = "a".into();
        server.at = 5;
        store
            .save_observations(&[handshake("imap.example.com", 5)], &[server.clone()])
            .unwrap();
        // An older note of the same server doesn't replace a newer one.
        store
            .save_observations(&[handshake("imap.example.com", 1)], &[])
            .unwrap();
        let (handshakes, servers) = store.observations().unwrap();
        assert_eq!(handshakes.len(), 1);
        assert_eq!(handshakes[0].at, 5);
        assert_eq!(servers, vec![server]);
        let many: Vec<Handshake> = (0..(OBSERVATIONS_KEPT as i64 + 20))
            .map(|i| handshake(&format!("h{i}.example.com"), 100 + i))
            .collect();
        store.save_observations(&many, &[]).unwrap();
        let (handshakes, _) = store.observations().unwrap();
        assert_eq!(handshakes.len(), OBSERVATIONS_KEPT);
        assert!(handshakes.iter().all(|h| h.at >= 120));
        store.record_sync_run(&run("a", true, 1), &[], &[]).unwrap();
        store.remove_account("a").unwrap();
        assert!(store.sync_runs("a", 10).unwrap().is_empty());
        assert!(store.observations().unwrap().1.is_empty());
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
