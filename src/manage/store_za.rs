//! The store's side of zero-access Pinal Mail (`zero_access`): what the
//! server said about each listed message beyond its row (`za_messages`),
//! and how far each server mailbox has been listed (`za_mailboxes`).
//!
//! - `za_messages`: per row id, its server mailbox and UID, its flags as
//!   the server keeps them (a flag change sends them all), the key its
//!   content key is sealed to (version, and folder for a folder key) and
//!   that sealed key (for resealing after a move or a key rotation), its blob id (what its keys are bound to), and its MIME
//!   structure from its opened index (IMAP BODYSTRUCTURE: where its text is,
//!   for reading that alone ahead of time). Never a key; what it holds of
//!   the message is no more than its row, and it goes with its message.
//! - `za_mailboxes`: per server mailbox, the listing's state.
use super::*;
use rusqlite::OptionalExtension as _;

/// What the server said about a listed message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZaRow {
    /// The row id (`{account}:za:{server id}`).
    pub id: String,
    pub mailbox: String,
    pub uid: i64,
    /// Space-separated, as the server keeps them.
    pub flags: String,
    pub fv: u64,
    /// The folder key its content key is sealed to; empty for the service key.
    pub folder: String,
    /// The sealed content key, base64url.
    pub ek: String,
    pub blob: String,
    /// Its IMAP BODYSTRUCTURE, from its index; empty where unknown.
    pub structure: String,
}

fn za_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<ZaRow> {
    Ok(ZaRow {
        id: r.get(0)?,
        mailbox: r.get(1)?,
        uid: r.get(2)?,
        flags: r.get(3)?,
        fv: r.get::<_, i64>(4)?.max(0) as u64,
        ek: r.get(5)?,
        blob: r.get(6)?,
        structure: r.get(7)?,
        folder: r.get(8)?,
    })
}
const ZA_COLUMNS: &str = "id, mailbox, uid, flags, fv, ek, blob, structure, folder";
/// The longest structure kept: a message of many parts' is a few kilobytes.
pub const MOST_STRUCTURE: usize = 64 * 1024;

