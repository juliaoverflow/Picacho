//! The store's side of Local Folders (`manage::backend::local_folders`):
//! `local_index`, what was read from each message file's headers, so a
//! folder of tens of thousands of messages lists without reading each
//! file again.
//!
//! The files are the truth; this is a cache of them. A row is keyed by
//! its folder's directory (its path, as text) and the file's unique name
//! (before Maildir's flags, which change as marks do), and is trusted only
//! while the file's size and modification time are those it was read
//! with. Rows of files gone are dropped as their folder is listed again;
//! a folder renamed, moved or deleted takes its rows (and its subfolders')
//! along or away. A sealed file's row is sealed too (`data` then starts
//! with `local_folders::SEALED_ROW`), so what it says is no more readable
//! here than in its file.
use super::*;

/// One file's row: its unique name, the size and time it was read at,
/// its date and what was read (JSON, `local_folders::Summary`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalIndexRow {
    pub name: String,
    pub size: i64,
    pub mtime: i64,
    pub date: i64,
    pub data: String,
}

/// The first text past every text starting with `prefix` and then
/// `separator`: the end of the key range of `prefix`'s subfolders. Paths'
/// separators are ASCII, so the next character is too.
fn after_children(prefix: &str, separator: char) -> (String, String) {
    let start = format!("{prefix}{separator}");
    let next = char::from_u32(separator as u32 + 1).unwrap_or(char::MAX);
    let end = format!("{prefix}{next}");
    (start, end)
}

impl Store {
    /// Makes the table, as the store opens. Its primary key (directory,
    /// then name) serves both a folder's rows and a subtree's range.
    pub(super) fn open_local(&self) -> Result<()> {
        self.write().execute_batch(
            "CREATE TABLE IF NOT EXISTS local_index (dir TEXT NOT NULL, name TEXT NOT NULL, size INTEGER NOT NULL, mtime INTEGER NOT NULL, date INTEGER NOT NULL, data TEXT NOT NULL, PRIMARY KEY (dir, name)) WITHOUT ROWID;",
        )?;
        Ok(())
    }

