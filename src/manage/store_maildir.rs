//! The store's side of Maildir storage (`manage::maildir`): saving
//! sources as files, the triggers that note files to remove or move, the
//! housekeeping that does so, and moving sources between the database and
//! the tree when Maildir storage is turned on or off.
use super::*;
use crate::manage::maildir::{self, Place, REF_SQL};
use rusqlite::OptionalExtension as _;

/// Whether `column` holds a saved source naming a file: short (the length
/// of a blob is known without reading it, so large sources aren't read),
/// and starting with `maildir::REF`. Word for word in the index and the
/// queries it serves.
fn is_ref_sql(column: &str) -> String {
    format!("(length({column}) < 4096 AND substr({column},1,6)={REF_SQL})")
}

/// What's left to move to the tree: sources in the database (neither
/// empty nor a file's reference already), by id from `?2`, `?1` at most.
/// Through the `maildir_unmoved` index (made while Maildir storage is on,
/// when this is asked), whose condition it repeats word for word: once
/// all is moved, every step otherwise read the whole table, the planner
/// preferring the key's index it knows no better than.
fn move_out_sql() -> String {
    format!(
        "SELECT s.id, m.data, ifnull(length(s.raw),0)+ifnull(length(s.source),0)
         FROM message_sources s INDEXED BY maildir_unmoved JOIN messages m ON m.id=s.id
         WHERE s.id > ?2 AND {} ORDER BY s.id LIMIT ?1",
        unmoved_sql("s.")
    )
}

/// Sources not moved to the tree, their columns prefixed with `table`.
fn unmoved_sql(table: &str) -> String {
    format!(
        "({table}raw IS NOT NULL OR {table}source IS NOT NULL) AND NOT {}",
        is_ref_sql(&format!("{table}source"))
    )
}

/// At most this many messages, or bytes, are handled per housekeeping or
/// moving step, so other work gets the cache in between.
const STEP_ROWS: usize = 200;
const STEP_BYTES: usize = 32 * 1024 * 1024;
/// The most files a sweep looks at.
const SWEEP_FILES: usize = 2_000_000;

/// What Maildir storage is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaildirStatus {
    /// Whether new sources go to the tree.
    pub on: bool,
    /// Sources kept as files.
    pub in_files: usize,
    /// Sources kept in the database.
    pub in_database: usize,
}

impl MaildirStatus {
    /// Whether sources are still moving to where they're kept now.
    pub fn moving(&self) -> bool {
        if self.on {
            self.in_database > 0
        } else {
            self.in_files > 0
        }
    }
}

impl Store {
    /// Sets Maildir storage up as the store opens: the tree is one sources
    /// may name; with Maildir storage on (and the database unencrypted),
    /// its triggers, and sources' names follow a data directory moved.
    pub(super) fn open_maildir(&self) -> Result<()> {
        crate::manage::maildir::register_root(&self.maildir_root);
        let wanted = self.database_preference(maildir::PREFERENCE).as_deref() == Some("on");
        let db = self.write();
        let has_refs: bool = db
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name='maildir_gone'",
                [],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        let on = wanted && !self.encrypted();
        if on || has_refs {
            install_triggers(&db, on)?;
        }
        drop(db);
        if on {
            self.rebase_refs()?;
        }
        self.maildir_on
            .store(on, std::sync::atomic::Ordering::Release);
        Ok(())
    }

    /// Where Maildir storage keeps the files.
    pub fn maildir_root(&self) -> &Path {
        &self.maildir_root
    }

