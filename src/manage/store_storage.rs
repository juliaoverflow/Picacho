//! The store's side of Settings → Storage (`manage::backend::storage`):
//! how much room each account's mail takes as this computer knows it, by
//! sender, its largest messages and attachments, and what the database
//! file itself holds.
//!
//! Sizes are the servers' (RFC822.SIZE, JMAP's `size`, Graph's…), kept in
//! each row whether or not the message was downloaded, so they say what
//! the mail takes on its server. Copies of one message that the server
//! stores once (Gmail's labels, OBJECTID's EMAILID in several mailboxes)
//! count once; copies in several IMAP folders are copies, and count as
//! such, as the server's quota counts them.
//!
//! Every query reads one account at a time and keeps only the largest
//! `limit` of what it ranks (`TopN`), however many senders, messages or
//! attachments there are: memory stays bounded by `limit`, not by the
//! size of the mailbox.
use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// What identifies a stored message once among its copies, as SQL: Gmail's
/// id, else OBJECTID's EMAILID, else the row itself. Written with the
/// `gmail` and `email_id` indexes' expressions.
fn copy_key() -> String {
    format!(
        "CASE WHEN {GMAIL_ID} > 0 THEN 'g' || {GMAIL_ID} WHEN {EMAIL_ID} <> '' THEN 'e' || {EMAIL_ID} ELSE 'i' || id END"
    )
}

/// An account's (?1) largest message ids (?2 of them), by the
/// `message_size` index.
const LARGEST_IDS: &str =
    "SELECT id FROM messages WHERE account=?1 ORDER BY json_extract(data,'$.size') DESC LIMIT ?2";

/// An account's (?1) largest attachments (?2 of them): their message, their
/// place in its list and their size. The `with_attachments` index's
/// condition, word for word.
const LARGEST_ATTACHMENTS: &str = "SELECT m.id, CAST(j.key AS INTEGER), CAST(COALESCE(json_extract(j.value,'$.size'),0) AS INTEGER) AS z
     FROM messages m, json_each(m.data,'$.attachments') j
     WHERE m.account=?1 AND json_extract(data,'$.has_attachments')
     ORDER BY z DESC, m.id LIMIT ?2";

/// The largest `limit` items offered, by a rank: a min-heap of at most
/// `limit` entries, so whatever is offered, only those are kept. Ties keep
/// the one offered first.
pub struct TopN<T> {
    limit: usize,
    seq: u64,
    heap: BinaryHeap<Reverse<Ranked<T>>>,
}

struct Ranked<T> {
    rank: u64,
    /// Later offers rank lower among equals (`Reverse` of the sequence).
    seq: Reverse<u64>,
    item: T,
}

impl<T> PartialEq for Ranked<T> {
    fn eq(&self, other: &Self) -> bool {
        (self.rank, self.seq) == (other.rank, other.seq)
    }
}
impl<T> Eq for Ranked<T> {}
impl<T> PartialOrd for Ranked<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for Ranked<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.rank, self.seq).cmp(&(other.rank, other.seq))
    }
}

impl<T> TopN<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            seq: 0,
            heap: BinaryHeap::with_capacity(limit.min(1024) + 1),
        }
    }
    /// Whether an item of `rank` would be kept: what to check before
    /// building an item that costs something to make.
    pub fn wants(&self, rank: u64) -> bool {
        if self.limit == 0 {
            return false;
        }
        self.heap.len() < self.limit
            || self
                .heap
                .peek()
                .is_some_and(|Reverse(least)| rank > least.rank)
    }
    pub fn offer(&mut self, rank: u64, item: T) {
        if !self.wants(rank) {
            return;
        }
        self.seq += 1;
        self.heap.push(Reverse(Ranked {
            rank,
            seq: Reverse(self.seq),
            item,
        }));
        if self.heap.len() > self.limit {
            self.heap.pop();
        }
    }
    /// The items kept, largest first.
    pub fn into_sorted(self) -> Vec<T> {
        let mut ranked: Vec<Ranked<T>> = self.heap.into_iter().map(|Reverse(r)| r).collect();
        ranked.sort_by(|a, b| b.cmp(a));
        ranked.into_iter().map(|r| r.item).collect()
    }
}

/// One sender's mail in an account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SenderBytes {
    /// Their address, lowercase.
    pub address: String,
    /// The name their mail gives, where it does.
    pub name: String,
    pub messages: u64,
    pub bytes: u64,
}

/// What an account's mail takes, as this computer knows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AccountBytes {
    pub messages: u64,
    pub bytes: u64,
    /// Of `bytes`, what messages with attachments take.
    pub with_attachments: u64,
}

/// One of an account's largest attachments: its message (id) and its
/// place among the message's listed attachments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentRow {
    pub id: String,
    pub index: usize,
    pub size: u64,
}

/// The database file, and what is in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DatabaseBytes {
    /// The file itself.
    pub file: u64,
    /// Its write-ahead log and shared memory, beside it.
    pub journal: u64,
    /// Pages nothing uses any more: what giving space back frees.
    pub free: u64,
    /// Downloaded messages' sources kept inside it (compressed, or only
    /// a reference where Maildir storage keeps them).
    pub sources: u64,
    /// It gives free pages back while Picacho runs (`auto_vacuum`
    /// incremental); an older one does only once rebuilt as Picacho quits.
    pub incremental: bool,
}

