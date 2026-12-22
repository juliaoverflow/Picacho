//! A mailbox listed from a search of all of it (`full_sync`): its first
//! sync, and the fallback when its changes can't be read. A large
//! mailbox's first sync on a server with UIDBATCHES (RFC 10022) lists its
//! newest batch alone instead (`first_batch`), leaving the search of the
//! rest to the catalog, which lays the mailbox out (`layout_for`) anyway.
use super::*;

/// A mailbox this large, seen for the first time, starts from its newest
/// batch: below it, searching all of it costs the server little.
const BATCHED_FROM: u32 = 10_000;

impl Backend {
    /// Searches the whole mailbox (within the sync window), lists the newest
    /// `limit` messages that are not cached, refreshes the flags of the cached
    /// ones among them, and reconciles removals: the first synchronization of
    /// a mailbox, and the fallback when changes cannot be read incrementally.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn full_sync(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        selected: &crate::sync::transport::Selected,
        starred_only: bool,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        self.follow_changed_uids(c, a, remote, selected)?;
        if !starred_only
            && let Some(newest) = self.first_batch(c, a, mailbox, remote, selected, limit)?
        {
            return Ok(newest);
        }
        let folder = mailbox.folder();
        let validity = selected.validity;
        let all = search(c, a, starred_only)?;
        let mut all_ids: Vec<_> = all
            .iter()
            .map(|uid| format!("{}:{remote}:{validity}:{uid}", a.id))
            .collect();
        let newest = &all[all.len().saturating_sub(limit)..];
        // Only the newest rows are refreshed; do not load a whole cataloged
        // mailbox to find them.
        let mut cached: HashMap<u32, Mail> = HashMap::new();
        for uid in newest {
            if let Some(m) = self
                .store
                .message(&format!("{}:{remote}:{validity}:{uid}", a.id))?
            {
                cached.insert(*uid, m);
            }
        }
        let (known, unknown): (Vec<u32>, Vec<u32>) =
            newest.iter().partition(|uid| cached.contains_key(uid));
        let mut result = self.list_uids(c, a, folder, remote, validity, &unknown)?;
        let gmail = c.extensions()?.gmail;
        for chunk in known.chunks(c.batch(500, false)) {
            let rows = c.fetch_rows(&uid_ranges(chunk), flag_items(gmail))?;
            c.settle_junk(&rows)?;
            for row in rows {
                // Unsolicited updates for other messages are not part of this.
                if !chunk.contains(&row.uid) || row.flags.is_none() {
                    continue;
                }
                let Some(old) = cached.get(&row.uid) else {
                    continue;
                };
                // Changed again meanwhile, the server says so in a second
                // reply: the latest holds.
                let before = result.iter().position(|m: &Mail| m.uid == row.uid);
                let mut m = before.map_or_else(|| old.clone(), |i| result.swap_remove(i));
                m.unread = !row.seen();
                m.starred = row.flagged();
                m.set_pinned(row.pinned());
                m.set_keywords(crate::manage::keywords::merged(
                    row.keywords(),
                    m.keywords(),
                    selected.kept_keywords(),
                ));
                m.answered = row.answered();
                m.forwarded = row.forwarded();
                // Kept once handled here; see `Store::apply_changes`.
                m.mdn_sent |= row.mdn_sent();
                if let Some(labels) = row.labels(gmail) {
                    m.set_labels(labels);
                }
                result.push(m);
            }
        }
        if result.len() != newest.len() {
            // An expunge can race SEARCH/FETCH. Confirm vanished UIDs before
            // removing them; an incomplete successful FETCH is not a snapshot.
            let current: std::collections::HashSet<u32> =
                search(c, a, starred_only)?.into_iter().collect();
            let fetched: std::collections::HashSet<u32> = result.iter().map(|m| m.uid).collect();
            ensure!(
                newest
                    .iter()
                    .all(|uid| !current.contains(uid) || fetched.contains(uid)),
                t!("manage-backend-the-server-omitted-requested-headers-cached")
            );
            all_ids.retain(|id| {
                id.rsplit(':')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .is_some_and(|uid| current.contains(&uid))
            });
            result.retain(|m| current.contains(&m.uid));
        }
        self.store.apply_snapshot(
            &store::MailboxSnapshot {
                account: &a.id,
                mailbox,
                remote,
                validity,
                ids: &all_ids,
                starred_only,
            },
            &result,
        )?;
        if !starred_only {
            let state = selected.uid_next.map(|uid_next| store::MailboxState {
                validity,
                uid_next,
                exists: selected.exists,
                modseq: selected.modseq,
                days: a.sync.days,
                mailbox_id: selected.mailbox_id.clone(),
            });
            // The state saved next says nothing of older mail's changes.
            self.refresh_older(c, a, mailbox, remote, selected, newest, true)?;
            self.store
                .save_mailbox_state(&a.id, remote, state.as_ref())?;
            let uids = all_ids
                .iter()
                .filter_map(|id| id.rsplit(':').next()?.parse().ok())
                .collect();
            self.set_layout(a, mailbox, remote, validity, uids);
            let _ = self.thread_mailbox(c, a, remote, validity);
        }
        let keep: std::collections::HashSet<_> = all_ids.iter().collect();
        let prefix = format!("{}:{remote}:{validity}:", a.id);
        self.readable.lock().unwrap().retain(|id, m| {
            m.account != a.id
                || m.remote_folder != remote
                || (id.starts_with(&prefix) && (starred_only || keep.contains(id)))
        });
        result.sort_by(Mail::newest_first);
        Ok(result)
    }
    /// Lists messages by UID, 100 per request (fewer where the server
    /// limits how many one command names: MESSAGELIMIT, RFC 9738).
    pub(super) fn list_uids(
        &self,
        c: &mut Connection,
        a: &Account,
        folder: Folder,
        remote: &str,
        validity: u32,
        uids: &[u32],
    ) -> Result<Vec<Mail>> {
        let mut result = Vec::new();
        for chunk in uids.chunks(c.batch(100, false)) {
            result.extend(self.list_messages(
                c,
                a,
                folder,
                remote,
                validity,
                &uid_ranges(chunk),
                |uid| chunk.contains(&uid),
            )?);
        }
        Ok(result)
    }
    /// The first sync of a large mailbox, on a server with UIDBATCHES: the
    /// UID range of its newest `limit` messages (at least the 500 RFC 10022
    /// §3.1.3 asks for, at most the server's MESSAGELIMIT, §3.2), searched
    /// within the sync window and listed, and the mailbox's state kept, so
    /// the next check reads its changes. `None` where this doesn't apply
    /// (something cached, a small mailbox, a server without it or refusing
    /// it, TOOFEW or TOOMANY), for `full_sync` to search the whole mailbox.
    fn first_batch(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        selected: &crate::sync::transport::Selected,
        limit: usize,
    ) -> Result<Option<Vec<Mail>>> {
        let ext = c.extensions()?;
        let wanted = u32::try_from(limit).unwrap_or(u32::MAX).max(MIN_UID_BATCH);
        let size = match ext.message_limit {
            Some(most) if most < MIN_UID_BATCH => return Ok(None),
            Some(most) => wanted.min(most),
            None => wanted,
        };
        if !ext.uid_batches
            || selected.exists < BATCHED_FROM
            || selected.exists <= size
            || selected.uid_next.is_none()
            || !self
                .store
                .cached_ids(&a.id, &format!("{}:{remote}:", a.id))?
                .is_empty()
        {
            return Ok(None);
        }
        let (high, low) = match uid_batches(&mut c.session, size, 1, 1) {
            Ok(ranges) => match ranges.first() {
                Some(range) => *range,
                None => return Ok(None),
            },
            Err(ImapError::No(_) | ImapError::Bad(_)) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let query = window_query(a.sync.days, false, chrono::Utc::now());
        let mut found: Vec<u32> = uid_search_any(
            &mut c.session,
            ext.esearch,
            &format!("UID {low}:{high} {query}"),
        )?
        .into_iter()
        .filter(|uid| (low..=high).contains(uid))
        .collect();
        found.sort_unstable();
        let validity = selected.validity;
        let newest = &found[found.len().saturating_sub(limit)..];
        let mut result = self.list_uids(c, a, mailbox.folder(), remote, validity, newest)?;
        let ids: Vec<String> = found
            .iter()
            .map(|uid| format!("{}:{remote}:{validity}:{uid}", a.id))
            .collect();
        self.store.apply_snapshot(
            &store::MailboxSnapshot {
                account: &a.id,
                mailbox,
                remote,
                validity,
                ids: &ids,
                starred_only: false,
            },
            &result,
        )?;
        let state = selected.uid_next.map(|uid_next| store::MailboxState {
            validity,
            uid_next,
            exists: selected.exists,
            modseq: selected.modseq,
            days: a.sync.days,
            mailbox_id: selected.mailbox_id.clone(),
        });
        self.store
            .save_mailbox_state(&a.id, remote, state.as_ref())?;
        let _ = self.thread_mailbox(c, a, remote, validity);
        result.sort_by(Mail::newest_first);
        Ok(Some(result))
    }
}
