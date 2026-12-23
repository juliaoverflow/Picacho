//! Delete Attachment and Detach Attachment: attachments taken out of mail
//! already received, to free room on the server and here. Detaching saves
//! each to a file first, and only once all are saved takes them out.
//!
//! The message is rewritten without them (`sync::mime::strip`: a short
//! note in each one's place) and the rewritten copy put where the original
//! was, with its marks, labels and date, before the original goes:
//!
//! - IMAP: REPLACE (RFC 8508) where the server has it, in one step; else
//!   APPEND, then the original removed (UID EXPUNGE), once the server has
//!   said where the copy is, or it's found and read back.
//! - Gmail, over IMAP or its API: added and read back, then the original
//!   moved to Trash. Gmail may keep one message for each Message-ID, and
//!   answer with the original instead of adding the copy: refused, as there
//!   is no way to have the copy without deleting the original first.
//! - JMAP, Microsoft Graph, Exchange (EWS), Proton, Tuta and Pinal's
//!   zero-access mail: added and read back (`copy`), then the original
//!   moved to Trash. A message Graph or Tuta wouldn't keep whole is refused
//!   before.
//! - POP3, and mail kept only here: the saved source rewritten in place;
//!   the server's copy, which POP3 can't change, is left as it was.
//!
//! What goes is what was chosen, by what it holds, and everything else is
//! read back from the new copy before it's used (`removal`,
//! `sync::mime::removal`): anything uncertain is refused.
//!
//! Nothing is removed until the new copy is there: a failure in between
//! leaves both, never neither.
//!
//! Encrypted mail is refused: its attachments are inside the encryption,
//! and taking them out would mean storing it decrypted. Signed mail is
//! unwrapped to what it signed (see `strip`), since a signature can't
//! survive a change to what it covers.
//!
//! A file packed in winmail.dat or uuencoded in the text is taken out of
//! there (`sync::mime::repack`).
use super::*;
use std::path::PathBuf;

#[path = "detach_copy.rs"]
mod copy;

/// The largest message whose attachments can be removed: the largest
/// downloaded whole, since the whole source is rewritten.
pub(super) const MOST: usize = large::MAX_DOWNLOAD;
/// How much of a saved source `attachments_removable` reads.
const HEAD: u64 = 256 * 1024;

/// Puts saved files where the person chose, and answers each one's place.
pub(super) type Publish<'p> = &'p mut dyn FnMut(&[PathBuf]) -> Result<Vec<String>>;

/// What removing attachments did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detached {
    /// The message's id now: its rewritten copy, where it is already
    /// listed here; `None` where it arrives with the mailbox's next check.
    pub id: Option<String>,
    /// The names of the attachments taken out.
    pub names: Vec<String>,
    /// How many bytes smaller the message is.
    pub freed: u64,
    /// Where detached attachments were saved.
    pub saved: Vec<PathBuf>,
    /// Its signature went with them (it was signed; see `strip`).
    pub unsigned: bool,
    /// The original, with them, is in the account's Trash.
    pub in_trash: bool,
}

/// Where detached attachments are saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DetachTo {
    /// One attachment, as this file.
    File(ChosenFile),
    /// Each in this folder, under its own name, numbered apart from the
    /// others and from what is there.
    Folder(PathBuf),
}

impl Backend {
    /// Why `m`'s attachments can't be removed, said before anything is
    /// downloaded or asked (`None` where they can be tried): drafts are
    /// changed in the composer; encrypted mail and mail too large to
    /// rewrite are refused.
    pub fn attachments_removable(&self, a: &Account, m: &Mail) -> Option<String> {
        if m.account != a.id {
            return Some(t!("manage-backend-message-belongs-to-another-account").into());
        }
        if !m.has_attachments && m.attachments().is_empty() {
            return Some(t!("manage-detach-this-message-has-no-attachments").into());
        }
        if m.folder == Folder::Drafts {
            return Some(t!("manage-detach-drafts-attachments-are-changed-in-the").into());
        }
        if m.size as usize > MOST {
            return Some(t!("manage-detach-this-message-is-too-large-to").into());
        }
        // The original goes there, and never for good.
        if m.folder == Folder::Trash && to_trash(a) {
            return Some(t!("manage-detach-move-it-out-of-trash").into());
        }
        // Its start alone (the window asks this): encryption shows in the
        // headers. `remove_attachments` checks the whole source again.
        if let Ok(Some(head)) = self.store.raw_head(&m.id, HEAD) {
            if sealed(a, &head) {
                return Some(t!("manage-detach-attachments-cant-be-removed-from-encrypted").into());
            }
            if !copy::header_kept(a, &head) {
                return Some(copy::lost(a));
            }
        }
        None
    }

