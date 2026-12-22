//! What a list shows of messages decrypted here (`Backend::readable`): put
//! back on rows read from the cache, which has only what their envelopes
//! say.
use super::*;
use crate::manage::security_label::{self, SecurityLabel};

impl Mail {
    /// Shows what decrypting it as `r` told, but for its text.
    pub(super) fn show_decrypted(&mut self, r: &Mail) {
        self.subject = r.subject.clone();
        self.reply_to = r.reply_to.clone();
        self.snippet = r.snippet.clone();
        self.set_attachments(r.attachments().to_vec());
        self.has_attachments = r.has_attachments;
        self.take_sender_fields(r);
    }
    /// Keeps of Author, SIO-Label and Message-Context only `outer`, what its
    /// envelope says (`outer_sender_fields`).
    pub(super) fn keep_outer_sender_fields(&mut self, outer: Mail) {
        self.set_authors(outer.authors().to_vec());
        self.set_security_label(outer.security_label().cloned());
        self.set_context(outer.context());
    }
}

/// Those three as `raw`'s own header section says them.
pub(super) fn outer_sender_fields(raw: &[u8]) -> Mail {
    let mut said = Mail::default();
    if let Ok((headers, _)) = mailparse::parse_headers(raw) {
        crate::sync::mime::sender_fields::set_from(&mut said, &headers);
    }
    said
}

/// What `Backend::readable` keeps of a decrypted message past the latest
/// `READABLE_BODIES`: what lists show of it (`with_readable_previews`,
/// `real_subject`) and whose and where it is, not its text nor the rest of
/// its headers. Kept as long as the message is (an encrypted mailbox read
/// through over a long session adds one for each).
pub(super) fn readable_preview(m: &mut Mail) -> Mail {
    let mut kept = Mail {
        id: std::mem::take(&mut m.id),
        account: std::mem::take(&mut m.account),
        remote_folder: std::mem::take(&mut m.remote_folder),
        subject: std::mem::take(&mut m.subject),
        reply_to: std::mem::take(&mut m.reply_to),
        snippet: std::mem::take(&mut m.snippet),
        has_attachments: m.has_attachments,
        ..Mail::default()
    };
    kept.set_attachments(m.attachments().to_vec());
    kept.take_sender_fields(m);
    kept
}

impl Backend {
    /// The security label `m` really has: as decrypted here, where it was,
    /// else as listed.
    fn real_security_label(&self, m: &Mail) -> Option<SecurityLabel> {
        self.readable
            .lock()
            .unwrap()
            .get(&m.id)
            .and_then(|r| r.security_label())
            .or(m.security_label())
            .cloned()
    }
    /// Starts `d`, which answers or forwards `m`, with `m`'s security label
    /// where the organization offers it (`security_label::start_answer`).
    pub fn label_answer(&self, d: &mut Draft, m: &Mail) {
        security_label::start_answer(
            d,
            self.real_security_label(m).as_ref(),
            &crate::manage::policy::current().security_labels,
        );
    }
    /// As `label_answer`, for a forward sent without a composer: no one is
    /// there to see that the original's label isn't offered, so it stays.
    pub(super) fn label_forward(&self, d: &mut Draft, m: &Mail) {
        self.label_answer(d, m);
        security_label::keep_original(d);
    }
}

#[cfg(test)]
#[path = "decrypted_rows_tests.rs"]
mod tests;
