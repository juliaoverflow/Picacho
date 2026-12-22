//! What a message says of itself beside its text: when it loses its
//! validity (Expires, RFC 10080), its security label (SIO-Label, RFC 7444),
//! what kind of message it is (Message-Context, RFC 3458) and, to a mailing
//! list, who wrote it (Author, RFC 9057). A draft's copy keeps all but the
//! last, to be read back.
use super::raw_header;
use crate::manage::model::Draft;
use crate::manage::{author, message_context, security_label};
use lettre::message::{Mailbox, MessageBuilder, header};

pub(super) fn add(
    mut builder: MessageBuilder,
    d: &Draft,
    from: &Mailbox,
    draft: bool,
) -> MessageBuilder {
    if let Some(at) = d.expires_at.and_then(crate::manage::expiry::header_value) {
        builder = builder.raw_header(raw_header("Expires", at));
    }
    if let Some(label) = &d.security_label {
        builder = builder.raw_header(encoded(security_label::HEADER, label.header_value()));
    }
    if let Some(context) = message_context::of_draft(d).header_value() {
        builder = builder.raw_header(raw_header(message_context::HEADER, context.into()));
    }
    // Identical to From (RFC 9057 §3), never the mailbox behind an alias.
    if !draft && d.to_list && d.send_as.trim().is_empty() {
        let mut only = header::Headers::new();
        only.set(header::From::from(lettre::message::Mailboxes::from(
            from.clone(),
        )));
        let written = only.to_string();
        if let Some(value) = written.strip_prefix("From: ") {
            builder = builder.raw_header(encoded(author::HEADER, value.trim_end().to_owned()));
        }
    }
    builder
}

/// A field whose value is already folded, printable ASCII.
fn encoded(name: &'static str, value: String) -> header::HeaderValue {
    header::HeaderValue::dangerous_new_pre_encoded(
        header::HeaderName::new_from_ascii_str(name),
        value.clone(),
        value,
    )
}
