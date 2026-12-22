//! What senders say in Author, SIO-Label and Message-Context, read from
//! mail downloaded before they were kept, and which addresses are mailing
//! lists', from the mail that came through them.
use super::*;

/// How much of a source is read for its header section.
const HEAD: u64 = 64 * 1024;
/// The most recent list mail looked through for a list's address.
const RECENT_LIST_MAIL: usize = 5_000;

impl Store {
    /// Reads those fields from the downloaded source of messages kept
    /// before they were. Returns how many messages have any.
    pub fn backfill_sender_fields(&self) -> Result<usize> {
        let ids: Vec<String> = {
            let db = self.read();
            let mut q = db.prepare(&format!("SELECT id FROM messages WHERE {DOWNLOADED}"))?;
            q.query_map([], |r| r.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        let mut total = 0;
        // In batches, so sync and the interface get the cache in between.
        for chunk in ids.chunks(100) {
            let mut found = Vec::new();
            {
                let db = self.read();
                let mut q = db.prepare_cached(&format!(
                    "SELECT {SOURCE_COLUMNS} FROM messages {SOURCES} WHERE messages.id=?1"
                ))?;
                for id in chunk {
                    let Some(saved) = q.query_map([id], |r| source_columns(r, 0))?.next() else {
                        continue;
                    };
                    let (raw, source) = saved?;
                    // One that can't be read is left as it is.
                    let Ok(Some(head)) = unpack_head(raw, source, HEAD) else {
                        continue;
                    };
                    let Ok((headers, _)) = mailparse::parse_headers(&head) else {
                        continue;
                    };
                    let mut said = Mail::default();
                    crate::sync::mime::sender_fields::set_from(&mut said, &headers);
                    if said.has_sender_fields() {
                        found.push((id, said));
                    }
                }
            }
            if found.is_empty() {
                continue;
            }
            let mut db = self.write();
            let tx = db.transaction()?;
            for (id, said) in found {
                use rusqlite::OptionalExtension;
                let data: Option<String> = tx
                    .prepare_cached("SELECT data FROM messages WHERE id=?1")?
                    .query_row([id], |r| r.get(0))
                    .optional()?;
                let Some(mut row) = data.and_then(|d| serde_json::from_str::<Mail>(&d).ok()) else {
                    continue;
                };
                row.take_sender_fields(&said);
                tx.prepare_cached("UPDATE messages SET data=?2 WHERE id=?1")?
                    .execute(params![id, row.metadata_json()?])?;
                total += 1;
            }
            tx.commit()?;
        }
        Ok(total)
    }
    /// Whether one of `addresses` (lowercase) is where a mailing list takes
    /// posts, by the List-Post of the list mail `account` got lately.
    pub fn has_list_among(&self, account: &str, addresses: &[String]) -> Result<bool> {
        if addresses.is_empty() {
            return Ok(false);
        }
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT data FROM messages WHERE account=?1 AND json_extract(data,'$.list_unsubscribe') IS NOT NULL ORDER BY date DESC LIMIT {RECENT_LIST_MAIL}"
        ))?;
        let mut rows = q.query([account])?;
        while let Some(row) = rows.next()? {
            let data = row.get_ref(0)?.as_str()?;
            if !data.contains("\"Post\"") {
                continue;
            }
            let Ok(mail) = serde_json::from_str::<Mail>(data) else {
                continue;
            };
            let post = crate::manage::list_headers::post_address(mail.list_links());
            if post.is_some_and(|p| {
                p.split(", ")
                    .any(|p| addresses.iter().any(|a| a.eq_ignore_ascii_case(p)))
            }) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