impl Store {
    /// Makes zero-access mail's tables, as the store opens.
    pub(super) fn open_za(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS za_messages (id TEXT PRIMARY KEY, account TEXT NOT NULL, mailbox TEXT NOT NULL, uid INTEGER NOT NULL, flags TEXT NOT NULL, fv INTEGER NOT NULL, ek TEXT NOT NULL, blob TEXT NOT NULL) WITHOUT ROWID;
             -- Vanished UIDs, and a mailbox's rows (a new UIDVALIDITY).
             CREATE INDEX IF NOT EXISTS za_messages_mailbox ON za_messages(account, mailbox, uid);
             DROP INDEX IF EXISTS za_messages_fv;
             CREATE TRIGGER IF NOT EXISTS za_messages_forget AFTER DELETE ON messages BEGIN DELETE FROM za_messages WHERE id=OLD.id; END;
             CREATE TABLE IF NOT EXISTS za_mailboxes (account TEXT NOT NULL, mailbox TEXT NOT NULL, data TEXT NOT NULL, PRIMARY KEY (account, mailbox)) WITHOUT ROWID;",
        )?;
        let db = self.write();
        if !has_column(&db, "za_messages", "structure")? {
            db.execute_batch(
                "ALTER TABLE za_messages ADD COLUMN structure TEXT NOT NULL DEFAULT '';",
            )?;
        }
        if !has_column(&db, "za_messages", "folder")? {
            db.execute_batch(
                "ALTER TABLE za_messages ADD COLUMN folder TEXT NOT NULL DEFAULT '';",
            )?;
        }
        Ok(())
    }

    /// Saves what the server said about `rows` of `account`, in one transaction.
    pub fn save_za_rows(&self, account: &str, rows: &[ZaRow]) -> Result<()> {
        if rows.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut q = tx.prepare_cached(
                "INSERT INTO za_messages (id, account, mailbox, uid, flags, fv, ek, blob, structure, folder) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)
                 ON CONFLICT(id) DO UPDATE SET account=excluded.account, mailbox=excluded.mailbox, uid=excluded.uid,
                   flags=excluded.flags, fv=excluded.fv, ek=excluded.ek, blob=excluded.blob, folder=excluded.folder,
                   structure=CASE WHEN excluded.structure<>'' THEN excluded.structure ELSE structure END",
            )?;
            for r in rows {
                q.execute(params![
                    r.id,
                    account,
                    r.mailbox,
                    r.uid,
                    r.flags,
                    i64::try_from(r.fv).unwrap_or(i64::MAX),
                    r.ek,
                    r.blob,
                    // One too long to be a message's isn't kept (nor used).
                    if r.structure.len() <= MOST_STRUCTURE {
                        r.structure.as_str()
                    } else {
                        ""
                    },
                    r.folder
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn za_row(&self, id: &str) -> Result<Option<ZaRow>> {
        Ok(self
            .read()
            .query_row(
                &format!("SELECT {ZA_COLUMNS} FROM za_messages WHERE id=?1"),
                [id],
                za_row,
            )
            .optional()?)
    }
    /// The rows of `account`'s server mailbox `mailbox`.
    pub fn za_rows_in(&self, account: &str, mailbox: &str) -> Result<Vec<ZaRow>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT {ZA_COLUMNS} FROM za_messages WHERE account=?1 AND mailbox=?2 ORDER BY uid"
        ))?;
        let rows = q
            .query_map(params![account, mailbox], za_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
    /// The row ids of `account`'s server mailbox `mailbox` with these UIDs.
    pub fn za_ids_by_uid(&self, account: &str, mailbox: &str, uids: &[i64]) -> Result<Vec<String>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id FROM za_messages WHERE account=?1 AND mailbox=?2 AND uid=?3",
        )?;
        let mut out = Vec::new();
        for uid in uids {
            if let Some(id) = q
                .query_row(params![account, mailbox, uid], |r| r.get(0))
                .optional()?
            {
                out.push(id);
            }
        }
        Ok(out)
    }
    /// A server mailbox's listing state, as saved (JSON).
    pub fn za_mailbox_state(&self, account: &str, mailbox: &str) -> Result<Option<String>> {
        Ok(self
            .read()
            .query_row(
                "SELECT data FROM za_mailboxes WHERE account=?1 AND mailbox=?2",
                params![account, mailbox],
                |r| r.get(0),
            )
            .optional()?)
    }
    /// Saves (or, with None, forgets) a server mailbox's listing state.
    pub fn save_za_mailbox_state(
        &self,
        account: &str,
        mailbox: &str,
        data: Option<&str>,
    ) -> Result<()> {
        let db = self.write();
        match data {
            Some(d) => db.execute(
                "INSERT INTO za_mailboxes (account, mailbox, data) VALUES (?1,?2,?3)
                 ON CONFLICT(account, mailbox) DO UPDATE SET data=excluded.data WHERE data IS NOT excluded.data",
                params![account, mailbox, d],
            )?,
            None => db.execute(
                "DELETE FROM za_mailboxes WHERE account=?1 AND mailbox=?2",
                params![account, mailbox],
            )?,
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_follow_their_messages() {
        let path = crate::sys::temp_dir().join(format!("picacho-za-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&path).unwrap();
        let mail = Mail {
            id: "acc:za:e1".into(),
            account: "acc".into(),
            folder: Folder::Inbox,
            subject: "s".into(),
            date: 1,
            ..Default::default()
        };
        store.save_messages(std::slice::from_ref(&mail)).unwrap();
        let row = ZaRow {
            id: mail.id.clone(),
            mailbox: "m1".into(),
            uid: 7,
            flags: "\\Seen".into(),
            fv: 1,
            folder: "m1".into(),
            ek: "ek".into(),
            blob: "00".repeat(16),
            structure: "(\"text\" \"plain\" NIL NIL NIL \"7bit\" 1 1)".into(),
        };
        store
            .save_za_rows("acc", std::slice::from_ref(&row))
            .unwrap();
        assert_eq!(store.za_row(&mail.id).unwrap(), Some(row.clone()));
        assert_eq!(
            store.za_ids_by_uid("acc", "m1", &[7, 8]).unwrap(),
            vec![mail.id.clone()]
        );
        store
            .save_za_mailbox_state("acc", "m1", Some("{}"))
            .unwrap();
        assert_eq!(
            store.za_mailbox_state("acc", "m1").unwrap().as_deref(),
            Some("{}")
        );
        // The message goes: so does what was kept of it.
        store
            .delete_ids("acc", std::slice::from_ref(&mail.id))
            .unwrap();
        assert_eq!(store.za_row(&mail.id).unwrap(), None);
        store.save_za_mailbox_state("acc", "m1", None).unwrap();
        assert_eq!(store.za_mailbox_state("acc", "m1").unwrap(), None);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(&path);
    }
}
