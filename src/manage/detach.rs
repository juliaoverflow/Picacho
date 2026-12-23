//! Delete Attachment and Detach Attachment: attachments taken out of mail
//! already received, to free room on the server and here. Detaching saves
//! each to a file first, and only once all are saved takes them out.
//!
//! The message is rewritten without them (`sync::mime::strip`: a short
//! note in each one's place) and the rewritten copy put where the original
//! was, with its marks, labels and date, before the original goes:
//!
//! - IMAP: REPLACE (RFC 8508) where the server has it, in one step; else
//!   APPEND, then the original removed (UID EXPUNGE). Gmail removes a
//!   message from a label's folder by taking the label off, so there the
//!   original goes to Trash and is deleted there, as Gmail deletes mail.
//! - JMAP: Email/import into the same mailboxes with the same keywords and
//!   arrival date, then Email/set destroy.
//! - Gmail's API, Microsoft Graph, Exchange (EWS), Proton and Tuta:
//!   imported into the same place with the same marks, then the original
//!   deleted. Tuta files an import on its own time: one it hasn't filed
//!   within its wait leaves the original where it was.
//! - POP3, and mail kept only here: the saved source rewritten in place;
//!   the server's copy, which POP3 can't change, is left as it was.
//!
//! What goes is what was chosen, by what it holds, and everything else is
//! read back from the new copy before it's used (`removal`,
//! `sync::mime::removal`): anything uncertain is refused.
//!
//! Nothing is removed until the new copy is there: a failure in between
//! leaves both, never neither. A server that answers an import with the
//! original itself (Gmail and JMAP keep one copy of a message they think
//! they already have) is caught, and the original kept.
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
}