impl Store {
    /// What `account`'s mail takes, and its `limit` senders whose mail
    /// takes the most. Every row is read once (the `mailbox` index's
    /// account), grouped by copy then by sender inside SQLite; only the
    /// senders kept are held here.
    pub fn sender_bytes(
        &self,
        account: &str,
        limit: usize,
    ) -> Result<(AccountBytes, Vec<SenderBytes>)> {
        let db = self.read();
        // The inner grouping is a message's copies: its size once (bare
        // columns come from the row with the largest size).
        let mut q = db.prepare_cached(&format!(
            "SELECT lower(COALESCE(f,'')), COALESCE(MAX(s),''), COUNT(*), COALESCE(SUM(z),0), COALESCE(SUM(CASE WHEN a THEN z ELSE 0 END),0)
             FROM (SELECT json_extract(data,'$.from') AS f, json_extract(data,'$.sender') AS s,
                          MAX(COALESCE(json_extract(data,'$.size'),0)) AS z,
                          MAX(COALESCE(json_extract(data,'$.has_attachments'),0)) AS a
                   FROM messages WHERE account=?1 GROUP BY {})
             GROUP BY lower(COALESCE(f,''))",
            copy_key()
        ))?;
        let mut total = AccountBytes::default();
        let mut top = TopN::new(limit);
        let mut rows = q.query([account])?;
        while let Some(row) = rows.next()? {
            let messages = row.get::<_, i64>(2)?.max(0) as u64;
            let bytes = row.get::<_, i64>(3)?.max(0) as u64;
            let with_attachments = row.get::<_, i64>(4)?.max(0) as u64;
            total.messages += messages;
            total.bytes = total.bytes.saturating_add(bytes);
            total.with_attachments = total.with_attachments.saturating_add(with_attachments);
            if !top.wants(bytes) {
                continue;
            }
            // Bounded as rows are: a sender's own words.
            let cut = |s: String, n: usize| -> String { s.chars().take(n).collect() };
            let address = cut(row.get::<_, String>(0)?, 320);
            let name = cut(row.get::<_, String>(1)?, 200);
            top.offer(
                bytes,
                SenderBytes {
                    address,
                    name,
                    messages,
                    bytes,
                },
            );
        }
        Ok((total, top.into_sorted()))
    }

