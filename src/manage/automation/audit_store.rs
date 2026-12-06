//! The store's side of the log of what programs asked (`automation::audit`):
//! the `automation_audit` table, a row per request, kept to the newest
//! `AUDIT_KEPT`. A child of `store` (for its connections), kept beside the
//! rest of what programs may ask.
//!
//! Local to this computer (never in settings sync), in the same database
//! as the mail (encrypted with it). Rows hold no mail: when, the profile,
//! the client, the command, the account named and the status. Writes are
//! by rowid, and the newest are read through `automation_audit_at`.
use super::*;
use crate::manage::automation::{AUDIT_KEPT, AuditEntry, Client};

const COLUMNS: &str = "at, profile, client, command, account, status, profile_id";

fn client_name(client: Client) -> &'static str {
    match client {
        Client::Cli => "cli",
        Client::Mcp => "mcp",
        Client::Other => "other",
    }
}

fn entry_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<AuditEntry> {
    Ok(AuditEntry {
        at: r.get(0)?,
        profile: r.get(1)?,
        client: match r.get_ref(2)?.as_str().unwrap_or("") {
            "mcp" => Client::Mcp,
            "other" => Client::Other,
            _ => Client::Cli,
        },
        command: r.get(3)?,
        account: r.get(4)?,
        status: r.get(5)?,
        profile_id: r.get(6)?,
    })
}

impl Store {
    /// Makes the table and its index, as the store opens; a table from
    /// before profiles' ids were kept gets their column.
    pub(super) fn open_audit(&self) -> Result<()> {
        let db = self.write();
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS automation_audit (seq INTEGER PRIMARY KEY, at INTEGER NOT NULL, profile TEXT NOT NULL, client TEXT NOT NULL, command TEXT NOT NULL, account TEXT NOT NULL, status TEXT NOT NULL, profile_id TEXT NOT NULL DEFAULT '');
             -- The newest first (Settings), entries noted without the
             -- database coming in later with their own times.
             CREATE INDEX IF NOT EXISTS automation_audit_at ON automation_audit(at, seq);",
        )?;
        let has_id: bool = db.query_row(
            "SELECT count(*) FROM pragma_table_info('automation_audit') WHERE name='profile_id'",
            [],
            |r| r.get::<_, i64>(0).map(|n| n > 0),
        )?;
        if !has_id {
            db.execute_batch(
                "ALTER TABLE automation_audit ADD COLUMN profile_id TEXT NOT NULL DEFAULT ''",
            )?;
        }
        Ok(())
    }

    /// Records `entries` (`AuditEntry::bounded` already) in one
    /// transaction, then keeps only the newest `AUDIT_KEPT`.
    pub fn record_audit(&self, entries: &[AuditEntry]) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut put = tx.prepare_cached(&format!(
                "INSERT INTO automation_audit ({COLUMNS}) VALUES (?1,?2,?3,?4,?5,?6,?7)"
            ))?;
            for e in entries.iter().take(AUDIT_KEPT) {
                put.execute(rusqlite::params![
                    e.at,
                    e.profile,
                    client_name(e.client),
                    e.command,
                    e.account,
                    e.status,
                    e.profile_id,
                ])?;
            }
        }
        tx.prepare_cached(
            "DELETE FROM automation_audit WHERE seq <=
               (SELECT seq FROM automation_audit ORDER BY seq DESC LIMIT 1 OFFSET ?1)",
        )?
        .execute([AUDIT_KEPT as i64])?;
        tx.commit()?;
        Ok(())
    }

    /// The newest `most` entries (at most `AUDIT_KEPT`), newest first.
    pub fn audit_entries(&self, most: usize) -> Result<Vec<AuditEntry>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM automation_audit ORDER BY at DESC, seq DESC LIMIT ?1"
        ))?;
        let rows = q
            .query_map([most.min(AUDIT_KEPT) as i64], entry_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Forgets every entry.
    pub fn clear_audit(&self) -> Result<()> {
        self.write().execute("DELETE FROM automation_audit", [])?;
        Ok(())
    }
}