/// Where detached attachments are saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DetachTo {
    /// One attachment, as this file.
    File(PathBuf),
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
        // Its start alone (the window asks this): encryption shows in the
        // headers. `remove_attachments` checks the whole source again.
        if let Ok(Some(head)) = self.store.raw_head(&m.id, HEAD)
            && sealed(a, &head)
        {
            return Some(t!("manage-detach-attachments-cant-be-removed-from-encrypted").into());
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
        let opened = plain != raw;
        drop(plain);

        let mut saved = Vec::new();
        let mut places = Vec::new();
        if let Some((to, publish)) = save {
            let names = found.iter().map(|x| x.attachment.name.as_str());
            for (x, path) in found.iter().zip(removal::paths(to, names)?) {
                self.attachment_to(a, &now, x.attachment.part, &path)
                    .and_then(|_| removal::on_disk(&path, &x.holds))
                    .map_err(|e| removal::not_saved(std::slice::from_ref(x), e))?;
                // Saved as any attachment saved is: marked as from the
                // internet.
                opened::mark_from_internet(&path);
                saved.push(path);
            }
            places = removal::published(&found, &saved, publish)?;
        }

        let picks = removal::picks(&found, places);
        let when = chrono::Local::now().fixed_offset();
        let stripped = crate::sync::mime::removal::remove(&raw, &picks, &when).map_err(|e| {
            // Opened to something else that isn't the same in the source.
            if opened { e.context(refused()) } else { e }
        })?;
        let rewritten = if a.provider == Provider::Pop3 {
            stripped.raw
        } else {
            crate::sync::mime::removal::for_a_server(stripped.raw)?
        };
        let freed = raw.len().saturating_sub(rewritten.len()) as u64;
        let id = self.replace_source(a, &row, &rewritten, &raw)?;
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
        })
    }

    /// Puts `raw` in the place of `m` (whose source was `original`), on its
    /// server and here. Returns the new copy's id where it is listed here.
    fn replace_source(
        &self,
        a: &Account,
        m: &Mail,
        raw: &[u8],
        original: &[u8],
    ) -> Result<Option<String>> {
        // POP3 and imported mail: only this computer's copy.
        if a.provider == Provider::Pop3 {
            let row = self.rewritten_row(a, m, raw, &m.id, m.uid)?;
            self.store.save_raw_with(&m.id, raw, Some(&row))?;
            return Ok(Some(m.id.clone()));
        }
        if a.imap() {
            return self.replace_imap(a, m, raw, original);
        }
        let lock = self.account_lock(&a.id);
        let operation = lock.lock().unwrap();
        let (id, restore) = if a.provider == Provider::Jmap {
            (jmap::row_id(a, &self.replace_jmap(a, m, raw)?), Vec::new())
        } else if a.gmail_api() {
            (
                gmail::row_id(a, &self.replace_gmail_api(a, m, raw, original)?),
                Vec::new(),
            )
        } else if a.graph() {
            (
                graph::row_id(a, &self.replace_graph(a, m, raw)?),
                Vec::new(),
            )
        } else if a.ews() {
            let m = self.ews_current(a, m);
            let id = ews::row_id(a, &self.replace_ews(a, &m, raw)?);
            // Exchange takes read or unread with the message; its flag after.
            (
                id,
                [Change::Star(true)]
                    .into_iter()
                    .filter(|_| m.starred)
                    .collect(),
            )
        } else if a.zero_access() {
            // Stored with its flags: nothing to restore.
            (
                zero_access::row_id(a, &self.replace_za(a, m, raw)?),
                Vec::new(),
            )
        } else if a.provider == Provider::Proton {
            let id = proton::row_id(a, &self.replace_proton(a, m, raw)?);
            // Proton imports mail read and unstarred: its marks after.
            let restore = [
                (m.unread, Change::Read(false)),
                (m.starred, Change::Star(true)),
            ]
            .into_iter()
            .filter_map(|(on, change)| on.then_some(change))
            .collect();
            (id, restore)
        } else if a.tuta() {
            let id = tuta::row_id(a, &self.replace_tuta(a, m, raw)?);
            // Tuta's labels aren't carried by an import: put back after.
            let restore = m
                .labels()
                .iter()
                .map(|l| Change::Label(l.to_string(), true))
                .collect();
            (id, restore)
        } else {
            bail!(t!(
                "manage-connection-this-isnt-available-for-accounts",
                service = a.service_label()
            ));
        };
        // Here: the original's row (and source) gone, the copy's saved.
        self.store.commit_changes(std::slice::from_ref(m), true)?;
        let row = self.rewritten_row(a, m, raw, &id, m.uid)?;
        self.save_rewritten(&row, raw)?;
        drop(operation);
        // Marks the import couldn't carry (`change_many` takes the lock).
        for change in restore {
            if let Err(e) = self.change_many(a, std::slice::from_ref(&row), change) {
                eprintln!("Picacho: a rewritten message's mark wasn't kept: {e:#}");
            }
        }
        Ok(Some(id))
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
    fn replace_imap(
        &self,
        a: &Account,
        m: &Mail,
        raw: &[u8],
        original: &[u8],
    ) -> Result<Option<String>> {
        use imap_types::flag::Flag;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let what = t!("manage-detach-remove-attachments");
        let (validity, uid) = self.with_imap(a, |c| {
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
            if uid.is_none() && !m.message_id.trim().is_empty() {
                // No APPENDUID: the newest copy with its Message-ID.
                let query = format!(
                    "UID {}:* HEADER Message-ID {}",
                    floor.saturating_add(1),
                    crate::sync::transport::quote(m.message_id.trim())?
                );
                uid = c
                    .uid_search(&query)
                    .ok()
                    .and_then(|found| found.into_iter().filter(|u| *u > floor).max());
            }
            if replaced.is_none() {
                // The server kept the original instead (Gmail keeps one
                // copy of a message it already has): nothing is removed,
                // and the copy goes another way.
                if uid == Some(m.uid) {
                    if !gmail {
                        bail!(t!("manage-detach-the-server-kept-the-original-message"));
                    }
                    return self.replace_gmail_imap_again(c, a, m, raw, original, &flags);
                }
                // Gmail's labels, which APPEND doesn't carry.
                if gmail && let Some(uid) = uid {
                    gmail_labels(c, uid, m.labels());
                }
                let erased = if gmail {
                    erase_gmail(c, a, m)
                } else {
                    c.erase(&[m.uid])
                };
                erased.context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            }
            Ok((selected.validity, uid))
        })?;
        self.extend_layout(a, &m.mailbox(), validity, uid.into_iter(), &[m.uid]);
        self.store.commit_changes(std::slice::from_ref(m), true)?;
        let Some(uid) = uid else {
            // Listed with the mailbox's next check.
            return Ok(None);
        };
        let id = format!("{}:{}:{validity}:{uid}", a.id, m.remote_folder);
        let mut row = self.rewritten_row(a, m, raw, &id, uid)?;
        // A new message to Gmail, with a new id it gives at the next check.
        row.gmail_id = 0;
        self.save_rewritten(&row, raw)?;
        Ok(Some(id))
    }

    /// Gmail kept the original rather than add the copy (it keeps one
    /// message per Message-ID): the original is deleted first, then the
    /// copy added; if that fails the original is added back as it was.
    /// Returns where the copy went, as `replace_imap`'s step does.
    fn replace_gmail_imap_again(
        &self,
        c: &mut Connection,
        a: &Account,
        m: &Mail,
        raw: &[u8],
        original: &[u8],
        flags: &[imap_types::flag::Flag<'_>],
    ) -> Result<(u32, Option<u32>)> {
        erase_gmail(c, a, m)?;
        let selected = c.select(&m.remote_folder)?;
        let wire = c.wire(&m.remote_folder);
        let received = (m.date > 0).then_some(m.date);
        match c.append_dated(&wire, raw, flags, received) {
            Ok(heard) => {
                let uid = crate::sync::transport::append_uid(&heard)
                    .filter(|(v, _)| *v == selected.validity)
                    .map(|(_, uid)| uid);
                if let Some(uid) = uid {
                    gmail_labels(c, uid, m.labels());
                }
                Ok((selected.validity, uid))
            }
            Err(e) => {
                let restored = c.append_dated(&wire, original, flags, received);
                let e = anyhow::Error::from(e);
                Err(match restored {
                    Ok(_) => e.context(t!("manage-detach-the-original-message-was-put-back")),
                    Err(_) => e.context(t!("manage-detach-the-original-couldnt-be-put-back")),
                })
            }
        }
    }

    /// `replace_source` over JMAP: the new message's id. Callers hold the
    /// account's lock.
    fn replace_jmap(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = jmap::jmap_id(a, m)
            .with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?
            .to_owned();
        self.with_jmap(a, |s| {
            let current = s
                .emails(std::slice::from_ref(&id))?
                .into_iter()
                .next()
                .with_context(|| t!("manage-large-message-no-longer-exists-on-the"))?;
            let mut mailboxes: Vec<String> = current
                .mailbox_ids
                .iter()
                .filter(|(_, on)| **on)
                .map(|(mailbox, _)| mailbox.clone())
                .collect();
            if mailboxes.is_empty() {
                let places = self.jmap_places(a, s, false)?;
                mailboxes.push(jmap::mailbox_id(&places, &m.mailbox())?);
            }
            mailboxes.sort();
            let mut keywords: Vec<&str> = current
                .keywords
                .iter()
                .filter(|(_, on)| **on)
                .map(|(k, _)| k.as_str())
                .collect();
            keywords.sort_unstable();
            let mailboxes: Vec<&str> = mailboxes.iter().map(String::as_str).collect();
            let new =
                s.import_received(raw, &mailboxes, &keywords, current.received_at.as_deref())?;
            ensure!(
                !new.is_empty() && new != id,
                t!("manage-detach-the-server-kept-the-original-message")
            );
            s.destroy(std::slice::from_ref(&id))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            Ok(new)
        })
    }

    /// `replace_source` through Gmail's API: the new message's id. Callers
    /// hold the account's lock.
    fn replace_gmail_api(
        &self,
        a: &Account,
        m: &Mail,
        raw: &[u8],
        original: &[u8],
    ) -> Result<String> {
        use crate::sync::gmail::label;
        let id = gmail::gmail_id(a, m)
            .with_context(|| t!("manage-detach-this-message-isnt-from-this-account"))?
            .to_owned();
        self.with_gmail(a, |s| {
            let labels = s.labels()?;
            // Where it is (Archive and All Mail are no label), its marks,
            // and the person's labels on it.
            let (place, _) = gmail::listing(&labels, &m.mailbox(), 0).unwrap_or_default();
            let mut on: Vec<String> = place.into_iter().filter(|l| l != label::STARRED).collect();
            if m.unread {
                on.push(label::UNREAD.into());
            }
            if m.starred {
                on.push(label::STARRED.into());
            }
            for name in m.labels() {
                if let Some(l) = labels
                    .iter()
                    .find(|l| !l.system && (l.name.eq_ignore_ascii_case(name) || &l.id == name))
                {
                    on.push(l.id.clone());
                }
            }
            on.sort();
            on.dedup();
            let on: Vec<&str> = on.iter().map(String::as_str).collect();
            let new = s.insert(raw, &on)?;
            ensure!(
                !new.is_empty(),
                t!("manage-detach-the-server-kept-the-original-message")
            );
            if new != id {
                s.delete(std::slice::from_ref(&id))
                    .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
                return Ok(new);
            }
            // Gmail kept the original: deleted first, then the copy added,
            // or the original put back if that fails.
            s.delete(std::slice::from_ref(&id))?;
            match s.insert(raw, &on) {
                Ok(new) if !new.is_empty() => Ok(new),
                failed => {
                    let e = failed.err().unwrap_or_else(|| {
                        anyhow::anyhow!(t!("manage-detach-the-server-kept-the-original-message"))
                    });
                    Err(match s.insert(original, &on) {
                        Ok(_) => e.context(t!("manage-detach-the-original-message-was-put-back")),
                        Err(_) => e.context(t!("manage-detach-the-original-couldnt-be-put-back")),
                    })
                }
            }
        })
    }

    /// `replace_source` through Microsoft Graph: the new message's id.
    /// Callers hold the account's lock.
    fn replace_graph(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = graph::graph_id(a, m)
            .with_context(|| t!("manage-detach-this-message-isnt-from-this-account"))?
            .to_owned();
        self.with_graph(a, |s| {
            let folders = s.folders()?;
            let folder = match graph::listing(&folders, &m.mailbox())? {
                graph::Listing::Folder(folder) => folder,
                graph::Listing::Everywhere(_) => {
                    bail!(t!("manage-proton-choose-one-of-the-accounts-folders"))
                }
            };
            let new = s.import(raw, &folder, !m.unread, m.starred)?;
            ensure!(
                !new.is_empty() && new != id,
                t!("manage-detach-the-server-kept-the-original-message")
            );
            s.delete(std::slice::from_ref(&id))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            Ok(new)
        })
    }

    /// `replace_source` through Exchange Web Services: the new message's
    /// id. Callers hold the account's lock.
    fn replace_ews(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = ews::ews_id(a, m)
            .with_context(|| t!("manage-detach-this-message-isnt-from-this-account"))?
            .to_owned();
        self.with_ews(a, |s| {
            let folder = ews::listing(&s.folders()?, &m.mailbox())?;
            let new = s.import(raw, &folder, !m.unread)?;
            ensure!(
                !new.is_empty() && new != id,
                t!("manage-detach-the-server-kept-the-original-message")
            );
            s.delete(std::slice::from_ref(&id))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            Ok(new)
        })
    }

    /// `replace_source` through Proton's API: the new message's id. Callers
    /// hold the account's lock.
    fn replace_proton(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = proton::proton_id(a, m)
            .with_context(|| t!("manage-proton-this-message-isnt-from-proton"))?
            .to_owned();
        self.with_proton(a, |s| {
            let label = proton::label_for(&s.folders(), &m.mailbox())?;
            let new = s.import(raw, &label, m.folder == Folder::Sent)?;
            ensure!(
                !new.is_empty() && new != id,
                t!("manage-detach-the-server-kept-the-original-message")
            );
            s.delete(std::slice::from_ref(&id))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            Ok(new)
        })
    }

    /// `replace_source` through Tuta's API: the new mail's id, imported
    /// read or unread and answered or forwarded as `m` is. Callers hold
    /// the account's lock.
    fn replace_tuta(
        &self,
        a: &Account,
        m: &Mail,
        raw: &[u8],
    ) -> Result<safe_email_bridge::ids::IdTuple> {
        let id = tuta::tuta_id(a, m)
            .with_context(|| t!("manage-detach-this-message-isnt-from-this-account"))?;
        self.with_tuta(a, |s| {
            let folder = tuta::folder_for(&s.folders(), &m.mailbox())?;
            let reply_type = u64::from(m.answered) | (u64::from(m.forwarded) << 1);
            let new = s
                .import_as(raw, &folder, m.folder == Folder::Sent, m.unread, reply_type)?
                // Not filed yet: deleting the original now could leave neither.
                .with_context(|| t!("manage-detach-tuta-copy-not-filed-yet"))?;
            ensure!(
                new != id,
                t!("manage-detach-the-server-kept-the-original-message")
            );
            s.delete(std::slice::from_ref(&id))
                .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
            Ok(new)
        })
    }
}

/// Whether a message's attachments are sealed inside encryption: OpenPGP
/// or S/MIME encrypted, or Pinal Mail's own encryption.
fn sealed(a: &Account, raw: &[u8]) -> bool {
    crate::manage::crypto::encrypted_part(raw).is_some()
        || crate::manage::crypto::sender_encrypted(raw)
        || (a.service == Service::Pinal && crate::manage::crypto::is_encrypted(raw))
}

/// Puts Gmail labels (as the cache names them) on the selected mailbox's
/// message `uid`; labels Gmail refuses are left off.
fn gmail_labels(c: &mut Connection, uid: u32, labels: &[impl AsRef<str>]) {
    let quoted: Vec<String> = labels
        .iter()
        .filter_map(|l| crate::sync::transport::gmail_label(l.as_ref()).ok())
        .collect();
    if quoted.is_empty() {
        return;
    }
    let _ = c.session.run_command_and_check_ok(format!(
        "UID STORE {uid} +X-GM-LABELS ({})",
        quoted.join(" ")
    ));
}

/// Deletes a Gmail message for good over IMAP: to Trash (Gmail takes
/// only a label off where it is), then removed there. Leaves Trash
/// selected. Where Gmail doesn't say its UID in Trash, it stays there,
/// which Gmail empties after 30 days.
fn erase_gmail(c: &mut Connection, a: &Account, m: &Mail) -> Result<()> {
    let trash = c.standard_folder(a.provider, Folder::Trash)?;
    c.select_for(m)?;
    if m.remote_folder == trash {
        return c.erase(&[m.uid]);
    }
    let target = c.mailbox(&trash)?;
    let heard = c.heard(&format!("UID MOVE {} {target}", m.uid))?;
    let in_trash = crate::sync::transport::copy_uids(&heard).and_then(|(_, pairs)| {
        pairs
            .iter()
            .find(|(old, _)| *old == m.uid)
            .map(|(_, new)| *new)
    });
    c.select(&trash)?;
    let in_trash = match in_trash {
        Some(uid) => Some(uid),
        None if m.gmail_id != 0 => c
            .uid_search(&format!("X-GM-MSGID {}", m.gmail_id))?
            .into_iter()
            .max(),
        None => None,
    };
    if let Some(uid) = in_trash {
        c.erase(&[uid])?;
    }
    Ok(())
}
