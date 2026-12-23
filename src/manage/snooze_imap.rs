//! Snoozing on IMAP servers that do it themselves (SNOOZE,
//! draft-ietf-extra-email-snooze §3): `UID SNOOZE` takes messages to the
//! mailbox marked `\Snoozed` with the time they come back, and the server
//! brings them back even while Picacho isn't running. Such a server refuses
//! ordinary moves into that mailbox, but takes them out of it, so ending a
//! snooze is a move as it is elsewhere.
use super::*;
use crate::manage::keywords::attributes::SNOOZED as SNOOZED_ATTRIBUTE;

/// How long past its time the server is given to bring a message back,
/// before Picacho does (SNOOZE turned off at the server since, say).
const LATE: i64 = 10 * 60;

/// What the server took.
#[derive(Default)]
pub(super) struct Taken {
    /// Its `\Snoozed` mailbox.
    pub(super) folder: String,
    /// The messages' ids, as they were before.
    pub(super) ids: HashSet<String>,
}

/// The arguments after the message set: the time, `\Seen` taken off then,
/// and the inbox to come back to.
fn arguments(until: i64, inbox: &str) -> Result<String> {
    let when = chrono::DateTime::from_timestamp(until, 0)
        .with_context(|| t!("manage-snooze-choose-a-time-in-the-future"))?
        .format("%d-%b-%Y %H:%M:%S +0000");
    Ok(format!("\"{when}\" -FLAGS (\\Seen) {inbox}"))
}

impl Backend {
    /// Has the server snooze `current` until `until`; also those in its
    /// `\Snoozed` mailbox already, which take the new time. Without SNOOZE
    /// it takes none. Those it refuses are left out, for an ordinary move,
    /// unless they're in that mailbox already: they'd keep their old time.
    /// `taken` has what was done also after an error.
    pub(super) fn snooze_by_server(
        &self,
        c: &mut Connection,
        a: &Account,
        current: &[Mail],
        until: i64,
        taken: &mut Taken,
    ) -> Result<()> {
        if !c.extensions()?.snooze {
            return Ok(());
        }
        let mut marked = self.server_snooze_folder(c)?;
        let inbox = c.mailbox("INBOX")?;
        let arguments = arguments(until, &inbox)?;
        for group in same_mailbox(current) {
            let first = group[0];
            let source = first.remote_folder.to_string();
            let validity = generation(first)?;
            let (selected, group) = c.all_here(&group)?;
            c.require_writable(t!("manage-backend-move-messages-out"))?;
            c.require_rights(&source, "te", t!("manage-backend-remove-messages"))?;
            let uids: Vec<u32> = group.iter().map(|m| m.uid).collect();
            let batch = c.batch(200, false);
            for chunk in uids.chunks(batch) {
                let here: Vec<Mail> = group
                    .iter()
                    .filter(|m| chunk.contains(&m.uid))
                    .cloned()
                    .collect();
                // A pin stays with its folder, as with a move.
                let pinned: Vec<u32> = here.iter().filter(|m| m.pinned()).map(|m| m.uid).collect();
                if !pinned.is_empty() && selected.keeps(PINNED_KEYWORD) {
                    optional(
                        c.session
                            .uid_store(
                                uid_set(&pinned),
                                format!("-FLAGS.SILENT ({PINNED_KEYWORD})"),
                            )
                            .map(|_| ()),
                    )?;
                }
                let heard = match c.heard(&format!("UID SNOOZE {} {arguments}", uid_set(chunk))) {
                    Ok(heard) => heard,
                    Err(e) => {
                        let e = anyhow::Error::from(e);
                        if crate::sync::transport::refused(&e) && marked.as_ref() != Some(&source) {
                            return Ok(());
                        }
                        return Err(e);
                    }
                };
                if marked.is_none() {
                    // Made by the server for this.
                    marked = marked_folder(c.names(true)?, SNOOZED_ATTRIBUTE);
                }
                let folder = marked.clone().unwrap_or_else(|| FOLDER.to_owned());
                if source != folder
                    && let Some(mut state) = self.store.mailbox_state(&a.id, &source)?
                    && state.validity == validity
                {
                    state.exists = state.exists.saturating_sub(chunk.len() as u32);
                    self.store
                        .save_mailbox_state(&a.id, &source, Some(&state))?;
                }
                let before: Vec<Mail> = here.iter().cloned().map(as_cached).collect();
                let left: Vec<u32> = before.iter().map(|m| m.uid).collect();
                self.extend_layout(a, &first.mailbox(), validity, std::iter::empty(), &left);
                let change = Change::MoveTo(folder.clone());
                self.commit_change(&before, change.clone(), true)?;
                if let Some((validity, pairs)) = crate::sync::transport::copy_uids(&heard) {
                    self.place_moved(a, &here, &change, &folder, validity, &pairs)?;
                }
                taken.ids.extend(before.into_iter().map(|m| m.id));
                taken.folder = folder;
            }
        }
        if !taken.ids.is_empty() {
            let folders = custom_folders(c.names(false)?);
            self.store.save_folders(&a.id, &folders)?;
        }
        Ok(())
    }

