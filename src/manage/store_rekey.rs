//! Cached mail kept under new UIDs, where a mailbox's don't last
//! (`backend::changed_uids`).
use super::*;

/// What tells a cached message apart without its UID.
pub struct Identity {
    pub id: String,
    pub message_id: String,
    pub size: u32,
    pub date: i64,
    pub from: String,
    pub unread: bool,
    pub starred: bool,
}

impl Store {
    /// The messages cached of `remote` under a UIDVALIDITY other than
    /// `validity`: the latest generation first, each in UID order.
    pub fn other_generations(
        &self,
        account: &str,
        remote: &str,
        validity: u32,
    ) -> Result<Vec<Identity>> {
        let prefix = format!("{account}:{remote}:");
        let end = format!("{prefix}\u{10FFFF}");
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id, coalesce(json_extract(data,'$.message_id'),''), coalesce(json_extract(data,'$.size'),0), date,
                    coalesce(json_extract(data,'$.from'),''), coalesce(json_extract(data,'$.unread'),0), coalesce(json_extract(data,'$.starred'),0)
             FROM messages WHERE id >= ?2 AND id < ?3 AND account=?1 ORDER BY rowid DESC",
        )?;
        let rows = q.query_map(params![account, prefix, end], |r| {
            Ok(Identity {
                id: r.get(0)?,
                message_id: r.get(1)?,
                size: r.get(2)?,
                date: r.get(3)?,
                from: r.get(4)?,
                unread: r.get(5)?,
                starred: r.get(6)?,
            })
        })?;
        let mut out: Vec<(usize, u32, Identity)> = Vec::new();
        // Generations by when their latest row was written.
        let mut generations: Vec<u32> = Vec::new();
        for row in rows {
            let row = row?;
            // Another mailbox's name can start with this one's and a colon.
            let Some((generation, uid)) = row.id[prefix.len()..]
                .split_once(':')
                .and_then(|(v, uid)| Some((v.parse::<u32>().ok()?, uid.parse::<u32>().ok()?)))
                .filter(|(v, _)| *v != validity)
            else {
                continue;
            };
            let age = generations.iter().position(|v| *v == generation);
            let age = age.unwrap_or_else(|| {
                generations.push(generation);
                generations.len() - 1
            });
            out.push((age, uid, row));
        }
        out.sort_unstable_by_key(|(age, uid, _)| (*age, *uid));
        Ok(out.into_iter().map(|(.., row)| row).collect())
    }
    /// Gives messages of `remote` (by their id) the UIDs they have in the
    /// generation `validity`, with all that is kept of them here. One
    /// already cached there stays as it is.
    pub fn rekey(
        &self,
        account: &str,
        remote: &str,
        validity: u32,
        moved: &[(String, u32)],
    ) -> Result<()> {
        use rusqlite::OptionalExtension;
        if moved.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        for (old, uid) in moved {
            let next = format!("{account}:{remote}:{validity}:{uid}");
            let data: Option<String> = tx
                .prepare_cached(
                    "SELECT data FROM messages WHERE id=?1 AND account=?2
                     AND NOT EXISTS (SELECT 1 FROM messages WHERE id=?3)",
                )?
                .query_row(params![old, account, next], |r| r.get(0))
                .optional()?;
            let Some(data) = data else { continue };
            let mut m: Mail = serde_json::from_str(&data)?;
            m.id = next.clone();
            m.uid = *uid;
            // Its pin kept here first: the row's change drops the old one.
            tx.prepare_cached(
                "UPDATE OR REPLACE message_pins SET id=?3 WHERE account=?1 AND id=?2",
            )?
            .execute(params![account, old, next])?;
            tx.prepare_cached(
                "UPDATE messages SET id=?2, data=json_remove(?3,'$.body','$.html') WHERE id=?1",
            )?
            .execute(params![old, next, m.metadata_json()?])?;
        }
        tx.commit()?;
        store_pins::pins_changed();
        Ok(())
    }
}
