//! Searching the whole mailbox on the server, not just the mail listed
//! here. Gmail is asked in its own search syntax (X-GM-RAW, written by
//! `Search::gmail_raw`), so words of Gmail's own search box this search
//! doesn't know (`is:important`, `filename:pdf`) still work; other
//! servers get the search's terms as IMAP SEARCH criteria (OR and NOT
//! nested as the search is), with words searching the whole message
//! (TEXT). What a server can't be asked (folders, accounts, categories) is
//! checked on what it found (`Search::keeps`). Results come newest first,
//! ordered by the server (SORT) where it can, and those not listed yet are
//! fetched (headers only) and kept like any other listed mail.
use super::*;
use crate::manage::search::Dialect;

/// What a server-side search found.
#[derive(Clone, Debug, Default)]
pub struct ServerResults {
    /// The newest matches, newest first.
    pub mails: Vec<Mail>,
    /// How many messages matched in all.
    pub total: usize,
    /// What of each (by row id) matched, where the server says (JMAP's
    /// SearchSnippet, RFC 8621 §5): its subject and preview with the
    /// matches marked. Kept with the search, never in the cache.
    pub snippets: HashMap<String, crate::sync::jmap::SearchSnippet>,
}

/// The most server folders an All Mail search goes through.
const MOST_FOLDERS: usize = 25;

/// How far an IMAP search of All Mail goes (`Backend::search_imap`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Reach {
    /// Every folder (up to `MOST_FOLDERS` of your own): a search asked for.
    Everywhere,
    /// What the server searches in one command (MULTISEARCH), else Inbox,
    /// Sent and Archive, and `known` (server folders where some of what's
    /// searched for is listed here already): completing the conversation
    /// the reader opened, which shouldn't keep the account busy.
    Quick { known: Vec<String> },
}

