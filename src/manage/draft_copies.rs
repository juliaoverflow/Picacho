//! The copies of drafts in an IMAP server's Drafts folder: found by the id
//! they carry, and removed once replaced, sent or discarded, also where the
//! server can't expunge just them yet.
use super::changed_uids::Followed;
use super::connection::connection_failed;
use super::*;

/// Held while a pending list of draft removals is read and written back.
static DRAFT_REMOVALS: Mutex<()> = Mutex::new(());

/// Where a draft's copies are: the selected Drafts folder and its generation.
#[derive(Clone, Copy)]
pub(super) struct DraftsFolder<'a> {
    pub(super) mailbox: &'a str,
    pub(super) validity: u32,
}
impl DraftsFolder<'_> {
    fn holds(&self, r: &RemoteDraft) -> bool {
        r.mailbox == self.mailbox && r.validity == self.validity
    }
}

fn places_key(account: &str) -> String {
    format!("draft_places:{account}")
}

impl Backend {
    /// Where UIDs don't last (`changed_uids`), gives the drafts here, and
    /// the removals waiting, the UIDs their copies have in the Drafts folder
    /// just `selected`, by what it held after the last check.
    pub(super) fn follow_drafts(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &str,
        selected: &crate::sync::transport::Selected,
    ) -> Result<()> {
        if !selected.uids_change {
            return Ok(());
        }
        let Some(mut before) = self
            .store
            .preference(&places_key(&a.id))
            .and_then(|j| serde_json::from_str::<Followed>(&j).ok())
        else {
            return Ok(());
        };
        let was = before.validity;
        let known = |r: &RemoteDraft| r.mailbox == mailbox && r.validity == was;
        let mut now = |uid: u32| -> Result<Option<RemoteDraft>> {
            let found = before.now(c, selected, &[uid])?;
            Ok(found.first().map(|(_, uid)| RemoteDraft {
                mailbox: mailbox.to_owned(),
                validity: selected.validity,
                uid: *uid,
            }))
        };
        for mut d in self.store.drafts(&a.id)? {
            let Some(uid) = d.remote.as_ref().filter(|r| known(r)).map(|r| r.uid) else {
                continue;
            };
            // One no longer there: known to be gone (no message is UID 0).
            d.remote = Some(now(uid)?.unwrap_or_else(|| RemoteDraft {
                mailbox: mailbox.to_owned(),
                validity: selected.validity,
                uid: 0,
            }));
            self.store.update_draft(&d)?;
        }
        let waiting: Vec<RemoteDraft> = self
            .draft_removals(&a.id)
            .into_iter()
            .filter(known)
            .collect();
        for r in &waiting {
            if let Some(there) = now(r.uid)? {
                self.queue_draft_removal(&a.id, there)?;
            }
        }
        self.clear_draft_removals(&a.id, &waiting)
    }
    /// Keeps what the Drafts folder holds after a check, for the next one's
    /// `follow_drafts`.
    pub(super) fn note_draft_places(
        &self,
        c: &mut Connection,
        a: &Account,
        selected: &crate::sync::transport::Selected,
    ) -> Result<()> {
        if !selected.uids_change {
            return Ok(());
        }
        let places = serde_json::to_string(&Followed::new(c, selected)?)?;
        self.store.set_preference(&places_key(&a.id), &places)
    }
    /// Notes a draft's server copy to be removed at the next draft sync.
    pub(super) fn queue_draft_removal(&self, account: &str, remote: RemoteDraft) -> Result<()> {
        let _guard = DRAFT_REMOVALS.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = self.draft_removals(account);
        if !pending.contains(&remote) {
            pending.push(remote);
        }
        self.save_draft_removals(account, &pending)
    }
    /// Forgets the removals `done`, keeping any queued since they were read.
    pub(super) fn clear_draft_removals(&self, account: &str, done: &[RemoteDraft]) -> Result<()> {
        if done.is_empty() {
            return Ok(());
        }
        let _guard = DRAFT_REMOVALS.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = self.draft_removals(account);
        pending.retain(|r| !done.contains(r));
        self.save_draft_removals(account, &pending)
    }
    /// Records a draft's new server copy after an upload. Returns false when
    /// the draft was discarded meanwhile: the caller removes that copy (or,
    /// failing that, queues it), so it doesn't come back as a draft.
    /// A composer may have saved a newer version meanwhile; it keeps its
    /// words, and uploads again next time.
    pub(super) fn finish_draft_upload(
        &self,
        d: &Draft,
        remote: RemoteDraft,
        fingerprint: String,
    ) -> Result<bool> {
        let Some(mut current) = self.store.draft(&d.id)? else {
            return Ok(false);
        };
        current.remote = Some(remote);
        current.uploaded = fingerprint;
        self.store.update_draft(&current)
    }
    pub(super) fn draft_removals(&self, account: &str) -> Vec<RemoteDraft> {
        self.store
            .preference(&format!("draft_removals:{account}"))
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save_draft_removals(&self, account: &str, pending: &[RemoteDraft]) -> Result<()> {
        self.store.set_preference(
            &format!("draft_removals:{account}"),
            &serde_json::to_string(pending)?,
        )
    }
    /// Removes the server copies of drafts sent or discarded here. Those
    /// that can't be expunged yet stay queued, and are returned: they're no
    /// drafts any more, and hold nothing else up.
    pub(super) fn send_draft_removals(
        &self,
        c: &mut Connection,
        a: &Account,
        folder: DraftsFolder<'_>,
    ) -> Result<HashSet<u32>> {
        let mut pending = self.draft_removals(&a.id);
        let gone: Vec<u32> = pending
            .iter()
            .filter(|r| folder.holds(r))
            .map(|r| r.uid)
            .collect();
        let waiting = self.expunge_or_mark(c, &gone)?;
        if !waiting {
            self.clear_draft_removals(&a.id, &pending)?;
            return Ok(HashSet::new());
        }
        pending.retain(|r| !folder.holds(r));
        self.clear_draft_removals(&a.id, &pending)?;
        Ok(gone.into_iter().collect())
    }
    /// Removes earlier copies of a draft (`uids`), now or, where that can't
    /// be done yet, with a later check.
    pub(super) fn retire_draft_copies(
        &self,
        c: &mut Connection,
        a: &Account,
        folder: DraftsFolder<'_>,
        uids: &[u32],
    ) -> Result<()> {
        let result = self.expunge_or_mark(c, uids);
        if !matches!(result, Ok(false)) {
            for uid in uids {
                self.queue_draft_removal(
                    &a.id,
                    RemoteDraft {
                        mailbox: folder.mailbox.to_owned(),
                        validity: folder.validity,
                        uid: *uid,
                    },
                )?;
            }
        }
        result.map(drop)
    }
    /// Expunges `uids`. Where the server refuses, or can't expunge them
    /// without other mail marked deleted (`Connection::can_erase`), marks
    /// them deleted, so other apps don't show them as drafts, and returns
    /// true.
    fn expunge_or_mark(&self, c: &mut Connection, uids: &[u32]) -> Result<bool> {
        match c.erase(uids) {
            Ok(()) => Ok(false),
            Err(e) if connection_failed(&e) => Err(e),
            Err(_) => {
                optional(
                    c.session
                        .uid_store(uid_ranges(uids), "+FLAGS.SILENT (\\Deleted)"),
                )?;
                Ok(true)
            }
        }
    }
}

/// The UIDs of the selected Drafts folder's copies of draft `id`, by its
/// `X-Picacho-Draft` header. The server is asked to search for the header;
/// one that finds nothing (some don't search arbitrary headers) has the
/// messages above `floor` read instead, keeping those that carry the id.
pub(super) fn draft_copies(
    session: &mut ImapSession,
    esearch: bool,
    id: &str,
    floor: u32,
) -> Result<Vec<u32>> {
    let header = crate::sync::smtp::DRAFT_HEADER;
    let found = match uid_search_any(session, esearch, &format!("HEADER {header} {}", quote(id)?)) {
        Ok(found) => found,
        Err(ImapError::No(_) | ImapError::Bad(_)) => Default::default(),
        Err(e) => return Err(e.into()),
    };
    if !found.is_empty() {
        let mut found: Vec<u32> = found.into_iter().collect();
        found.sort_unstable();
        return Ok(found);
    }
    // `n:*` always includes the highest UID, even below n.
    let newer: Vec<u32> = uid_search_any(
        session,
        esearch,
        &format!("UID {}:*", floor.saturating_add(1)),
    )?
    .into_iter()
    .filter(|u| *u > floor)
    .collect();
    if newer.is_empty() {
        return Ok(vec![]);
    }
    let items = format!("(UID BODY.PEEK[HEADER.FIELDS ({header})])");
    let mut out: Vec<u32> = uid_fetch_rows(session, &uid_ranges(&newer), &items)?
        .into_iter()
        .filter(|row| newer.contains(&row.uid) && draft_id(row.header.as_deref()) == Some(id))
        .map(|row| row.uid)
        .collect();
    out.sort_unstable();
    Ok(out)
}
/// The draft id in a fetched `X-Picacho-Draft` header, if any.
fn draft_id(header: Option<&[u8]>) -> Option<&str> {
    let text = std::str::from_utf8(header?).ok()?;
    let (name, value) = text.split_once(':')?;
    name.trim()
        .eq_ignore_ascii_case(crate::sync::smtp::DRAFT_HEADER)
        .then(|| value.trim())
        .filter(|v| !v.is_empty())
}
