//! A conversation as its server keeps it, wherever its messages are filed:
//! the reader completes the open conversation with it, and Show Whole
//! Conversation searches for it (`thread:…`, `search::thread_query`).
//!
//! What each kind of server is asked, by the id `Mail::thread_id` keeps:
//! an IMAP server with OBJECTID (RFC 8474) is searched for THREADID
//! ("oid:…") and Gmail over IMAP for X-GM-THRID ("gm:…"), both through
//! `search_imap` (Gmail's All Mail; elsewhere every folder where one
//! command searches them all, MULTISEARCH, else Inbox, Sent, Archive and
//! the folders some of it is listed in here already, `Store::thread_folders`,
//! so the reader's completing it never keeps the account busy long; Show
//! Whole Conversation's search goes through every folder); a
//! JMAP server reads the thread (Thread/get, "jmap:…"); the Gmail API its
//! thread ("gmail:…"); Microsoft Graph and Exchange the conversation
//! ("graph:…", "ews:…"); Tuta its conversation list ("tuta:…"). IMAP
//! THREAD's ids ("t:…") are this computer's own, and Proton's and Pinal's
//! zero-access conversations are read with their mailboxes, so neither is
//! asked about.
//!
//! Messages not listed here yet are kept like any other listed mail
//! (listing only, no bodies); at most `MOST` of the newest are returned.
use super::*;

/// The most messages of one conversation brought in.
pub const MOST: usize = 100;
/// The most folders where some of a conversation is listed here already
/// that the reader's completing it also searches (IMAP).
const KNOWN_FOLDERS: usize = 10;

/// Whether `a`'s server can be asked for the conversation `thread` (as
/// `Mail::thread_id` keeps it).
pub fn asks_server(a: &Account, thread: &str) -> bool {
    if a.provider == Provider::Pop3 || a.provider == Provider::Proton || a.zero_access() {
        return false;
    }
    let id = |prefix: &str| {
        thread
            .strip_prefix(prefix)
            .is_some_and(|id| !id.is_empty() && id.len() <= 512)
    };
    if a.provider == Provider::Jmap {
        return id("jmap:");
    }
    if a.gmail_api() {
        return id("gmail:");
    }
    if a.graph() {
        return id("graph:");
    }
    if a.ews() {
        return id("ews:");
    }
    if a.tuta() {
        // A list id goes into Tuta's request path: its own alphabet only.
        return id("tuta:")
            && thread["tuta:".len()..]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    }
    // The kind of id says the server has the key: it was fetched with it.
    a.imap() && (id("oid:") || id("gm:"))
}

impl Backend {
    /// The conversation `m` belongs to on its server, oldest first: those
    /// of its messages not listed here yet are listed and kept. Empty
    /// where the server can't be asked (`asks_server`).
    pub fn server_conversation(&self, a: &Account, m: &Mail) -> Result<Vec<Mail>> {
        ensure!(m.account == a.id, "the message isn't the account's");
        let thread = m.thread_id();
        if !asks_server(a, thread) {
            return Ok(Vec::new());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut found = self.conversation_on_server(a, thread, MOST)?;
        found.sort_by_key(|m| m.date);
        Ok(found)
    }

    /// The newest `most` messages of the conversation `thread` on `a`'s
    /// server, in no particular order; the account's lock held.
    pub(super) fn conversation_on_server(
        &self,
        a: &Account,
        thread: &str,
        most: usize,
    ) -> Result<Vec<Mail>> {
        ensure!(
            asks_server(a, thread),
            t!("manage-jmap-this-message-has-no-conversation-on")
        );
        let most = most.clamp(1, MOST);
        let rows = if let Some(id) = thread.strip_prefix("jmap:") {
            return self.jmap_thread(a, id, most);
        } else if let Some(id) = thread.strip_prefix("gmail:") {
            self.gmail_conversation_newest(a, id, most)?
        } else if let Some(id) = thread.strip_prefix("graph:") {
            self.graph_conversation(a, id)?
        } else if let Some(id) = thread.strip_prefix("ews:") {
            self.ews_conversation(a, id)?
        } else if let Some(id) = thread.strip_prefix("tuta:") {
            self.tuta_conversation(a, id, most)?
        } else {
            // THREADID or X-GM-THRID, in All Mail's folders.
            let query = crate::manage::search::thread_query(thread)
                .with_context(|| t!("manage-jmap-this-message-has-no-conversation-on"))?;
            return Ok(self
                .search_imap(
                    a,
                    &Mailbox::from(Folder::All),
                    &query,
                    most,
                    super::remote_search::Reach::Quick {
                        known: self.store.thread_folders(&a.id, thread, KNOWN_FOLDERS)?,
                    },
                )?
                .mails);
        };
        self.keep_listed(newest(rows, most))
    }

    /// Rows a server listed, as kept here: the copy already kept where
    /// there is one (with what was downloaded of it), else the row, kept
    /// from now on.
    fn keep_listed(&self, rows: Vec<Mail>) -> Result<Vec<Mail>> {
        let mut out = Vec::with_capacity(rows.len());
        let mut new = Vec::new();
        for row in rows {
            match self.store.message(&row.id)? {
                Some(kept) => out.push(kept),
                None => new.push(row),
            }
        }
        if !new.is_empty() {
            self.store.save_messages(&new)?;
            out.extend(new);
        }
        Ok(out)
    }
}

/// The newest `most` of `rows`.
fn newest(mut rows: Vec<Mail>, most: usize) -> Vec<Mail> {
    if rows.len() > most {
        rows.sort_by(Mail::newest_first);
        rows.truncate(most);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(provider: Provider) -> Account {
        let mut a = Account::new(provider);
        a.id = "a".into();
        a
    }

    #[test]
    fn servers_are_asked_for_their_own_kind_of_conversation() {
        let imap = account(Provider::Imap);
        assert!(asks_server(&imap, "oid:T64b478a75b7ea9"));
        assert!(asks_server(&imap, "gm:1278455344230334865"));
        assert!(!asks_server(&imap, "t:INBOX:7:1"), "this computer's own");
        assert!(!asks_server(&imap, "jmap:T1"));
        assert!(!asks_server(&imap, "oid:"));
        assert!(!asks_server(&imap, ""));
        let jmap = account(Provider::Jmap);
        assert!(asks_server(&jmap, "jmap:T1"));
        assert!(!asks_server(&jmap, "oid:T1"));
        assert!(!asks_server(&account(Provider::Pop3), "oid:T1"));
        assert!(!asks_server(&account(Provider::Proton), "oid:T1"));
        assert!(!asks_server(&imap, &format!("oid:{}", "x".repeat(600))));
        let ews = account(Provider::Ews);
        assert!(asks_server(&ews, "ews:AAQk"));
        assert!(!asks_server(&ews, "graph:AAQk"));
        let tuta = account(Provider::Tuta);
        assert!(asks_server(&tuta, "tuta:O1qC70d--3-0"));
        assert!(!asks_server(&tuta, "tuta:"));
        assert!(!asks_server(&tuta, "tuta:../mail"), "not a list id");
        assert!(!asks_server(&tuta, "ews:AAQk"));
    }

    #[test]
    fn only_the_newest_are_kept() {
        let rows: Vec<Mail> = (0..5)
            .map(|i| Mail {
                id: format!("m{i}"),
                date: i,
                ..Default::default()
            })
            .collect();
        let kept: Vec<i64> = newest(rows.clone(), 2).iter().map(|m| m.date).collect();
        assert_eq!(kept, [4, 3]);
        assert_eq!(newest(rows, 9).len(), 5);
    }
}
