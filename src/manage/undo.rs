//! Undo for moves: messages a move (archive, trash, spam, a folder) took
//! out of their mailbox go back where each one was.
//!
//! Proton and JMAP keep a message's id wherever it is, so the move is made
//! again the other way. IMAP gives a moved message a new UID (and so a new
//! id) in its new mailbox, so it is found there by its Message-ID, as
//! snoozing does, and moved back. A message without a Message-ID, or no
//! longer where the move put it, stays where it is.
//!
//! Gmail's All Mail holds every message under all its labels: archived
//! mail is copied back to where it was (giving back that label) rather than
//! moved out of All Mail, which at Gmail would put it in the trash.
use super::*;

/// One message as it was before a move, and where the move put it.
#[derive(Clone, Debug)]
pub struct Moved {
    pub before: Mail,
    pub change: Change,
    /// It was pinned on this computer (`manage::pins`) where it was: moved
    /// back, it is pinned there again, as a pin its server kept
    /// (`before.pinned()`) is.
    pub pinned_here: bool,
}

impl Backend {
    /// Puts back messages a move took out of their mailboxes. Returns how
    /// many went back.
    pub fn undo_move(&self, a: &Account, moved: &[Moved]) -> Result<usize> {
        self.undo_moves_which(a, moved).map(|back| back.len())
    }

