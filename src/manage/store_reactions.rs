//! The store's side of reactions (`manage::reactions`): each reaction is
//! its message's row, its JSON's `reaction`, found by the Message-ID it
//! reacts to through the partial index `reactions`.
use super::*;

/// The most reaction rows read for one message.
pub const MOST_REACTIONS: usize = 500;

/// A row's reaction's target, written exactly as the index has it.
const TARGET: &str = "json_extract(data,'$.reaction.to')";

/// `reactions_to`'s query, its condition the index's own so SQLite uses
/// it. Unordered: ordered by date, SQLite would rather walk the account's
/// mail by date than sort the few rows the index finds.
fn reactions_sql() -> String {
    format!(
        "SELECT data FROM messages WHERE account=?1 AND {TARGET}=?2 AND {TARGET} IS NOT NULL
         AND folder NOT IN ('trash','junk','drafts') LIMIT ?3"
    )
}

impl Store {
    /// Makes the index, as the store opens.
    pub(super) fn open_reactions(&self) -> Result<()> {
        self.write().execute_batch(&format!(
            "CREATE INDEX IF NOT EXISTS reactions ON messages(account, {TARGET}) WHERE {TARGET} IS NOT NULL;"
        ))?;
        Ok(())
    }

    /// `account`'s rows reacting to the message whose Message-ID is
    /// `message_id` (`<…>`), oldest first, those in the Trash, Spam or
    /// Drafts aside: their metadata, without text. At most `MOST_REACTIONS`.
    pub fn reactions_to(&self, account: &str, message_id: &str) -> Result<Vec<Mail>> {
        let db = self.read();
        let mut q = db.prepare_cached(&reactions_sql())?;
        let rows = q.query_map(params![account, message_id, MOST_REACTIONS as i64], |r| {
            r.get::<_, String>(0)
        })?;
        let mut out: Vec<Mail> = Vec::new();
        for json in rows {
            if let Ok(m) = serde_json::from_str(&json?) {
                out.push(m);
            }
        }
        out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.id.cmp(&b.id)));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::reactions::Reaction;

    fn reacting(id: &str, folder: Folder, to: &str) -> Mail {
        let mut m = Mail {
            id: id.into(),
            account: "a".into(),
            folder,
            from: "bo@example.com".into(),
            message_id: format!("<{id}@x>"),
            date: 1_700_000_000,
            ..Mail::default()
        };
        m.set_reaction(Some(Reaction {
            to: to.into(),
            emoji: vec!["👍".into()].into(),
        }));
        m
    }

    #[test]
    fn reactions_are_found_by_what_they_react_to() -> Result<()> {
        let path =
            crate::sys::temp_dir().join(format!("picacho-reactions-{}", uuid::Uuid::new_v4()));
        let s = Store::open(&path)?;
        let plain = Mail {
            id: "a:p".into(),
            account: "a".into(),
            message_id: "<p@x>".into(),
            ..Mail::default()
        };
        s.save_messages(&[
            reacting("a:1", Folder::Inbox, "<t@x>"),
            reacting("a:2", Folder::Sent, "<t@x>"),
            reacting("a:3", Folder::Trash, "<t@x>"),
            reacting("a:4", Folder::Inbox, "<other@x>"),
            plain,
        ])?;
        let mut found: Vec<String> = s
            .reactions_to("a", "<t@x>")?
            .into_iter()
            .map(|m| m.id)
            .collect();
        found.sort();
        assert_eq!(found, ["a:1", "a:2"]);
        assert!(s.reactions_to("b", "<t@x>")?.is_empty());
        let plan = {
            let db = s.read();
            let mut q = db.prepare(&format!("EXPLAIN QUERY PLAN {}", reactions_sql()))?;
            q.query_map(params!["a", "<t@x>", 10], |r| r.get::<_, String>(3))?
                .collect::<rusqlite::Result<Vec<_>>>()?
                .join("\n")
        };
        assert!(plan.contains("INDEX reactions"), "{plan}");
        drop(s);
        let _ = crate::sys::fs::remove_dir_all(path);
        Ok(())
    }
}