    /// Deletes `attachments` (some of `m.attachments()`; none for all of
    /// them) from `m`, on its server and here, leaving a note in each
    /// one's place. `m` is the message as it was listed when they were
    /// chosen (see `removal`).
    pub fn delete_attachments(
        &self,
        a: &Account,
        m: &Mail,
        attachments: &[Attachment],
    ) -> Result<Detached> {
        self.take_out(a, m, attachments, None)
    }

    /// Saves `attachments` (some of `m.attachments()`; none for all of
    /// them) to `to`, then takes them out of `m` as `delete_attachments`
    /// does, each note saying where it was saved. Nothing is taken out
    /// unless every one was saved. (The window saves through
    /// `detach_attachments_then`, which puts the files where the person
    /// chose first.)
    #[cfg(test)]
    pub fn detach_attachments(
        &self,
        a: &Account,
        m: &Mail,
        attachments: &[Attachment],
        to: &DetachTo,
    ) -> Result<Detached> {
        self.detach_attachments_then(a, m, attachments, to, &mut |saved| {
            Ok(saved.iter().map(|p| p.display().to_string()).collect())
        })
    }

    /// `detach_attachments`, calling `publish` once every one is saved and
    /// before any is taken out: it puts the files where the person chose
    /// (on Android, copied from where they were staged into the documents
    /// picked) and answers each one's place, for the note left in its
    /// stead. Nothing is taken out if it fails.
    pub fn detach_attachments_then(
        &self,
        a: &Account,
        m: &Mail,
        attachments: &[Attachment],
        to: &DetachTo,
        publish: &mut dyn FnMut(&[PathBuf]) -> Result<Vec<String>>,
    ) -> Result<Detached> {
        self.take_out(a, m, attachments, Some((to, publish)))
    }