    /// `undo_move`, returning which went back: each one's id as it was
    /// before the move (`Moved::before`). Those already back where they
    /// were, without a Message-ID to find them by, or no longer where the
    /// move put them, aren't among them.
    pub fn undo_moves_which(&self, a: &Account, moved: &[Moved]) -> Result<Vec<String>> {
        ensure!(
            moved
                .iter()
                .all(|m| m.before.account == a.id && m.change.moves()),
            t!("manage-undo-only-moves-of-this-accounts-mail")
        );
        if moved.is_empty() {
            return Ok(Vec::new());
        }
        if a.provider == Provider::Pop3 {
            // Moves are only on this computer: put the rows back as they were.
            let before: Vec<Mail> = moved.iter().map(|m| m.before.clone()).collect();
            self.store.commit_changes(&before, false)?;
            let pinned: Vec<Mail> = moved
                .iter()
                .filter(|m| m.pinned_here)
                .map(|m| m.before.clone())
                .collect();
            self.store.set_local_pins(&pinned, true)?;
            return Ok(before.into_iter().map(|m| m.id).collect());
        }
        if matches!(
            a.provider,
            Provider::Proton | Provider::Jmap | Provider::Ews | Provider::Tuta
        ) || a.native_api()
            || a.zero_access()
        {
            return self.undo_by_id(a, moved);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            self.replay_offline(c, a)?;
            let names = c.names(false)?.to_vec();
            let gmail = c.extensions()?.gmail;
            let all_mail = gmail
                .then(|| resolve_in(&names, a.provider, Folder::Archive).ok())
                .flatten();
            let mut back = Vec::new();
            let objectid = c.extensions()?.objectid;
            for m in moved {
                let id = m.before.message_id.trim();
                // The message itself where the server names it (OBJECTID's
                // EMAILID, which a move keeps, RFC 8474 §5.1), else any
                // copy with its Message-ID.
                let email_id = objectid
                    .then(|| crate::sync::transport::email_id_criterion(m.before.email_id()))
                    .flatten();
                if id.is_empty() && email_id.is_none() {
                    continue;
                }
                let target = match &m.change {
                    // Archived into a folder by date, where the account files so.
                    Change::Move(Folder::Archive) => {
                        match self.dated_archive_target(a, &names, &m.before, gmail) {
                            Some(dated) => dated,
                            None => resolve_in(&names, a.provider, Folder::Archive)?,
                        }
                    }
                    Change::Move(folder) => resolve_in(&names, a.provider, *folder)?,
                    Change::MoveTo(name) => name.clone(),
                    _ => continue,
                };
                let home = m.before.remote_folder.clone();
                if home == target {
                    continue;
                }
                let selected = c.select(&target)?;
                // Another account's folder may give the same id to another
                // message.
                let email_id = email_id.filter(|_| !c.session.ids_are_anothers());
                if id.is_empty() && email_id.is_none() {
                    continue;
                }
                let criteria = match email_id {
                    Some(criteria) => criteria,
                    None => format!("HEADER Message-ID {}", quote(id)?),
                };
                let uids: Vec<u32> = c.uid_search(&criteria)?.into_iter().collect();
                if uids.is_empty() {
                    continue;
                }
                let set = uid_ranges(&uids);
                let wire = c.mailbox(&home)?;
                if all_mail.as_ref() == Some(&target) {
                    // Gmail: the label back; All Mail keeps it as it always does.
                    c.session
                        .run_command_and_check_ok(format!("UID COPY {set} {wire}"))?;
                    back.push(m.before.id.clone());
                    continue;
                }
                // COPY alone (above) leaves the mailbox as it is; moving
                // out of it changes it.
                c.require_writable(t!("manage-undo-move-messages-back"))?;
                // Where it went back to (UIDPLUS's COPYUID), to pin it
                // there again.
                let heard = if c.extensions()?.moves {
                    c.heard(&format!("UID MOVE {set} {wire}"))?
                } else {
                    c.can_erase(&uids)?;
                    let heard = c.heard(&format!("UID COPY {set} {wire}"))?;
                    c.erase(&uids)?;
                    heard
                };
                let back_at = (m.before.pinned() || m.pinned_here)
                    .then(|| crate::sync::transport::copy_uids(&heard))
                    .flatten();
                // The copies in the mailbox it went to are gone from there.
                let prefix = format!("{}:{target}:{}:", a.id, selected.validity);
                let gone: Vec<String> = uids.iter().map(|u| format!("{prefix}{u}")).collect();
                self.store.delete_ids(&a.id, &gone)?;
                let to = match &m.change {
                    Change::Move(folder)
                        if resolve_in(&names, a.provider, *folder).ok().as_ref()
                            == Some(&target) =>
                    {
                        Mailbox::Standard(*folder)
                    }
                    _ => Mailbox::Remote(target.clone()),
                };
                self.extend_layout(a, &to, selected.validity, std::iter::empty(), &uids);
                if let Some(mut state) = self.store.mailbox_state(&a.id, &target)?
                    && state.validity == selected.validity
                {
                    state.exists = state.exists.saturating_sub(uids.len() as u32);
                    self.store
                        .save_mailbox_state(&a.id, &target, Some(&state))?;
                }
                if let Some((validity, pairs)) = back_at {
                    self.repin_moved_back(c, a, m, &home, validity, &pairs)?;
                }
                back.push(m.before.id.clone());
            }
            Ok(back)
        })
    }

    /// Pins `m` again in `home`, where its move was undone, under the UIDs
    /// it has there now (`pairs`: old UID, new UID; COPYUID) in `home`'s
    /// generation `validity`: by `$Pinned` where the mailbox keeps it, else
    /// on this computer.
    fn repin_moved_back(
        &self,
        c: &mut Connection,
        a: &Account,
        m: &Moved,
        home: &str,
        validity: u32,
        pairs: &[(u32, u32)],
    ) -> Result<()> {
        let new: Vec<u32> = pairs.iter().map(|(_, new)| *new).collect();
        if new.is_empty() {
            return Ok(());
        }
        let selected = c.select(home)?;
        if selected.validity != validity {
            return Ok(());
        }
        let keeps =
            selected.keeps(PINNED_KEYWORD) && !selected.read_only && c.has_rights(home, "w")?;
        if m.before.pinned() && keeps {
            // Its next listing shows it pinned; failing that, it's unpinned.
            let _ = c.session.uid_store(
                uid_ranges(&new),
                format!("+FLAGS.SILENT ({})", PINNED_KEYWORD),
            );
        } else {
            let rows: Vec<Mail> = new
                .iter()
                .map(|uid| {
                    let mut row = m.before.clone();
                    row.uid = *uid;
                    row.id = format!("{}:{home}:{validity}:{uid}", a.id);
                    row
                })
                .collect();
            self.store.set_local_pins(&rows, true)?;
        }
        Ok(())
    }

    /// Proton and JMAP: each message keeps its id, so it moves back by it,
    /// to the folder it was in.
    fn undo_by_id(&self, a: &Account, moved: &[Moved]) -> Result<Vec<String>> {
        let mut back = Vec::new();
        for m in moved {
            let home = if m.before.folder == Folder::Other {
                Change::MoveTo(m.before.remote_folder.to_string())
            } else {
                Change::Move(m.before.folder)
            };
            let mut now = if a.ews() {
                // An Exchange item's id changed as it moved.
                self.ews_current(a, &m.before)
            } else {
                self.store
                    .message(&m.before.id)?
                    .unwrap_or_else(|| m.before.clone())
            };
            if home.moved_already(&now) {
                continue;
            }
            // Where the move put it, if the cache hasn't caught up (an
            // archive filed by date is where the cache says, not in the
            // Archive folder).
            if now.folder == m.before.folder && now.remote_folder == m.before.remote_folder {
                m.change.apply(&mut now);
            }
            // Exactly where it was: an archive undone from elsewhere goes
            // back to the Archive folder itself, not to one by date.
            self.change_many_now(a, &[now], home)?;
            back.push(m.before.id.clone());
            // Pinned there again, as it was.
            if m.before.pinned() || m.pinned_here {
                let current = if a.ews() {
                    self.ews_current(a, &m.before)
                } else {
                    self.store
                        .message(&m.before.id)?
                        .unwrap_or_else(|| m.before.clone())
                };
                if m.before.pinned() && crate::manage::pins::server_keeps(a) {
                    self.change_many_now(a, std::slice::from_ref(&current), Change::Pin(true))?;
                } else {
                    self.store
                        .set_local_pins(std::slice::from_ref(&current), true)?;
                }
            }
        }
        Ok(back)
    }
}
