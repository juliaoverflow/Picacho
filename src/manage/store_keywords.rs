//! A cached message's marks as its server reports them now (`FlagUpdate`),
//! made to the copy here by `Store::apply_changes`; and the messages whose
//! RFC 9979 keywords mute or follow their conversation.
use super::*;
use crate::manage::keywords::Keywords;

/// The most messages read for muted and followed conversations: each
/// conversation needs one, and a muted one has all of its marked.
pub const MOST_THREAD_MARKED: usize = 20_000;
/// The bits of `Keywords::MUTED` and `Keywords::FOLLOWED`, as SQLite
/// tests them in the stored JSON (`thread_marks` index).
const THREAD_BITS: u16 = Keywords::MUTED.bits() | Keywords::FOLLOWED.bits();

impl Store {
    /// The index of messages that mute or follow their conversation.
    pub(super) fn open_keywords(&self) -> Result<()> {
        self.write().execute_batch(&format!(
            "CREATE INDEX IF NOT EXISTS thread_marks ON messages(account) WHERE (coalesce(json_extract(data,'$.keywords'),0) & {THREAD_BITS}) <> 0;"
        ))?;
        Ok(())
    }
    /// The cached messages carrying `$muted` or `$followed` (by the
    /// `thread_marks` index), without their text; at most
    /// `MOST_THREAD_MARKED`.
    pub fn thread_marked(&self) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(&format!(
            "SELECT data FROM messages WHERE (coalesce(json_extract(data,'$.keywords'),0) & {THREAD_BITS}) <> 0 LIMIT {MOST_THREAD_MARKED}"
        ))?;
        let rows = q.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for json in rows {
            if let Ok(m) = serde_json::from_str::<Mail>(&json?) {
                out.push(m);
            }
        }
        Ok(out)
    }
    /// The UIDs of the cached messages whose ids start with `prefix` (one
    /// mailbox's generation), each with whether it's unread and starred.
    pub fn read_marks(&self, account: &str, prefix: &str) -> Result<Vec<(u32, bool, bool)>> {
        let db = self.read();
        let mut q = db.prepare_cached(
            "SELECT id, coalesce(json_extract(data,'$.unread'),0), coalesce(json_extract(data,'$.starred'),0)
             FROM messages WHERE id >= ?2 AND id < ?3 AND account=?1",
        )?;
        let end = format!("{prefix}\u{10FFFF}");
        let rows = q.query_map(params![account, prefix, end], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, unread, starred) = row?;
            if let Some(uid) = id.strip_prefix(prefix).and_then(|u| u.parse().ok()) {
                out.push((uid, unread, starred));
            }
        }
        Ok(out)
    }
}

/// A cached message's state as the server reports it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagUpdate {
    pub uid: u32,
    pub unread: bool,
    pub starred: bool,
    /// Its labels, when the server said (`None` leaves them as they were).
    pub labels: Option<Vec<String>>,
    pub answered: bool,
    pub forwarded: bool,
    pub mdn_sent: bool,
    /// Pinned to the top of its mailbox (`$Pinned`).
    pub pinned: bool,
    /// Its RFC 9979 keywords (`manage::keywords`).
    pub keywords: Keywords,
    /// The keywords its mailbox keeps: others set here stay
    /// (`keywords::merged`).
    pub kept: Keywords,
}

impl FlagUpdate {
    /// Makes the update to `mail`; returns whether anything changed.
    pub(super) fn apply(&self, mail: &mut Mail) -> bool {
        let labels_changed = self.labels.as_ref().is_some_and(|l| *l != mail.labels());
        // A receipt handled here stays handled: where the mailbox can't
        // keep $MDNSent (no \* in PERMANENTFLAGS, RFC 3503 §3.1), the server
        // never shows it, and asking again would send a second receipt.
        let marks = (
            self.answered,
            self.forwarded,
            self.mdn_sent || mail.mdn_sent,
        );
        let mut keywords =
            crate::manage::keywords::merged(self.keywords, mail.keywords(), self.kept);
        if !self.starred {
            keywords = keywords.without(Keywords::FLAG_COLOR);
        }
        if (mail.unread, mail.starred, mail.pinned()) == (self.unread, self.starred, self.pinned)
            && !labels_changed
            && (mail.answered, mail.forwarded, mail.mdn_sent) == marks
            && mail.keywords() == keywords
        {
            return false;
        }
        mail.unread = self.unread;
        mail.starred = self.starred;
        mail.set_pinned(self.pinned);
        (mail.answered, mail.forwarded, mail.mdn_sent) = marks;
        if let Some(labels) = &self.labels {
            mail.set_labels(labels.clone());
        }
        mail.set_keywords(keywords);
        true
    }
}