    /// `account`'s `limit` largest messages, without their text, largest
    /// first: by the `message_size` index, the rows themselves read only
    /// for the ids kept. Copies of one message may each be listed
    /// (`subscriptions::one_copy_each` keeps one).
    pub fn largest_messages(&self, account: &str, limit: usize) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT data FROM messages WHERE id IN ({LARGEST_IDS})"
        ))?;
        let mut out = Vec::new();
        let mut rows = q.query(params![account, limit as i64])?;
        while let Some(row) = rows.next()? {
            if let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) {
                out.push(mail);
            }
        }
        out.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.id.cmp(&b.id)));
        Ok(out)
    }

    /// `account`'s `limit` largest attachments listed here, largest first:
    /// read from the messages with attachments only (the
    /// `with_attachments` index), each message's list unrolled inside
    /// SQLite and ranked there.
    pub fn largest_attachments(&self, account: &str, limit: usize) -> Result<Vec<AttachmentRow>> {
        let db = self.read();
        let mut q = db.prepare_cached(LARGEST_ATTACHMENTS)?;
        let rows = q
            .query_map(params![account, limit as i64], |r| {
                Ok(AttachmentRow {
                    id: r.get(0)?,
                    index: r.get::<_, i64>(1)?.max(0) as usize,
                    size: r.get::<_, i64>(2)?.max(0) as u64,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// The rows of `ids` as lists keep them, without their text, by id.
    pub fn listed_rows(&self, ids: &[String]) -> Result<HashMap<String, Mail>> {
        let mut out = HashMap::new();
        let db = self.read();
        // SQLite's limit on bound parameters, with room.
        for chunk in ids.chunks(500) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut q = db.prepare(&format!("SELECT data FROM messages WHERE id IN ({marks})"))?;
            let mut rows = q.query(rusqlite::params_from_iter(chunk.iter()))?;
            while let Some(row) = rows.next()? {
                if let Ok(mail) = serde_json::from_str::<Mail>(row.get_ref(0)?.as_str()?) {
                    out.insert(mail.id.clone(), mail);
                }
            }
        }
        Ok(out)
    }

    /// The database file's size and what's in it. The sources' sizes are
    /// their columns' lengths, which SQLite reads from each row's header
    /// without loading the sources themselves.
    pub fn database_bytes(&self) -> Result<DatabaseBytes> {
        let file = self.path.join(vault::DATABASE_FILE);
        let size = |p: &std::path::Path| std::fs::metadata(p).map_or(0, |m| m.len());
        let side = |suffix: &str| {
            let mut name = file.as_os_str().to_owned();
            name.push(suffix);
            size(std::path::Path::new(&name))
        };
        let db = self.read();
        let pragma = |name: &str| -> Result<i64> {
            Ok(db.query_row(&format!("PRAGMA {name}"), [], |r| r.get(0))?)
        };
        let free = pragma("freelist_count")?.max(0) as u64 * pragma("page_size")?.max(0) as u64;
        let incremental = pragma("auto_vacuum")? == 2;
        let sources: i64 = db.query_row(
            "SELECT COALESCE(SUM(length(raw)),0) + COALESCE(SUM(length(source)),0) FROM message_sources",
            [],
            |r| r.get(0),
        )?;
        Ok(DatabaseBytes {
            file: size(&file),
            journal: side("-wal") + side("-shm"),
            free,
            sources: sources.max(0) as u64,
            incremental,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_n_keeps_the_largest_in_order_and_the_first_of_equals() {
        let mut top = TopN::new(3);
        for (rank, name) in [(5, "a"), (1, "b"), (9, "c"), (5, "d"), (7, "e"), (0, "f")] {
            top.offer(rank, name);
        }
        assert_eq!(top.into_sorted(), vec!["c", "e", "a"]);
        let mut none = TopN::new(0);
        none.offer(1, ());
        assert!(none.into_sorted().is_empty());
        let mut few = TopN::new(10);
        few.offer(2, "x");
        few.offer(3, "y");
        assert!(few.wants(0));
        assert_eq!(few.into_sorted(), vec!["y", "x"]);
    }

    fn mail(account: &str, id: &str, from: &str, size: u32, gmail: u64) -> Mail {
        Mail {
            id: id.into(),
            account: account.into(),
            folder: Folder::Inbox,
            from: from.into(),
            sender: from.split('@').next().unwrap_or_default().into(),
            message_id: format!("<{id}@x>"),
            size,
            gmail_id: gmail,
            date: 1_700_000_000,
            ..Mail::default()
        }
    }

    /// The largest messages come from the `message_size` index and the
    /// largest attachments from the messages with attachments alone
    /// (`with_attachments`), not from sorting or reading every row.
    #[test]
    fn the_largest_are_found_by_their_indexes() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        let plan = |sql: &str| -> Result<String> {
            let db = store.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
            let rows = q
                .query_map(params!["a", 10], |r| r.get::<_, String>(3))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows.join("\n"))
        };
        let largest = plan(LARGEST_IDS)?;
        assert!(largest.contains("message_size"), "{largest}");
        assert!(!largest.contains("TEMP B-TREE"), "{largest}");
        let attachments = plan(LARGEST_ATTACHMENTS)?;
        assert!(attachments.contains("with_attachments"), "{attachments}");
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }

    #[test]
    fn senders_and_largest_mail_count_each_stored_message_once() -> Result<()> {
        let p = std::env::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p)?;
        let mut big = mail("a", "a:1", "Ana@Example.org", 9_000_000, 7);
        big.has_attachments = true;
        big.set_attachments(vec![
            Attachment {
                name: "film.mov".into(),
                size: 8_000_000,
                mime: "video/quicktime".into(),
                part: 2,
                section: String::new(),
                encoding: String::new(),
            },
            Attachment {
                name: "notes.txt".into(),
                size: 100,
                mime: "text/plain".into(),
                part: 3,
                section: String::new(),
                encoding: String::new(),
            },
        ]);
        // Gmail's copy of it under another label: stored once.
        let mut label = big.clone();
        label.id = "a:2".into();
        label.folder = Folder::Other;
        label.remote_folder = "Work".into();
        let small = mail("a", "a:3", "bo@example.org", 1_000, 0);
        let again = mail("a", "a:4", "ana@example.org", 2_000, 0);
        let other = mail("b", "b:1", "ana@example.org", 50_000_000, 0);
        store.save_messages(&[big, label, small, again, other])?;

        let (total, senders) = store.sender_bytes("a", 10)?;
        assert_eq!(total.messages, 3);
        assert_eq!(total.bytes, 9_003_000);
        assert_eq!(total.with_attachments, 9_000_000);
        assert_eq!(senders.len(), 2);
        assert_eq!(senders[0].address, "ana@example.org");
        assert_eq!(senders[0].messages, 2);
        assert_eq!(senders[0].bytes, 9_002_000);
        assert_eq!(senders[1].address, "bo@example.org");
        let (_, one) = store.sender_bytes("a", 1)?;
        assert_eq!(one.len(), 1);

        let largest = store.largest_messages("a", 2)?;
        assert_eq!(largest.len(), 2);
        assert!(largest.iter().all(|m| m.size == 9_000_000));
        let attachments = store.largest_attachments("a", 3)?;
        assert_eq!(attachments[0].size, 8_000_000);
        assert_eq!(attachments[0].index, 0);
        assert!(attachments.iter().any(|x| x.index == 1 && x.size == 100));
        // The other account's mail isn't counted.
        assert!(store.largest_attachments("b", 3)?.is_empty());

        let db = store.database_bytes()?;
        assert!(db.file > 0);
        drop(store);
        let _ = std::fs::remove_dir_all(p);
        Ok(())
    }
}