    /// Whether Maildir storage is on.
    pub fn maildir_on(&self) -> bool {
        self.maildir_on.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Turns Maildir storage on or off. New sources go where asked at once;
    /// those saved already move a step at a time (`maildir_step`). Not
    /// while the database is encrypted: the files would be readable.
    pub fn set_maildir(&self, on: bool) -> Result<()> {
        ensure!(
            !on || !self.encrypted(),
            t!("manage-maildir-not-while-encrypted")
        );
        {
            let db = self.write();
            install_triggers(&db, on)?;
        }
        if on {
            self.set_preference(maildir::PREFERENCE, "on")?;
            self.set_preference(
                maildir::ROOT_PREFERENCE,
                &self.maildir_root.to_string_lossy(),
            )?;
        } else {
            self.remove_preference(maildir::PREFERENCE)?;
        }
        self.maildir_on
            .store(on, std::sync::atomic::Ordering::Release);
        Ok(())
    }

    /// How many sources are where.
    pub fn maildir_status(&self) -> Result<MaildirStatus> {
        let db = self.read();
        let in_files: i64 = if table_exists(&db, "maildir_gone")? {
            db.query_row(
                &format!(
                    "SELECT COUNT(*) FROM message_sources WHERE {}",
                    is_ref_sql("source")
                ),
                [],
                |r| r.get(0),
            )?
        } else {
            0
        };
        // Downloaded messages, by the index rather than the sources.
        let all: i64 = db.query_row(
            &format!("SELECT COUNT(*) FROM messages WHERE {DOWNLOADED}"),
            [],
            |r| r.get(0),
        )?;
        Ok(MaildirStatus {
            on: self.maildir_on(),
            in_files: in_files.max(0) as usize,
            in_database: (all - in_files).max(0) as usize,
        })
    }

    /// The saved form of message `id`'s source `raw`: compressed, for the
    /// database; or, with Maildir storage on, written as a file in the tree
    /// (where its row, `row` or the cache's, says) and named. A message
    /// not cached gets the compressed form, which `SAVE_SOURCE` then
    /// doesn't save.
    pub(super) fn source_blob(&self, id: &str, raw: &[u8], row: Option<&Mail>) -> Result<Vec<u8>> {
        if !self.maildir_on() {
            return pack(raw);
        }
        let found = match row {
            Some(m) => Some((m.account.to_string(), Place::of(m))),
            None => self.maildir_place(id)?,
        };
        let Some((account, place)) = found else {
            return pack(raw);
        };
        let dir = maildir::dir_for(&self.maildir_root, &self.account_folder(&account), &place);
        let path = maildir::deliver(&dir, raw, &place.flags)?;
        Ok(maildir::make_ref(&path))
    }

    /// Where a cached message's file goes: its account and place.
    fn maildir_place(&self, id: &str) -> Result<Option<(String, Place)>> {
        let data: Option<String> = self
            .read()
            .query_row("SELECT data FROM messages WHERE id=?1", [id], |r| r.get(0))
            .optional()?;
        Ok(match data {
            Some(data) => {
                let m: Mail = serde_json::from_str(&data)?;
                Some((m.account.to_string(), Place::of(&m)))
            }
            None => None,
        })
    }

    /// An account's folder in the tree: its address.
    fn account_folder(&self, account: &str) -> String {
        let email = self
            .read()
            .query_row(
                "SELECT json_extract(data,'$.email') FROM accounts WHERE id=?1",
                [account],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()
            .ok()
            .flatten()
            .flatten()
            .unwrap_or_default();
        maildir::account_dir(&email, account)
    }

    /// Sources' names written for the tree where it was before (the data
    /// directory moved, or copied elsewhere) name it where it is now.
    fn rebase_refs(&self) -> Result<()> {
        let now = self.maildir_root.to_string_lossy().into_owned();
        let before = self.database_preference(maildir::ROOT_PREFERENCE);
        let Some(before) = before.filter(|b| *b != now) else {
            if self.database_preference(maildir::ROOT_PREFERENCE).is_none() {
                self.set_preference(maildir::ROOT_PREFERENCE, &now)?;
            }
            return Ok(());
        };
        let old_prefix = maildir::make_ref(Path::new(&before));
        loop {
            let rows: Vec<(String, Vec<u8>)> = {
                let db = self.read();
                let mut q = db.prepare(&format!(
                    "SELECT id, source FROM message_sources WHERE {} AND substr(source,1,?1)=?2 LIMIT ?3",
                    is_ref_sql("source")
                ))?;
                q.query_map(
                    params![old_prefix.len() as i64, old_prefix, STEP_ROWS as i64],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?
                .collect::<rusqlite::Result<_>>()?
            };
            if rows.is_empty() {
                break;
            }
            let mut db = self.write();
            let tx = db.transaction()?;
            // Not a removal: the files are where the new names say.
            tx.execute_batch("DROP TRIGGER IF EXISTS maildir_replaced;")?;
            for (id, source) in &rows {
                let mut new = maildir::make_ref(&self.maildir_root);
                new.extend_from_slice(&source[old_prefix.len()..]);
                tx.execute(
                    "UPDATE message_sources SET source=?2 WHERE id=?1",
                    params![id, new],
                )?;
            }
            install_triggers(&tx, true)?;
            tx.commit()?;
        }
        self.set_preference(maildir::ROOT_PREFERENCE, &now)
    }

    /// Does what Maildir storage left for later, a step at a time: removes
    /// the files of sources gone, moves and renames those whose message
    /// moved or changed its marks, and moves sources between the database
    /// and the tree when Maildir storage was turned on or off. Returns
    /// whether there is more to do.
    pub fn maildir_step(&self) -> Result<bool> {
        if !table_exists(&self.read(), "maildir_gone")? {
            return Ok(false);
        }
        let mut more = self.maildir_follow_marks()?;
        more |= self.maildir_remove_gone()?;
        more |= if self.maildir_on() {
            self.maildir_move_out()?
        } else {
            self.maildir_move_in()?
        };
        if !more && !self.maildir_on() {
            // Nothing names a file any more: the triggers and tables go.
            let db = self.write();
            let left: i64 = db.query_row(
                &format!(
                    "SELECT COUNT(*) FROM message_sources WHERE {}",
                    is_ref_sql("source")
                ),
                [],
                |r| r.get(0),
            )?;
            if left == 0 {
                remove_triggers(&db)?;
                drop(db);
                maildir::prune(&self.maildir_root);
            }
        }
        Ok(more)
    }

    /// Files of sources no longer saved (their messages removed, or saved
    /// again), removed once nothing else names them.
    fn maildir_remove_gone(&self) -> Result<bool> {
        let gone: Vec<Vec<u8>> = {
            let db = self.read();
            let mut q = db.prepare("SELECT source FROM maildir_gone LIMIT ?1")?;
            q.query_map([STEP_ROWS as i64], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        if gone.is_empty() {
            return Ok(false);
        }
        // Which are still named, looked up with one reader; the files then
        // removed, and the step's rows forgotten in one transaction (a
        // file already gone, if this is cut short, is passed over next
        // time).
        let named: Vec<bool> = {
            let db = self.read();
            let mut q = db.prepare_cached(&format!(
                "SELECT 1 FROM message_sources WHERE {} AND source=?1 LIMIT 1",
                is_ref_sql("source")
            ))?;
            gone.iter()
                .map(|source| Ok(q.query_row([source], |_| Ok(())).optional()?.is_some()))
                .collect::<Result<_>>()?
        };
        for (source, named) in gone.iter().zip(&named) {
            if !named && let Err(e) = maildir::remove(source) {
                eprintln!("Picacho: couldn't remove a message file: {e:#}");
            }
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut forget = tx.prepare_cached("DELETE FROM maildir_gone WHERE source=?1")?;
            for source in &gone {
                forget.execute([source])?;
            }
        }
        tx.commit()?;
        Ok(gone.len() == STEP_ROWS)
    }

    /// Messages that moved or changed their marks have their files moved
    /// into their folder and renamed with their flags.
    fn maildir_follow_marks(&self) -> Result<bool> {
        let rows: Vec<(String, Option<String>, Option<Vec<u8>>)> = {
            let db = self.read();
            let mut q = db.prepare(
                "SELECT d.id, m.data, s.source FROM maildir_dirty d
                 LEFT JOIN messages m ON m.id=d.id LEFT JOIN message_sources s ON s.id=d.id
                 LIMIT ?1",
            )?;
            q.query_map([STEP_ROWS as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<rusqlite::Result<_>>()?
        };
        if rows.is_empty() {
            return Ok(false);
        }
        // Each account's folder looked up once a step; the files moved;
        // then the step's rows written in one transaction. (A step cut
        // short leaves a moved file's row naming where it was: read, it is
        // missing, and the message downloads again.)
        let mut folders: std::collections::HashMap<String, String> = Default::default();
        // (id, new ref, old ref, shared)
        let mut moves: Vec<(String, Vec<u8>, Vec<u8>, bool)> = Vec::new();
        for (id, data, source) in &rows {
            let moved = (|| -> Result<()> {
                let (Some(data), Some(source)) = (data, source) else {
                    return Ok(());
                };
                let Some(path) = maildir::ref_path(source) else {
                    return Ok(());
                };
                let m: Mail = serde_json::from_str(data)?;
                let place = Place::of(&m);
                let folder = folders
                    .entry(m.account.to_string())
                    .or_insert_with(|| self.account_folder(&m.account));
                let dir = maildir::dir_for(&self.maildir_root, folder, &place);
                let Some(to) = maildir::moved_path(&path, &dir, &place.flags) else {
                    return Ok(());
                };
                let shared: i64 = self
                    .read()
                    .prepare_cached(&format!(
                        "SELECT COUNT(*) FROM message_sources WHERE {} AND source=?1",
                        is_ref_sql("source")
                    ))?
                    .query_row([source], |r| r.get(0))?;
                maildir::relocate(&path, &to, shared > 1)?;
                moves.push((
                    id.clone(),
                    maildir::make_ref(&to),
                    source.clone(),
                    shared > 1,
                ));
                Ok(())
            })();
            if let Err(e) = moved {
                eprintln!("Picacho: couldn't move a message file: {e:#}");
            }
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            let mut renamed = tx
                .prepare_cached("UPDATE message_sources SET source=?2 WHERE id=?1 AND source=?3")?;
            // Moved already: not a file to remove.
            let mut kept = tx.prepare_cached("DELETE FROM maildir_gone WHERE source=?1")?;
            for (id, to, from, shared) in &moves {
                renamed.execute(params![id, to, from])?;
                if !shared {
                    kept.execute([from])?;
                }
            }
            let mut clean = tx.prepare_cached("DELETE FROM maildir_dirty WHERE id=?1")?;
            for (id, _, _) in &rows {
                clean.execute([id])?;
            }
        }
        tx.commit()?;
        Ok(rows.len() == STEP_ROWS)
    }

    /// Maildir storage on: sources saved in the database move to the tree,
    /// in the order of their ids from where the last step stopped (so each
    /// step reads on rather than over those moved already); once through,
    /// from the start again for any saved behind it.
    fn maildir_move_out(&self) -> Result<bool> {
        let after = self
            .maildir_cursor
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let candidates: Vec<(String, String, usize)> = {
            let db = self.read();
            let mut q = db.prepare(&move_out_sql())?;
            q.query_map(params![STEP_ROWS as i64, after], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)?.max(0) as usize))
            })?
            .collect::<rusqlite::Result<_>>()?
        };
        if candidates.is_empty() {
            let mut cursor = self
                .maildir_cursor
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if cursor.is_empty() {
                return Ok(false);
            }
            // Through to the end: from the start once more.
            cursor.clear();
            return Ok(true);
        }
        let mut bytes = 0;
        let mut folders: std::collections::HashMap<String, String> = Default::default();
        let mut delivered: Vec<(String, std::path::PathBuf)> = Vec::new();
        let mut failed = None;
        for (done, (id, data, size)) in candidates.iter().enumerate() {
            if done > 0 && bytes + size > STEP_BYTES {
                break;
            }
            bytes += size;
            // Past it next time, whatever happens to it now.
            *self
                .maildir_cursor
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = id.clone();
            let step = (|| -> Result<()> {
                let Some(raw) = self.raw(id)? else {
                    return Ok(());
                };
                let m: Mail = serde_json::from_str(data)?;
                let place = Place::of(&m);
                let folder = folders
                    .entry(m.account.to_string())
                    .or_insert_with(|| self.account_folder(&m.account));
                let dir = maildir::dir_for(&self.maildir_root, folder, &place);
                delivered.push((id.clone(), maildir::deliver(&dir, &raw, &place.flags)?));
                Ok(())
            })();
            if let Err(e) = step {
                failed = Some(e);
                break;
            }
        }
        // The files written, their rows changed in one transaction. (Cut
        // short, the files are nobody's, and the sweep takes them.)
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut replaced = Vec::new();
        {
            let mut moved = tx.prepare_cached(&format!(
                "UPDATE message_sources SET raw=NULL, source=?2 WHERE id=?1 AND NOT {}",
                is_ref_sql("source")
            ))?;
            for (id, path) in &delivered {
                if moved.execute(params![id, maildir::make_ref(path)])? == 0 {
                    // Saved again meanwhile (and so to the tree).
                    replaced.push(path.clone());
                }
            }
        }
        tx.commit()?;
        drop(db);
        for path in replaced {
            let _ = crate::sys::fs::remove_file(&path);
        }
        match failed {
            Some(e) => Err(e),
            None => Ok(true),
        }
    }

    /// Maildir storage off: sources kept as files come back into the
    /// database (compressed), and their files go.
    fn maildir_move_in(&self) -> Result<bool> {
        let rows: Vec<(String, Vec<u8>)> = {
            let db = self.read();
            let mut q = db.prepare(&format!(
                "SELECT id, source FROM message_sources WHERE {} LIMIT ?1",
                is_ref_sql("source")
            ))?;
            q.query_map([STEP_ROWS as i64], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?
        };
        if rows.is_empty() {
            return Ok(false);
        }
        let mut bytes = 0;
        // Read (and packed) first, then written in one transaction.
        // (id, its file's ref, the source packed, or None: unreadable)
        type Back<'a> = (&'a String, &'a Vec<u8>, Option<Vec<u8>>);
        let mut back: Vec<Back> = Vec::new();
        for (i, (id, source)) in rows.iter().enumerate() {
            if i > 0 && bytes > STEP_BYTES {
                break;
            }
            match maildir::read(source, MAX_SOURCE, true) {
                Ok(raw) => {
                    bytes += raw.len();
                    back.push((id, source, Some(pack(&raw)?)));
                }
                Err(e) => {
                    // A file gone or unreadable: its message downloads again.
                    eprintln!("Picacho: a message file couldn't be read back: {e:#}");
                    back.push((id, source, None));
                }
            }
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        {
            // The trigger notes each file as gone.
            let mut packed_in = tx.prepare_cached(
                "UPDATE message_sources SET raw=NULL, source=?2 WHERE id=?1 AND source=?3",
            )?;
            let mut lost =
                tx.prepare_cached("DELETE FROM message_sources WHERE id=?1 AND source=?2")?;
            for (id, source, packed) in &back {
                match packed {
                    Some(packed) => packed_in.execute(params![id, packed, source])?,
                    None => lost.execute(params![id, source])?,
                };
            }
        }
        tx.commit()?;
        Ok(true)
    }

    /// Removes files in the tree nothing names (a write cut short before
    /// its row was committed, a source replaced in a way the triggers don't
    /// see), older than `maildir::ORPHAN_AGE`. Returns how many went.
    pub fn maildir_sweep(&self) -> Result<usize> {
        if !self.maildir_root.exists() || !table_exists(&self.read(), "maildir_gone")? {
            return Ok(0);
        }
        let now = web_time::SystemTime::now();
        let mut removed = 0;
        let old: Vec<std::path::PathBuf> = maildir::files(&self.maildir_root, SWEEP_FILES)
            .into_iter()
            .filter(|(_, modified)| {
                now.duration_since(*modified).unwrap_or_default() >= maildir::ORPHAN_AGE
            })
            .map(|(path, _)| path)
            .collect();
        // Looked up a chunk at a time, each with one reader and one
        // compiled statement (not a reader taken and a statement compiled
        // for each of up to millions of files), letting the reader go
        // between chunks.
        const CHUNK: usize = 512;
        for chunk in old.chunks(CHUNK) {
            let orphans: Vec<&std::path::PathBuf> = {
                let db = self.read();
                let mut q = db.prepare_cached(&format!(
                    "SELECT 1 FROM message_sources WHERE {} AND source=?1 LIMIT 1",
                    is_ref_sql("source")
                ))?;
                let mut orphans = Vec::new();
                for path in chunk {
                    let source = maildir::make_ref(path);
                    if q.query_row([&source], |_| Ok(())).optional()?.is_none() {
                        orphans.push(path);
                    }
                }
                orphans
            };
            for path in orphans {
                if crate::sys::fs::remove_file(path).is_ok() {
                    removed += 1;
                }
            }
        }
        maildir::clean_tmp(&self.maildir_root, maildir::ORPHAN_AGE);
        Ok(removed)
    }

    /// Maildir storage's housekeeping for a background pass: at most
    /// `steps` steps (`maildir_step`), and a sweep (`maildir_sweep`) once a
    /// day. Returns whether there is more to do. A no-op when Maildir
    /// storage was never used.
    pub fn maildir_upkeep(&self, steps: usize, stop: &dyn Fn() -> bool) -> Result<bool> {
        const SWEPT: &str = "maildir_swept";
        let mut more = false;
        for _ in 0..steps {
            if stop() {
                return Ok(true);
            }
            more = self.maildir_step()?;
            if !more {
                break;
            }
        }
        let now = chrono::Utc::now().timestamp();
        let swept = self
            .database_preference(SWEPT)
            .and_then(|t| t.parse::<i64>().ok())
            .unwrap_or(0);
        if !more && now - swept >= 86_400 && self.maildir_root.exists() {
            self.maildir_sweep()?;
            self.set_preference(SWEPT, &now.to_string())?;
        }
        Ok(more)
    }

    /// Before the database is encrypted: every source back inside, and
    /// Maildir storage off.
    pub(super) fn maildir_bring_back(&self) -> Result<()> {
        if !self.maildir_on() && !table_exists(&self.read(), "maildir_gone")? {
            return Ok(());
        }
        self.set_maildir(false)?;
        while self.maildir_step()? {}
        Ok(())
    }
}

fn table_exists(db: &Connection, name: &str) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
            [name],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// The tables, index and triggers Maildir storage keeps: those noting files
/// to remove always (while any source names a file), those noting
/// messages that moved or changed only with Maildir storage `on`.
fn install_triggers(db: &Connection, on: bool) -> Result<()> {
    let old = is_ref_sql("OLD.source");
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS maildir_gone (source BLOB PRIMARY KEY) WITHOUT ROWID;
         CREATE TABLE IF NOT EXISTS maildir_dirty (id TEXT PRIMARY KEY) WITHOUT ROWID;
         CREATE INDEX IF NOT EXISTS maildir_refs ON message_sources(source) WHERE {refs};
         CREATE TRIGGER IF NOT EXISTS maildir_dropped AFTER DELETE ON message_sources WHEN {old} BEGIN
           INSERT OR IGNORE INTO maildir_gone VALUES (OLD.source);
         END;
         CREATE TRIGGER IF NOT EXISTS maildir_replaced AFTER UPDATE OF source ON message_sources WHEN {old} AND NEW.source IS NOT OLD.source BEGIN
           INSERT OR IGNORE INTO maildir_gone VALUES (OLD.source);
         END;",
        refs = is_ref_sql("source"),
    ))?;
    if on {
        // The sources still to move, for `maildir_move_out`: once all are,
        // it's empty, and a step finds that at once.
        db.execute_batch(&format!(
            "CREATE INDEX IF NOT EXISTS maildir_unmoved ON message_sources(id) WHERE {};",
            unmoved_sql("")
        ))?;
        db.execute_batch(
            "CREATE TRIGGER IF NOT EXISTS maildir_marked AFTER UPDATE OF folder, data ON messages WHEN NEW.downloaded<>0 BEGIN
               INSERT OR IGNORE INTO maildir_dirty VALUES (NEW.id);
             END;
             CREATE TRIGGER IF NOT EXISTS maildir_renamed AFTER UPDATE OF id ON messages WHEN NEW.downloaded<>0 BEGIN
               INSERT OR IGNORE INTO maildir_dirty VALUES (NEW.id);
             END;",
        )?;
    } else {
        db.execute_batch(
            "DROP TRIGGER IF EXISTS maildir_marked;
             DROP TRIGGER IF EXISTS maildir_renamed;
             DROP INDEX IF EXISTS maildir_unmoved;
             DELETE FROM maildir_dirty;",
        )?;
    }
    Ok(())
}

/// Everything `install_triggers` made, once no source names a file.
fn remove_triggers(db: &Connection) -> Result<()> {
    db.execute_batch(
        "DROP TRIGGER IF EXISTS maildir_marked;
         DROP TRIGGER IF EXISTS maildir_renamed;
         DROP TRIGGER IF EXISTS maildir_dropped;
         DROP TRIGGER IF EXISTS maildir_replaced;
         DROP INDEX IF EXISTS maildir_refs;
         DROP INDEX IF EXISTS maildir_unmoved;
         DROP TABLE IF EXISTS maildir_dirty;
         DROP TABLE IF EXISTS maildir_gone;",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::vault::MemoryKeys;
    use crate::sync::transport::parse_message;

    fn store(dir: &Path) -> Store {
        Store::open_with_keys(dir, Arc::new(MemoryKeys::default())).unwrap()
    }

    fn account() -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = "acc".into();
        a.email = "ana@example.com".into();
        a
    }

    fn message(store: &Store, a: &Account, i: u32) -> Result<(Mail, Vec<u8>)> {
        let raw =
            format!("Subject: Hi {i}\r\nMessage-ID: <{i}@x>\r\n\r\nBody {i}\r\n").into_bytes();
        let id = format!("{}:{i}", a.id);
        let m = parse_message(&raw, a, &id, Folder::Inbox, "INBOX", i)?;
        store.save_messages(std::slice::from_ref(&m))?;
        Ok((m, raw))
    }

    /// Looking for sources to move reads the index of those not moved, not
    /// the whole table.
    #[test]
    fn what_is_left_to_move_is_found_by_its_index() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-store-md-{}", uuid::Uuid::new_v4()));
        let s = store(&dir);
        s.set_maildir(true)?;
        let db = s.read();
        let plan: Vec<String> = db
            .prepare(&format!("EXPLAIN QUERY PLAN {}", move_out_sql()))?
            .query_map(params![1, ""], |r| r.get::<_, String>(3))?
            .collect::<rusqlite::Result<_>>()?;
        assert!(
            plan.iter().any(|p| p.contains("maildir_unmoved")),
            "{plan:?}"
        );
        drop(db);
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn sources_move_to_the_tree_follow_their_messages_and_come_back() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-store-md-{}", uuid::Uuid::new_v4()));
        let s = store(&dir);
        let a = account();
        s.save_account(&a)?;
        // One saved before Maildir storage is on.
        let (m1, raw1) = message(&s, &a, 1)?;
        s.save_raw(&m1.id, &raw1)?;
        s.set_maildir(true)?;
        assert_eq!(
            s.maildir_status()?,
            MaildirStatus {
                on: true,
                in_files: 0,
                in_database: 1
            }
        );
        // One saved after: a file at once.
        let (m2, raw2) = message(&s, &a, 2)?;
        s.save_raw(&m2.id, &raw2)?;
        while s.maildir_step()? {}
        let status = s.maildir_status()?;
        assert_eq!((status.in_files, status.in_database), (2, 0));
        assert_eq!(s.raw(&m1.id)?.as_deref(), Some(&raw1[..]));
        assert_eq!(s.raw_head(&m2.id, 7)?.as_deref(), Some(&b"Subject"[..]));
        let inbox = s.maildir_root().join("ana@example.com/cur");
        assert_eq!(crate::sys::fs::read_dir(&inbox)?.count(), 2);

        // Read and starred, then moved to Archive: its file follows.
        let mut moved = m2.clone();
        moved.unread = false;
        moved.starred = true;
        moved.folder = Folder::Archive;
        moved.remote_folder = "Archive".into();
        s.save_messages(std::slice::from_ref(&moved))?;
        while s.maildir_step()? {}
        let archive = s.maildir_root().join("ana@example.com/.Archive/cur");
        let names: Vec<String> = crate::sys::fs::read_dir(&archive)?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 1);
        assert!(names[0].ends_with("2,FS"), "{names:?}");
        assert_eq!(s.raw(&m2.id)?.as_deref(), Some(&raw2[..]));

        // Removed: its file goes.
        s.commit_changes(std::slice::from_ref(&m1), true)?;
        while s.maildir_step()? {}
        assert_eq!(crate::sys::fs::read_dir(&inbox)?.count(), 0);

        // Off: back in the database, and the tree goes.
        s.set_maildir(false)?;
        while s.maildir_step()? {}
        let status = s.maildir_status()?;
        assert_eq!((status.in_files, status.in_database), (0, 1));
        assert_eq!(s.raw(&m2.id)?.as_deref(), Some(&raw2[..]));
        assert!(!s.maildir_root().exists());
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn maildir_storage_isnt_kept_beside_an_encrypted_database() -> Result<()> {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-store-mde-{}", uuid::Uuid::new_v4()));
        let s = store(&dir);
        let a = account();
        s.save_account(&a)?;
        s.set_maildir(true)?;
        let (m, raw) = message(&s, &a, 1)?;
        s.save_raw(&m.id, &raw)?;
        assert_eq!(s.maildir_status()?.in_files, 1);
        s.set_encrypted(true)?;
        assert!(!s.maildir_on());
        assert_eq!(s.maildir_status()?.in_files, 0);
        assert_eq!(s.raw(&m.id)?.as_deref(), Some(&raw[..]));
        assert!(s.set_maildir(true).is_err());
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn lookups_by_file_use_the_index() -> Result<()> {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-store-mdq-{}", uuid::Uuid::new_v4()));
        let s = store(&dir);
        s.set_maildir(true)?;
        let plan: Vec<String> = {
            let db = s.read();
            // A reader takes the new index with its next statement (an
            // EXPLAIN alone doesn't read the schema again).
            let _: i64 = db.query_row("SELECT count(*) FROM message_sources", [], |r| r.get(0))?;
            let mut q = db.prepare(&format!(
                "EXPLAIN QUERY PLAN SELECT 1 FROM message_sources WHERE {} AND source=?1 LIMIT 1",
                is_ref_sql("source")
            ))?;
            q.query_map([b"x".to_vec()], |r| r.get::<_, String>(3))?
                .collect::<rusqlite::Result<_>>()?
        };
        assert!(plan.iter().any(|d| d.contains("maildir_refs")), "{plan:?}");
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn files_nothing_names_are_swept() -> Result<()> {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-store-mds-{}", uuid::Uuid::new_v4()));
        let s = store(&dir);
        s.set_maildir(true)?;
        let stray = maildir::deliver(&s.maildir_root().join("x@y"), b"Subject: x\r\n\r\n", "")?;
        // Too new to tell from one being written.
        assert_eq!(s.maildir_sweep()?, 0);
        let old = web_time::SystemTime::now() - maildir::ORPHAN_AGE * 2;
        crate::sys::fs::File::options()
            .write(true)
            .open(&stray)?
            .set_modified(old)?;
        assert_eq!(s.maildir_sweep()?, 1);
        assert!(!stray.exists());
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