impl Backend {
    /// Searches the mailbox (or, for All Mail and Starred, the account's
    /// mailboxes) on the server for `query`, returning up to `limit` of
    /// the newest matches.
    pub fn search_server(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
    ) -> Result<ServerResults> {
        self.search_server_in(a, mailbox, query, limit, false)
    }
    /// `search_server` for a list showing a conversation as one row
    /// (`conversations`): where the server can (JMAP's `collapseThreads`),
    /// it finds each conversation's newest match alone, so `limit` counts
    /// conversations and `total` is how many conversations matched.
    pub fn search_server_in(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
        conversations: bool,
    ) -> Result<ServerResults> {
        ensure!(
            a.provider != Provider::Pop3,
            t!("manage-remote-search-pop3-servers-cant-search-only-mail")
        );
        ensure!(
            mailbox.folder() != Folder::Drafts,
            t!("manage-remote-search-drafts-are-searched-on-this-computer")
        );
        let query = query.trim();
        ensure!(
            !query.is_empty(),
            t!("manage-remote-search-type-something-to-search-for")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        if a.provider == Provider::Proton {
            return self.search_proton(a, mailbox, query, limit);
        }
        if a.tuta() {
            return self.search_tuta(a, mailbox, query, limit);
        }
        if a.zero_access() {
            return self.search_za(a, mailbox, query, limit);
        }
        // A conversation (`thread:…`, as Show Whole Conversation asks)
        // where the server's search has no such key: the server's
        // conversation itself (Thread/get, Gmail's and Microsoft's
        // threads), rather than its newest mail narrowed down here, which
        // would miss most of it. IMAP asks THREADID or X-GM-THRID below.
        let parsed = crate::manage::search::Search::parse(query);
        if mailbox.folder() == Folder::All
            && !a.imap()
            && let Some(thread) = parsed.thread_only()
            && super::server_thread::asks_server(a, thread)
        {
            let mut mails = self.conversation_on_server(a, thread, limit)?;
            mails.sort_by(Mail::newest_first);
            let total = mails.len();
            mails.truncate(limit);
            return Ok(ServerResults {
                mails,
                total,
                ..Default::default()
            });
        }
        if a.provider == Provider::Jmap {
            return self.search_jmap(a, mailbox, query, limit, conversations);
        }
        if a.gmail_api() {
            return self.search_gmail(a, mailbox, query, limit);
        }
        if a.graph() {
            return self.search_graph(a, mailbox, query, limit);
        }
        if a.ews() {
            return self.search_ews(a, mailbox, query, limit);
        }
        self.search_imap(a, mailbox, query, limit, Reach::Everywhere)
    }

    /// `search_server` on an IMAP server, the account's lock held.
    pub(super) fn search_imap(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
        reach: Reach,
    ) -> Result<ServerResults> {
        self.with_imap(a, |c| {
            let names = c.names(false)?.to_vec();
            let ext = c.extensions()?;
            // Quick: what one command searches (MULTISEARCH), else the
            // folders a conversation is mostly in.
            let everywhere = reach == Reach::Everywhere || ext.multisearch;
            let known = match &reach {
                Reach::Quick { known } if !everywhere => known.as_slice(),
                _ => &[],
            };
            let remotes = search_targets(&names, a, mailbox, everywhere, known)?;
            let (criteria, search, dialect) =
                imap_search_for(&ext, c.enabled.utf8, a, mailbox, query)?;
            let mut out = self.search_remotes(c, a, mailbox, remotes, &criteria, limit)?;
            // What the server wasn't asked (a folder, an account, an OR
            // with a side it can't search) is checked here.
            let before = out.mails.len();
            out.mails.retain(|m| search.keeps(m, dialect));
            out.total = out.total.saturating_sub(before - out.mails.len());
            out.mails.sort_by(Mail::newest_first);
            // The same Gmail message under several labels shows once.
            let mut seen = std::collections::HashSet::new();
            out.mails.retain(|m| {
                seen.insert(if m.message_id.is_empty() {
                    m.id.clone()
                } else {
                    m.message_id.clone()
                })
            });
            out.mails.truncate(limit);
            Ok(out)
        })
    }

    /// The newest `limit` matches of IMAP search `criteria` in each of
    /// `remotes` (server folders behind `mailbox`), in one command where
    /// the server has MULTISEARCH, else folder by folder. Matches not
    /// listed yet are fetched (headers only) and kept; the result is in no
    /// particular order, its total every folder's.
    pub(super) fn search_remotes(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        mut remotes: Vec<(String, Folder)>,
        criteria: &str,
        limit: usize,
    ) -> Result<ServerResults> {
        let ext = c.extensions()?;
        let utf8 = c.enabled.utf8;
        let literals = c.literals();
        let mut out = ServerResults::default();
        // All Mail and Starred in one command where the server can
        // (MULTISEARCH), without selecting each folder; each mailbox's
        // newest matches are then listed as below.
        if ext.multisearch && remotes.len() > 1 {
            let wire: Vec<String> = remotes
                .iter()
                .map(|(r, _)| c.mailbox(r))
                .collect::<Result<_>>()?;
            // A server refusing it (one mailbox it can't search, say)
            // is searched folder by folder below instead.
            // A reply without a mailbox is no match there (RFC 7377
            // §2 lets the server leave those out); only a refusal is
            // searched again.
            let (found, searched) = match crate::sync::transport::multisearch(
                &mut c.session,
                literals.as_ref(),
                &wire,
                criteria,
                utf8,
            ) {
                Ok(found) => (found, std::mem::take(&mut remotes)),
                Err(_) => (Vec::new(), Vec::new()),
            };
            for f in found {
                let Some((remote, folder)) = searched
                    .iter()
                    .find(|(r, _)| c.wire(r) == f.mailbox || *r == f.mailbox)
                    .cloned()
                else {
                    continue;
                };
                out.total += f.count;
                let mut newest = f.uids;
                newest.sort_unstable_by(|a, b| b.cmp(a));
                newest.truncate(limit);
                let prefix = format!("{}:{remote}:{}:", a.id, f.validity);
                let mut missing = Vec::new();
                for uid in &newest {
                    match self.store.message(&format!("{prefix}{uid}"))? {
                        Some(m) => out.mails.push(m),
                        None => missing.push(*uid),
                    }
                }
                if !missing.is_empty() {
                    // Headers come from the mailbox itself.
                    let selected = c.select(&remote)?;
                    if selected.validity != f.validity {
                        continue;
                    }
                    let listed =
                        self.list_uids(c, a, folder, &remote, selected.validity, &missing)?;
                    self.store.save_messages(&listed)?;
                    out.mails.extend(listed);
                }
            }
        }
        for (remote, folder) in remotes {
            let selected = match c.select(&remote) {
                Ok(selected) => selected,
                // One folder that can't be opened doesn't stop the rest.
                Err(e) if !crate::sync::retry::later(&e) && mailbox.folder().is_virtual() => {
                    continue;
                }
                Err(e) => return Err(e),
            };
            let (uids, total) = newest_search(
                &mut c.session,
                literals.as_ref(),
                &ext,
                &selected,
                criteria,
                utf8,
                limit,
            )?;
            out.total += total;
            let newest = &uids[..];
            let prefix = format!("{}:{remote}:{}:", a.id, selected.validity);
            let mut missing = Vec::new();
            for uid in newest {
                match self.store.message(&format!("{prefix}{uid}"))? {
                    Some(m) => out.mails.push(m),
                    None => missing.push(*uid),
                }
            }
            let listed = self.list_uids(c, a, folder, &remote, selected.validity, &missing)?;
            self.store.save_messages(&listed)?;
            out.mails.extend(listed);
        }
        Ok(out)
    }
}

/// What an IMAP server with `ext` (`utf8`: UTF8=ACCEPT on) is asked for
/// `query` in `mailbox`: its search criteria, with the search to check
/// what it finds and the dialect it was asked in.
pub(super) fn imap_search_for(
    ext: &crate::sync::transport::Extensions,
    utf8: bool,
    a: &Account,
    mailbox: &Mailbox,
    query: &str,
) -> Result<(String, crate::manage::search::Search, Dialect)> {
    let string = |text: &str| search_string(text, ext, utf8);
    let search = crate::manage::search::Search::parse(query).with_accounts(std::slice::from_ref(a));
    let can = crate::manage::search::ImapSearch {
        within: ext.within,
        fuzzy: ext.fuzzy,
        objectid: ext.objectid,
        gmail: ext.gmail,
        savedate: ext.savedate,
    };
    // Gmail is asked in its own syntax, but for code mail and package
    // updates, which it knows nothing of: their subjects are asked for as
    // anywhere else. Nor for a conversation, which only X-GM-THRID finds.
    let raw = if ext.gmail && !search.wants_kinds() && !search.wants_thread() {
        search.gmail_raw()
    } else {
        None
    };
    let dialect = if raw.is_some() {
        Dialect::Gmail
    } else {
        Dialect::Imap(can)
    };
    let mut criteria = match raw {
        Some(raw) => format!("X-GM-RAW {}", string(&raw)?),
        None => search.imap_criteria_with(&string, can)?,
    };
    if mailbox.folder() == Folder::Starred {
        criteria.push_str(" FLAGGED");
    }
    Ok((criteria, search, dialect))
}

/// The server folders a search of `mailbox` looks in: its own, or for All
/// Mail and Starred the account's standard folders and (`everywhere`) its
/// own ones, up to `MOST_FOLDERS`, with `known` server folders added.
pub(super) fn search_targets(
    names: &[Name],
    a: &Account,
    mailbox: &Mailbox,
    everywhere: bool,
    known: &[String],
) -> Result<Vec<(String, Folder)>> {
    let mut remotes: Vec<(String, Folder)> = Vec::new();
    if mailbox.folder().is_virtual() {
        // The account's own folders, made once for every look below.
        let own = shown_folders(names);
        let standard = if a.provider == Provider::Gmail {
            vec![Folder::Archive]
        } else if everywhere {
            vec![
                Folder::Inbox,
                Folder::Sent,
                Folder::Archive,
                Folder::Junk,
                Folder::Trash,
            ]
        } else {
            vec![Folder::Inbox, Folder::Sent, Folder::Archive]
        };
        for folder in standard {
            if let Ok(remote) = resolve_in(names, a.provider, folder)
                && !remotes.iter().any(|(r, _)| *r == remote)
            {
                remotes.push((remote, folder));
            }
        }
        if a.provider != Provider::Gmail && everywhere {
            for f in own.iter().take(MOST_FOLDERS) {
                if !remotes.iter().any(|(r, _)| *r == f.name) {
                    remotes.push((f.name.clone(), Folder::Other));
                }
            }
        }
        // Only folders the server still lists (a name kept here
        // from before is never sent), within `MOST_FOLDERS`.
        for name in known.iter().take(MOST_FOLDERS) {
            if remotes.iter().any(|(r, _)| r == name) {
                continue;
            }
            if let Some(f) = own.iter().find(|f| f.name == *name) {
                remotes.push((f.name.clone(), Folder::Other));
            } else if let Some(folder) = [Folder::Junk, Folder::Trash]
                .into_iter()
                .find(|f| resolve_in(names, a.provider, *f).is_ok_and(|r| r == *name))
            {
                remotes.push((name.clone(), folder));
            }
        }
    } else {
        remotes.push((remote_name(names, a, mailbox)?, mailbox.folder()));
    }
    Ok(remotes)
}