    /// The server's `\Snoozed` mailbox. Where it has none, Picacho/Snoozed
    /// is made as one if the server can mark it (RFC 6154) and there's none
    /// of that name; otherwise `None`: it may make its own when asked to
    /// snooze.
    fn server_snooze_folder(&self, c: &mut Connection) -> Result<Option<String>> {
        let names = c.names(true)?.to_vec();
        if let Some(found) = marked_folder(&names, SNOOZED_ATTRIBUTE) {
            return Ok(Some(found));
        }
        if !c.extensions()?.create_special_use {
            return Ok(None);
        }
        let prefix = c.namespace()?.unwrap_or_default();
        let delimiter = names.iter().find_map(|n| n.delimiter()).unwrap_or("/");
        let name = format!("{prefix}{PARENT}{delimiter}{FOLDER}");
        if names.iter().any(|n| n.name.eq_ignore_ascii_case(&name)) {
            return Ok(None);
        }
        let wire = c.mailbox(&name)?;
        optional(
            c.session
                .run_command_and_check_ok(format!("CREATE {wire} (USE (\\{SNOOZED_ATTRIBUTE}))")),
        )?;
        let found = marked_folder(c.names(true)?, SNOOZED_ATTRIBUTE);
        if let Some(name) = &found {
            subscribe(c, name)?;
        }
        Ok(found)
    }

    /// A message the server snoozed, its time come: whether it's back in
    /// the inbox, unread, or `None` while the server hasn't got to it.
    /// Long after its time it's moved back from here.
    pub(super) fn woken_by_server(
        &self,
        c: &mut Connection,
        account: &str,
        s: &Snoozed,
        there: bool,
    ) -> Result<Option<bool>> {
        let id = format!("HEADER Message-ID {}", quote(&s.message_id)?);
        if there {
            c.select(&s.folder)?;
            if !c.uid_search(&id)?.is_empty() {
                if chrono::Utc::now().timestamp() < s.until + LATE {
                    return Ok(None);
                }
                return self.wake(c, account, s).map(Some);
            }
        }
        c.select("INBOX")?;
        Ok(Some(!c.uid_search(&format!("UNSEEN {id}"))?.is_empty()))
    }

    /// Gives messages the server snoozed anew the times in `previous`
    /// again: an undone change of time.
    pub(super) fn snooze_by_server_again(&self, a: &Account, previous: &[Snoozed]) -> Result<()> {
        self.with_imap(a, |c| {
            if !c.extensions()?.snooze {
                return Ok(());
            }
            let inbox = c.mailbox("INBOX")?;
            for s in previous {
                c.select(&s.folder)?;
                let id = format!("HEADER Message-ID {}", quote(&s.message_id)?);
                let uids: Vec<u32> = c.uid_search(&id)?.into_iter().collect();
                if !uids.is_empty() {
                    let arguments = arguments(s.until, &inbox)?;
                    c.session.run_command_and_check_ok(format!(
                        "UID SNOOZE {} {arguments}",
                        uid_set(&uids)
                    ))?;
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "snooze_imap_tests.rs"]
mod tests;
