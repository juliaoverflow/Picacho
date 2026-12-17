//! Tuta's own ways of sending (`sync/tuta/sending.rs`): a scheduled
//! message handed to Tuta, which holds it in its Scheduled folder and sends
//! it then; Undo through Tuta holding a message briefly; password-protected
//! mail to recipients without Tuta keys; and opening such a message sent to
//! one of the person's other addresses from its link.
use super::*;
use crate::sync::tuta::sending::{self, SendHow, Sent};

/// The name Tuta's Scheduled folder is listed by here, as Proton's is.
pub(super) const SCHEDULED: &str = "Scheduled";

/// How `d` goes through Tuta: at `hold_until` (Tuta holds it), else held
/// for an undo where the composer asked for one; with its password for
/// recipients without Tuta keys (the one kept while it waited to be sent
/// later, where the draft was read back without it), else their
/// contacts' where the account uses those.
pub(super) fn send_how(d: &Draft, hold_until: Option<i64>, contact_passwords: bool) -> SendHow {
    let password = match d.message_password.get() {
        Some(p) => Some(p.to_owned()),
        None => super::proton_extras::kept_message_password(&d.id)
            .get()
            .map(str::to_owned),
    };
    SendHow {
        send_at: hold_until,
        allow_undo: d.server_undo > 0 && hold_until.is_none(),
        password: password.map(zeroize::Zeroizing::new),
        contact_passwords,
    }
}

/// The most messages Tuta holds for an undo that are remembered here,
/// newest kept.
const MAX_HELD: usize = 64;

/// A message Tuta holds for an undo, by the draft it was sent from.
#[derive(Clone, Debug, PartialEq)]
struct Held {
    draft: String,
    account: String,
    sent: Sent,
}

/// In memory: an undo is only offered while the window that sent it is
/// open, and only for `sending::UNDO_SECONDS`.
static HELD: std::sync::LazyLock<Mutex<Vec<Held>>> =
    std::sync::LazyLock::new(|| Mutex::new(Vec::new()));

fn note_held(draft: &str, account: &str, sent: Sent) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    held.retain(|h| h.draft != draft);
    held.push(Held {
        draft: draft.to_owned(),
        account: account.to_owned(),
        sent,
    });
    if held.len() > MAX_HELD {
        let extra = held.len() - MAX_HELD;
        held.drain(..extra);
    }
}
/// Whether Tuta holds the message sent from `draft` for an undo.
pub fn held(draft: &str) -> bool {
    HELD.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|h| h.draft == draft)
}
fn held_from(draft: &str) -> Option<Held> {
    HELD.lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .find(|h| h.draft == draft)
        .cloned()
}
fn forget_held(draft: &str) {
    HELD.lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|h| h.draft != draft);
}

impl Backend {
    /// Sends a finished message through Tuta as `how` says. A message Tuta
    /// holds for an undo is noted by `draft` for taking back (`held`). With
    /// a time, a plan without scheduled mail leaves it scheduled here
    /// (`NoServerHold`): nothing was sent.
    pub(super) fn send_tuta_with(
        &self,
        a: &Account,
        from: &str,
        to: &[String],
        raw: &[u8],
        how: &SendHow,
        draft: &str,
    ) -> Result<()> {
        ensure!(
            !to.is_empty(),
            t!("manage-proton-add-at-least-one-recipient")
        );
        let chosen = message_id_of(raw);
        let wanted = crate::manage::patch_series::sent_id_wanted(&chosen);
        self.with_tuta(a, |s| {
            if how.send_at.is_some() && !s.schedules_mail()? {
                return Err(crate::sync::smtp::NoServerHold.into());
            }
            let sent = s.send_with(from, to, raw, how)?;
            if how.allow_undo && sent.send_job.is_some() && !draft.is_empty() {
                note_held(draft, &a.id, sent.clone());
            }
            if !draft.is_empty() {
                super::proton_extras::forget_message_password(draft);
            }
            // Tuta writes its own Message-ID; a patch series answers its
            // first message by it. Sent already: not knowing isn't a failure.
            if wanted && let Ok(id) = s.sent_message_id(&sent.mail) {
                crate::manage::patch_series::note_sent_id(&chosen, &id);
            }
            Ok(())
        })
    }
    /// Takes back the message Tuta holds that was sent from `draft` (Undo):
    /// it is that draft again. Tuta's own copy, back in its Drafts, goes,
    /// so it isn't there twice.
    pub fn tuta_undo_send(&self, draft: &str) -> Result<()> {
        let held = held_from(draft).with_context(|| t!("sync-tuta-too-late-to-take-back"))?;
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == held.account && a.tuta())
            .with_context(|| t!("sync-tuta-too-late-to-take-back"))?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(&a, |s| {
            s.unschedule(&held.sent.mail, held.sent.send_job.as_ref())?;
            let _ = s.delete(std::slice::from_ref(&held.sent.mail));
            Ok(())
        })?;
        forget_held(draft);
        let _ = self
            .store
            .delete_ids(&a.id, &[super::tuta::row_id(&a, &held.sent.mail)]);
        Ok(())
    }
    /// Takes back the message Proton or Tuta holds for an undo that was
    /// sent from `draft`: it is that draft again.
    pub fn undo_held_send(&self, draft: &str) -> Result<()> {
        if held(draft) {
            self.tuta_undo_send(draft)
        } else {
            self.proton_undo_send(draft).map(drop)
        }
    }
    /// Takes back a message Tuta holds in its Scheduled folder, as a row
    /// of the list: it is a draft again, in Drafts.
    pub fn tuta_cancel_scheduled(&self, a: &Account, m: &Mail) -> Result<()> {
        let id = super::tuta::tuta_id(a, m)
            .with_context(|| t!("manage-tuta-this-message-isnt-from-tuta"))?;
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.with_tuta(a, |s| {
                // Sent meanwhile: it isn't scheduled any more.
                ensure!(s.is_scheduled(&id)?, t!("sync-tuta-too-late-to-take-back"));
                s.unschedule(&id, None)
            })?;
        }
        // Its row leaves Scheduled; Drafts brings it back.
        let _ = self.store.delete_ids(&a.id, std::slice::from_ref(&m.id));
        let _ = self.sync_drafts(a);
        Ok(())
    }
    /// Opens a password-protected message sent through Tuta to one of the
    /// person's addresses (its link, the password they were given, and
    /// when the message with the link came): as MIME, kept in memory.
    pub fn open_tuta_external(link: &str, password: &str, near: i64) -> Result<Vec<u8>> {
        let raw = sending::open_external(link, password, near)?;
        ensure!(
            raw.len() <= large::MAX_DOWNLOAD,
            t!("manage-proton-message-exceeds-the-download-limit")
        );
        Ok(raw)
    }
    /// Answers that message (its link, the password, when the message
    /// with the link came) with `text` and the files at `files`, from the
    /// outside recipient's mailbox at Tuta, to its sender.
    pub fn reply_tuta_external(
        link: &str,
        password: &str,
        near: i64,
        text: &str,
        files: &[std::path::PathBuf],
    ) -> Result<()> {
        let files = super::reply_files::read_reply_files(files)?;
        sending::reply_external(link, password, near, text, &files)
    }
}

/// Whether a row is a message Tuta holds in its Scheduled folder.
pub fn is_scheduled_row(a: &Account, m: &Mail) -> bool {
    a.tuta() && m.folder == Folder::Other && &*m.remote_folder == SCHEDULED
}

#[cfg(test)]
#[path = "tuta_send_tests.rs"]
mod tests;
