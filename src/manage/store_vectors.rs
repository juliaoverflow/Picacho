//! The store's side of searching by meaning (`semantic`): the
//! `message_vectors` table, one row per message, holding the vector of
//! what it's about (`semantic::encode`: 8 bits a number and a scale, 388
//! bytes for e5-small), which model wrote it (`model`, `semantic::MODEL`),
//! and the message's account and date (so a search scans them without
//! touching `messages`).
//!
//! Vectors are made from what the full-text index reads already (each
//! message's subject and its text here, else its preview; never
//! decrypted mail, which stays in memory), and kept beside it in the same
//! database (encrypted with it under SQLCipher). Triggers drop a vector
//! when its message goes, is renamed, moves to another account or date,
//! or its subject, preview or text changes, so it is made again
//! (`semantic::index_pass`). Turning the feature off empties the table
//! (`forget_vectors`).
use super::*;

/// The most of a message's text read for its vector, in characters: far
/// more than the model reads (`embed::Role::Passage`), so nothing it would
/// read is lost, and a long message costs no more.
#[cfg_attr(not(feature = "semantic"), allow(dead_code))]
const TEXT_CHARS: i64 = 4_000;
/// The most words a hybrid search asks the full-text index for together.
#[cfg_attr(not(feature = "semantic"), allow(dead_code))]
const MOST_ANY_WORDS: usize = 16;

/// What `Store::each_vector` hands each vector to: its message's id,
/// account and date, and the vector.
pub type VisitVector<'a> = dyn FnMut(&str, &str, i64, &[u8]) + 'a;

/// A message waiting for its vector: its id, date, subject and text.
#[cfg_attr(not(feature = "semantic"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorSource {
    pub id: String,
    pub date: i64,
    pub subject: String,
    pub text: String,
}

// Without the search model (the `semantic` feature) only the counts and
// `forget_vectors` are reached.
#[cfg_attr(not(feature = "semantic"), allow(dead_code))]
impl Store {
    /// Up to `batch` messages without a vector of `model`, newest first,
    /// from before `before` (a message's date and id; from the newest
    /// without), with their subject and text (at most `TEXT_CHARS`), so
    /// recent mail can be searched first: placeholders (`pending`) are
    /// passed over, as they have nothing yet. Walks the `messages_date`
    /// index back from `before`.
    pub fn vectors_wanted(
        &self,
        before: Option<(i64, &str)>,
        model: i64,
        batch: usize,
    ) -> Result<Vec<VectorSource>> {
        let (date, id) = before.unwrap_or((i64::MAX, ""));
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT m.id, m.date, coalesce(json_extract(m.data,'$.subject'),''),
               coalesce((SELECT substr(b.body,1,?5) FROM message_bodies b WHERE b.id=m.id AND b.body IS NOT NULL),
                        substr(json_extract(m.data,'$.snippet'),1,?5), '')
             FROM messages m INDEXED BY messages_date LEFT JOIN message_vectors v ON v.id=m.id
             WHERE (m.date<?1 OR (m.date=?1 AND m.id<?2)) AND (v.id IS NULL OR v.model<>?3)
               AND NOT coalesce(json_extract(m.data,'$.pending'),0)
             ORDER BY m.date DESC, m.id DESC LIMIT ?4",
        )?;
        let rows = q.query_map(params![date, id, model, batch as i64, TEXT_CHARS], |r| {
            Ok(VectorSource {
                id: r.get(0)?,
                date: r.get(1)?,
                subject: r.get(2)?,
                text: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Keeps each message's vector (by id) as `model` wrote it, with its
    /// account and date as they are now; a message gone meanwhile gets
    /// none. An empty vector marks a message with nothing to read, so it
    /// isn't asked for again. Returns how many were kept.
    pub fn save_vectors(&self, model: i64, vectors: &[(String, Vec<u8>)]) -> Result<usize> {
        if vectors.is_empty() {
            return Ok(0);
        }
        let mut db = self.write();
        let tx = db.transaction()?;
        let mut kept = 0;
        {
            let mut put = tx.prepare_cached(
                "INSERT OR REPLACE INTO message_vectors (id, account, date, model, vector)
                 SELECT id, account, date, ?2, ?3 FROM messages WHERE id=?1",
            )?;
            for (id, vector) in vectors {
                kept += put.execute(params![id, model, vector])?;
            }
        }
        tx.commit()?;
        Ok(kept)
    }

    /// Calls `visit` with each vector of `model`: its message's id,
    /// account, date and vector, read a row at a time (never all of them at
    /// once), straight through the table. A search looks at every one (how
    /// close the mail is on the whole tells which stand out), so no index
    /// would spare it rows.
    pub fn each_vector(&self, model: i64, visit: &mut VisitVector<'_>) -> Result<()> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id, account, date, vector FROM message_vectors
             WHERE model=?1 AND length(vector)>0",
        )?;
        let mut rows = q.query(params![model])?;
        while let Some(row) = rows.next()? {
            let id = row.get_ref(0)?.as_str()?;
            let account = row.get_ref(1)?.as_str()?;
            let date = row.get_ref(2)?.as_i64()?;
            let vector = row.get_ref(3)?.as_blob()?;
            visit(id, account, date, vector);
        }
        drop(rows);
        drop(q);
        // Read straight through: the pages it cached are no use to the
        // next read, which would otherwise find the cache full of them.
        let _ = db.execute_batch("PRAGMA shrink_memory;");
        Ok(())
    }

    /// How many messages have a vector of `model`, and how many messages
    /// there are, for Settings: from the tables' keys alone, no row parsed.
    pub fn vector_counts(&self, model: i64) -> Result<(usize, usize)> {
        let db = self.read();
        let done: i64 = db.query_row(
            "SELECT COUNT(*) FROM message_vectors WHERE model=?1",
            [model],
            |r| r.get(0),
        )?;
        let all: i64 = db.query_row("SELECT COUNT(*) FROM messages", [], |r| r.get(0))?;
        Ok((done.max(0) as usize, all.max(done).max(0) as usize))
    }

    /// Forgets every vector (the feature was turned off, or its model
    /// deleted).
    pub fn forget_vectors(&self) -> Result<()> {
        self.write().execute("DELETE FROM message_vectors", [])?;
        Ok(())
    }

    /// Messages whose subject, people, text or attachments hold any of
    /// `words` (each a phrase, its last word's start enough), best matches
    /// first, at most `limit`: the full-text side of a hybrid search
    /// (`semantic::search`), which ranks rather than requires its words.
    pub fn search_any_texts(&self, words: &[String], limit: usize) -> Result<Vec<String>> {
        let phrases: Vec<String> = words
            .iter()
            .take(MOST_ANY_WORDS)
            .filter_map(|w| fts_query(std::slice::from_ref(w), &[]))
            .collect();
        if phrases.is_empty() {
            return Ok(Vec::new());
        }
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT t.id FROM message_text f JOIN message_text_ids t ON t.rid=f.rowid WHERE message_text MATCH ?1 ORDER BY rank LIMIT ?2",
        )?;
        let ids = q
            .query_map(params![phrases.join(" OR "), limit as i64], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(ids)
    }
}