    /// `delete_attachments` and `detach_attachments_then`: the files looked
    /// for in the source as it is now (`removal::find`), saved, read back
    /// from the disk, and taken out of the very bytes they were found in
    /// (`mime::removal::remove`); the result then put in the original's
    /// place. One removal at a time for each message.
    fn take_out(
        &self,
        a: &Account,
        m: &Mail,
        attachments: &[Attachment],
        save: Option<(&DetachTo, Publish<'_>)>,
    ) -> Result<Detached> {
        let one = self.account_lock(&format!("removal {}", m.id));
        let _alone = one.lock().unwrap();
        if let Some(why) = self.attachments_removable(a, m) {
            bail!(why);
        }
        let raw = self.original(a, m)?;
        // The message as it is now: a sync may have changed its marks.
        let row = self.store.message(&m.id)?.unwrap_or_else(|| m.clone());
        if let Some(why) = self.attachments_removable(a, &row) {
            bail!(why);
        }
        ensure!(
            raw.len() <= MOST,
            t!("manage-detach-this-message-is-too-large-to")
        );
        let refused = || t!("manage-detach-attachments-cant-be-removed-from-encrypted");
        ensure!(!sealed(a, &raw), refused());
        copy::kept_whole(a, &raw)?;
        // What the reader shows (and numbers attachments by): signed mail
        // opened to what it signed.
        let plain = {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.plaintext(a, &raw)?.1
        };
        let (folder, remote) = (row.folder, &row.remote_folder);
        let read = self.read_as(&row);
        let now = parse_message_as(&plain, a, &m.id, folder, remote, row.uid, read)?;
        let found = removal::find(&m.id, &now, &plain, m.attachments(), attachments)?;
        let before = removal::files(&now, &plain)?;

        let mut saved = Vec::new();
        let mut places = Vec::new();
        if let Some((to, publish)) = save {
            saved = removal::save(&found, &plain, to, &mut |x, file| {
                self.attachment_into(a, &now, x.attachment.part, file)
                    .map(drop)
            })?;
            places = removal::published(&found, &saved, publish)?;
        }
        let opened = plain != raw;
        drop(plain);

        let picks = removal::picks(&found, places);
        let when = chrono::Local::now().fixed_offset();
        let stripped = crate::sync::mime::removal::remove(&raw, &picks, &when).map_err(|e| {
            // Opened to something else that isn't the same in the source.
            if opened { e.context(refused()) } else { e }
        })?;
        let rewritten = if a.provider == Provider::Pop3 {
            stripped.raw
        } else {
            let raw = crate::sync::mime::removal::for_a_server(stripped.raw)?;
            copy::for_service(a, raw)?
        };
        copy::kept_whole(a, &rewritten)?;
        // Not before the Trash the original goes to is emptied.
        let freed = match to_trash(a) {
            true => 0,
            false => raw.len().saturating_sub(rewritten.len()) as u64,
        };
        let id = self.replace_source(a, &row, &rewritten)?;
        // Its files are numbered anew: what was kept by number goes.
        self.forget_saved_attachments(&m.id);
        self.remove_opened_attachments(&[row, now]);
        if id.as_deref() == Some(m.id.as_str()) {
            removal::rewritten(&m.id, before);
        }
        Ok(Detached {
            id,
            names: stripped.names,
            freed,
            saved,
            unsigned: stripped.unsigned,
            in_trash: to_trash(a),
        })
    }

    /// Puts `raw` in the place of `m`, on its server and here. Returns the
    /// new copy's id where it is listed here.
    fn replace_source(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<Option<String>> {
        // POP3 and imported mail: only this computer's copy.
        if a.provider == Provider::Pop3 {
            let row = self.rewritten_row(a, m, raw, &m.id, m.uid)?;
            self.store.save_raw_with(&m.id, raw, Some(&row))?;
            return Ok(Some(m.id.clone()));
        }
        if a.imap() {
            return self.replace_imap(a, m, raw);
        }
        self.replace_through_api(a, m, raw).map(Some)
    }

    /// Saves a rewritten copy's new row, then its source (which is kept
    /// only for a row that exists).
    fn save_rewritten(&self, row: &Mail, raw: &[u8]) -> Result<()> {
        self.store.save_messages(std::slice::from_ref(row))?;
        self.store.save_raw(&row.id, raw)
    }

    /// The row for `m` rewritten as `raw`, under `id` and `uid`: read from
    /// `raw`, with `m`'s marks, labels, mailbox, thread and date.
    fn rewritten_row(&self, a: &Account, m: &Mail, raw: &[u8], id: &str, uid: u32) -> Result<Mail> {
        let mut row = parse_message(raw, a, id, m.folder, &m.remote_folder, uid)?;
        row.unread = m.unread;
        row.starred = m.starred;
        row.answered = m.answered;
        row.forwarded = m.forwarded;
        row.mdn_sent = m.mdn_sent;
        row.set_pinned(m.pinned());
        row.set_keywords(m.keywords());
        row.date = m.date;
        row.set_shared_labels(m.labels());
        row.set_thread_id(m.thread_id());
        row.set_saved(m.saved());
        row.set_server_category(m.server_category());
        Ok(row)
    }

    /// `replace_source` over IMAP.
    fn replace_imap(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<Option<String>> {
        use imap_types::flag::Flag;
        let lock = self.account_lock(&a.id);
        let operation = lock.lock().unwrap();
        let what = t!("manage-detach-remove-attachments");
        let (validity, uid, gmail) = self.with_imap(a, |c| {
            let (selected, m) = &c.here(m)?;
            c.require_writable(what)?;
            // RFC 4314: i to add the copy, t and e to remove the original.
            c.require_rights(&m.remote_folder, "ite", what)?;
            let gmail = c.extensions()?.gmail;
            if !gmail {
                // Refused before anything is added, where removing just the
                // original can't be done (no UIDPLUS, others marked).
                c.can_erase(&[m.uid])?;
            }
            // Still there: a message removed meanwhile isn't added again.
            ensure!(
                c.uid_search(&format!("UID {}", m.uid))?.contains(&m.uid),
                t!("manage-large-message-no-longer-exists-on-the")
            );
            let mut flags: Vec<Flag<'static>> = [
                (!m.unread, Flag::Seen),
                (m.answered, Flag::Answered),
                (m.starred, Flag::Flagged),
            ]
            .into_iter()
            .filter_map(|(on, flag)| on.then_some(flag))
            .collect();
            for (on, keyword) in [
                (m.forwarded, "$Forwarded"),
                (m.mdn_sent, "$MDNSent"),
                (m.pinned(), crate::sync::transport::PINNED_KEYWORD),
            ] {
                if on && selected.keeps(keyword) {
                    flags.push(Flag::Keyword(imap_types::core::Atom::unvalidated(keyword)));
                }
            }
            // Labels kept as keywords; Gmail's are labels (below).
            if !gmail {
                for label in m.labels() {
                    if let Ok(k) = crate::sync::transport::keyword(label)
                        && selected.keeps(&k)
                        && let Ok(k) = imap_types::core::Atom::try_from(k)
                    {
                        flags.push(Flag::Keyword(k));
                    }
                }
            }
            flags.dedup();
            let received = (m.date > 0).then_some(m.date);
            let wire = c.wire(&m.remote_folder);
            // The highest UID before the copy: anything after is newer.
            let floor = selected
                .uid_next
                .map(|n| n.saturating_sub(1))
                .unwrap_or(0)
                .max(m.uid);
            // In one step where the server can (the original goes with it).
            // A refusal changes nothing (RFC 8508 §3.3): appended instead.
            let replaced = if gmail {
                None
            } else {
                c.replace(m.uid, &wire, raw, &flags, received)
                    .unwrap_or(None)
            };
            let heard = match &replaced {
                Some(heard) => heard.clone(),
                None => c.append_dated(&wire, raw, &flags, received)?,
            };
            let mut uid = crate::sync::transport::append_uid(&heard)
                .filter(|(v, _)| *v == selected.validity)
                .map(|(_, uid)| uid);
            if uid.is_none() {
                uid = match find_copy(c, m, raw, floor) {
                    // Put in its place already: listed with the next check.
                    Err(_) if replaced.is_some() => None,
                    found => found?,
                };
            }
            if replaced.is_none() {
                // The server kept the original instead (Gmail keeps one
                // copy of a message it already has): nothing is removed.
                let new = uid.with_context(|| t!("manage-detach-copy-not-found"))?;
                ensure!(
                    new != m.uid,
                    t!("manage-detach-the-server-kept-the-original-message")
                );
                if gmail {
                    ensure!(
                        crate::sync::mime::stored::same(raw, &fetch_whole(c, new)?),
                        t!("manage-detach-the-server-kept-the-original-message")
                    );
                    // Its labels, which APPEND doesn't carry.
                    gmail_labels(c, new, m.labels())
                        .context(t!("manage-detach-the-copy-is-left-beside"))?;
                } else {
                    c.erase(&[m.uid])
                        .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
                }
            }
            Ok((selected.validity, uid, gmail))
        })?;
        if gmail {
            let uid = uid.with_context(|| t!("manage-detach-copy-not-found"))?;
            self.extend_layout(a, &m.mailbox(), validity, std::iter::once(uid), &[]);
            let id = format!("{}:{}:{validity}:{uid}", a.id, m.remote_folder);
            let mut row = self.rewritten_row(a, m, raw, &id, uid)?;
            // A new message to Gmail, with a new id it gives at the next check.
            row.gmail_id = 0;
            self.save_rewritten(&row, raw)?;
            drop(operation);
            self.change_many(a, std::slice::from_ref(m), Change::Move(Folder::Trash))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            return Ok(Some(id));
        }
        self.extend_layout(a, &m.mailbox(), validity, uid.into_iter(), &[m.uid]);
        self.store.commit_changes(std::slice::from_ref(m), true)?;
        let Some(uid) = uid else {
            // Listed with the mailbox's next check.
            return Ok(None);
        };
        let id = format!("{}:{}:{validity}:{uid}", a.id, m.remote_folder);
        let row = self.rewritten_row(a, m, raw, &id, uid)?;
        self.save_rewritten(&row, raw)?;
        Ok(Some(id))
    }
}

/// Whether an original replaced at `a`'s service goes to its Trash: all
/// but IMAP's, which goes in one step with the copy or once that's there.
fn to_trash(a: &Account) -> bool {
    a.provider != Provider::Pop3 && (!a.imap() || a.provider == Provider::Gmail)
}

/// Whether `a`'s service makes a message given to it anew, rather than keep
/// its source: what's copied there may lack some of it, so an original is
/// never deleted for good after.
pub(super) fn makes_anew(a: &Account) -> bool {
    a.graph() || a.ews() || a.tuta() || a.provider == Provider::Proton
}

/// The copy `raw` of `m` the server was given without saying where it is:
/// a message past `floor` that holds what it does.
fn find_copy(c: &mut Connection, m: &Mail, raw: &[u8], floor: u32) -> Result<Option<u32>> {
    /// How many that came since are read.
    const LOOKED_AT: usize = 5;
    let mut query = format!("UID {}:*", floor.saturating_add(1));
    if !m.message_id.trim().is_empty() {
        query.push_str(" HEADER Message-ID ");
        query.push_str(&crate::sync::transport::quote(m.message_id.trim())?);
    }
    let mut newer: Vec<u32> = c
        .uid_search(&query)?
        .into_iter()
        // "n:*" names the last message, however low its UID.
        .filter(|uid| *uid > floor)
        .collect();
    newer.sort_unstable_by_key(|uid| std::cmp::Reverse(*uid));
    for uid in newer.into_iter().take(LOOKED_AT) {
        if crate::sync::mime::stored::same(raw, &fetch_whole(c, uid)?) {
            return Ok(Some(uid));
        }
    }
    Ok(None)
}

/// The source of message `uid` of the selected mailbox.
fn fetch_whole(c: &mut Connection, uid: u32) -> Result<Vec<u8>> {
    let fetched = c.session.uid_fetch(uid.to_string(), "(UID BODY.PEEK[])")?;
    let found = fetched
        .iter()
        .filter(|f| f.uid == Some(uid))
        .find_map(|f| f.body())
        .with_context(|| t!("manage-detach-copy-not-found"))?;
    Ok(found.to_vec())
}

/// Whether a message's attachments are sealed inside encryption: OpenPGP
/// or S/MIME encrypted, or Pinal Mail's own encryption.
fn sealed(a: &Account, raw: &[u8]) -> bool {
    crate::manage::crypto::encrypted_part(raw).is_some()
        || crate::manage::crypto::sender_encrypted(raw)
        || (a.service == Service::Pinal && crate::manage::crypto::is_encrypted(raw))
}

/// Puts Gmail labels (as the cache names them) on the selected mailbox's
/// message `uid`.
fn gmail_labels(c: &mut Connection, uid: u32, labels: &[impl AsRef<str>]) -> Result<()> {
    let quoted: Vec<String> = labels
        .iter()
        .map(|l| crate::sync::transport::gmail_label(l.as_ref()))
        .collect::<Result<_>>()?;
    if !quoted.is_empty() {
        c.session.run_command_and_check_ok(format!(
            "UID STORE {uid} +X-GM-LABELS ({})",
            quoted.join(" ")
        ))?;
    }
    Ok(())
}
