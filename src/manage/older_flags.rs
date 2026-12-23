//! Flags of cached mail older than a check looks at. Without CONDSTORE a
//! check reads only the newest messages' flags. For the rest, now and then:
//! read and star changes made elsewhere are found by comparing the server's
//! unseen and flagged UIDs with the cache's, and every flag (labels too) is
//! read again a stretch at a time, going round the mailbox. With CONDSTORE
//! the server says which changed.
use super::*;
use crate::sync::transport::{Selected, refused, search_uids};
use std::time::Duration;
use web_time::Instant;

/// How often a mailbox's older mail is compared.
const EVERY: Duration = Duration::from_secs(10 * 60);
/// The most messages whose flags one comparison reads, newest first; the
/// next check goes on with the rest.
const MOST: usize = 5_000;

/// The most messages read again per comparison, whatever the searches say.
const STRETCH: usize = 2_000;

/// When each mailbox (account and name) was last compared, and the UID
/// its reading again goes on below.
pub(super) type Compared = Mutex<HashMap<(String, String), (Option<Instant>, u32)>>;

impl Backend {
    /// Brings the marks of `mailbox`'s cached mail but `checked` (just
    /// read) up to date, if it's time or `now` says to. `remote` is
    /// selected.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn refresh_older(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        selected: &Selected,
        checked: &[u32],
        now: bool,
    ) -> Result<()> {
        let key = (a.id.clone(), remote.to_owned());
        let last = self.older_flags.lock().unwrap().get(&key).copied();
        let (at, below) = last.unwrap_or((None, u32::MAX));
        if !now && at.is_some_and(|at| at.elapsed() < EVERY) {
            return Ok(());
        }
        let prefix = format!("{}:{remote}:{}:", a.id, selected.validity);
        let checked: HashSet<u32> = checked.iter().copied().collect();
        let mut older = self.store.read_marks(&a.id, &prefix)?;
        older.retain(|(uid, ..)| !checked.contains(uid));
        if older.is_empty() {
            return Ok(());
        }
        let ext = c.extensions()?;
        let saved = self.store.mailbox_state(&a.id, remote)?;
        let since = saved
            .filter(|s| s.validity == selected.validity)
            .and_then(|s| s.modseq);
        if ext.condstore
            && let (Some(old), Some(new)) = (since, selected.modseq)
        {
            if old != new {
                let ours: HashSet<u32> = older.iter().map(|(uid, ..)| *uid).collect();
                let (mut rows, _) = c.fetch_changes(flag_items(ext.gmail), old)?;
                rows.retain(|r| ours.contains(&r.uid));
                self.keep_flags(c, a, mailbox, &prefix, selected, &rows)?;
            }
            return Ok(());
        }
        let mut find = |criteria: &str| -> Result<Option<HashSet<u32>>> {
            match search_uids(&mut c.session, None, &ext, selected, criteria) {
                Ok(uids) => Ok(Some(uids.into_iter().collect())),
                Err(e) if refused(&e) => Ok(None),
                Err(e) => Err(e),
            }
        };
        let found = find("UNSEEN")?.zip(find("FLAGGED")?);
        older.sort_unstable_by_key(|(uid, ..)| std::cmp::Reverse(*uid));
        let mut wanted: Vec<u32> = older
            .iter()
            .filter(|(uid, unread, starred)| {
                found.as_ref().is_some_and(|(unseen, flagged)| {
                    *unread != unseen.contains(uid) || *starred != flagged.contains(uid)
                })
            })
            .map(|(uid, ..)| *uid)
            .collect();
        let more = wanted.len() > MOST;
        wanted.truncate(MOST);
        let stretch: Vec<u32> = older
            .iter()
            .map(|(uid, ..)| *uid)
            .filter(|uid| *uid < below)
            .take(STRETCH)
            .collect();
        // The end reached: from the newest again.
        let below = stretch
            .last()
            .copied()
            .filter(|_| stretch.len() == STRETCH)
            .unwrap_or(u32::MAX);
        wanted.extend(stretch);
        wanted.sort_unstable();
        wanted.dedup();
        for chunk in wanted.chunks(c.batch(500, false)) {
            let rows = c.fetch_rows(&uid_ranges(chunk), flag_items(ext.gmail))?;
            self.keep_flags(c, a, mailbox, &prefix, selected, &rows)?;
        }
        let at = (!more).then(Instant::now);
        self.older_flags.lock().unwrap().insert(key, (at, below));
        Ok(())
    }
    /// Keeps the flags `rows` give for cached mail of `mailbox`.
    fn keep_flags(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        prefix: &str,
        selected: &Selected,
        rows: &[crate::sync::transport::Row],
    ) -> Result<()> {
        c.settle_junk(rows)?;
        let gmail = c.extensions()?.gmail;
        let flags: Vec<store::FlagUpdate> = rows
            .iter()
            .filter(|r| r.flags.is_some())
            .map(|r| flag_update(r, gmail, selected.kept_keywords()))
            .collect();
        self.store
            .apply_changes(mailbox, &a.id, prefix, &[], &flags, &[], None)
    }
}