    /// Every row kept for the folder at `dir`.
    pub fn local_index(&self, dir: &str) -> Result<Vec<LocalIndexRow>> {
        let db = self.read();
        let mut statement = db.prepare_cached(
            "SELECT name, size, mtime, date, data FROM local_index WHERE dir = ?1",
        )?;
        let rows = statement
            .query_map([dir], |r| {
                Ok(LocalIndexRow {
                    name: r.get(0)?,
                    size: r.get(1)?,
                    mtime: r.get(2)?,
                    date: r.get(3)?,
                    data: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The row kept for the file `name` of the folder at `dir`.
    pub fn local_index_row(&self, dir: &str, name: &str) -> Result<Option<LocalIndexRow>> {
        use rusqlite::OptionalExtension as _;
        let db = self.read();
        let row = db
            .prepare_cached(
                "SELECT name, size, mtime, date, data FROM local_index WHERE dir = ?1 AND name = ?2",
            )?
            .query_row(params![dir, name], |r| {
                Ok(LocalIndexRow {
                    name: r.get(0)?,
                    size: r.get(1)?,
                    mtime: r.get(2)?,
                    date: r.get(3)?,
                    data: r.get(4)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    /// The keychain (or, in tests, what stands in for it) this store keeps
    /// its keys in: Local Folders keeps its own key there too.
    pub(crate) fn key_store(&self) -> &dyn crate::manage::vault::KeyStore {
        &*self.keys
    }

    /// Keeps `rows` for the folder at `dir` (replacing those of the same
    /// names) and forgets the rows named in `gone`, in one transaction.
    pub fn update_local_index(
        &self,
        dir: &str,
        rows: &[LocalIndexRow],
        gone: &[String],
    ) -> Result<()> {
        if rows.is_empty() && gone.is_empty() {
            return Ok(());
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut put = tx.prepare_cached(
                "INSERT OR REPLACE INTO local_index (dir, name, size, mtime, date, data) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?;
            for r in rows {
                put.execute(params![dir, r.name, r.size, r.mtime, r.date, r.data])?;
            }
            let mut drop =
                tx.prepare_cached("DELETE FROM local_index WHERE dir = ?1 AND name = ?2")?;
            for name in gone {
                drop.execute(params![dir, name])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The rows of the folder at `from` and its subfolders, now at `to`
    /// (renamed or moved). `separator` is the paths' own.
    pub fn move_local_index(&self, from: &str, to: &str, separator: char) -> Result<()> {
        let (start, end) = after_children(from, separator);
        let mut db = self.write();
        let tx = db.transaction()?;
        // Rows already kept under the new name are stale (a folder of that
        // name deleted outside Picacho): the moved ones replace them.
        let (to_start, to_end) = after_children(to, separator);
        tx.execute(
            "DELETE FROM local_index WHERE dir = ?1 OR (dir >= ?2 AND dir < ?3)",
            params![to, to_start, to_end],
        )?;
        tx.execute(
            "UPDATE local_index SET dir = ?2 || substr(dir, ?3) WHERE dir = ?1 OR (dir >= ?4 AND dir < ?5)",
            // SQLite counts a text's characters, not its bytes.
            params![from, to, from.chars().count() as i64 + 1, start, end],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Forgets the rows of the folder at `dir` and its subfolders.
    pub fn forget_local_index(&self, dir: &str, separator: char) -> Result<()> {
        let (start, end) = after_children(dir, separator);
        self.write().execute(
            "DELETE FROM local_index WHERE dir = ?1 OR (dir >= ?2 AND dir < ?3)",
            params![dir, start, end],
        )?;
        Ok(())
    }

    /// Every folder directory rows are kept for.
    pub fn local_index_dirs(&self) -> Result<Vec<String>> {
        let db = self.read();
        let mut statement = db.prepare("SELECT DISTINCT dir FROM local_index")?;
        let dirs = statement
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        Ok(dirs)
    }

    /// Forgets the rows of every folder but those in `keep`: folders gone
    /// from the tree, or of a location no longer used.
    pub fn keep_local_index(&self, keep: &std::collections::HashSet<String>) -> Result<usize> {
        let dirs = self.local_index_dirs()?;
        let gone: Vec<&String> = dirs.iter().filter(|d| !keep.contains(*d)).collect();
        if gone.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut drop = tx.prepare_cached("DELETE FROM local_index WHERE dir = ?1")?;
            for dir in &gone {
                drop.execute([dir])?;
            }
        }
        tx.commit()?;
        Ok(gone.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn row(name: &str) -> LocalIndexRow {
        LocalIndexRow {
            name: name.into(),
            size: 10,
            mtime: 20,
            date: 30,
            data: "{}".into(),
        }
    }

    /// Rows follow their folder and its subfolders when it's renamed, but
    /// not a sibling whose name merely starts the same; forgetting takes
    /// the subtree alone.
    #[test]
    fn rows_follow_their_folder_and_its_subfolders_only() -> Result<()> {
        let p = crate::sys::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&p)?;
        s.update_local_index("/r/A", &[row("1")], &[])?;
        s.update_local_index("/r/A/B", &[row("2")], &[])?;
        s.update_local_index("/r/AB", &[row("3")], &[])?;
        s.update_local_index("/r/C", &[row("stale")], &[])?;
        s.move_local_index("/r/A", "/r/C", '/')?;
        assert!(s.local_index("/r/A")?.is_empty());
        assert_eq!(s.local_index("/r/C")?, vec![row("1")]);
        assert_eq!(s.local_index("/r/C/B")?, vec![row("2")]);
        assert_eq!(s.local_index("/r/AB")?, vec![row("3")]);
        s.forget_local_index("/r/C", '/')?;
        assert!(s.local_index("/r/C")?.is_empty());
        assert!(s.local_index("/r/C/B")?.is_empty());
        assert_eq!(s.local_index("/r/AB")?.len(), 1);
        s.update_local_index("/r/AB", &[], &["3".into()])?;
        assert!(s.local_index("/r/AB")?.is_empty());
        s.update_local_index("/r/X", &[row("1")], &[])?;
        s.update_local_index("/r/Y", &[row("1")], &[])?;
        let keep = ["/r/X".to_owned()].into_iter().collect();
        assert_eq!(s.keep_local_index(&keep)?, 1);
        assert_eq!(s.local_index("/r/X")?.len(), 1);
        assert!(s.local_index("/r/Y")?.is_empty());
        // Names past ASCII: the subfolder's path is cut where its parent's
        // ends, in characters.
        s.update_local_index("/r/Café", &[row("1")], &[])?;
        s.update_local_index("/r/Café/Año", &[row("2")], &[])?;
        s.move_local_index("/r/Café", "/r/Tè", '/')?;
        assert_eq!(s.local_index("/r/Tè")?, vec![row("1")]);
        assert_eq!(s.local_index("/r/Tè/Año")?, vec![row("2")]);
        assert_eq!(
            s.local_index_dirs()?
                .iter()
                .filter(|d| d.contains("Caf"))
                .count(),
            0
        );
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(p);
        Ok(())
    }
}
