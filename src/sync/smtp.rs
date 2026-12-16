//! Build a MIME message and deliver it once. Acceptance is the send boundary.
use crate::manage::model::{Account, Draft};
use crate::sync::{sasl, wire::Wire};
use anyhow::{Context, Result, bail, ensure};
use lettre::message::{Attachment, Mailbox, Message, MultiPart, SinglePart, header};
use std::io::{BufRead, BufReader, Read, Write};
use std::time::Duration;

pub(crate) mod mtqp;
pub(crate) mod odmr;
pub(crate) mod pool;

/// Without a SIZE limit from the server, messages larger than this aren't
/// sent: most servers refuse them, often only after the upload.
pub(crate) const DEFAULT_LIMIT: usize = crate::sync::transport::MAX_MESSAGE;
/// Identifies a draft's copy on the server, so later versions replace it
/// and other devices running Picacho find the same draft.
pub(crate) const DRAFT_HEADER: &str = "X-Picacho-Draft";
/// Marks a draft written in Markdown, whose text part is its source.
pub(crate) const FORMAT_HEADER: &str = "X-Picacho-Format";
/// A draft's choices that the message itself doesn't show (read and
/// delivery receipts chosen for it, which of its headers are the sender's
/// own, the language its spelling is checked in), so another device opens
/// it as it was left.
pub(crate) const OPTIONS_HEADER: &str = "X-Picacho-Options";

/// A draft's `OPTIONS_HEADER`: `read-receipt=yes; delivery-receipt=no;
/// headers=X-A, X-B; spelling=en_GB`, only what was chosen.
fn draft_options(d: &Draft, headers: &[crate::manage::custom_headers::CustomHeader]) -> String {
    let yes = |on: bool| if on { "yes" } else { "no" };
    let mut parts = Vec::new();
    if let Some(on) = d.read_receipt {
        parts.push(format!("read-receipt={}", yes(on)));
    }
    if let Some(on) = d.delivery_receipt {
        parts.push(format!("delivery-receipt={}", yes(on)));
    }
    if !headers.is_empty() {
        let names: Vec<&str> = headers.iter().map(|h| h.name.as_str()).collect();
        parts.push(format!("headers={}", names.join(", ")));
    }
    // Only a language tag (letters, digits, `_`, `-`) goes in the header.
    if crate::manage::spelling::valid_tag(&d.spell_language) {
        parts.push(format!("spelling={}", d.spell_language));
    }
    // The recipient rules' state (`compose_rules::DraftRules`).
    if let Some(rules) = d.rules {
        parts.push(format!("rules={}", rules.to_option()));
    }
    parts.join("; ")
}

/// The recipient rules' state a draft's `OPTIONS_HEADER` keeps, if any.
pub(crate) fn read_draft_rules(value: &str) -> Option<crate::manage::compose_rules::DraftRules> {
    value
        .split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("rules"))
        .and_then(|(_, words)| crate::manage::compose_rules::DraftRules::from_option(words))
}

/// The spelling language a draft's `OPTIONS_HEADER` names, if one that
/// reads as a language tag; empty otherwise.
pub(crate) fn read_draft_spelling(value: &str) -> String {
    value
        .split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("spelling"))
        .map(|(_, tag)| tag.trim())
        .filter(|tag| crate::manage::spelling::valid_tag(tag))
        .unwrap_or_default()
        .to_owned()
}

/// What a draft's `OPTIONS_HEADER` says: its read and delivery receipt
/// choices and the names of its own headers. Anything else is ignored.
pub(crate) fn read_draft_options(value: &str) -> (Option<bool>, Option<bool>, Vec<String>) {
    let (mut read, mut delivery, mut names) = (None, None, Vec::new());
    for part in value.split(';') {
        let Some((key, v)) = part.split_once('=') else {
            continue;
        };
        let v = v.trim();
        let choice = match v.to_ascii_lowercase().as_str() {
            "yes" => Some(true),
            "no" => Some(false),
            _ => None,
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "read-receipt" => read = choice,
            "delivery-receipt" => delivery = choice,
            "headers" => {
                names = v
                    .split(',')
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .take(crate::manage::custom_headers::MAX_HEADERS)
                    .map(str::to_owned)
                    .collect()
            }
            _ => {}
        }
    }
    (read, delivery, names)
}

fn raw_header(name: &'static str, value: String) -> header::HeaderValue {
    header::HeaderValue::new(header::HeaderName::new_from_ascii_str(name), value)
}
/// One of the sender's own headers (checked by `custom_headers`): the
/// value is encoded (RFC 2047) and folded as lettre does for any header.
fn custom_header(h: &crate::manage::custom_headers::CustomHeader) -> Result<header::HeaderValue> {
    let name = header::HeaderName::new_from_ascii(h.name.clone())
        .map_err(|_| anyhow::anyhow!(t!("manage-custom-headers-name-invalid", name = h.name)))?;
    Ok(header::HeaderValue::new(name, h.value.clone()))
}
/// Whom a draft is from: one of the mailbox's other addresses (unless
/// sent as an alias), else the account, with the name to show; with the
/// draft's plus-addressing tag (`Draft::plus_tag`), as `you+tag@domain`.
fn sender<'a>(
    a: &'a Account,
    d: &Draft,
) -> Result<(Option<&'a crate::manage::model::Identity>, Mailbox)> {
    let (identity, mut from) = untagged_sender(a, d)?;
    // Not on a shared or another's mailbox (`subaddress::own_addresses`).
    if let Some(tag) = plus_tag(d)
        && !identity.is_some_and(|i| i.delegated())
    {
        let address = crate::manage::subaddress::tagged(from.email.as_ref(), tag)
            .with_context(|| t!("sync-smtp-the-plus-address-tag-isnt-valid", tag = tag))?;
        from.email = address
            .parse()
            .with_context(|| t!("sync-smtp-the-plus-address-tag-isnt-valid", tag = tag))?;
    }
    Ok((identity, from))
}
/// The plus-addressing tag From gets: the draft's, unless it is sent as an
/// alias (or routed to an address of the provider's), which is an address
/// of its own.
fn plus_tag(d: &Draft) -> Option<&str> {
    let tag = d.plus_tag.trim();
    (!tag.is_empty() && d.send_as.trim().is_empty() && d.from_address.trim().is_empty())
        .then_some(tag)
}
/// `sender` without the plus-addressing tag: the mailbox's own address,
/// which the envelope names (bounces come back to it, the server checks it
/// as the address signed in may send as, the keys that sign are its).
fn untagged_sender<'a>(
    a: &'a Account,
    d: &Draft,
) -> Result<(Option<&'a crate::manage::model::Identity>, Mailbox)> {
    // One of the mailbox's other addresses, unless sent as an alias.
    let identity = match d.identity.as_str() {
        "" => None,
        _ if !d.send_as.trim().is_empty() => None,
        id => Some(a.identity(id).with_context(|| {
            t!(
                "sync-smtp-the-address-this-message-is-from",
                email = a.email
            )
        })?),
    };
    // One of the account's own addresses at its provider, routed to as an
    // alias (a Proton address): From names it, and the provider sends it.
    if !d.from_address.trim().is_empty() {
        let name = Some(d.from_name.trim())
            .filter(|n| !n.is_empty())
            .map_or_else(|| a.name.clone(), str::to_owned);
        let from = Mailbox::new(
            Some(name),
            d.from_address
                .trim()
                .parse()
                .with_context(|| t!("sync-smtp-the-address-in-from-isnt-valid"))?,
        );
        return Ok((None, from));
    }
    let from = match identity {
        Some(i) => Mailbox::new(
            Some(if i.name.trim().is_empty() {
                a.name.clone()
            } else {
                i.name.trim().to_owned()
            }),
            i.email
                .trim()
                .parse()
                .with_context(|| t!("sync-smtp-the-address-in-from-isnt-valid"))?,
        ),
        None => Mailbox::new(Some(a.name.clone()), a.email.parse()?),
    };
    Ok((identity, from))
}
/// The message a draft makes, as sent (`draft: false`) or as saved in the
/// server's Drafts folder: then incomplete drafts are allowed, Bcc is kept,
/// and Picacho's own headers let it be found again.
pub(crate) fn build(a: &Account, d: &Draft, draft: bool) -> Result<Built> {
    build_to(a, d, draft, None, None)
}

/// Files from this size up aren't read into the message as it's built:
/// each is encoded straight from disk into the message's bytes as they
/// are made (`Built::formatted`), so nothing holds it read whole, or
/// encoded twice.
const DEFER_FROM: u64 = 256 * 1024;

/// A file left out of a built message until it's written (`DEFER_FROM`):
/// its part's body is `marker` until then.
struct Deferred {
    marker: String,
    path: std::path::PathBuf,
}

/// A message built from a draft (`build`): lettre's, with its large files
/// still on disk (`Deferred`).
pub(crate) struct Built {
    message: Message,
    deferred: Vec<Deferred>,
}

impl Built {
    pub(crate) fn envelope(&self) -> &lettre::address::Envelope {
        self.message.envelope()
    }
    #[cfg(test)]
    pub(crate) fn headers(&self) -> &header::Headers {
        self.message.headers()
    }
    /// The message's bytes, its large files encoded into them from disk
    /// here (base64, as lettre writes it), straight into the one buffer.
    pub(crate) fn formatted(&self) -> Result<Vec<u8>> {
        let base = self.message.formatted();
        if self.deferred.is_empty() {
            return Ok(base);
        }
        let mut at: Vec<(usize, &Deferred)> = self
            .deferred
            .iter()
            .map(|d| {
                memchr::memmem::find(&base, d.marker.as_bytes())
                    .map(|i| (i, d))
                    .context("a deferred part went missing")
            })
            .collect::<Result<_>>()?;
        at.sort_by_key(|(i, _)| *i);
        let mut sizes = 0usize;
        for (_, d) in &at {
            sizes += base64_lines_len(crate::manage::sealed_files::len(&d.path)? as usize);
        }
        let mut out = Vec::with_capacity(base.len() + sizes);
        let mut from = 0;
        for (i, d) in at {
            out.extend_from_slice(&base[from..i]);
            encode_file_into(&d.path, &mut out).with_context(|| {
                t!(
                    "sync-smtp-the-attachment-cant-be-read",
                    path = d.path.display()
                )
            })?;
            from = i + d.marker.len();
        }
        out.extend_from_slice(&base[from..]);
        Ok(out)
    }
}

/// A part's body standing for the file at `path` until the message is
/// written (`Deferred`).
fn deferred_body(path: &std::path::Path, deferred: &mut Vec<Deferred>) -> lettre::message::Body {
    let marker = format!("PICACHO-DEFERRED-{}", uuid::Uuid::new_v4().simple());
    deferred.push(Deferred {
        marker: marker.clone(),
        path: path.to_owned(),
    });
    lettre::message::Body::dangerous_pre_encoded(
        marker.into_bytes(),
        header::ContentTransferEncoding::Base64,
    )
}

/// Input bytes on each line of base64 a body is written in: 76 characters.
const BASE64_LINE: usize = 57;

/// How long `len` bytes are as a base64 body: lines of 76 characters,
/// CRLF between them.
fn base64_lines_len(len: usize) -> usize {
    let lines = len.div_ceil(BASE64_LINE);
    len.div_ceil(3) * 4 + 2 * lines.saturating_sub(1)
}

/// The file at `path` (opened if sealed) appended to `out` as a base64
/// body, as lettre encodes one, read a piece at a time.
fn encode_file_into(path: &std::path::Path, out: &mut Vec<u8>) -> Result<()> {
    use base64::Engine as _;
    let (mut reader, _) = crate::manage::sealed_files::reader(path)?;
    let mut buf = vec![0u8; BASE64_LINE * 4096];
    let mut first = true;
    loop {
        // Filled whole but at the end, so each line but the last is whole.
        let mut n = 0;
        while n < buf.len() {
            match reader.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(k) => n += k,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e.into()),
            }
        }
        for line in buf[..n].chunks(BASE64_LINE) {
            if !first {
                out.extend_from_slice(b"\r\n");
            }
            first = false;
            let start = out.len();
            out.resize(start + line.len().div_ceil(3) * 4, 0);
            base64::engine::general_purpose::STANDARD
                .encode_slice(line, &mut out[start..])
                .map_err(|e| anyhow::anyhow!("{e}"))?;
        }
        if n < buf.len() {
            return Ok(());
        }
    }
}
/// As `build`, sent only to `only_to` when given: the To and Cc headers
/// are the draft's, but the envelope (and so whom it is encrypted to)
/// names that one address. RFC 5322 §3.6.3: a Bcc recipient's own copy
/// of a message whose other copy has no Bcc field. `message_id`, when
/// given, is the one all copies of the message share.
pub(crate) fn build_to(
    a: &Account,
    d: &Draft,
    draft: bool,
    only_to: Option<&str>,
    message_id: Option<&str>,
) -> Result<Built> {
    let mut deferred = Vec::new();
    let message = build_message(a, d, draft, only_to, message_id, &mut deferred)?;
    Ok(Built { message, deferred })
}

/// `build_to`'s message, its large files left in `deferred`.
fn build_message(
    a: &Account,
    d: &Draft,
    draft: bool,
    only_to: Option<&str>,
    message_id: Option<&str>,
    deferred: &mut Vec<Deferred>,
) -> Result<Message> {
    let (identity, from) = sender(a, d)?;
    // Sent on behalf of another's mailbox: Sender names you (RFC 5322
    // §3.6.2), and so does the envelope, so bounces come back to you and
    // your own keys sign it.
    let on_behalf = identity
        .filter(|i| i.delegation == crate::manage::model::Delegation::OnBehalf)
        .map(|_| -> Result<Mailbox> {
            Ok(Mailbox::new(
                Some(a.name.clone()).filter(|n| !n.trim().is_empty()),
                a.email
                    .trim()
                    .parse()
                    .with_context(|| t!("sync-smtp-the-address-in-from-isnt-valid"))?,
            ))
        })
        .transpose()?;
    // A plus address in From: the envelope names the mailbox's own address
    // (`untagged_sender`), so the server, the keys and bounces see that.
    let mail_from = match (&on_behalf, plus_tag(d)) {
        (Some(you), _) => you.email.clone(),
        (None, Some(_)) => untagged_sender(a, d)?.1.email,
        (None, None) => from.email.clone(),
    };
    // Its recipients, once each, for that envelope (only then).
    let own_envelope = !draft && only_to.is_none() && mail_from != from.email;
    let mut envelope_to: Vec<lettre::Address> = Vec::new();
    let mut in_envelope = std::collections::HashSet::new();
    let mut builder = Message::builder().from(from.clone()).subject(&d.subject);
    if let Some(you) = on_behalf {
        builder = builder.sender(you);
    }
    if !draft {
        // RFC 5322 §3.6.4: a Message-ID unique to this message. Without
        // one, lettre would name the computer's host; this uses the
        // sender's domain (the alias's, sent as an alias) and a random
        // part, so it says nothing about the computer.
        let id = match message_id {
            Some(id) => id.to_owned(),
            None => message_id_for(a, d)?,
        };
        builder = builder.message_id(Some(id));
    }
    let mut count = 0;
    for (field, list) in [(0, &d.to), (1, &d.cc), (2, &d.bcc)] {
        for (name, address) in recipients(list)? {
            let mailbox = Mailbox::new(name, address.parse()?);
            if own_envelope && in_envelope.insert(mailbox.email.to_string().to_lowercase()) {
                envelope_to.push(mailbox.email.clone());
            }
            builder = match field {
                0 => builder.to(mailbox),
                1 => builder.cc(mailbox),
                // Bcc recipients are on the envelope only; lettre leaves the
                // header out of the sent message.
                _ => builder.bcc(mailbox),
            };
            count += 1;
        }
    }
    if draft {
        // Drafts may have no recipients yet; nothing is sent.
        builder = builder
            .keep_bcc()
            .envelope(lettre::address::Envelope::new(
                Some(mail_from.clone()),
                vec![mail_from.clone()],
            )?)
            .raw_header(raw_header(DRAFT_HEADER, d.id.clone()));
        if d.formatted {
            // How the draft is read back: its HTML part (as written by
            // hand, or as the formatted editor wrote it), or (as Picacho
            // wrote them before) its text as Markdown.
            let format = if d.html.is_empty() {
                "markdown"
            } else if d.html_source {
                "html-source"
            } else {
                "html"
            };
            builder = builder.raw_header(raw_header(FORMAT_HEADER, format.into()));
        }
    } else {
        ensure!(
            count > 0 || only_to.is_some(),
            t!("sync-smtp-add-at-least-one-recipient")
        );
        if let Some(to) = only_to {
            builder = builder.envelope(lettre::address::Envelope::new(
                Some(mail_from.clone()),
                vec![
                    to.parse()
                        .with_context(|| t!("sync-smtp-isnt-a-valid-address", to = to))?,
                ],
            )?);
        } else if own_envelope {
            // As lettre would make it from the headers, but from the
            // mailbox's own address.
            builder = builder.envelope(lettre::address::Envelope::new(
                Some(mail_from.clone()),
                envelope_to,
            )?);
        }
    }
    // Sent as an alias, the forwarding service puts the alias in From; the
    // mailbox's own address must not show up elsewhere in the message.
    let alias = d.send_as.trim();
    // Replies go where the message, or else the account, says. The
    // account's Reply-To is its own and isn't used for alias mail.
    let reply_to = if !d.reply_to.trim().is_empty() {
        &d.reply_to
    } else if let Some(i) = identity {
        &i.reply_to
    } else if alias.is_empty() {
        &a.reply_to
    } else {
        ""
    };
    for (name, address) in
        recipients(reply_to).with_context(|| t!("sync-smtp-enter-a-valid-reply-to-address"))?
    {
        builder = builder.reply_to(Mailbox::new(name, address.parse()?));
    }
    // The sender's own headers. A draft's copy keeps those that pass the
    // checks (and says which they are); a message sent must pass them all.
    let own_headers = if draft {
        crate::manage::custom_headers::kept(d.headers.iter().cloned())
    } else {
        crate::manage::custom_headers::check(&d.headers)?;
        d.headers.clone()
    };
    for h in &own_headers {
        builder = builder.raw_header(custom_header(h)?);
    }
    if draft {
        let options = draft_options(d, &own_headers);
        if !options.is_empty() {
            builder = builder.raw_header(raw_header(OPTIONS_HEADER, options));
        }
    }
    if d.asks_read_receipt(a) && !draft {
        // RFC 8098: the recipient's app may offer to say it was read.
        builder = builder.raw_header(raw_header(
            "Disposition-Notification-To",
            format!(
                "<{}>",
                match identity {
                    _ if !alias.is_empty() => alias.to_owned(),
                    // The plus address From names, where it names one.
                    _ if plus_tag(d).is_some() => from.email.to_string(),
                    Some(i) => i.email.trim().to_owned(),
                    None => a.email.clone(),
                }
            ),
        ));
    }
    // Urgency for the recipients' apps: Importance (RFC 2156) and the
    // X-Priority most apps read. Normal says nothing.
    let (importance, x_priority) = match d.priority {
        crate::manage::model::Priority::High => (Some("high"), Some("1 (Highest)")),
        crate::manage::model::Priority::Low => (Some("low"), Some("5 (Lowest)")),
        crate::manage::model::Priority::Normal => (None, None),
    };
    if let (Some(i), Some(x)) = (importance, x_priority) {
        builder = builder
            .raw_header(raw_header("Importance", i.into()))
            .raw_header(raw_header("X-Priority", x.into()));
    }
    // Sent by a rule on its own (RFC 3834 §5): only its registered values.
    if !draft && matches!(d.auto_submitted.as_str(), "auto-replied" | "auto-generated") {
        builder = builder.raw_header(raw_header("Auto-Submitted", d.auto_submitted.clone()));
        if d.auto_submitted == "auto-replied" {
            // Exchange's own: no out-of-office or other automatic answer to it.
            builder = builder.raw_header(raw_header("X-Auto-Response-Suppress", "All".into()));
        }
    }
    if !d.reply_id.is_empty() {
        // Both come from the message replied to, written by its sender:
        // kept to one line so they can't add headers of their own.
        let one_line = |s: &str| -> String { s.chars().filter(|c| !c.is_control()).collect() };
        builder = builder.in_reply_to(one_line(&d.reply_id));
        let references = if d.references.trim().is_empty() {
            one_line(&d.reply_id)
        } else {
            one_line(&d.references)
        };
        builder = builder.references(references);
    }
    // Plain text as format=flowed (RFC 3676): long paragraphs reflow on
    // narrow screens instead of breaking mid-sentence.
    // A formatted body's `file:` pictures read as their alt text there:
    // no local file name goes out (`html_body_with`). A draft's copy in
    // Drafts keeps its source, which is how it's read back (FORMAT_HEADER).
    // The formatted composer's HTML: its text version is the body.
    let rich = d.formatted && !d.html.is_empty();
    // HTML written by hand (Edit HTML) goes as written.
    let source = rich && d.html_source;
    let text_body = if rich {
        d.body.clone()
    } else if !draft && d.formatted && !file_images(&d.body).is_empty() {
        rewrite_file_images(&d.body, false, |_| None)
    } else {
        d.body.clone()
    };
    let plain = || {
        // A patch goes as written: `git am` doesn't read format=flowed.
        if d.verbatim && !d.formatted {
            return SinglePart::builder()
                .header(
                    header::ContentType::parse("text/plain; charset=utf-8")
                        .expect("a valid content type"),
                )
                .body(text_body.clone());
        }
        SinglePart::builder()
            .header(
                header::ContentType::parse("text/plain; charset=utf-8; format=flowed; delsp=no")
                    .expect("a valid content type"),
            )
            .body(flowed(&text_body))
    };
    // Pictures placed in a formatted body (`![…](file:<attachment name>)`)
    // go beside its HTML, named by Content-ID (RFC 2387, RFC 2392).
    let inline = if source {
        let names = crate::manage::richtext::html::source_file_images(&d.html);
        inline_images_named(names, &d.attachments, &from_address(a, d)?)
    } else if rich {
        let names = crate::manage::richtext::html::parse(&d.html, true).file_images();
        inline_images_named(names, &d.attachments, &from_address(a, d)?)
    } else if d.formatted {
        inline_images(&d.body, &d.attachments, &from_address(a, d)?)
    } else {
        InlineImages::default()
    };
    // Code colored and math drawn as it is sent (`manage::typeset`), never
    // in the draft's copy in Drafts, which is read back as written. Hand-
    // written HTML goes as written.
    let (html_text, generated) = if d.formatted {
        let options = if draft || source {
            crate::manage::typeset::Options::default()
        } else {
            d.typeset
        };
        let mut typesetter = crate::manage::typeset::Typesetter::new(
            options,
            &content_id_domain(&from_address(a, d)?),
        );
        let text = if source {
            source_html_body(&d.html, &inline)
        } else if rich {
            rich_html_typeset(&d.html, &inline, &mut typesetter)
        } else {
            html_body_typeset(&d.body, &d.signature_html, &inline, &mut typesetter)
        };
        (text, typesetter.into_parts())
    } else {
        (String::new(), Vec::new())
    };
    let html = || SinglePart::html(html_text.clone());
    // The pictures the HTML shows go beside it, in multipart/related
    // (RFC 2387 §3.1): the HTML first, its pictures after; the required
    // `type` parameter names the HTML's type. `total` counts what's read.
    let related = |total: &mut usize, deferred: &mut Vec<Deferred>| -> Result<MultiPart> {
        let kind = header::ContentType::parse(&format!(
            "multipart/related; type=\"text/html\"; boundary=\"{}\"",
            uuid::Uuid::new_v4().simple()
        ))
        .expect("a valid content type");
        let mut related = MultiPart::builder().header(kind).singlepart(html());
        for image in &inline.images {
            let size = crate::manage::sealed_files::len(&image.path).with_context(|| {
                t!(
                    "sync-smtp-the-picture-cant-be-read",
                    path = image.path.display()
                )
            })?;
            *total += size as usize;
            ensure!(
                *total < 4 * DEFAULT_LIMIT,
                t!("sync-smtp-attachments-are-too-large-to-send")
            );
            let name = image.name.clone();
            let inline = Attachment::new_inline_with_name(image.content_id.clone(), name);
            related = related.singlepart(if size >= DEFER_FROM {
                inline.body(
                    deferred_body(&image.path, deferred),
                    content_type(&image.path),
                )
            } else {
                // A draft's files are sealed while the database is encrypted.
                let bytes = crate::manage::sealed_files::read(&image.path)?;
                inline.body(bytes, content_type(&image.path))
            });
        }
        // Equations drawn for it (`manage::typeset::math`).
        for part in &generated {
            *total += part.png.len();
            ensure!(
                *total < 4 * DEFAULT_LIMIT,
                t!("sync-smtp-attachments-are-too-large-to-send")
            );
            related = related.singlepart(
                Attachment::new_inline_with_name(part.content_id.clone(), part.name.clone()).body(
                    part.png.clone(),
                    header::ContentType::parse("image/png").expect("a valid content type"),
                ),
            );
        }
        Ok(related)
    };
    let shows_pictures = !inline.images.is_empty() || !generated.is_empty();
    let mut total = d.body.len();
    // Without attachments, the text alone: a multipart/mixed wrapper made
    // every message look like it had some.
    if d.attachments.is_empty() {
        return Ok(if d.formatted && shows_pictures {
            builder.multipart(
                MultiPart::alternative()
                    .singlepart(plain())
                    .multipart(related(&mut total, deferred)?),
            )?
        } else if d.formatted {
            builder.multipart(
                MultiPart::alternative()
                    .singlepart(plain())
                    .singlepart(html()),
            )?
        } else {
            builder.singlepart(plain())?
        });
    }
    let text = if d.formatted && shows_pictures {
        MultiPart::alternative()
            .singlepart(plain())
            .multipart(related(&mut total, deferred)?)
    } else if d.formatted {
        MultiPart::alternative()
            .singlepart(plain())
            .singlepart(html())
    } else {
        MultiPart::alternative().singlepart(plain())
    };
    let mut multipart = MultiPart::mixed().multipart(text);
    for path in d
        .attachments
        .iter()
        .filter(|p| !inline.images.iter().any(|i| &i.path == *p))
    {
        let size = crate::manage::sealed_files::len(path).with_context(|| {
            t!(
                "sync-smtp-the-attachment-cant-be-read",
                path = path.display()
            )
        })?;
        total += size as usize;
        // The server's own limit is checked once connected; this only
        // keeps absurd files out of memory.
        ensure!(
            total < 4 * DEFAULT_LIMIT,
            t!("sync-smtp-attachments-are-too-large-to-send")
        );
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let kind = content_type(path);
        let part = if size >= DEFER_FROM
            && kind != header::ContentType::parse("message/rfc822").unwrap()
        {
            Attachment::new(name).body(deferred_body(path, deferred), kind)
        } else {
            attachment_part(name, crate::manage::sealed_files::read(path)?, kind)
        };
        multipart = multipart.singlepart(part);
    }
    Ok(builder.multipart(multipart)?)
}
/// Text as format=flowed (RFC 3676 §4.2, without DelSp): lines longer
/// than 78 characters wrapped at spaces, each wrapped line ending in a
/// space (a soft break); lines that ended in spaces lose them (they'd read
/// as soft); `>` quotes and lines starting with a space or "From " are
/// space-stuffed. The signature separator "-- " stays as it is.
pub(crate) fn flowed(text: &str) -> String {
    const WIDTH: usize = 78;
    let mut out = String::with_capacity(text.len() + text.len() / 40);
    for line in text.replace("\r\n", "\n").split('\n') {
        if line == "-- " {
            out.push_str("-- \r\n");
            continue;
        }
        let quotes = line.chars().take_while(|c| *c == '>').count();
        let (prefix, rest) = line.split_at(quotes);
        let rest = rest.trim_end_matches(' ');
        // Stuffed: a line starting with a space or "From " (§4.4); a
        // quote's text follows its `>`s after one space.
        let stuff = rest.starts_with(' ') || (quotes == 0 && rest.starts_with("From "));
        let lead = if (quotes > 0 && !rest.is_empty()) || stuff {
            format!("{prefix} ")
        } else {
            prefix.to_owned()
        };
        let rest = if quotes > 0 {
            rest.strip_prefix(' ').unwrap_or(rest)
        } else {
            rest
        };
        let mut current = String::new();
        let words: Vec<&str> = rest.split(' ').collect();
        let room = WIDTH.saturating_sub(lead.chars().count()).max(20);
        for (i, word) in words.iter().enumerate() {
            let last = i + 1 == words.len();
            let piece = if last {
                (*word).to_owned()
            } else {
                format!("{word} ")
            };
            if !current.is_empty() && current.chars().count() + word.chars().count() > room {
                // A soft break: the line ends in its space.
                out.push_str(&lead);
                out.push_str(&current);
                out.push_str("\r\n");
                current.clear();
            }
            current.push_str(&piece);
        }
        out.push_str(&lead);
        out.push_str(current.trim_end_matches(' '));
        out.push_str("\r\n");
    }
    // The text's own last line break isn't doubled.
    if !text.ends_with('\n') {
        out.truncate(out.len() - 2);
    }
    out
}

/// One attached file. A forwarded message (message/rfc822) goes as it is
/// (7bit or 8bit, as RFC 2046 asks of messages), so recipients' apps open it
/// as a message; when its lines are too long for that, it is encoded like any
/// other file. One whose headers are in UTF-8 (an internationalized message)
/// goes as message/global (RFC 6532 §3.7), which may be encoded like any
/// other part where message/rfc822 may not.
fn attachment_part(name: String, bytes: Vec<u8>, kind: header::ContentType) -> SinglePart {
    use lettre::message::{Body, header::ContentTransferEncoding};
    if kind == header::ContentType::parse("message/rfc822").unwrap() {
        let head_end = memchr::memmem::find(&bytes, b"\r\n\r\n")
            .or_else(|| memchr::memmem::find(&bytes, b"\n\n"))
            .unwrap_or(bytes.len());
        if !bytes[..head_end].is_ascii() && std::str::from_utf8(&bytes[..head_end]).is_ok() {
            let global = header::ContentType::parse("message/global").unwrap();
            return Attachment::new(name).body(bytes, global);
        }
        let encoding = if bytes.is_ascii() {
            ContentTransferEncoding::SevenBit
        } else {
            ContentTransferEncoding::EightBit
        };
        // UTF-8 text is given as text: as bytes, lettre takes any non-ASCII
        // as binary and refuses 8bit for it.
        let text: lettre::message::MaybeString = match String::from_utf8(bytes) {
            Ok(text) => text.into(),
            Err(e) => e.into_bytes().into(),
        };
        // Refused, it hands the bytes back: no copy is kept for trying.
        return match Body::new_with_encoding(text, encoding) {
            Ok(body) => SinglePart::builder()
                .header(kind)
                .header(header::ContentDisposition::attachment(&name))
                .body(body),
            Err(bytes) => Attachment::new(name).body(bytes, kind),
        };
    }
    Attachment::new(name).body(bytes, kind)
}
/// An attachment's type from its name (image/png, application/pdf…), so
/// recipients' apps show it; unknown kinds are sent as plain bytes.
pub(crate) fn content_type(path: &std::path::Path) -> header::ContentType {
    let guess = new_mime_guess::from_path(path).first_or_octet_stream();
    header::ContentType::parse(guess.essence_str())
        .unwrap_or(header::ContentType::parse("application/octet-stream").unwrap())
}
/// What an outgoing server says it can do, after EHLO.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ServerLimits {
    /// SIZE (RFC 1870): the largest message it accepts, if it says.
    pub(crate) size: Option<usize>,
    /// SIZE was listed at all (with a limit or none): MAIL FROM may then
    /// declare the message's size.
    pub(crate) size_offered: bool,
    /// DSN (RFC 3461): it can report delivery.
    pub(crate) dsn: bool,
    pub(crate) eight_bit: bool,
    pub(crate) utf8: bool,
    /// PIPELINING (RFC 2920): commands may be sent without waiting for each
    /// reply.
    pub(crate) pipelining: bool,
    /// CHUNKING (RFC 3030): the message may go in BDAT chunks, as is.
    pub(crate) chunking: bool,
    /// REQUIRETLS (RFC 8689): it can insist on TLS all the way.
    pub(crate) require_tls: bool,
    pub(crate) starttls: bool,
    /// SASL mechanisms it takes (AUTH), uppercase.
    pub(crate) auth: Vec<String>,
    /// ENHANCEDSTATUSCODES (RFC 2034): replies start with a class.subject.detail
    /// code such as 5.1.1.
    pub(crate) enhanced: bool,
    /// LIMITS RCPTMAX (RFC 9422): how many recipients one message may have.
    pub(crate) rcpt_max: Option<usize>,
    /// LIMITS MAILMAX: how many messages one connection may send.
    pub(crate) mail_max: Option<usize>,
    /// LIMITS RCPTDOMAINMAX: how many recipient domains one message may
    /// have.
    pub(crate) rcpt_domain_max: Option<usize>,
    /// BURL (RFC 4468): the message may be named by an IMAP URL rather than
    /// sent again; `imap` when the server fetches from IMAP servers.
    pub(crate) burl_imap: bool,
    /// BINARYMIME (RFC 3030): 8-bit lines of any length and NULs, with BDAT.
    pub(crate) binary_mime: bool,
    /// FUTURERELEASE (RFC 4865): how far ahead it holds a message for
    /// release, in seconds (0 where it doesn't).
    pub(crate) future_release: u64,
    /// FUTURERELEASE's max-future-release-date-time (RFC 4865 §3): the
    /// latest moment it holds a message until, a Unix time.
    pub(crate) future_release_until: Option<i64>,
    /// MT-PRIORITY (RFC 6710): it takes a message's priority.
    pub(crate) mt_priority: bool,
    /// The priority profile it named (MIXER, STANAG4406, NSEP), if any.
    pub(crate) mt_profile: String,
    /// DELIVERBY (RFC 2852): the shortest time it accepts for BY=, in
    /// seconds (0: any); `None` where it doesn't.
    pub(crate) deliver_by: Option<u64>,
    /// SUBMITTER (RFC 4405): it takes the message's responsible address.
    pub(crate) submitter: bool,
    /// MTRK (RFC 3885): it keeps tracking data for a message.
    pub(crate) mtrk: bool,
    /// RRVS (RFC 7293): it checks recipients' mailboxes have had the same
    /// owner since a time.
    pub(crate) rrvs: bool,
    /// CONPERM (RFC 4141 §4): it enforces the conversions a message's
    /// parts permit (Content-Convert). CONNEG (§5) isn't asked for: it
    /// tells the client what each recipient's software can show, for the
    /// client to convert the content, and Picacho sends a message as it
    /// was written.
    pub(crate) conperm: bool,
    /// NO-SOLICITING (RFC 3865): it refuses solicitations its recipients
    /// opted out of, by the keywords MAIL FROM's SOLICIT= names.
    pub(crate) no_soliciting: bool,
    /// ETRN (RFC 1985): it starts delivering a domain's queued mail.
    pub(crate) etrn: bool,
    /// ATRN (RFC 2645): it turns around and delivers a domain's queued
    /// mail over the same connection (On-Demand Mail Relay).
    pub(crate) atrn: bool,
}

/// The outgoing server can't hold a message for sending later (no
/// FUTURERELEASE, or not that far ahead): nothing was sent.
#[derive(Debug)]
pub(crate) struct NoServerHold;

/// A message larger than its outgoing server takes (its SIZE, RFC 1870),
/// refused before anything was sent: it may go again smaller (its large
/// attachments shared as links, `manage::outgoing`).
#[derive(Debug)]
pub(crate) struct MessageTooLarge {
    pub(crate) size: usize,
    pub(crate) limit: usize,
    pub(crate) host: String,
}
impl std::fmt::Display for MessageTooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!(
            "sync-smtp-this-message-is-with-its-attachments",
            size = megabytes(self.size),
            host = self.host,
            limit = megabytes(self.limit)
        ))
    }
}
impl std::error::Error for MessageTooLarge {}
impl std::fmt::Display for NoServerHold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("sync-smtp-the-outgoing-server-cant-hold-this"))
    }
}
impl std::error::Error for NoServerHold {}

/// Encrypted mail with Bcc through a service that takes one message for
/// all its recipients (Proton, JMAP): its encryption would name every Bcc
/// recipient's key to everyone, and the service can't be sent a separate
/// copy for each without delivering to To and Cc again or filing each copy
/// in Sent. Refused before anything is sent; the recipients can be written
/// to separately.
#[derive(Debug)]
pub(crate) struct EncryptedBccUnsupported {
    /// The service, as named to the person sending.
    pub(crate) service: String,
}
impl std::fmt::Display for EncryptedBccUnsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!(
            "sync-smtp-encrypted-mail-with-bcc-cant-be",
            service = self.service
        ))
    }
}
impl std::error::Error for EncryptedBccUnsupported {}
pub(crate) fn server_limits<'a>(lines: impl Iterator<Item = &'a str>) -> ServerLimits {
    let mut limits = ServerLimits::default();
    for line in lines {
        let mut words = line.split_whitespace();
        match words.next().map(str::to_ascii_uppercase).as_deref() {
            // "SIZE 0" (or no number) means no fixed limit.
            Some("SIZE") => {
                limits.size_offered = true;
                limits.size = words.next().and_then(|n| n.parse().ok()).filter(|n| *n > 0)
            }
            Some("DSN") => limits.dsn = true,
            Some("8BITMIME") => limits.eight_bit = true,
            Some("SMTPUTF8") => limits.utf8 = true,
            Some("PIPELINING") => limits.pipelining = true,
            Some("CHUNKING") => limits.chunking = true,
            Some("REQUIRETLS") => limits.require_tls = true,
            Some("STARTTLS") => limits.starttls = true,
            // RFC 4865 §3: "FUTURERELEASE <max interval> <max date-time>".
            Some("FUTURERELEASE") => {
                limits.future_release = words.next().and_then(|n| n.parse().ok()).unwrap_or(0);
                limits.future_release_until = words
                    .next()
                    .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
                    .map(|t| t.timestamp());
            }
            Some("ENHANCEDSTATUSCODES") => limits.enhanced = true,
            // "MT-PRIORITY MIXER" (a profile, or none).
            Some("MT-PRIORITY") => {
                limits.mt_priority = true;
                limits.mt_profile = words
                    .next()
                    .map(str::to_ascii_uppercase)
                    .unwrap_or_default();
            }
            // "DELIVERBY 240" (or no minimum).
            Some("DELIVERBY") => {
                limits.deliver_by = Some(words.next().and_then(|n| n.parse().ok()).unwrap_or(0))
            }
            Some("BINARYMIME") => limits.binary_mime = true,
            Some("SUBMITTER") => limits.submitter = true,
            Some("MTRK") => limits.mtrk = true,
            Some("RRVS") => limits.rrvs = true,
            Some("CONPERM") => limits.conperm = true,
            Some("NO-SOLICITING") => limits.no_soliciting = true,
            Some("ETRN") => limits.etrn = true,
            Some("ATRN") => limits.atrn = true,
            // "BURL imap" (or a bare BURL, which fetches from URLs it is given).
            Some("BURL") => {
                // Each word is a scheme (`imap`) or a trusted authority
                // URL (`imap://imap.example.com`, RFC 4468 §3).
                let schemes: Vec<String> = words.map(str::to_ascii_lowercase).collect();
                limits.burl_imap = schemes.is_empty()
                    || schemes
                        .iter()
                        .any(|s| s == "imap" || s.starts_with("imap://"));
            }
            // "LIMITS RCPTMAX=100 MAILMAX=1000 RCPTDOMAINMAX=10"
            Some("LIMITS") => {
                for word in words {
                    let Some((name, value)) = word.split_once('=') else {
                        continue;
                    };
                    let value = value.parse::<usize>().ok().filter(|n| *n > 0);
                    match name.to_ascii_uppercase().as_str() {
                        "RCPTMAX" => limits.rcpt_max = value,
                        "MAILMAX" => limits.mail_max = value,
                        "RCPTDOMAINMAX" => limits.rcpt_domain_max = value,
                        _ => {}
                    }
                }
            }
            // Some servers still write "AUTH=PLAIN LOGIN".
            Some(word) if word == "AUTH" || word.starts_with("AUTH=") => {
                let first = word.strip_prefix("AUTH=").filter(|w| !w.is_empty());
                for m in first
                    .into_iter()
                    .map(str::to_owned)
                    .chain(words.map(str::to_ascii_uppercase))
                {
                    if !limits.auth.contains(&m) {
                        limits.auth.push(m);
                    }
                }
            }
            _ => {}
        }
    }
    limits
}
/// A delivery time limit (DELIVERBY, RFC 2852) as the account asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeliverBy {
    /// How long, in seconds.
    pub(crate) seconds: u64,
    /// Late, it is delivered and the sender told (N) rather than returned
    /// (R).
    pub(crate) notify: bool,
    /// Each server on the way reports relaying it (T).
    pub(crate) trace: bool,
}
impl DeliverBy {
    /// The account's limit, if it sets one; N and T mean nothing alone.
    pub(crate) fn of(a: &Account) -> Option<Self> {
        (a.deliver_within_hours > 0).then(|| Self {
            seconds: u64::from(a.deliver_within_hours) * 3600,
            notify: a.deliver_late_notify,
            trace: a.deliver_by_trace,
        })
    }
    /// The BY= value (RFC 2852 §4: `by-time;by-mode[trace]`) for a server
    /// whose least by-time is `minimum` seconds. That minimum is for R mode
    /// only (§4: a server refuses an R by-time below it); an N by-time is
    /// as asked. At most nine digits.
    pub(crate) fn parameter(self, minimum: u64) -> String {
        let seconds = if self.notify {
            self.seconds
        } else {
            self.seconds.max(minimum)
        }
        .min(999_999_999);
        format!(
            "{seconds};{}{}",
            if self.notify { "N" } else { "R" },
            if self.trace { "T" } else { "" }
        )
    }
}

/// How a held message's release is asked for (RFC 4865 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// HOLDUNTIL: at this moment (a Unix time), by the server's clock.
    Until(i64),
    /// HOLDFOR: this many seconds from when the server takes it.
    For(u64),
}
impl Hold {
    /// The MAIL FROM parameter: HOLDUNTIL's date-time in UTC (RFC 3339,
    /// as §4 has it), or HOLDFOR's seconds.
    fn parameter(self) -> String {
        match self {
            Self::Until(at) => match chrono::DateTime::from_timestamp(at, 0) {
                Some(at) => format!(" HOLDUNTIL={}", at.format("%Y-%m-%dT%H:%M:%SZ")),
                None => String::new(),
            },
            Self::For(seconds) => format!(" HOLDFOR={seconds}"),
        }
    }
}
/// How far this computer's clock may be from the server's before a
/// HOLDUNTIL could be refused for it: one this near the server's
/// max-future-release-interval, or due this soon, goes as HOLDFOR.
pub(crate) const HOLD_CLOCK_MARGIN: i64 = 5 * 60;
/// How a message due at `at`, when it is `now` here, is held (RFC 4865
/// §4), where the server can hold it that long: within its
/// max-future-release-interval and, if it named one, not after its
/// max-future-release-date-time. HOLDUNTIL names the moment chosen, so it
/// goes out then by the server's clock, however long the message took to
/// reach it and wherever this computer's clock is; HOLDFOR where a clock
/// a few minutes off could matter (due within `HOLD_CLOCK_MARGIN`, or
/// that close to the server's longest hold), since the server refuses
/// either past its limits. `None` where it can't (no FUTURERELEASE
/// gives 0).
fn hold_for(limits: &ServerLimits, at: i64, now: i64) -> Option<Hold> {
    let ahead = at.saturating_sub(now).max(1);
    let longest = i64::try_from(limits.future_release).unwrap_or(i64::MAX);
    let within = ahead <= longest;
    let before_end = limits.future_release_until.is_none_or(|end| at <= end);
    if !(within && before_end) {
        return None;
    }
    let clear = ahead > HOLD_CLOCK_MARGIN
        && ahead.saturating_add(HOLD_CLOCK_MARGIN) <= longest
        && limits
            .future_release_until
            .is_none_or(|end| at.saturating_add(HOLD_CLOCK_MARGIN) <= end)
        && chrono::DateTime::from_timestamp(at, 0).is_some();
    Some(if clear {
        Hold::Until(at)
    } else {
        Hold::For(ahead as u64)
    })
}
/// What happened to a message the server accepted.
pub(crate) struct Delivered {
    /// The message as sent: signed or encrypted with OpenPGP if asked.
    pub(crate) raw: Vec<u8>,
    /// Delivery receipts were asked for, but this server can't send them.
    pub(crate) receipts_unsupported: bool,
    /// Message tracking (RFC 3885), where the server tracks: one for each
    /// transaction (Bcc recipients sent apart have their own).
    pub(crate) tracking: Vec<Tracking>,
    /// The server sends on a domain's waiting mail when asked (ETRN, RFC
    /// 1985) or over this connection (ATRN, RFC 2645): for Settings to
    /// offer it.
    pub(crate) etrn: bool,
    pub(crate) atrn: bool,
}
fn megabytes(bytes: usize) -> String {
    t!(
        "sync-smtp-mb",
        megabytes = crate::i18n::decimal(bytes as f64 / 1_048_576.0, 1)
    )
}

/// How a message sent with tracking (RFC 3885) is asked about later.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Tracking {
    /// Its unique envelope id (§3.2).
    pub(crate) envid: String,
    /// The secret A (base64) whose SHA-1 the servers keep, which a
    /// tracking query (MTQP, RFC 3887 §4) proves it sent the message with.
    pub(crate) secret: String,
    /// The server it was handed to: the first one asked (RFC 3887 §2).
    pub(crate) server: String,
}

/// An outgoing server and who signs in to it: the account's own, or one
/// of its sending addresses'.
#[derive(Clone, Debug)]
pub(crate) struct Endpoint {
    pub(crate) host: String,
    pub(crate) port: u16,
    pub(crate) user: String,
    /// Signs in with an access token rather than a password.
    pub(crate) oauth: bool,
    /// TLS from the first byte, rather than STARTTLS.
    pub(crate) implicit_tls: bool,
    /// Signs in with Kerberos (SASL GSSAPI) rather than a password.
    pub(crate) kerberos: bool,
    /// The account (its id) whose TLS client certificate is presented,
    /// and signs in where the server offers EXTERNAL (`sync::client_tls`).
    pub(crate) client_certificate: Option<String>,
    /// The account (its id) whose network the connection takes (Settings →
    /// Network's settings of its own, if any); `None`: the thread's.
    pub(crate) route: Option<String>,
    /// The identity signing in acts as (`Account::act_as`), or "" for its
    /// own: SASL's authorization identity.
    pub(crate) act_as: String,
    /// The mailbox of whoever submits through it (the account's or the
    /// sending address's own), for MAIL FROM's AUTH= (RFC 4954 §5).
    pub(crate) submitter: String,
}
impl Endpoint {
    /// The account's own outgoing server.
    pub(crate) fn of(a: &Account) -> Self {
        Self {
            host: a.smtp_host.clone(),
            port: a.smtp_port,
            user: if a.oauth && a.sso.is_none() {
                a.email.clone()
            } else {
                a.login().to_owned()
            },
            oauth: a.oauth,
            implicit_tls: crate::manage::model::smtp_implicit_tls(a.smtp_tls, a.smtp_port),
            kerberos: a.kerberos,
            client_certificate: (!a.client_certificate.is_empty()).then(|| a.id.clone()),
            route: Some(a.id.clone()),
            act_as: a.authzid().to_owned(),
            submitter: a.email.trim().to_owned(),
        }
    }
    /// This server, reached by account `id`'s network.
    pub(crate) fn routed(self, id: &str) -> Self {
        Self {
            route: Some(id.to_owned()),
            ..self
        }
    }
    /// A sending address's own outgoing server (its account's network
    /// given by `routed`).
    pub(crate) fn of_identity(i: &crate::manage::model::Identity) -> Option<Self> {
        let s = i.smtp.as_ref()?;
        Some(Self {
            host: s.host.clone(),
            port: s.port,
            user: i.login().to_owned(),
            oauth: false,
            implicit_tls: crate::manage::model::smtp_implicit_tls(s.tls, s.port),
            // A sending address's own server signs in with its password.
            kerberos: false,
            client_certificate: None,
            route: None,
            act_as: String::new(),
            submitter: i.email.trim().to_owned(),
        })
    }
}

/// How Picacho greets an outgoing server: an address literal, as
/// Thunderbird says hello. The computer's own name would be written into
/// every message's Received header.
const HELLO: &str = "[127.0.0.1]";

/// One server reply: its code and text lines.
#[derive(Debug)]
struct Reply {
    code: u16,
    lines: Vec<String>,
    /// The server offered ENHANCEDSTATUSCODES: its replies start with one
    /// (RFC 2034 §3). Elsewhere text like "5.1.1" is only text.
    enhanced: bool,
}
impl Reply {
    /// A completion (2xx). Intermediate replies (3xx: 334, 354) are
    /// expected by their own code where they belong, never as success.
    fn positive(&self) -> bool {
        (200..300).contains(&self.code)
    }
    /// The reply's text, its lines joined. RFC 2034 §4: each line of a
    /// multi-line reply starts with the same enhanced code; it is kept on
    /// the first line only.
    fn text(&self) -> String {
        let code = self.enhanced().map(|_| {
            self.lines[0]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_owned()
        });
        let mut out = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            let line = match &code {
                Some(code) if i > 0 => line
                    .strip_prefix(code.as_str())
                    .map_or(line.as_str(), str::trim_start),
                _ => line.as_str(),
            };
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(line);
        }
        out
    }
    /// The enhanced status code (RFC 3463) the reply starts with, if any.
    /// Only one whose class agrees with the reply code's (RFC 2034 §4).
    fn enhanced(&self) -> Option<(u8, u16, u16)> {
        if !self.enhanced {
            return None;
        }
        enhanced_code(self.lines.first()?)
            .filter(|(class, ..)| u16::from(*class) == self.code / 100)
    }
    /// "Too many recipients" (RFC 5321 §4.5.3.1.10): 452, or 4.5.3. The
    /// recipients refused for it go in another transaction.
    fn too_many_recipients(&self) -> bool {
        self.code == 452 && self.enhanced().is_none_or(|e| e == (4, 5, 3))
            || self.enhanced() == Some((4, 5, 3))
    }
    /// The server's text, with what its enhanced code means in front when
    /// the text alone is unclear.
    fn explained(&self) -> String {
        match self.enhanced().and_then(|(c, s, d)| meaning(c, s, d)) {
            Some(meaning) => format!("{meaning} ({} {})", self.code, self.text()),
            None => format!("{} {}", self.code, self.text()),
        }
    }
}

/// An enhanced status code at the start of a reply line: `5.1.1 …`.
pub(crate) fn enhanced_code(line: &str) -> Option<(u8, u16, u16)> {
    let code = line.split_whitespace().next()?;
    let mut parts = code.split('.');
    fn digits(p: &str, most: usize) -> Option<&str> {
        (!p.is_empty() && p.len() <= most && p.bytes().all(|b| b.is_ascii_digit())).then_some(p)
    }
    // RFC 3463 §2: subject and detail are 1–3 digits each.
    let class: u8 = digits(parts.next()?, 1)?.parse().ok()?;
    let subject: u16 = digits(parts.next()?, 3)?.parse().ok()?;
    let detail: u16 = digits(parts.next()?, 3)?.parse().ok()?;
    (parts.next().is_none() && matches!(class, 2 | 4 | 5)).then_some((class, subject, detail))
}

/// What an enhanced status code (RFC 3463, and the IANA registry) means,
/// for the codes people most often meet.
pub(crate) fn meaning(class: u8, subject: u16, detail: u16) -> Option<&'static str> {
    if class == 2 {
        return None;
    }
    Some(match (subject, detail) {
        (1, 1) => t!("sync-smtp-that-mailbox-doesnt-exist"),
        (1, 2) => t!("sync-smtp-that-domain-doesnt-exist-or-takes"),
        (1, 3) => t!("sync-smtp-that-address-isnt-valid"),
        (1, 6) => t!("sync-smtp-that-person-has-moved-and-no"),
        (1, 7) | (1, 8) => t!("sync-smtp-the-server-wont-send-from-this"),
        (1, 10) => t!("sync-smtp-that-domain-takes-no-mail-null"),
        (2, 1) => t!("sync-smtp-that-mailbox-isnt-taking-mail-now"),
        (2, 2) => t!("sync-smtp-that-mailbox-is-full"),
        (2, 3) | (3, 4) => t!("sync-smtp-the-message-is-too-large"),
        (3, 1) => t!("sync-smtp-the-servers-storage-is-full"),
        (4, 1) | (4, 2) | (4, 7) => t!("sync-smtp-the-recipients-server-couldnt-be-reached"),
        (4, 4) => t!("sync-smtp-the-recipients-domain-couldnt-be-routed"),
        (5, 3) => t!("sync-smtp-too-many-recipients-for-one-message"),
        (6, _) => t!("sync-smtp-the-server-cant-take-this-messages"),
        (7, 0) | (7, 1) => t!("sync-smtp-the-server-refused-this-by-its"),
        (7, 8) | (7, 9) => t!("sync-smtp-the-sign-in-wasnt-accepted"),
        (7, 13) => t!("sync-smtp-this-account-is-disabled"),
        (7, 23) => t!("sync-smtp-spf-says-this-server-may-not"),
        (7, 25) | (7, 26) | (7, 27) => t!("sync-smtp-the-message-failed-the-receiving-servers"),
        (7, 30) => t!("sync-smtp-the-server-cant-keep-the-message"),
        (_, _) if class == 4 => t!("sync-smtp-the-server-cant-take-this-now"),
        _ => return None,
    })
}
/// A server's refusal, with what it said.
#[derive(Debug)]
pub(crate) struct Refused(pub(crate) String);
impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Refused {}

/// The outgoing server refused to fetch a message by its IMAP URL (BURL,
/// RFC 4468 §3), as the first transaction: nobody was sent it, so it can
/// be sent again as itself.
#[derive(Debug)]
pub(crate) struct BurlRefused(pub(crate) Refused);
impl std::fmt::Display for BurlRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for BurlRefused {}

/// A stream whose reads may be told to wait longer than usual.
trait Patience {
    fn wait_for(&mut self, wait: Option<Duration>);
    /// The TLS channel binding (SCRAM-PLUS), where the stream is TLS.
    fn binding(&self) -> Vec<u8> {
        Vec::new()
    }
    /// More of a transfer the caller bounds itself arrived (`odmr`): the
    /// stream's own budget for one reply starts again.
    fn received(&mut self) {}
}
impl Patience for Wire {
    fn wait_for(&mut self, wait: Option<Duration>) {
        Wire::wait_for(self, wait)
    }
    fn received(&mut self) {
        self.replenish()
    }
}
impl Patience for native_tls::TlsStream<Wire> {
    fn wait_for(&mut self, wait: Option<Duration>) {
        self.get_mut().wait_for(wait)
    }
    fn received(&mut self) {
        self.get_mut().replenish()
    }
    fn binding(&self) -> Vec<u8> {
        sasl::binding(self)
    }
}

/// An SMTP session: commands out, replies in.
struct Session<S: Read + Write> {
    reader: BufReader<S>,
    /// The last EHLO listed ENHANCEDSTATUSCODES (RFC 2034).
    enhanced: bool,
    /// The last EHLO's keywords, as listed (for Settings → Developer → Sync Diagnostics).
    keywords: Vec<String>,
    /// Signed in (AUTH accepted): MAIL FROM then says who submits (RFC
    /// 4954 §5).
    authenticated: bool,
}
impl<S: Read + Write + Patience> Session<S> {
    fn new(stream: S) -> Self {
        Self {
            reader: BufReader::new(stream),
            enhanced: false,
            keywords: Vec::new(),
            authenticated: false,
        }
    }
    fn reply(&mut self) -> Result<Reply> {
        let mut lines = Vec::new();
        let mut first_code = None;
        loop {
            let mut line = String::new();
            let read = match self.reader.by_ref().take(4097).read_line(&mut line) {
                Err(e) if crate::sync::stream::closed_without_goodbye(&e) => 0,
                other => other?,
            };
            ensure!(
                read > 0,
                t!("sync-smtp-the-outgoing-server-closed-the-connection")
            );
            ensure!(
                line.ends_with('\n') && line.len() <= 4096 && lines.len() < 512,
                t!("sync-smtp-the-outgoing-server-sent-an-invalid")
            );
            let line = line.trim_end_matches(['\r', '\n']);
            let code: u16 = line
                .get(..3)
                .and_then(|c| c.parse().ok())
                .with_context(|| t!("sync-smtp-the-outgoing-server-sent-an-invalid"))?;
            let rest = line.get(3..).unwrap_or("");
            // Every line of a reply carries the same code (RFC 5321 §4.2.1).
            if let Some(first) = first_code {
                ensure!(
                    first == code,
                    t!("sync-smtp-the-outgoing-server-sent-an-invalid")
                );
            }
            first_code = Some(code);
            ensure!(
                rest.is_empty() || rest.starts_with(['-', ' ']),
                t!("sync-smtp-the-outgoing-server-sent-an-invalid")
            );
            lines.push(rest.get(1..).unwrap_or("").to_owned());
            if !rest.starts_with('-') {
                return Ok(Reply {
                    code,
                    lines,
                    enhanced: self.enhanced,
                });
            }
        }
    }
    /// Writes a command without waiting for its reply.
    fn send(&mut self, line: &str) -> Result<()> {
        ensure!(
            !line.contains(['\r', '\n']),
            t!("sync-smtp-invalid-smtp-command")
        );
        let stream = self.reader.get_mut();
        stream.write_all(line.as_bytes())?;
        stream.write_all(b"\r\n")?;
        Ok(())
    }
    fn flush(&mut self) -> Result<()> {
        self.reader.get_mut().flush()?;
        Ok(())
    }
    fn command(&mut self, line: &str) -> Result<Reply> {
        self.send(line)?;
        self.flush()?;
        self.reply()
    }
    /// A command that must succeed; its refusal names `what`.
    fn expect(&mut self, line: &str, what: &str) -> Result<Reply> {
        let reply = self.command(line)?;
        if !reply.positive() {
            return Err(Refused(format!("{what}: {}", reply.explained())).into());
        }
        Ok(reply)
    }
    fn ehlo(&mut self) -> Result<ServerLimits> {
        // An address literal, as Thunderbird says hello: the computer's own
        // name would be written into every message's Received header.
        let reply = self.command(&format!("EHLO {HELLO}"))?;
        if !reply.positive() {
            // A server from before ESMTP (RFC 5321 §4.1.4): HELO, and no
            // extensions. Without STARTTLS it is only used over TLS.
            if matches!(reply.code, 500 | 502) {
                // HELO takes a domain, not an address literal (RFC 5321
                // §4.1.1.1).
                self.expect(
                    "HELO localhost.localdomain",
                    "The outgoing server refused HELO",
                )?;
                self.enhanced = false;
                self.keywords.clear();
                return Ok(ServerLimits::default());
            }
            return Err(Refused(t!(
                "sync-smtp-the-outgoing-server-refused-ehlo",
                explained = reply.explained()
            ))
            .into());
        }
        let limits = server_limits(reply.lines.iter().skip(1).map(String::as_str));
        self.enhanced = limits.enhanced;
        self.keywords = reply.lines.iter().skip(1).cloned().collect();
        Ok(limits)
    }
    /// Signs in with the best mechanism the server offers.
    fn authenticate(
        &mut self,
        endpoint: &Endpoint,
        limits: &ServerLimits,
        secret: &str,
    ) -> Result<()> {
        let order: &[sasl::Mechanism] = if endpoint.kerberos {
            &sasl::KERBEROS_ORDER
        } else if endpoint.oauth {
            &sasl::TOKEN_ORDER
        } else {
            &sasl::PASSWORD_ORDER
        };
        // Acting as another identity: only mechanisms that carry it.
        let acting = !endpoint.act_as.is_empty();
        let order = sasl::Mechanism::acting_order(order, acting);
        let bound = !self.reader.get_ref().binding().is_empty();
        // The client certificate signs in where the server takes it (RFC
        // 4422 Appendix A), before any other way.
        let external = endpoint.client_certificate.is_some()
            && sasl::Mechanism::choose(
                &[sasl::Mechanism::External],
                limits.auth.iter().map(String::as_str),
            )
            .is_some();
        let mechanism = external
            .then_some(sasl::Mechanism::External)
            .or_else(|| {
                sasl::Mechanism::choose_bound(&order, limits.auth.iter().map(String::as_str), bound)
            })
            .with_context(|| {
                if acting && !limits.auth.is_empty() {
                    t!(
                        "sync-sasl-no-sign-in-can-act-as",
                        host = endpoint.host,
                        name = endpoint.act_as
                    )
                } else if limits.auth.is_empty() {
                    t!(
                        "sync-smtp-offers-no-sign-in-method-picacho",
                        host = endpoint.host
                    )
                } else {
                    t!(
                        "sync-smtp-offers-no-sign-in-method-it-offers",
                        host = endpoint.host,
                        methods = limits.auth.join(", ")
                    )
                }
            })?;
        let mut exchange = sasl::Exchange::new(
            mechanism,
            sasl::Credentials {
                user: endpoint.user.clone(),
                secret: secret.to_owned(),
                host: endpoint.host.clone(),
                port: endpoint.port,
                binding: self.reader.get_ref().binding(),
                service: "smtp",
            },
        )
        .acting_as(&endpoint.act_as);
        // RFC 4954 §4: the first message may go with the command, where the
        // line stays within 512 octets; otherwise it answers the server's
        // empty challenge.
        let first = exchange.initial()?.map(|first| {
            if first.is_empty() {
                "=".to_owned()
            } else {
                sasl::encode(&first)
            }
        });
        let inline = format!("AUTH {} ", mechanism.name());
        let mut reply = match first {
            Some(first) if inline.len() + first.len() + 2 <= 512 => {
                self.command(&format!("{inline}{first}"))?
            }
            Some(first) => {
                let reply = self.command(&format!("AUTH {}", mechanism.name()))?;
                if reply.code == 334 {
                    self.command(if first == "=" { "" } else { &first })?
                } else {
                    reply
                }
            }
            None => self.command(&format!("AUTH {}", mechanism.name()))?,
        };
        loop {
            match reply.code {
                235 => {
                    // A server may send SCRAM's signature with its success.
                    // With ENHANCEDSTATUSCODES the text starts `2.7.0 `.
                    let extra = reply
                        .lines
                        .first()
                        .map(|t| match reply.enhanced() {
                            Some(_) => t.split_once(' ').map_or("", |(_, rest)| rest.trim()),
                            None => t.trim(),
                        })
                        .and_then(|t| sasl::decode(t).ok())
                        .filter(|d| d.starts_with(b"v="));
                    exchange.finish(extra.as_deref())?;
                    self.authenticated = true;
                    return Ok(());
                }
                334 => {
                    let challenge = sasl::decode(reply.lines.first().map_or("", String::as_str))?;
                    match exchange.step(&challenge) {
                        Ok(answer) => reply = self.command(&sasl::encode(&answer))?,
                        Err(e) => {
                            // "*" cancels; the server answers 501.
                            let _ = self.command("*");
                            return Err(e);
                        }
                    }
                }
                _ => {
                    // RFC 4954 §6 and RFC 3463: 535 5.7.8 and the like say
                    // why; the mechanism's own reason (SCRAM's e=) follows.
                    let why = match exchange.refusal() {
                        Some(reason) => format!("{} ({reason})", reply.explained()),
                        None => reply.explained(),
                    };
                    return Err(Refused(t!(
                        "sync-smtp-refused-the-sign-in-with",
                        host = endpoint.host,
                        name = mechanism.name(),
                        why = why
                    ))
                    .into());
                }
            }
        }
    }
    /// The message with dots stuffed and the end-of-data line (DATA).
    fn data(&mut self, bytes: &[u8]) -> Result<Reply> {
        let reply = self.command("DATA")?;
        if reply.code != 354 {
            return Err(Refused(t!(
                "sync-smtp-the-server-refused-the-message",
                explained = reply.explained()
            ))
            .into());
        }
        // Stuffed a piece at a time as it goes out: a whole stuffed copy was
        // a second message's worth of memory (with attachments, a hundred
        // megabytes and more).
        dot_stuff_into(bytes, self.reader.get_mut())?;
        self.flush()?;
        // RFC 5321 §4.1.1.4: only a 2xx after the final dot accepts it.
        let reply = self.final_reply()?;
        if !reply.positive() {
            return Err(Refused(t!(
                "sync-smtp-the-server-refused-the-message",
                explained = reply.explained()
            ))
            .into());
        }
        Ok(reply)
    }
    /// The message as is, in BDAT chunks (CHUNKING); with PIPELINING all
    /// chunks go before their replies are read.
    fn bdat(&mut self, bytes: &[u8], pipelining: bool) -> Result<Reply> {
        const CHUNK: usize = 1024 * 1024;
        // Replies are read at least every few chunks, so neither side's
        // buffers fill while the other waits (RFC 2920 §3.1).
        const WINDOW: usize = 4;
        let mut chunks: Vec<&[u8]> = bytes.chunks(CHUNK).collect();
        if chunks.is_empty() {
            // An empty message is `BDAT 0 LAST`.
            chunks.push(&[]);
        }
        let last = chunks.len() - 1;
        let mut pending = 0;
        let mut reply = None;
        for (i, chunk) in chunks.iter().enumerate() {
            let command = if i == last {
                format!("BDAT {} LAST", chunk.len())
            } else {
                format!("BDAT {}", chunk.len())
            };
            self.send(&command)?;
            self.reader.get_mut().write_all(chunk)?;
            pending += 1;
            if !pipelining || i == last || pending >= WINDOW {
                self.flush()?;
                while pending > 0 {
                    let r = if pending == 1 && i == last {
                        self.final_reply()?
                    } else {
                        self.reply()?
                    };
                    pending -= 1;
                    if !r.positive() {
                        return Err(Refused(t!(
                            "sync-smtp-the-server-refused-the-message",
                            explained = r.explained()
                        ))
                        .into());
                    }
                    reply = Some(r);
                }
            }
        }
        reply.with_context(|| t!("sync-smtp-no-reply-to-the-message"))
    }
    /// The message named by an IMAP URL, which the server fetches (BURL,
    /// RFC 4468), as the whole of the message.
    fn burl(&mut self, url: &str) -> Result<Reply> {
        self.send(&format!("BURL {url} LAST"))?;
        self.flush()?;
        let reply = self.final_reply()?;
        if !reply.positive() {
            // RFC 4468 §3: a refused BURL ends the transaction with nothing
            // delivered, so the message can still be sent another way.
            return Err(BurlRefused(Refused(t!(
                "sync-smtp-the-server-couldnt-fetch-the-message",
                explained = reply.explained()
            )))
            .into());
        }
        Ok(reply)
    }
    /// The reply to the end of a message: servers may check it first, so
    /// it is waited for longer (RFC 5321 suggests ten minutes).
    fn final_reply(&mut self) -> Result<Reply> {
        self.reader
            .get_mut()
            .wait_for(Some(Duration::from_secs(600)));
        let reply = self.reply();
        self.reader.get_mut().wait_for(None);
        reply
    }
}

/// Connects, secures and signs in to an outgoing server: TLS from the
/// first byte or STARTTLS (`Endpoint::implicit_tls`), never in the clear.
/// A server that offers no sign-in at all (a relay that knows its senders
/// by their network) is sent to without one.
fn open(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<(Session<native_tls::TlsStream<Wire>>, ServerLimits)> {
    // The account's network, for the connection and everything signing in
    // asks for (Kerberos).
    let _route = endpoint.route.as_deref().map(crate::sync::proxy::scope);
    let socket = crate::sync::transport::tcp(
        crate::sync::proxy::Service::Smtp,
        &endpoint.host,
        endpoint.port,
    )?;
    // The account's client certificate, where it has one.
    let certificate = match &endpoint.client_certificate {
        Some(account) => crate::sync::client_tls::of(account, true)?,
        None => None,
    };
    // The server's greeting, for Settings → Developer → Sync Diagnostics.
    let said;
    let mut session = if endpoint.implicit_tls {
        let stream = crate::sync::trust::connect_as(
            tls,
            certificate.as_deref(),
            &endpoint.host,
            endpoint.port,
            crate::sync::trust::Upgrade::None,
            socket,
        )
        .map_err(|e| {
            anyhow::anyhow!(t!(
                "sync-smtp-tls-with-failed",
                host = endpoint.host,
                error = e.to_string()
            ))
        })?;
        let mut session = Session::new(stream);
        let greeting = session.reply()?;
        ensure!(
            greeting.code == 220,
            t!(
                "sync-smtp-refused-the-connection",
                host = endpoint.host,
                explained = greeting.explained()
            )
        );
        said = greeting.text();
        session
    } else {
        let mut plain = Session::new(socket);
        let greeting = plain.reply()?;
        said = greeting.text();
        ensure!(
            greeting.code == 220,
            t!(
                "sync-smtp-refused-the-connection",
                host = endpoint.host,
                explained = greeting.explained()
            )
        );
        let limits = plain.ehlo()?;
        // Never send credentials or mail unencrypted.
        ensure!(
            limits.starttls,
            t!(
                "sync-smtp-doesnt-offer-starttls-on-port-picacho",
                host = endpoint.host,
                port = endpoint.port
            )
        );
        let reply = plain.command("STARTTLS")?;
        ensure!(
            reply.code == 220,
            t!(
                "sync-smtp-refused-starttls",
                host = endpoint.host,
                explained = reply.explained()
            )
        );
        // Anything sent before the handshake could be an attacker's.
        ensure!(
            plain.reader.buffer().is_empty(),
            t!(
                "sync-smtp-unexpected-data-from-before-encryption-started",
                host = endpoint.host
            )
        );
        let stream = crate::sync::trust::connect_as(
            tls,
            certificate.as_deref(),
            &endpoint.host,
            endpoint.port,
            crate::sync::trust::Upgrade::Smtp,
            plain.reader.into_inner(),
        )
        .map_err(|e| {
            anyhow::anyhow!(t!(
                "sync-smtp-tls-with-failed",
                host = endpoint.host,
                error = e.to_string()
            ))
        })?;
        Session::new(stream)
    };
    let limits = session.ehlo()?;
    crate::sync::health::note_server(
        crate::sync::health::Server::new(
            crate::sync::health::Protocol::Smtp,
            &endpoint.host,
            endpoint.port,
            &session.keywords,
            &limits.auth,
        )
        .detail("greeting", said),
    );
    // A relay that takes mail by its senders' network offers no AUTH.
    // An access token, or Kerberos, is only for servers that sign in: one
    // offering no sign-in then is refused, not sent mail unauthenticated.
    if !limits.auth.is_empty() || endpoint.oauth || endpoint.kerberos {
        session.authenticate(endpoint, &limits, secret)?;
    }
    Ok((session, limits))
}

/// Signs in to an outgoing server and leaves: checks a sending address's
/// own server before it is saved.
pub(crate) fn check_server(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<()> {
    let (mut session, _) = open(endpoint, secret, tls)?;
    let _ = session.command("QUIT");
    Ok(())
}

/// Delivers `d`. With `hold_until` (a Unix time) the server holds it and
/// sends it then (FUTURERELEASE's HOLDUNTIL or HOLDFOR, `hold_for`); a
/// server that can't, or not
/// that far ahead, is left before anything is sent, with `NoServerHold`.
pub(crate) fn deliver(
    a: &Account,
    d: &Draft,
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    hold_until: Option<i64>,
    keys: &Keys,
) -> Result<Delivered> {
    let mut delivered = if d.encrypt && !d.bcc.trim().is_empty() {
        deliver_bcc_apart(a, d, endpoint, secret, tls, hold_until, keys)?
    } else {
        let (bytes, envelope) = protected_alone(build(a, d, false)?, d, keys)?;
        deliver_bytes(
            a, d, &envelope, bytes, endpoint, secret, tls, hold_until, None,
        )?
    };
    // RFC 5322 §3.6.3: what went out has no Bcc field; the sender's own
    // copy (in Sent) keeps it, so it shows whom the message also went to.
    delivered.raw = with_bcc(delivered.raw, d)?;
    Ok(delivered)
}

/// Encrypted with Bcc: the Bcc recipients' keys would be listed in the
/// copy everyone gets (each encrypted session key names its key), telling
/// To and Cc who else got it. Each Bcc recipient gets a copy of their own
/// instead, encrypted to them alone and the sender; its To and Cc are the
/// message's, with no Bcc field (RFC 5322 §3.6.3), and its envelope names
/// only them. The result is the To/Cc copy (or, with no To or Cc, the first
/// Bcc copy), for Sent.
fn deliver_bcc_apart(
    a: &Account,
    d: &Draft,
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    hold_until: Option<i64>,
    keys: &Keys,
) -> Result<Delivered> {
    let visible = Draft {
        bcc: String::new(),
        ..d.clone()
    };
    let mut delivered = None;
    // One message, however many copies: the same Message-ID in each, so
    // replies thread together.
    let message_id = message_id_for(a, d)?;
    if !recipients(&d.to)?.is_empty() || !recipients(&d.cc)?.is_empty() {
        let message = build_to(a, &visible, false, None, Some(&message_id))?;
        let (bytes, envelope) = protected_alone(message, &visible, keys)?;
        delivered = Some(deliver_bytes(
            a, &visible, &envelope, bytes, endpoint, secret, tls, hold_until, None,
        )?);
    }
    for (n, (_, address)) in recipients(&d.bcc)?.into_iter().enumerate() {
        let message = build_to(a, &visible, false, Some(&address), Some(&message_id))?;
        let (bytes, envelope) = protected_alone(message, &visible, keys)?;
        // Each transaction its own envelope id (RFC 3461 §4.4, RFC 3885
        // §3.2: never reused by another message).
        let copy = Draft {
            id: format!("{}-bcc{}", d.id, n + 1),
            ..visible.clone()
        };
        let alone = deliver_bytes(
            a, &copy, &envelope, bytes, endpoint, secret, tls, hold_until, None,
        );
        let alone = match delivered {
            Some(_) => alone.with_context(|| {
                t!("sync-smtp-the-message-went-to-its-other", address = address)
            })?,
            None => alone?,
        };
        match &mut delivered {
            Some(first) => first.tracking.extend(alone.tracking),
            None => delivered = Some(alone),
        }
    }
    delivered.with_context(|| t!("sync-smtp-add-at-least-one-recipient"))
}

/// A new Message-ID at `address`'s domain (RFC 5322 §3.6.4): random
/// (a version 4 UUID), so unique, and naming nothing about the computer.
/// An internationalized domain is written as ASCII (IDNA).
pub(crate) fn new_message_id(address: &str) -> String {
    let domain = address
        .rsplit_once('@')
        .and_then(|(_, domain)| idna::domain_to_ascii(domain).ok())
        .filter(|d| !d.is_empty() && !d.contains(['<', '>', ' ', '[', ']']))
        .unwrap_or_else(|| "localhost".into());
    format!("<{}@{domain}>", uuid::Uuid::new_v4().simple())
}
/// The Message-ID `d` is sent with: the one chosen for it
/// (`Draft::message_id`) when it is one, else a new one.
pub(crate) fn message_id_for(a: &Account, d: &Draft) -> Result<String> {
    let chosen = d.message_id.trim();
    let well_formed = chosen.len() > 4
        && chosen.len() <= 250
        && chosen.starts_with('<')
        && chosen.ends_with('>')
        && chosen[1..chosen.len() - 1].contains('@')
        && chosen.chars().all(|c| c.is_ascii_graphic())
        && chosen[1..chosen.len() - 1]
            .chars()
            .all(|c| !matches!(c, '<' | '>'));
    if well_formed {
        return Ok(chosen.to_owned());
    }
    Ok(new_message_id(&from_address(a, d)?))
}
/// The address a draft is sent from, as Message-IDs name its domain: the
/// alias's, else the sending address's or the account's (with its plus
/// tag, as From names it).
pub(crate) fn from_address(a: &Account, d: &Draft) -> Result<String> {
    if !d.send_as.trim().is_empty() {
        return Ok(d.send_as.trim().to_owned());
    }
    Ok(sender(a, d)?.1.email.to_string())
}
/// `from_address` without the plus tag: the address of the mailbox the
/// draft goes from, as rules for a sender name it (`you@domain` covers
/// `you+tag@domain`, as the composer has it).
pub(crate) fn mailbox_address(a: &Account, d: &Draft) -> Result<String> {
    if !d.send_as.trim().is_empty() {
        return Ok(d.send_as.trim().to_owned());
    }
    Ok(untagged_sender(a, d)?.1.email.to_string())
}
/// The Message-ID a built message has.
#[cfg(test)]
fn message_id_of(message: &Built) -> String {
    message
        .headers()
        .get_raw("Message-ID")
        .unwrap_or_default()
        .to_owned()
}

/// `raw` with the draft's Bcc field added in front, for the sender's own
/// copy; as it is without Bcc recipients. Outside any signature or
/// encryption, which cover the body part only (RFC 3156 §5, RFC 8551).
pub(crate) fn with_bcc(raw: Vec<u8>, d: &Draft) -> Result<Vec<u8>> {
    let mut list = lettre::message::Mailboxes::new();
    for (name, address) in recipients(&d.bcc)? {
        list.push(Mailbox::new(name, address.parse()?));
    }
    if list.iter().next().is_none() {
        return Ok(raw);
    }
    let mut headers = header::Headers::new();
    headers.set(header::Bcc::from(list));
    // In place: no second copy of the whole message.
    let mut raw = raw;
    raw.splice(0..0, headers.to_string().into_bytes());
    Ok(raw)
}

/// What the server can be told to fetch instead of being sent the
/// message: an URLAUTH-authorized IMAP URL (RFC 4467) for BURL (RFC 4468).
pub(crate) struct Burl<'a> {
    pub(crate) url: &'a str,
}

/// Whether a server can take the message as a BURL reference.
pub(crate) fn takes_burl(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<bool> {
    // Kept for the send that follows.
    let lease = pool::take(endpoint, secret, tls)?;
    let takes = lease.limits.burl_imap && lease.limits.chunking;
    lease.release();
    Ok(takes)
}

/// Delivers `bytes`, the message built from `d` (`message`, for its
/// envelope). With `burl`, a server offering BURL fetches the message from
/// there rather than being sent it; others are sent `bytes`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn deliver_bytes(
    a: &Account,
    d: &Draft,
    envelope: &lettre::address::Envelope,
    bytes: Vec<u8>,
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    hold_until: Option<i64>,
    burl: Option<Burl<'_>>,
) -> Result<Delivered> {
    let failed = t!("sync-smtp-smtp-delivery-failed-your-draft-has");
    let mut lease = pool::take(endpoint, secret, tls).context(failed)?;
    let limits = lease.limits.clone();
    let limit = limits.size.unwrap_or(DEFAULT_LIMIT);
    // As the server will count it (RFC 1870 §4): with DATA, every line
    // ending a CRLF; with BDAT, the bytes as they are.
    let size = if limits.chunking {
        bytes.len()
    } else {
        data_size(&bytes)
    };
    if size > limit {
        // Nothing was sent: the session serves the smaller one that may
        // follow (`manage::outgoing`).
        lease.release();
        return Err(MessageTooLarge {
            size,
            limit,
            host: endpoint.host.clone(),
        }
        .into());
    }
    if a.require_tls {
        ensure!(
            limits.require_tls,
            t!(
                "sync-smtp-cant-promise-this-message-stays-encrypted",
                host = endpoint.host,
                email = a.email
            )
        );
    }
    // Held for later: until when, or for how long.
    let hold = match hold_until {
        None => None,
        Some(at) => match hold_for(&limits, at, chrono::Utc::now().timestamp()) {
            Some(hold) => Some(hold),
            None => {
                lease.release();
                return Err(NoServerHold.into());
            }
        },
    };
    let from = envelope.from().map(|f| f.to_string()).unwrap_or_default();
    // An internationalized domain with a plain local part goes as its
    // ASCII form (punycode), so a server without SMTPUTF8 takes it.
    let from = ascii_domain(&from);
    let mut mail = format!("MAIL FROM:<{from}>");
    if limits.size_offered {
        mail.push_str(&format!(" SIZE={size}"));
    }
    if let Some(auth) = auth_parameter(endpoint, lease.session.authenticated) {
        mail.push_str(&auth);
    }
    let non_ascii = envelope
        .from()
        .into_iter()
        .chain(envelope.to())
        .any(|address| !ascii_domain(AsRef::<str>::as_ref(address)).is_ascii());
    // A header in UTF-8 itself (not encoded words) needs SMTPUTF8 too
    // (RFC 6532 §3: such a message is an internationalized one).
    let head_end = memchr::memmem::find(&bytes, b"\r\n\r\n").unwrap_or(bytes.len());
    let utf8_headers = !bytes[..head_end].is_ascii();
    if utf8_headers && !non_ascii && limits.utf8 {
        mail.push_str(" SMTPUTF8");
    }
    if non_ascii {
        ensure!(
            limits.utf8,
            t!(
                "sync-smtp-cant-send-to-or-from-addresses",
                host = endpoint.host
            )
        );
        mail.push_str(" SMTPUTF8");
    }
    // BURL's chunk is a BDAT-style transfer (RFC 4468 §3 needs CHUNKING).
    let burl = burl.filter(|_| limits.burl_imap && limits.chunking);
    // Binary content (NULs, bare CR, very long lines) goes as BINARYMIME,
    // which only BDAT can carry; otherwise 8BITMIME for 8-bit text.
    let binary = needs_binary(&bytes) && limits.binary_mime && limits.chunking && burl.is_none();
    if binary {
        mail.push_str(" BODY=BINARYMIME");
    } else if !bytes.is_ascii() && limits.eight_bit {
        mail.push_str(" BODY=8BITMIME");
    }
    let receipts = d.asks_delivery_receipt(a) && limits.dsn;
    // RFC 3885: with receipts, the message is tracked where the server
    // keeps tracking data; its ENVID is then unique (§3.2: `local@host`).
    let tracking = (receipts && limits.mtrk).then(|| tracking_secret(&d.id, &from));
    if receipts {
        // RFC 3461 §4.3, §4.4: what a failure returns (the headers unless
        // asked otherwise), identified by the draft.
        let envid = tracking
            .as_ref()
            .map_or(d.id.as_str(), |(envid, _)| envid.as_str());
        mail.push_str(&format!(" RET={} ENVID={}", a.dsn.ret(), xtext(envid)));
    }
    if let Some((_, secret)) = &tracking {
        mail.push_str(&format!(" MTRK={}", tracking_certifier(secret)));
    }
    // RFC 4405 §4.1: the message's purported responsible address.
    if limits.submitter
        && let Some(pra) = responsible_address(&bytes)
    {
        mail.push_str(&format!(" SUBMITTER={}", xtext(&ascii_domain(&pra))));
    }
    // RFC 4141 §4.2: a message whose parts say which conversions they
    // permit (Content-Convert, as a forwarded fax may) has the transfer
    // service hold to them, where it can.
    if limits.conperm && converts(&bytes) {
        mail.push_str(" CONPERM");
    }
    if let Some(keywords) = limits.no_soliciting.then(|| solicitation(&bytes)).flatten() {
        mail.push_str(&format!(" SOLICIT={keywords}"));
    }
    if a.require_tls {
        mail.push_str(" REQUIRETLS");
    }
    if let Some(hold) = hold {
        mail.push_str(&hold.parameter());
    }
    // Priority (RFC 6710): only where it isn't the default, since a server
    // may lower it for senders it doesn't trust; that's the server's to do.
    if limits.mt_priority && !d.priority.is_normal() {
        // In the profile's own range (RFC 6710 §5, Appendices): MIXER's
        // levels are -4 and 4; STANAG 4406's six, NSEP's five, start at 0.
        let level = match (limits.mt_profile.as_str(), d.priority.mt_priority()) {
            ("STANAG4406", p) if p < 0 => 0,
            ("STANAG4406", _) => 5,
            ("NSEP", p) if p < 0 => 0,
            ("NSEP", _) => 3,
            (_, p) => p,
        };
        mail.push_str(&format!(" MT-PRIORITY={level}"));
    }
    // A time limit (RFC 2852). Not with a held message, whose release
    // would count against it.
    if hold.is_none()
        && let Some(minimum) = limits.deliver_by
        && let Some(by) = DeliverBy::of(a)
    {
        mail.push_str(&format!(" BY={}", by.parameter(minimum)));
    }
    let rcpt = |to: &lettre::Address| {
        let mut line = format!("RCPT TO:<{}>", ascii_domain(to.as_ref()));
        // RFC 7293 §3.1: refused if the mailbox changed owner since mail
        // was first heard from it, where the server checks.
        if limits.rrvs
            && let Some((_, since)) = d
                .valid_since
                .iter()
                .find(|(addr, _)| addr.eq_ignore_ascii_case(to.as_ref()))
        {
            line.push_str(&format!(" RRVS={}", rrvs_time(*since)));
        }
        if receipts {
            // RFC 3461 §4.1: the reports the account asks for.
            line.push_str(&format!(" NOTIFY={}", a.dsn.notify()));
            // The address as written, so a report names it (RFC 3461 §4.2).
            // Non-ASCII ones would need RFC 6533's utf-8-addr form; left out.
            let to: &str = to.as_ref();
            if to.is_ascii() {
                line.push_str(&format!(" ORCPT=rfc822;{}", xtext(to)));
            } else {
                // RFC 6533 §3: utf-8-addr-xtext, `\x{…}` for what isn't
                // printable ASCII (and `+`, `=`, `\`).
                let encoded: String = to
                    .chars()
                    .map(|c| match c {
                        '!'..='~' if !matches!(c, '+' | '=' | '\\') => c.to_string(),
                        c => format!("\\x{{{:X}}}", c as u32),
                    })
                    .collect();
                line.push_str(&format!(" ORCPT=utf-8;{encoded}"));
            }
        }
        line
    };
    let recipients: Vec<&lettre::Address> = envelope.to().iter().collect();
    let mut body = |session: &mut Session<pool::Tls>| {
        if let Some(burl) = &burl {
            session.burl(burl.url)
        } else if limits.chunking {
            session.bdat(&bytes, limits.pipelining)
        } else {
            session.data(&bytes)
        }
    };
    send_to_all(
        &mut lease,
        Peer {
            endpoint,
            secret,
            tls,
        },
        &mail,
        &recipients,
        &rcpt,
        &mut body,
        Wording::Draft {
            failed,
            from: &from,
        },
    )?;
    // Accepted; kept for the next send, or a goodbye whose failure
    // doesn't matter.
    lease.release();
    Ok(Delivered {
        raw: bytes,
        receipts_unsupported: d.asks_delivery_receipt(a) && !limits.dsn,
        tracking: tracking
            .map(|(envid, secret)| Tracking {
                envid,
                secret,
                server: endpoint.host.clone(),
            })
            .into_iter()
            .collect(),
        etrn: limits.etrn,
        atrn: limits.atrn,
    })
}

/// A message's tracking (RFC 3885 §3): its unique envelope id (the draft
/// id at the sender's domain, §3.2) and a random secret A (32 octets,
/// base64) kept for tracking queries. An envelope id longer than ENVID's
/// 100 characters has the domain's SHA-1 (base64, unpadded) in its place.
pub(crate) fn tracking_secret(draft: &str, from: &str) -> (String, String) {
    use base64::Engine as _;
    let address = ascii_domain(from);
    let host = address
        .rsplit_once('@')
        .map_or("picacho.invalid", |(_, d)| d);
    let mut envid = format!("{draft}@{host}");
    if xtext(&envid).len() > 100 {
        let hashed = base64::engine::general_purpose::STANDARD_NO_PAD
            .encode(openssl::sha::sha1(host.as_bytes()));
        envid = format!("{draft}@{hashed}");
    }
    let mut a = [0u8; 32];
    let _ = openssl::rand::rand_bytes(&mut a);
    (envid, base64::engine::general_purpose::STANDARD.encode(a))
}
/// The MTRK certifier (RFC 3885 §3.1): base64 of SHA-1 of the secret.
pub(crate) fn tracking_certifier(secret: &str) -> String {
    use base64::Engine as _;
    let a = base64::engine::general_purpose::STANDARD
        .decode(secret)
        .unwrap_or_default();
    let b = openssl::sha::sha1(&a);
    base64::engine::general_purpose::STANDARD.encode(b)
}
/// RRVS's time (RFC 7293 §3.1): an RFC 3339 date-time in UTC.
pub(crate) fn rrvs_time(t: i64) -> String {
    chrono::DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}
/// Whether any part of a message has a Content-Convert field (RFC 4141
/// §6.1): conversions its originator permits.
pub(crate) fn converts(bytes: &[u8]) -> bool {
    fn walk(p: &mailparse::ParsedMail) -> bool {
        use mailparse::MailHeaderMap;
        p.headers.get_first_value("Content-Convert").is_some() || p.subparts.iter().any(walk)
    }
    memchr::memmem::find(bytes, b"Content-Convert").is_some()
        && mailparse::parse_mail(bytes).is_ok_and(|p| walk(&p))
}
/// The most solicitation keywords MAIL FROM's SOLICIT= carries, and the
/// longest one: keywords are reverse domain names with a class
/// (`net.example:ADV`, RFC 3865 §2), and the parameter shares the
/// command's 512 octets with the others.
const MAX_SOLICIT_KEYWORDS: usize = 16;
const MAX_SOLICIT_KEYWORD: usize = 64;
const MAX_SOLICIT: usize = 256;
/// The SOLICIT= value (RFC 3865 §4) for a message that says it is a
/// solicitation: the keywords of its first Solicitation field (§3),
/// comma-separated. Keywords that aren't well formed are left out, so
/// nothing a sender wrote can break the command. `None` where it has none.
fn solicitation(bytes: &[u8]) -> Option<String> {
    let (headers, _) = mailparse::parse_headers(bytes).ok()?;
    let value = headers
        .iter()
        .find(|h| h.get_key_ref().eq_ignore_ascii_case("Solicitation"))?
        .get_value();
    let well_formed = |k: &&str| {
        k.len() <= MAX_SOLICIT_KEYWORD
            && k.starts_with(|c: char| c.is_ascii_alphabetic())
            && k.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | ':' | '_'))
    };
    let mut keywords: Vec<&str> = Vec::new();
    let mut length = 0;
    for k in value.split(',').map(str::trim).filter(well_formed) {
        if keywords.len() == MAX_SOLICIT_KEYWORDS || length + k.len() + 1 > MAX_SOLICIT {
            break;
        }
        if !keywords.iter().any(|seen| seen.eq_ignore_ascii_case(k)) {
            length += k.len() + 1;
            keywords.push(k);
        }
    }
    (!keywords.is_empty()).then(|| keywords.join(","))
}
/// The purported responsible address of a message (RFC 4407 §2, as RFC
/// 4405 §4.1 uses it): the first Resent-Sender, else Resent-From, else
/// Sender, else From, of its header.
pub(crate) fn responsible_address(bytes: &[u8]) -> Option<String> {
    let (headers, _) = mailparse::parse_headers(bytes).ok()?;
    for name in ["Resent-Sender", "Resent-From", "Sender", "From"] {
        let found = headers
            .iter()
            .find(|h| h.get_key_ref().eq_ignore_ascii_case(name))
            .map(|h| h.get_value());
        if let Some(value) = found
            && let Ok(list) = mailparse::addrparse(&value)
            && let Some(addr) = list.iter().find_map(|a| match a {
                mailparse::MailAddr::Single(s) => Some(s.addr.clone()),
                mailparse::MailAddr::Group(g) => g.addrs.first().map(|s| s.addr.clone()),
            })
        {
            return Some(addr);
        }
    }
    None
}

/// Asks the outgoing server to start delivering the queued mail of
/// `domain` (ETRN, RFC 1985 §5) to its own mail servers: for a domain whose
/// mail server is only sometimes online, as after it comes back. Returns
/// the server's answer.
pub(crate) fn request_queue_run(
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
    domain: &str,
) -> Result<String> {
    let domain = domain.trim();
    ensure!(
        !domain.is_empty()
            && domain
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-.@#".contains(c)),
        t!("sync-smtp-thats-not-a-domain-name")
    );
    let (mut session, limits) = open(endpoint, secret, tls)?;
    ensure!(
        limits.etrn,
        t!(
            "sync-smtp-the-server-cant-start-delivering-queued",
            host = endpoint.host
        )
    );
    let reply = session.command(&format!("ETRN {domain}"))?;
    let _ = session.command("QUIT");
    // RFC 1985 §5: 250 started, 251 already running, 252/253 queued;
    // 458/459 can't now; 500/501 refused.
    ensure!(
        reply.positive(),
        t!(
            "sync-smtp-the-server-refused-to-deliver-queued",
            explained = reply.explained()
        )
    );
    Ok(reply.text())
}

/// The next transaction's recipients from `pending`: at most `batch`, and
/// with RCPTDOMAINMAX (RFC 9422) at most that many different domains.
fn take_batch<'a>(
    pending: &mut Vec<&'a lettre::Address>,
    batch: usize,
    domains: Option<usize>,
) -> Vec<&'a lettre::Address> {
    let Some(most) = domains else {
        return pending.drain(..batch.min(pending.len())).collect();
    };
    let mut seen: Vec<String> = Vec::new();
    let mut these = Vec::new();
    let mut rest = Vec::new();
    for to in pending.drain(..) {
        let domain = to.domain().to_ascii_lowercase();
        let known = seen.contains(&domain);
        if these.len() < batch && (known || seen.len() < most.max(1)) {
            if !known {
                seen.push(domain);
            }
            these.push(to);
        } else {
            rest.push(to);
        }
    }
    *pending = rest;
    these
}
/// The server a send goes to, for a new session where MAILMAX ends one.
#[derive(Clone, Copy)]
struct Peer<'a> {
    endpoint: &'a Endpoint,
    secret: &'a str,
    tls: &'a native_tls::TlsConnector,
}
/// How a send's refusals are worded: a draft's (with `failed` saying it is
/// kept to send again), or a message made elsewhere (`deliver_raw`).
#[derive(Clone, Copy)]
enum Wording<'a> {
    Draft { failed: &'static str, from: &'a str },
    Raw { from: &'a str },
}
/// Sends a message to each of `to`, in as many transactions as the server
/// needs: at most RCPTMAX recipients each and RCPTDOMAINMAX domains (RFC
/// 9422), those refused with "too many recipients" (452, 4.5.3) in the next
/// one after RSET (RFC 5321 §4.5.3.1.10), and past MAILMAX over a new
/// session. `mail` begins each, and `body` sends the message once its
/// recipients are taken. A server that took no recipient in a transaction
/// ends the send; once one transaction was accepted, a refusal says the
/// message reached only some recipients.
fn send_to_all(
    lease: &mut pool::Lease,
    peer: Peer<'_>,
    mail: &str,
    to: &[&lettre::Address],
    rcpt: &dyn Fn(&lettre::Address) -> String,
    body: &mut dyn FnMut(&mut Session<pool::Tls>) -> Result<Reply>,
    wording: Wording<'_>,
) -> Result<()> {
    let host = &peer.endpoint.host;
    let partly = |error: anyhow::Error, sent: usize| -> anyhow::Error {
        match wording {
            _ if sent > 0 => error.context(t!("sync-smtp-the-message-went-to-some-recipients")),
            Wording::Draft { failed, .. } => error.context(failed),
            Wording::Raw { .. } => error,
        }
    };
    let mut pending: Vec<&lettre::Address> = to.to_vec();
    let mut sent = 0;
    while !pending.is_empty() {
        if lease.spent() {
            // The server's limit per connection (RFC 9422 MAILMAX): the
            // rest go over a new one.
            if let Err(e) = lease.reopen(peer.endpoint, peer.secret, peer.tls) {
                return Err(partly(e, sent));
            }
        } else if sent > 0 {
            let reset = lease.session.command("RSET")?;
            ensure!(
                reset.positive(),
                t!(
                    "sync-smtp-refused-to-start-another-message",
                    host = host,
                    explained = reset.explained()
                )
            );
        }
        let batch = lease.limits.rcpt_max.unwrap_or(usize::MAX).max(1);
        let domains = lease.limits.rcpt_domain_max;
        let pipelining = lease.limits.pipelining;
        let these = take_batch(&mut pending, batch, domains);
        lease.begun();
        let replies = transaction(&mut lease.session, mail, &these, rcpt, pipelining)?;
        let sender = &replies[0];
        if !sender.positive() {
            let _ = lease.session.command("QUIT");
            let refused = match wording {
                Wording::Draft { from, .. } => t!(
                    "sync-smtp-the-server-refused-to-send-from-2",
                    from = from,
                    explained = sender.explained()
                ),
                Wording::Raw { from } => t!(
                    "sync-smtp-the-server-refused-to-send-from",
                    address = if from.is_empty() { "<>" } else { from },
                    explained = sender.explained()
                ),
            };
            return Err(partly(Refused(refused).into(), sent));
        }
        let mut later = Vec::new();
        for (to, reply) in these.iter().zip(&replies[1..]) {
            if reply.positive() {
                continue;
            }
            if reply.too_many_recipients() {
                later.push(*to);
                continue;
            }
            let _ = lease.session.command("QUIT");
            let error = anyhow::Error::new(Refused(match wording {
                Wording::Draft { .. } => reply.explained(),
                Wording::Raw { .. } => t!(
                    "sync-smtp-the-server-refused-the-recipient-2",
                    address = to,
                    explained = reply.explained()
                ),
            }));
            return Err(match wording {
                _ if sent > 0 => error.context(t!(
                    "sync-smtp-the-message-went-to-some-recipients-2",
                    to = to
                )),
                Wording::Draft { .. } => {
                    error.context(t!("sync-smtp-the-server-refused-the-recipient", to = to))
                }
                Wording::Raw { .. } => error,
            });
        }
        if later.len() == these.len() {
            let _ = lease.session.command("QUIT");
            bail!(t!(
                "sync-smtp-took-none-of-this-messages-recipients",
                host = host
            ));
        }
        // Those refused for their number go first next time.
        later.append(&mut pending);
        pending = later;
        let accepted = body(&mut lease.session);
        if sent == 0 {
            if let Err(e) = &accepted
                && e.downcast_ref::<BurlRefused>().is_some()
            {
                // Nothing was delivered: the caller may send it as itself.
                let _ = lease.session.command("QUIT");
            }
            if let Err(e) = accepted {
                return Err(partly(e, 0));
            }
        } else {
            // Some recipients already have it: a refused BURL now is a
            // partial send, never one to repeat as a whole.
            accepted
                .map_err(|e| match e.downcast::<BurlRefused>() {
                    Ok(BurlRefused(refused)) => anyhow::Error::new(refused),
                    Err(e) => e,
                })
                .with_context(|| t!("sync-smtp-the-message-went-to-some-recipients"))?;
        }
        sent += 1;
    }
    Ok(())
}
/// MAIL FROM and the RCPT TO of `to`: with PIPELINING all at once and their
/// replies read after; otherwise one by one, stopping if the sender is
/// refused. The first reply is MAIL FROM's.
fn transaction<S: Read + Write + Patience>(
    session: &mut Session<S>,
    mail: &str,
    to: &[&lettre::Address],
    rcpt: &dyn Fn(&lettre::Address) -> String,
    pipelining: bool,
) -> Result<Vec<Reply>> {
    if pipelining {
        session.send(mail)?;
        for t in to {
            session.send(&rcpt(t))?;
        }
        session.flush()?;
        (0..=to.len()).map(|_| session.reply()).collect()
    } else {
        let mut replies = vec![session.command(mail)?];
        if replies[0].positive() {
            for t in to {
                replies.push(session.command(&rcpt(t))?);
            }
        }
        Ok(replies)
    }
}
/// The message's bytes as they go: signed and encrypted with OpenPGP where
/// the draft asks. Bcc recipients are among those encrypted to; the
/// envelope's recipients are exactly who receives it.
/// Your OpenPGP keys and S/MIME certificates, for signing and encrypting.
pub(crate) struct Keys<'a> {
    pub ring: &'a crate::manage::openpgp::Keyring,
    pub certs: &'a crate::manage::smime::Certificates,
}

/// `protected`, letting the built message go before what it made is sent:
/// with its attachments encoded in it, it is as large as the bytes. Gives
/// the bytes and the message's envelope.
pub(crate) fn protected_alone(
    message: Built,
    d: &Draft,
    keys: &Keys,
) -> Result<(Vec<u8>, lettre::address::Envelope)> {
    let bytes = protected(&message, d, keys)?;
    Ok((bytes, message.envelope().clone()))
}

pub(crate) fn protected(message: &Built, d: &Draft, keys: &Keys) -> Result<Vec<u8>> {
    let ring = keys.ring;
    let mut raw = message.formatted()?;
    // With only an S/MIME certificate, S/MIME is how it's protected.
    let smime = d.smime || (!ring.has_own() && (d.sign || d.encrypt));
    if smime && (d.sign || d.encrypt) {
        let envelope = message.envelope();
        let from = envelope.from().map(|f| f.to_string()).unwrap_or_default();
        let to: Vec<String> = envelope.to().iter().map(|t| t.to_string()).collect();
        // RFC 9788 §5.2.1: hide-subject applies to S/MIME as to OpenPGP.
        return crate::manage::smime::protect_with_options(
            keys.certs,
            &raw,
            &from,
            &to,
            d.sign,
            d.encrypt,
            d.encrypt_subject,
        );
    }
    // Mail from an address with a key tells recipients' apps that key
    // (Autocrypt 1.1 §2.1: in every message, signed or not).
    {
        let envelope = message.envelope();
        let from = envelope.from().map(|f| f.to_string()).unwrap_or_default();
        if let Some(header) = ring.autocrypt_header_line(&from) {
            // In place: no second copy of the whole message.
            raw.splice(0..0, header.bytes());
        }
    }
    if !d.sign && !d.encrypt {
        return Ok(raw);
    }
    let envelope = message.envelope();
    let from = envelope.from().map(|f| f.to_string()).unwrap_or_default();
    let to: Vec<String> = envelope.to().iter().map(|t| t.to_string()).collect();
    crate::manage::openpgp::protect(
        &raw,
        &from,
        &to,
        crate::manage::openpgp::Protect {
            sign: d.sign,
            encrypt: d.encrypt,
            subject: d.encrypt_subject,
            // Clearsigning escapes lines starting with "-": a patch's
            // removed lines and headers would no longer apply.
            inline: d.pgp_inline && !d.verbatim,
            ..Default::default()
        },
        ring,
    )
}
/// Sends a message made elsewhere (a read receipt, a redirect, an
/// invitation's answer) from `from` to `to`, as it is, in as many
/// transactions as the server's LIMITS need (`send_to_all`). No delivery
/// receipts are asked for.
pub(crate) fn deliver_raw(
    a: &Account,
    from: &str,
    to: &[String],
    bytes: &[u8],
    endpoint: &Endpoint,
    secret: &str,
    tls: &native_tls::TlsConnector,
) -> Result<()> {
    ensure!(!to.is_empty(), t!("sync-smtp-add-at-least-one-recipient"));
    let named = (!from.is_empty()).then_some(from);
    for address in named.into_iter().chain(to.iter().map(String::as_str)) {
        ensure!(
            !address.contains(['<', '>', '\r', '\n', ' ']) && address.contains('@'),
            t!("sync-smtp-isnt-a-valid-address-2", address = address)
        );
    }
    let mut lease = pool::take(endpoint, secret, tls)?;
    let limits = lease.limits.clone();
    if a.require_tls {
        ensure!(
            limits.require_tls,
            t!(
                "sync-smtp-cant-promise-this-message-stays-encrypted-2",
                host = endpoint.host
            )
        );
    }
    let limit = limits.size.unwrap_or(DEFAULT_LIMIT);
    // RFC 1870 §4: as the server counts it (see `deliver_bytes`).
    let size = if limits.chunking {
        bytes.len()
    } else {
        data_size(bytes)
    };
    ensure!(
        size <= limit,
        t!(
            "sync-smtp-this-message-is-accepts-up-to",
            size = megabytes(size),
            host = endpoint.host,
            limit = megabytes(limit)
        )
    );
    // `from` empty: the null reverse-path, for reports such as read
    // receipts, which must never be answered (RFC 8098 §3).
    let mut mail = format!("MAIL FROM:<{from}>");
    if limits.size_offered {
        mail.push_str(&format!(" SIZE={size}"));
    }
    if let Some(auth) = auth_parameter(endpoint, lease.session.authenticated) {
        mail.push_str(&auth);
    }
    // RFC 6531 §3.4 and RFC 6532 §3: UTF-8 addresses, or headers in UTF-8
    // (such as a message/global-disposition-notification, RFC 6533 §6),
    // need SMTPUTF8.
    let head_end = memchr::memmem::find(bytes, b"\r\n\r\n").unwrap_or(bytes.len());
    let utf8_report = has_global_part(bytes);
    if !from.is_ascii() || to.iter().any(|t| !t.is_ascii()) || utf8_report {
        ensure!(
            limits.utf8,
            t!(
                "sync-smtp-cant-send-to-this-address-no",
                host = endpoint.host
            )
        );
        mail.push_str(" SMTPUTF8");
    } else if !bytes[..head_end].is_ascii() && limits.utf8 {
        mail.push_str(" SMTPUTF8");
    }
    // Binary content (a redirected original with NULs, bare CR or LF, or
    // lines over 998 octets) goes as BINARYMIME, which only BDAT carries
    // (RFC 3030 §3); else 8-bit content only where the server takes it
    // (RFC 6152 §3).
    if needs_binary(bytes) && limits.binary_mime && limits.chunking {
        mail.push_str(" BODY=BINARYMIME");
    } else if !bytes.is_ascii() {
        ensure!(
            limits.eight_bit,
            t!(
                "sync-smtp-cant-take-this-messages-8-bit",
                host = endpoint.host
            )
        );
        mail.push_str(" BODY=8BITMIME");
    }
    if a.require_tls {
        mail.push_str(" REQUIRETLS");
    }
    // RFC 4405 §4.1: even with the null reverse-path.
    if limits.submitter
        && let Some(pra) = responsible_address(bytes)
    {
        mail.push_str(&format!(" SUBMITTER={}", xtext(&ascii_domain(&pra))));
    }
    if let Some(keywords) = limits.no_soliciting.then(|| solicitation(bytes)).flatten() {
        mail.push_str(&format!(" SOLICIT={keywords}"));
    }
    let rcpt = |t: &lettre::Address| format!("RCPT TO:<{t}>");
    let addresses: Vec<lettre::Address> = to
        .iter()
        .map(|t| {
            t.parse()
                .with_context(|| t!("sync-smtp-isnt-a-valid-address-3", address = t))
        })
        .collect::<Result<_>>()?;
    let refs: Vec<&lettre::Address> = addresses.iter().collect();
    let mut body = |session: &mut Session<pool::Tls>| {
        if limits.chunking {
            session.bdat(bytes, limits.pipelining)
        } else {
            session.data(bytes)
        }
    };
    send_to_all(
        &mut lease,
        Peer {
            endpoint,
            secret,
            tls,
        },
        &mail,
        &refs,
        &rcpt,
        &mut body,
        Wording::Raw { from },
    )?;
    lease.release();
    Ok(())
}
/// A message as DATA sends it (RFC 5321 §4.5.2): every line ended by CRLF,
/// a dot doubled at the start of a line, and the ending `.` line. A bare CR
/// or LF (from a forwarded original, or a file) becomes CRLF, so no
/// sequence in the message can be taken by a server for the end of the data
/// and the rest sent on as a message of its own (SMTP smuggling).
#[cfg(test)]
fn dot_stuffed(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    dot_stuff_into(bytes, &mut out).expect("writing to memory");
    out
}
/// The size of `bytes` as DATA sends it, for SIZE (RFC 1870 §4): each
/// line ending (CRLF, or a bare CR or LF, which `dot_stuff_into` makes
/// CRLF) counts two octets, and an unended last line gains its CRLF. The
/// dots stuffed in and the final `.` line aren't counted: RFC 1870 §4
/// counts the message's own octets, which the server gets back after it
/// removes them.
fn data_size(bytes: &[u8]) -> usize {
    let mut size = 0;
    let mut i = 0;
    let mut line_start = true;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' | b'\n' => {
                if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
                size += 2;
                line_start = true;
            }
            _ => {
                size += 1;
                line_start = false;
            }
        }
        i += 1;
    }
    if !line_start {
        size += 2;
    }
    size
}
/// `bytes` dot-stuffed (RFC 5321 §4.5.2) with CRLF line ends and the final
/// `.` line, written to `out` in pieces of at most a few hundred kilobytes.
fn dot_stuff_into(bytes: &[u8], out: &mut impl Write) -> std::io::Result<()> {
    const PIECE: usize = 256 * 1024;
    let mut buffer = Vec::with_capacity(PIECE + 8);
    let mut line_start = true;
    let mut i = 0;
    while i < bytes.len() {
        if buffer.len() >= PIECE {
            out.write_all(&buffer)?;
            buffer.clear();
        }
        let out = &mut buffer;
        let b = bytes[i];
        if b == b'\r' || b == b'\n' {
            // CRLF, a bare CR or a bare LF: one line ending.
            if b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            out.extend_from_slice(b"\r\n");
            line_start = true;
        } else {
            if line_start && b == b'.' {
                out.push(b'.');
            }
            out.push(b);
            line_start = false;
        }
        i += 1;
    }
    if !line_start {
        buffer.extend_from_slice(b"\r\n");
    }
    buffer.extend_from_slice(b".\r\n");
    out.write_all(&buffer)
}
/// A read receipt (MDN, RFC 8098) saying `m` was shown to `a`'s owner:
/// a multipart/report with a human-readable part and the machine-readable
/// disposition.
pub(crate) fn receipt(
    a: &Account,
    m: &crate::manage::model::Mail,
    to: &[String],
    original_recipient: &str,
) -> Vec<u8> {
    let encoded = crate::sync::mime::encoded_words;
    let boundary = format!("mdn-{}", uuid::Uuid::new_v4().simple());
    let domain = a.email.rsplit('@').next().unwrap_or("localhost");
    let now = chrono::Local::now();
    let name = crate::sync::mime::display_name(&a.name);
    // In the language of mail Picacho writes (Settings).
    let (subject, shown) = crate::i18n::in_outgoing(|| {
        let shown = t!(
            "outgoing-your-message-to-was-displayed-on",
            address = a.email,
            date = crate::i18n::dates::format(&now, t!("dates-receipt")),
        );
        let shown = format!(
            "{shown}\r\n{}\r\n\r\n{}\r\n",
            t!(
                "outgoing-receipt-subject",
                subject = m.subject.replace(['\r', '\n'], " ")
            ),
            t!("outgoing-this-only-says-the-message-was"),
        );
        (t!("outgoing-read", subject = m.subject), shown)
    });
    let subject = encoded(&subject);
    // The sender's Message-ID is theirs to write (and decoded, so CR/LF can
    // hide in an encoded word): kept to one line so it can't add headers.
    let original: String = m.message_id.chars().filter(|c| !c.is_control()).collect();
    let original = original.trim();
    // The same for the addresses, which come from the sender's
    // Disposition-Notification-To; all of them are written (RFC 8098 §2.1).
    let to: Vec<String> = to
        .iter()
        .map(|t| {
            t.chars()
                .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ','))
                .collect()
        })
        .collect();
    let mut out = String::new();
    out.push_str(&format!("From: {name} <{}>\r\n", a.email));
    out.push_str(&format!(
        "To: {}\r\n",
        to.iter()
            .map(|t| format!("<{t}>"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str(&format!("Subject: {subject}\r\n"));
    out.push_str(&format!("Date: {}\r\n", now.to_rfc2822()));
    out.push_str(&format!(
        "Message-ID: <{}@{domain}>\r\n",
        uuid::Uuid::new_v4()
    ));
    if !original.is_empty() {
        out.push_str(&format!(
            "In-Reply-To: {original}\r\nReferences: {original}\r\n"
        ));
    }
    out.push_str("Auto-Submitted: auto-replied\r\nMIME-Version: 1.0\r\n");
    out.push_str(&format!(
        "Content-Type: multipart/report; report-type=disposition-notification; boundary=\"{boundary}\"\r\n\r\n"
    ));
    out.push_str(&format!(
        "--{boundary}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: 8bit\r\n\r\n"
    ));
    out.push_str(&shown);
    // RFC 6533 §6: a report naming an address or message id that isn't
    // ASCII is message/global-disposition-notification, its addresses of
    // type utf-8 (which reads UTF-8 as is, as message/global does).
    let international =
        !a.email.is_ascii() || !original.is_ascii() || !original_recipient.is_ascii();
    out.push_str(&format!(
        "--{boundary}\r\nContent-Type: message/{}disposition-notification\r\n{}\r\n",
        if international { "global-" } else { "" },
        if international {
            "Content-Transfer-Encoding: 8bit\r\n"
        } else {
            ""
        },
    ));
    out.push_str(&format!(
        "Reporting-UA: Picacho; Picacho {}\r\n",
        env!("CARGO_PKG_VERSION")
    ));
    // As the message had it (`rfc822;address`), on one line.
    let original_recipient: String = original_recipient
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    if original_recipient.contains(';') {
        out.push_str(&format!(
            "Original-Recipient: {}\r\n",
            original_recipient.trim()
        ));
    }
    let address_type = if a.email.is_ascii() {
        "rfc822"
    } else {
        "utf-8"
    };
    out.push_str(&format!("Final-Recipient: {address_type};{}\r\n", a.email));
    if !original.is_empty() {
        out.push_str(&format!("Original-Message-ID: {original}\r\n"));
    }
    out.push_str("Disposition: manual-action/MDN-sent-manually; displayed\r\n");
    out.push_str(&format!("--{boundary}--\r\n"));
    out.into_bytes()
}
/// Whether a message has a part of a message/global type (RFC 6532 §3.7,
/// RFC 6533 §6) among its own parts, whose UTF-8 needs SMTPUTF8. Only the
/// top-level parts' own headers are looked at, not what they contain.
fn has_global_part(bytes: &[u8]) -> bool {
    let Ok(mail) = mailparse::parse_mail(bytes) else {
        return false;
    };
    let global = |m: &mailparse::ParsedMail| {
        m.ctype
            .mimetype
            .to_ascii_lowercase()
            .starts_with("message/global")
    };
    global(&mail) || mail.subparts.iter().any(global)
}
/// Whether a message can't go as 7- or 8-bit text (RFC 6152): it has a
/// NUL, a bare CR or LF, or a line over 998 octets.
fn needs_binary(bytes: &[u8]) -> bool {
    let mut line = 0;
    for (i, &b) in bytes.iter().enumerate() {
        match b {
            0 => return true,
            b'\r' if bytes.get(i + 1) != Some(&b'\n') => return true,
            b'\n' if i == 0 || bytes[i - 1] != b'\r' => return true,
            b'\n' => line = 0,
            b'\r' => {}
            _ => {
                line += 1;
                if line > 998 {
                    return true;
                }
            }
        }
    }
    false
}
/// A value as RFC 3461's xtext: printable ASCII but + and =, else +XX.
/// An address with its domain as ASCII (IDNA's punycode) where the local
/// part is ASCII already; as it is otherwise.
fn ascii_domain(address: &str) -> String {
    match address.rsplit_once('@') {
        Some((local, domain)) if local.is_ascii() && !domain.is_ascii() => {
            match idna::domain_to_ascii(domain) {
                Ok(ascii) => format!("{local}@{ascii}"),
                Err(_) => address.to_owned(),
            }
        }
        _ => address.to_owned(),
    }
}

/// MAIL FROM's AUTH= parameter (RFC 4954 §5) for a session signed in to
/// `endpoint`: who submits the message, as xtext. The identity acted as
/// where it is an address, else the account's (or sending address's) own;
/// `<>` (unknown) where neither is an address an ASCII parameter can
/// carry. None where the session didn't sign in: a server that took the
/// message without AUTH has no identity to vouch for.
fn auth_parameter(endpoint: &Endpoint, authenticated: bool) -> Option<String> {
    if !authenticated {
        return None;
    }
    let mailbox = |address: &str| {
        let address = ascii_domain(address.trim());
        let usable = address.is_ascii()
            && address.len() <= MAX_AUTH_MAILBOX
            && address.parse::<lettre::Address>().is_ok();
        usable.then_some(address)
    };
    let submitter = mailbox(&endpoint.act_as).or_else(|| mailbox(&endpoint.submitter));
    Some(match submitter {
        Some(address) => format!(" AUTH={}", xtext(&address)),
        None => " AUTH=<>".to_owned(),
    })
}
/// The longest submitter mailbox put in AUTH=: RFC 4954 §5 allows the
/// parameter 500 octets beyond the command's usual 512, xtext's escapes
/// included (each up to three octets).
const MAX_AUTH_MAILBOX: usize = 160;

fn xtext(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'!'..=b'~' if b != b'+' && b != b'=' => (b as char).to_string(),
            b => format!("+{b:02X}"),
        })
        .collect()
}

/// Addresses in a comma-separated recipient field, with display names.
pub(crate) fn recipients(list: &str) -> Result<Vec<(Option<String>, String)>> {
    if list.trim().is_empty() {
        return Ok(vec![]);
    }
    let parsed = mailparse::addrparse(list)
        .with_context(|| t!("sync-smtp-enter-valid-recipient-email-addresses-separated"))?;
    let mut out = vec![];
    for address in parsed.iter() {
        match address {
            mailparse::MailAddr::Single(s) => out.push((s.display_name.clone(), s.addr.clone())),
            mailparse::MailAddr::Group(g) => out.extend(
                g.addrs
                    .iter()
                    .map(|s| (s.display_name.clone(), s.addr.clone())),
            ),
        }
    }
    Ok(out)
}

/// Pictures a formatted body places, with the Content-IDs its HTML names
/// them by.
#[derive(Debug, Default)]
struct InlineImages {
    images: Vec<InlineImage>,
}
#[derive(Debug)]
struct InlineImage {
    /// The attachment's file name, as `file:` named it.
    name: String,
    path: std::path::PathBuf,
    /// Without its angle brackets.
    content_id: String,
}
/// The pictures `markdown` places with `![alt](file:<name>)` where `name`
/// is exactly one of `attachments`' file names; each is given a Content-ID
/// at `from`'s domain (RFC 2392, RFC 5322 §3.6.4), random so unique.
fn inline_images(markdown: &str, attachments: &[std::path::PathBuf], from: &str) -> InlineImages {
    inline_images_named(file_images(markdown), attachments, from)
}
/// As `inline_images`, for pictures named by attachment `names`.
fn inline_images_named(
    names: Vec<String>,
    attachments: &[std::path::PathBuf],
    from: &str,
) -> InlineImages {
    let mut found = InlineImages::default();
    let domain = content_id_domain(from);
    for name in names {
        if found.images.iter().any(|i| i.name == name) {
            continue;
        }
        let matching: Vec<&std::path::PathBuf> = attachments
            .iter()
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy() == name.as_str())
            })
            .collect();
        // Two attachments of one name: which is meant can't be told.
        if let [path] = matching[..] {
            found.images.push(InlineImage {
                name,
                path: path.clone(),
                content_id: format!("{}@{domain}", uuid::Uuid::new_v4().simple()),
            });
        }
    }
    found
}
/// The domain the Content-IDs of a message from `from` are made at: the
/// one its Message-ID would have (the address's), else `localhost`.
fn content_id_domain(from: &str) -> String {
    let id = new_message_id(from);
    id.trim_end_matches('>')
        .rsplit_once('@')
        .map_or("localhost", |(_, d)| d)
        .to_owned()
}
/// The names `![…](file:<name>)` images in `markdown` refer to, in order.
fn file_images(markdown: &str) -> Vec<String> {
    let mut names = Vec::new();
    let Ok(tree) = markdown::to_mdast(markdown, &markdown::ParseOptions::gfm()) else {
        return names;
    };
    fn walk(node: &markdown::mdast::Node, names: &mut Vec<String>) {
        if let markdown::mdast::Node::Image(image) = node
            && let Some(name) = image.url.strip_prefix("file:")
        {
            names.push(name.to_owned());
        }
        for child in node.children().into_iter().flatten() {
            walk(child, names);
        }
    }
    walk(&tree, &mut names);
    names
}

/// The HTML version of a formatted (Markdown) body. Raw HTML in the text is
/// escaped, not passed through.
#[cfg(test)]
pub(crate) fn html_body(markdown: &str) -> String {
    html_body_with(markdown, &InlineImages::default())
}
/// As `html_body`, with `![…](file:<name>)` pictures shown from `inline`'s
/// parts by `cid:` (RFC 2392). One not among them (its attachment removed,
/// or never there) shows its alt text: a `file:` address never goes out,
/// so no local file name or path does either.
#[cfg(test)]
fn html_body_with(markdown: &str, inline: &InlineImages) -> String {
    html_body_signed(markdown, "", inline)
}
/// As `html_body_with`, with an HTML signature (`Draft::signature_html`)
/// in place of its text where the body has that text unchanged after a
/// `-- ` line. Elsewhere, or changed, the text is what goes.
#[cfg(test)]
fn html_body_signed(markdown: &str, signature_html: &str, inline: &InlineImages) -> String {
    html_body_typeset(
        markdown,
        signature_html,
        inline,
        &mut crate::manage::typeset::Typesetter::off(),
    )
}
/// As `html_body_signed`, its code blocks colored and its math drawn as
/// `typesetter` says (the signature's HTML as it is).
fn html_body_typeset(
    markdown: &str,
    signature_html: &str,
    inline: &InlineImages,
    typesetter: &mut crate::manage::typeset::Typesetter,
) -> String {
    use crate::manage::typeset::{finish_markdown_html, mark_markdown_math};
    // Each placed picture's address becomes a placeholder the compiler
    // lets through (it drops `cid:` as an unknown protocol); after, the
    // placeholder becomes the `cid:` address.
    let placeholder = |i: usize| format!("https://inline.invalid/{i}");
    // Equations are marked before the Markdown is read, so their `_` and
    // `*` aren't taken for emphasis.
    let mut rewrite = |markdown: &str| {
        rewrite_file_images(&mark_markdown_math(markdown, typesetter), true, |name| {
            inline
                .images
                .iter()
                .position(|image| image.name == name)
                .map(placeholder)
        })
    };
    let mut html = match signed_at(markdown, signature_html) {
        Some((at, after, delimited)) => {
            let before = html_content(&rewrite(&markdown[..at]));
            let after = html_content(&rewrite(after));
            let before = finish_markdown_html(&before, typesetter);
            let after = finish_markdown_html(&after, typesetter);
            html_document(&format!(
                "{before}<div class=\"picacho-signature\">{}{}</div>{after}",
                if delimited { "-- <br>" } else { "" },
                safe_signature_html(signature_html),
            ))
        }
        None => {
            let content = html_content(&rewrite(markdown));
            html_document(&finish_markdown_html(&content, typesetter))
        }
    };
    for (i, image) in inline.images.iter().enumerate() {
        html = html.replace(
            &format!("src=\"{}\"", placeholder(i)),
            &format!("src=\"cid:{}\"", image.content_id),
        );
    }
    html
}
/// The HTML document of the formatted composer's `html`, its code blocks
/// colored and its math drawn as `typesetter` says: its `file:` pictures
/// shown from `inline`'s parts by `cid:`; one not among them (its
/// attachment removed) becomes its description, so no local file name
/// goes out.
fn rich_html_typeset(
    html: &str,
    inline: &InlineImages,
    typesetter: &mut crate::manage::typeset::Typesetter,
) -> String {
    let content = crate::manage::typeset::typeset_html(html, typesetter, &|image| {
        let Some(name) = image.file_name() else {
            return Some(image.clone());
        };
        let found = inline.images.iter().find(|i| i.name == name)?;
        Some(crate::manage::richtext::Image {
            src: format!("cid:{}", found.content_id),
            ..image.clone()
        })
    });
    html_document(&content)
}
/// Hand-written HTML (Edit HTML) as sent: as written, each `file:`
/// picture shown from its part by `cid:` or, not among them, replaced by
/// its alt text, so no local file name goes out; without scripts, frames
/// or event handlers (`richtext::html::rewrite_source`).
fn source_html_body(html: &str, inline: &InlineImages) -> String {
    use crate::manage::richtext::html::{SourceImage, file_image_name, rewrite_source};
    rewrite_source(html, true, &|src| match file_image_name(src) {
        None => SourceImage::Keep,
        Some(name) => inline
            .images
            .iter()
            .find(|i| i.name == name)
            .map_or(SourceImage::Alt, |i| {
                SourceImage::Src(format!("cid:{}", i.content_id))
            }),
    })
}
/// `markdown` with each `file:` image either pointed at what `resolve`
/// gives for its name, or replaced by its alt text where it gives nothing:
/// escaped to stay text where the result is compiled (`escape`), as it is
/// for the plain text.
fn rewrite_file_images(
    markdown: &str,
    escape: bool,
    resolve: impl Fn(&str) -> Option<String>,
) -> String {
    let Ok(tree) = markdown::to_mdast(markdown, &markdown::ParseOptions::gfm()) else {
        return markdown.to_owned();
    };
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    fn walk(
        node: &markdown::mdast::Node,
        escape: bool,
        resolve: &dyn Fn(&str) -> Option<String>,
        edits: &mut Vec<(usize, usize, String)>,
    ) {
        if let markdown::mdast::Node::Image(image) = node
            && let Some(name) = image.url.strip_prefix("file:")
            && let Some(at) = &image.position
        {
            // The alt text, escaped so it stays text.
            let alt: String = image
                .alt
                .chars()
                .flat_map(|c| {
                    let special = matches!(
                        c,
                        '\\' | '`'
                            | '*'
                            | '_'
                            | '['
                            | ']'
                            | '('
                            | ')'
                            | '!'
                            | '<'
                            | '>'
                            | '#'
                            | '&'
                    );
                    (escape && special)
                        .then_some('\\')
                        .into_iter()
                        .chain(std::iter::once(c))
                })
                .collect();
            let replacement = match resolve(name) {
                Some(url) => format!("![{alt}](<{url}>)"),
                None => alt,
            };
            edits.push((at.start.offset, at.end.offset, replacement));
        }
        for child in node.children().into_iter().flatten() {
            walk(child, escape, resolve, edits);
        }
    }
    walk(&tree, escape, &resolve, &mut edits);
    let mut out = markdown.to_owned();
    for (start, end, replacement) in edits.into_iter().rev() {
        out.replace_range(start..end, &replacement);
    }
    out
}
/// An HTML signature as sent: without scripts, frames, forms, event
/// handlers or `javascript:` addresses, which no mail app runs anyway.
///
/// Parsed as HTML and written back with only what the composer keeps
/// (`richtext::html::sanitize_fragment`): patterns over the text missed
/// `<img/onerror=…>`, entities in `javascript:` and tags inside tags, and
/// signatures can come from a provider (JMAP, Gmail).
fn safe_signature_html(html: &str) -> String {
    crate::manage::richtext::html::sanitize_fragment(html)
}
/// A body's HTML in the document every formatted message is sent in. Its
/// class lets a draft read back leave the wrapper out (`richtext::html`).
/// `dir="auto"` has the reader's mail app lay it out the way its text
/// reads: a message written in Arabic or Hebrew right to left.
fn html_document(content: &str) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head>\
<body><div class=\"picacho-body\" dir=\"auto\" style=\"font-family:-apple-system,'Segoe UI',Roboto,Helvetica,Arial,sans-serif;\
font-size:14px;line-height:1.5\">{content}</div></body></html>"
    )
}
/// Where a Markdown body has an HTML signature's text unchanged, whole
/// lines of its own: after its `-- ` line, or (the separator off) after a
/// blank line or at the start. Where it starts (its `-- ` line, if it has
/// one), the text after it, and whether it has the line.
fn signed_at<'a>(markdown: &'a str, signature_html: &str) -> Option<(usize, &'a str, bool)> {
    if signature_html.trim().is_empty() {
        return None;
    }
    let text = crate::manage::composing::signature_text(signature_html);
    let block = format!("{}{text}", crate::manage::composing::DELIMITER);
    let whole = |at: usize, len: usize| {
        let after = &markdown[at + len..];
        (after.is_empty() || after.starts_with('\n')).then_some(after)
    };
    let delimited = markdown
        .match_indices(&block)
        .map(|(i, _)| i)
        .filter(|&i| i == 0 || markdown[..i].ends_with('\n'))
        .find_map(|i| whole(i, block.len()).map(|after| (i, after, true)));
    delimited.or_else(|| {
        let at = crate::manage::composing::signature_text_at(markdown, &text)?;
        whole(at, text.trim().len()).map(|after| (at, after, false))
    })
}

/// `html_document`, for the formatted composer's HTML.
#[cfg(test)]
pub(crate) fn html_document_for(content: &str) -> String {
    html_document(content)
}
/// The HTML a Markdown body (with an HTML signature in place of its text,
/// as `html_body_signed` sends it) shows, without the document around it,
/// its `file:` pictures kept: how a Markdown draft opens in the formatted
/// composer.
pub(crate) fn markdown_fragment(markdown: &str, signature_html: &str) -> String {
    // `file:` addresses don't survive the compiler; each goes through as a
    // placeholder and is put back after.
    let mut names: Vec<String> = Vec::new();
    let placeholder = |i: usize| format!("https://inline.invalid/file/{i}");
    let names_cell = std::cell::RefCell::new(&mut names);
    let rewrite = |markdown: &str| {
        rewrite_file_images(markdown, true, |name| {
            let mut names = names_cell.borrow_mut();
            let i = names.iter().position(|n| n == name).unwrap_or_else(|| {
                names.push(name.to_owned());
                names.len() - 1
            });
            Some(placeholder(i))
        })
    };
    let mut html = match signed_at(markdown, signature_html) {
        Some((at, after, delimited)) => format!(
            "{}{}<div class=\"picacho-signature\">{}</div>{}",
            html_content(&rewrite(&markdown[..at])),
            if delimited { "<p>--&nbsp;</p>" } else { "" },
            safe_signature_html(signature_html),
            html_content(&rewrite(after)),
        ),
        None => html_content(&rewrite(markdown)),
    };
    for (i, name) in names.iter().enumerate().rev() {
        let mut src = String::new();
        for ch in format!("file:{name}").chars() {
            match ch {
                '"' => src.push_str("&quot;"),
                '&' => src.push_str("&amp;"),
                '<' => src.push_str("&lt;"),
                c => src.push(c),
            }
        }
        html = html.replace(
            &format!("src=\"{}\"", placeholder(i)),
            &format!("src=\"{src}\""),
        );
    }
    html
}
/// The HTML of a Markdown body, without the document around it.
fn html_content(markdown: &str) -> String {
    let options = markdown::Options {
        parse: markdown::ParseOptions::gfm(),
        compile: markdown::CompileOptions {
            allow_dangerous_html: false,
            allow_dangerous_protocol: false,
            gfm_tagfilter: true,
            ..markdown::CompileOptions::gfm()
        },
    };
    // Single line breaks are kept, as people expect from an email editor.
    markdown::to_html_with_options(&hard_breaks(markdown), &options)
        .unwrap_or_else(|_| markdown::to_html(markdown))
}

/// Ends each line inside a paragraph with Markdown's hard break, so a single
/// newline stays a new line. Lists, quotes, headings and code are left alone.
pub(crate) fn hard_breaks(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::with_capacity(text.len() + lines.len() * 2);
    let mut fenced = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            fenced = !fenced;
        }
        out.push_str(line);
        let next = lines.get(i + 1).map(|l| l.trim_start()).unwrap_or("");
        let block = |l: &str| {
            l.is_empty()
                || l.starts_with('>')
                || l.starts_with('#')
                || l.starts_with("- ")
                || l.starts_with("* ")
                || l.starts_with("```")
                || l.split_once(". ")
                    .is_some_and(|(n, _)| n.chars().all(|c| c.is_ascii_digit()))
        };
        if !fenced && i + 1 < lines.len() && !block(trimmed) && !block(next) {
            out.push('\\');
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn enhanced_codes_and_completions_are_strict() {
        assert_eq!(enhanced_code("5.1.1 no such user"), Some((5, 1, 1)));
        assert_eq!(enhanced_code("5.1234.1 odd"), None);
        let r = Reply {
            code: 354,
            lines: vec!["go ahead".into()],
            enhanced: true,
        };
        assert!(!r.positive());
        let r = Reply {
            code: 250,
            lines: vec!["5.0.0 mismatched".into()],
            enhanced: true,
        };
        assert_eq!(r.enhanced(), None);
        let limits = server_limits(
            [
                "SIZE",
                "BURL imap://imap.example.com",
                "LIMITS RCPTDOMAINMAX=2",
            ]
            .into_iter(),
        );
        assert!(limits.size_offered && limits.size.is_none() && limits.burl_imap);
        assert_eq!(limits.rcpt_domain_max, Some(2));
    }
    use super::*;

    #[test]
    fn formatted_bodies_become_safe_html_with_line_breaks() {
        let html = html_body("**Hi** _there_\nsecond line\n\n- one\n- two\n\n<script>x</script>");
        assert!(html.contains("<strong>Hi</strong>"));
        assert!(html.contains("<em>there</em><br />"));
        assert!(html.contains("<li>one</li>"));
        assert!(!html.contains("<script>"));
    }

    /// An HTML signature goes as its HTML where the body has its text
    /// unchanged; scripts and handlers in it don't.
    #[test]
    fn html_signatures_go_as_written() {
        let sig = "<div style=\"color:#336\"><b>Sam Lee</b><br>Acme</div><script>x()</script><img src=\"https://acme.test/logo.png\" onload=\"y()\">";
        let text = crate::manage::composing::signature_text(sig);
        let body = format!("**Hi**\n\n-- \n{text}\n\nOn Monday, Ana wrote:\n> hello");
        let html = html_body_signed(&body, sig, &InlineImages::default());
        assert!(html.contains("<strong>Hi</strong>"));
        assert!(html.contains("-- <br><div style=\"color:#336\"><b>Sam Lee</b><br>Acme</div>"));
        assert!(html.contains("<img src=\"https://acme.test/logo.png\">"));
        assert!(!html.contains("script") && !html.contains("onload"));
        assert!(html.contains("<blockquote>"));
        assert_eq!(html.matches("Sam Lee").count(), 1);
        // Its text changed: the text goes.
        let edited = body.replace("Acme", "Acme Ltd");
        let html = html_body_signed(&edited, sig, &InlineImages::default());
        assert!(!html.contains("<b>Sam Lee</b>") && html.contains("Acme Ltd"));
        // Without its "-- " line (Settings: separator off), after a blank
        // line, it goes as its HTML too, without the line.
        let bare = format!("**Hi**\n\n{text}\n\nOn Monday, Ana wrote:\n> hello");
        let html = html_body_signed(&bare, sig, &InlineImages::default());
        assert!(
            html.contains(
                "<div class=\"picacho-signature\"><div style=\"color:#336\"><b>Sam Lee</b>"
            ),
            "{html}"
        );
        assert!(!html.contains("-- <br>"));
        assert_eq!(html.matches("Sam Lee").count(), 1);
        assert_eq!(
            safe_signature_html("<a href=\"javascript:alert(1)\">x</a>"),
            "<a>x</a>"
        );
        for bad in [
            "<img/onerror=alert(1) src=x>",
            "<a href=\"&#106;avascript:alert(1)\">x</a>",
            "<svg><script>alert(1)</script></svg>",
            "<scr<script>ipt>alert(1)</script>",
            "<math><mtext><img src=x onerror=alert(1)></mtext></math>",
            "<div style=\"background:\\75 rl(javascript:alert(1))\">x</div>",
        ] {
            let safe = safe_signature_html(bad).to_ascii_lowercase();
            assert!(
                !safe.contains("onerror")
                    && !safe.contains("javascript")
                    && !safe.contains("<script")
                    && !safe.contains("<svg"),
                "{bad} → {safe}"
            );
        }
        assert_eq!(
            safe_signature_html("<b>Sam</b> &amp; co<br>"),
            "<b>Sam</b> &amp; co<br>"
        );
    }

    /// RFC 1870 §4: the size declared for DATA counts bare CR and LF as
    /// the CRLF they're sent as, and the unended last line's CRLF; it
    /// matches what the server gets once it undoes the dot-stuffing.
    /// RFC 2852 §4: BY= in each mode, with trace; the server's minimum
    /// raises R mode's time only; nothing without a time limit.
    #[test]
    fn deliver_by_modes_and_trace() {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        assert_eq!(DeliverBy::of(&a), None);
        a.deliver_late_notify = true;
        a.deliver_by_trace = true;
        assert_eq!(DeliverBy::of(&a), None, "N and T alone ask for nothing");
        a.deliver_within_hours = 1;
        let by = |notify, trace| DeliverBy {
            notify,
            trace,
            ..DeliverBy::of(&a).unwrap()
        };
        assert_eq!(by(false, false).parameter(0), "3600;R");
        assert_eq!(by(true, false).parameter(0), "3600;N");
        assert_eq!(by(false, true).parameter(0), "3600;RT");
        assert_eq!(by(true, true).parameter(0), "3600;NT");
        assert_eq!(by(false, false).parameter(7200), "7200;R");
        assert_eq!(by(true, true).parameter(7200), "3600;NT");
        let long = DeliverBy {
            seconds: 10_000_000_000,
            notify: false,
            trace: false,
        };
        assert_eq!(long.parameter(0), "999999999;R");
    }

    /// RFC 4865 §3: both limits FUTURERELEASE names are kept to.
    #[test]
    fn future_release_keeps_to_the_servers_interval_and_date() {
        let limits = server_limits(["FUTURERELEASE 604800 2030-01-01T00:00:00Z"].into_iter());
        assert_eq!(limits.future_release, 604_800);
        let end = chrono::DateTime::parse_from_rfc3339("2030-01-01T00:00:00Z")
            .unwrap()
            .timestamp();
        assert_eq!(limits.future_release_until, Some(end));
        let now = end - 10 * 86_400;
        // Well within: the moment chosen (RFC 4865 §4's HOLDUNTIL).
        assert_eq!(
            hold_for(&limits, now + 3600, now),
            Some(Hold::Until(now + 3600))
        );
        // Past the interval.
        assert_eq!(hold_for(&limits, now + 8 * 86_400, now), None);
        // Within the interval, but after the date-time.
        let late = end - 3600;
        assert_eq!(hold_for(&limits, end + 60, late), None);
        // At the date-time itself: a clock a little ahead here would put
        // HOLDUNTIL past it, so HOLDFOR.
        assert_eq!(hold_for(&limits, end, late), Some(Hold::For(3600)));
        // Only an interval (the date-time is optional in practice); at
        // its very end, HOLDFOR too.
        let open = server_limits(["FUTURERELEASE 600"].into_iter());
        assert_eq!(open.future_release_until, None);
        assert_eq!(hold_for(&open, now + 600, now), Some(Hold::For(600)));
        assert_eq!(hold_for(&open, now + 200, now), Some(Hold::For(200)));
        // Due in a moment, or already: HOLDFOR, at least a second.
        assert_eq!(hold_for(&limits, now + 60, now), Some(Hold::For(60)));
        assert_eq!(hold_for(&limits, now - 30, now), Some(Hold::For(1)));
        // No FUTURERELEASE: nothing is held.
        assert_eq!(hold_for(&ServerLimits::default(), now + 60, now), None);
        // As MAIL FROM's parameters: a UTC date-time, or seconds.
        let at = chrono::DateTime::parse_from_rfc3339("2029-12-31T09:30:05+02:00")
            .unwrap()
            .timestamp();
        assert_eq!(
            Hold::Until(at).parameter(),
            " HOLDUNTIL=2029-12-31T07:30:05Z"
        );
        assert_eq!(Hold::For(90).parameter(), " HOLDFOR=90");
    }

    #[test]
    fn data_size_counts_line_endings_as_sent() {
        for message in [
            &b"a\r\nb\r\n"[..],
            b"a\nb\rc\r\n",
            b"a\n.\n..b\r",
            b"no ending",
            b"",
            b"\r\r\n\n",
        ] {
            let stuffed = dot_stuffed(message);
            // What the server keeps: the stuffed text without the final
            // line, its doubled dots undone.
            let body = &stuffed[..stuffed.len() - 3];
            let kept: usize = body
                .split_inclusive(|b| *b == b'\n')
                .map(|line| line.len() - usize::from(line.starts_with(b"..")))
                .sum();
            assert_eq!(
                data_size(message),
                kept,
                "{:?}",
                String::from_utf8_lossy(message)
            );
        }
        assert_eq!(data_size(b"a\nb"), 6);
    }

    #[test]
    fn data_ends_only_where_it_should() {
        assert_eq!(dot_stuffed(b"a\r\n.b\r\n"), b"a\r\n..b\r\n.\r\n");
        assert_eq!(dot_stuffed(b"a"), b"a\r\n.\r\n");
        assert_eq!(dot_stuffed(b""), b".\r\n");
        // Bare line endings, as smuggling uses them, become CRLF.
        assert_eq!(
            dot_stuffed(b"a\n.\nb\r.\r\nc"),
            b"a\r\n..\r\nb\r\n..\r\nc\r\n.\r\n"
        );
        // Across the pieces it is written in, as in one.
        let long: Vec<u8> = b".x\r\n".repeat(200_000);
        let stuffed = dot_stuffed(&long);
        assert_eq!(stuffed.len(), long.len() + 200_000 + 3);
        assert!(stuffed.starts_with(b"..x\r\n..x") && stuffed.ends_with(b"..x\r\n.\r\n"));
    }

    /// A sender's Message-ID or receipt address with CR/LF in it (an
    /// encoded word decodes to anything) can't add headers to a receipt
    /// or reply.
    #[test]
    fn sender_values_cannot_inject_headers() -> Result<()> {
        // (See also `international_receipts_are_global_reports`.)
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let m = crate::manage::model::Mail {
            message_id: "<x@y>\r\nBcc: victim@example.com".into(),
            subject: "Hi".into(),
            ..Default::default()
        };
        let raw = String::from_utf8(receipt(
            &a,
            &m,
            &[
                "ana@example.com>\r\nX-Evil: 1".into(),
                "bo@example.com".into(),
            ],
            "rfc822;qa@example.com\r\nX-Evil: 2",
        ))?;
        let headers = raw.split("\r\n\r\n").next().unwrap_or_default();
        assert!(!headers.contains("\r\nBcc:"), "{headers}");
        assert!(!headers.contains("\r\nX-Evil:"), "{headers}");
        // Every address that asked is told (RFC 8098 §2.1).
        assert!(
            headers.contains("\r\nTo: <ana@example.comX-Evil: 1>, <bo@example.com>\r\n"),
            "{headers}"
        );
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Re: Hi".into(),
            reply_id: "<x@y>\r\nBcc: victim@example.com".into(),
            ..Draft::default()
        };
        let sent = String::from_utf8_lossy(&build(&a, &d, false)?.formatted()?).into_owned();
        assert!(!sent.contains("\r\nBcc:"), "{sent}");
        Ok(())
    }

    /// Autocrypt 1.1 §2.1–§2.2: mail from an address with a key carries
    /// its Autocrypt header, with prefer-encrypt=mutual only once chosen.
    #[test]
    fn sent_mail_carries_the_autocrypt_header_and_preference() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            ..Draft::default()
        };
        let message = build(&a, &d, false)?;
        let mut ring = crate::manage::openpgp::Keyring::default();
        let certs = crate::manage::smime::Certificates::default();
        let sent = |ring: &crate::manage::openpgp::Keyring| {
            let raw = protected(
                &message,
                &d,
                &Keys {
                    ring,
                    certs: &certs,
                },
            )
            .unwrap();
            String::from_utf8_lossy(&raw).into_owned()
        };
        assert!(!sent(&ring).contains("Autocrypt:"));
        ring.secret.push(
            crate::manage::openpgp::test_key("Me <me@example.com>", "")
                .to_armored_string(Default::default())?,
        );
        let plain = sent(&ring);
        assert!(
            plain.starts_with("Autocrypt: addr=me@example.com; keydata="),
            "{plain}"
        );
        ring.set_prefers_mutual("me@example.com", true);
        let mutual = sent(&ring);
        assert!(
            mutual.starts_with("Autocrypt: addr=me@example.com; prefer-encrypt=mutual; keydata="),
            "{mutual}"
        );
        Ok(())
    }

    /// A formatted draft with its attachments in a fresh folder.
    fn with_files(files: &[(&str, &[u8])]) -> (std::path::PathBuf, Vec<std::path::PathBuf>) {
        let dir = std::env::temp_dir().join(format!("picacho-inline-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let paths = files
            .iter()
            .map(|(name, bytes)| {
                let path = dir.join(name);
                std::fs::write(&path, bytes).unwrap();
                path
            })
            .collect();
        (dir, paths)
    }

    /// RFC 2387: a picture a formatted body places by `file:` goes in
    /// multipart/related (type="text/html") beside the HTML, which names
    /// it by `cid:`, and leaves the attachments; others stay attached.
    #[test]
    fn pictures_in_the_body_go_inline_by_content_id() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let (dir, attachments) =
            with_files(&[("Pasted image.png", b"\x89PNG-1"), ("notes.pdf", b"%PDF")]);
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Look".into(),
            body: "Here:\n\n![Pasted image](<file:Pasted image.png>)\n\nAnd `![x](file:notes.pdf)` in code.".into(),
            formatted: true,
            attachments,
            ..Draft::default()
        };
        let raw = String::from_utf8_lossy(&build(&a, &d, false)?.formatted()?).into_owned();
        let parsed = mailparse::parse_mail(raw.as_bytes())?;
        assert_eq!(parsed.ctype.mimetype, "multipart/mixed");
        let alternative = &parsed.subparts[0];
        assert_eq!(alternative.ctype.mimetype, "multipart/alternative");
        assert_eq!(alternative.subparts[0].ctype.mimetype, "text/plain");
        let related = &alternative.subparts[1];
        assert_eq!(related.ctype.mimetype, "multipart/related");
        assert_eq!(
            related.ctype.params.get("type").map(String::as_str),
            Some("text/html")
        );
        let html = related.subparts[0].get_body()?;
        let image = &related.subparts[1];
        assert_eq!(image.ctype.mimetype, "image/png");
        use mailparse::MailHeaderMap as _;
        let cid = image.headers.get_first_value("Content-ID").unwrap();
        let cid = cid.trim().trim_start_matches('<').trim_end_matches('>');
        assert!(cid.ends_with("@example.com"), "{cid}");
        assert!(html.contains(&format!("src=\"cid:{cid}\"")), "{html}");
        assert_eq!(
            image.get_content_disposition().disposition,
            mailparse::DispositionType::Inline
        );
        assert_eq!(image.get_body_raw()?, b"\x89PNG-1");
        // The PDF stays an attachment, and only it; the code span is text.
        assert_eq!(parsed.subparts.len(), 2);
        assert!(parsed.subparts[1].ctype.mimetype == "application/pdf");
        assert!(html.contains("<code>![x](file:notes.pdf)</code>"), "{html}");
        // No local name or `file:` address goes out as a picture's source;
        // the plain text reads the alt text.
        assert!(
            !html.contains("src=\"file:") && !html.contains("Pasted image.png"),
            "{html}"
        );
        let plain = alternative.subparts[0].get_body()?;
        assert!(
            plain.contains("Pasted image") && !plain.contains("<file:"),
            "{plain}"
        );
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// A `file:` picture with no attachment of its name (removed, or never
    /// there), or two of that name, shows its alt text; other images
    /// (https, data:) are as before.
    #[test]
    fn unmatched_file_pictures_are_their_alt_text() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let (dir, attachments) = with_files(&[("other.txt", b"x")]);
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Look".into(),
            body: "![My *photo*](file:/home/me/secret/photo.png) and ![web](https://example.com/a.png)".into(),
            formatted: true,
            attachments,
            ..Draft::default()
        };
        let raw = String::from_utf8_lossy(&build(&a, &d, false)?.formatted()?).into_owned();
        assert!(!raw.contains("file:") && !raw.contains("/home/me"), "{raw}");
        assert!(!raw.contains("multipart/related"));
        let parsed = mailparse::parse_mail(raw.as_bytes())?;
        let html = parsed.subparts[0].subparts[1].get_body()?;
        // Its alt text as text (Markdown's alt is plain: emphasis dropped).
        assert!(html.contains("<p>My photo and "), "{html}");
        assert!(
            html.contains("<img src=\"https://example.com/a.png\" alt=\"web\" />"),
            "{html}"
        );
        // Unchanged where there are no `file:` pictures.
        assert_eq!(
            html_body_with(
                "![web](https://example.com/a.png)",
                &InlineImages::default()
            ),
            html_body("![web](https://example.com/a.png)")
        );
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// Without `file:` pictures, the MIME structure is as before: the
    /// alternative straight in mixed, and the HTML as `html_body` made it.
    #[test]
    fn messages_without_inline_pictures_are_unchanged() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let (dir, attachments) = with_files(&[("photo.png", b"\x89PNG")]);
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Look".into(),
            body: "**Bold** and ![web](https://example.com/a.png)".into(),
            formatted: true,
            attachments,
            ..Draft::default()
        };
        let raw = build(&a, &d, false)?.formatted()?;
        let parsed = mailparse::parse_mail(&raw)?;
        assert_eq!(parsed.subparts[0].ctype.mimetype, "multipart/alternative");
        assert_eq!(parsed.subparts[0].subparts[1].ctype.mimetype, "text/html");
        assert_eq!(
            parsed.subparts[0].subparts[1]
                .get_body()?
                .replace("\r\n", "\n"),
            html_body(&d.body)
        );
        assert_eq!(parsed.subparts[0].subparts[0].get_body()?, flowed(&d.body));
        assert_eq!(
            parsed.subparts[1].get_content_disposition().disposition,
            mailparse::DispositionType::Attachment
        );
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// Sent with Settings → Composing's code coloring and math: the code
    /// colored in the HTML, each equation a picture beside it in
    /// multipart/related (also without attachments), the plain text as
    /// written. A draft's copy in Drafts is as written, and so is a
    /// message sent without them.
    #[test]
    fn code_and_math_are_typeset_as_sent() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let html = "<div>Euler: $e^{i\\pi}+1=0$</div>\
                    <pre class=\"language-rust\">fn main() {}</pre>";
        let mut d = Draft {
            to: "ana@example.com".into(),
            subject: "Math".into(),
            body: "Euler: $e^{i\\pi}+1=0$\n\nfn main() {}".into(),
            html: html.into(),
            formatted: true,
            typeset: crate::manage::typeset::Options {
                highlight: true,
                theme: crate::manage::typeset::CodeTheme::Github,
                math: true,
            },
            ..Draft::default()
        };
        let raw = String::from_utf8_lossy(&build(&a, &d, false)?.formatted()?).into_owned();
        let parsed = mailparse::parse_mail(raw.as_bytes())?;
        assert_eq!(parsed.ctype.mimetype, "multipart/alternative");
        let plain = parsed.subparts[0].get_body()?;
        assert!(plain.contains("$e^{i\\pi}+1=0$"), "{plain}");
        let related = &parsed.subparts[1];
        assert_eq!(related.ctype.mimetype, "multipart/related");
        let body = related.subparts[0].get_body()?;
        assert!(body.contains("<span style=\"color:#"), "{body}");
        assert!(body.contains("background-color:"), "{body}");
        let picture = &related.subparts[1];
        assert_eq!(picture.ctype.mimetype, "image/png");
        assert!(picture.get_body_raw()?.starts_with(b"\x89PNG"));
        use mailparse::MailHeaderMap as _;
        let cid = picture.headers.get_first_value("Content-ID").unwrap();
        let cid = cid.trim().trim_start_matches('<').trim_end_matches('>');
        assert!(
            cid.starts_with("math-") && cid.ends_with("@example.com"),
            "{cid}"
        );
        assert!(body.contains(&format!("src=\"cid:{cid}\"")), "{body}");
        // With an attachment: the same, inside multipart/mixed.
        let (dir, attachments) = with_files(&[("notes.pdf", b"%PDF")]);
        d.attachments = attachments;
        let raw_mixed = build(&a, &d, false)?.formatted()?;
        let parsed_mixed = mailparse::parse_mail(&raw_mixed)?;
        assert_eq!(parsed_mixed.ctype.mimetype, "multipart/mixed");
        assert_eq!(
            parsed_mixed.subparts[0].subparts[1].ctype.mimetype,
            "multipart/related"
        );
        assert_eq!(parsed_mixed.subparts[1].ctype.mimetype, "application/pdf");
        d.attachments.clear();
        std::fs::remove_dir_all(dir)?;
        // Its copy in Drafts: the HTML as written, no pictures.
        let saved = String::from_utf8_lossy(&build(&a, &d, true)?.formatted()?).into_owned();
        assert!(!saved.contains("multipart/related") && !saved.contains("image/png"));
        let parsed = mailparse::parse_mail(saved.as_bytes())?;
        let body = parsed.subparts[1].get_body()?;
        assert!(
            body.contains("$e^{i\\pi}+1=0$") && !body.contains("color:#"),
            "{body}"
        );
        // Off: as before.
        d.typeset = Default::default();
        let raw = build(&a, &d, false)?.formatted()?;
        let parsed = mailparse::parse_mail(&raw)?;
        assert_eq!(parsed.subparts[1].ctype.mimetype, "text/html");
        assert_eq!(
            parsed.subparts[1].get_body()?.replace("\r\n", "\n"),
            rich_html_typeset(
                html,
                &InlineImages::default(),
                &mut crate::manage::typeset::Typesetter::off()
            )
        );
        Ok(())
    }

    /// A Markdown body (as Picacho wrote formatted mail before) is typeset
    /// too: fenced code colored, math drawn, its signature's HTML as is.
    #[test]
    fn markdown_bodies_are_typeset() {
        let mut ts = crate::manage::typeset::Typesetter::new(
            crate::manage::typeset::Options {
                highlight: true,
                theme: crate::manage::typeset::CodeTheme::Github,
                math: true,
            },
            "example.com",
        );
        let sig = "<b>Sam</b>";
        let text = crate::manage::composing::signature_text(sig);
        let body =
            format!("See $x_1$:\n\n```python\ndef f(): pass\n```\n\n-- \n{text}\n\nAfter $y$");
        let html = html_body_typeset(&body, sig, &InlineImages::default(), &mut ts);
        assert!(html.contains("<b>Sam</b>"), "{html}");
        assert!(html.contains("<span style=\"color:#"), "{html}");
        let parts = ts.into_parts();
        assert_eq!(parts.len(), 2, "{html}");
        assert!(
            !html.contains("x_1$") || html.contains("alt=\"$x_1$\""),
            "{html}"
        );
        assert!(html.contains(&parts[1].content_id), "{html}");
    }

    /// RFC 6532 §3.7: a forwarded message whose headers are in UTF-8 is
    /// attached as message/global; an ASCII one stays message/rfc822, as
    /// it is.
    #[test]
    fn internationalized_forwards_are_message_global() {
        let kind = header::ContentType::parse("message/rfc822").unwrap();
        let formatted = |part: SinglePart| String::from_utf8_lossy(&part.formatted()).into_owned();
        let global = formatted(attachment_part(
            "fwd.eml".into(),
            "From: Jörg <jörg@bücher.example>\r\nSubject: Grüße\r\n\r\nHallo\r\n"
                .as_bytes()
                .to_vec(),
            kind.clone(),
        ));
        assert!(global.contains("Content-Type: message/global"), "{global}");
        let plain = formatted(attachment_part(
            "fwd.eml".into(),
            b"From: ana@example.com\r\nSubject: Hi\r\n\r\nHall\xc3\xb6\r\n".to_vec(),
            kind,
        ));
        assert!(plain.contains("Content-Type: message/rfc822"), "{plain}");
        assert!(plain.contains("Content-Transfer-Encoding: 8bit"), "{plain}");
    }

    /// RFC 6533 §6: a read receipt naming non-ASCII addresses is a
    /// message/global-disposition-notification with utf-8 addresses; an
    /// ASCII one stays message/disposition-notification.
    #[test]
    fn international_receipts_are_global_reports() {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "jörg@bücher.example".into();
        let m = crate::manage::model::Mail {
            message_id: "<id@example.com>".into(),
            subject: "Grüße".into(),
            ..Default::default()
        };
        let to = ["ana@example.com".to_owned()];
        let raw = String::from_utf8(receipt(&a, &m, &to, "")).unwrap();
        assert!(
            raw.contains("Content-Type: message/global-disposition-notification\r\n"),
            "{raw}"
        );
        assert!(
            raw.contains("Final-Recipient: utf-8;jörg@bücher.example\r\n"),
            "{raw}"
        );
        assert!(has_global_part(raw.as_bytes()));
        a.email = "me@example.com".into();
        let raw = String::from_utf8(receipt(&a, &m, &to, "rfc822;me@example.com")).unwrap();
        assert!(
            raw.contains("Content-Type: message/disposition-notification\r\n"),
            "{raw}"
        );
        assert!(
            raw.contains("Final-Recipient: rfc822;me@example.com\r\n"),
            "{raw}"
        );
        assert!(!has_global_part(raw.as_bytes()));
    }

    /// Mail sent as an alias asks for read receipts at the alias and
    /// doesn't take the account's Reply-To: neither shows the mailbox's own
    /// address, which the alias exists to keep private.
    #[test]
    fn alias_mail_never_names_the_mailbox() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        a.read_receipts = true;
        a.reply_to = "me@example.com".into();
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            send_as: "shop@alias.example".into(),
            ..Draft::default()
        };
        let headers = |m: Built| {
            let text = String::from_utf8_lossy(&m.formatted().unwrap()).into_owned();
            text.split("\r\n\r\n").next().unwrap_or_default().to_owned()
        };
        let sent = headers(build(&a, &d, false)?);
        assert!(
            sent.contains("Disposition-Notification-To: <shop@alias.example>"),
            "{sent}"
        );
        assert!(!sent.contains("Reply-To"), "{sent}");
        // As the account itself, both are its own.
        let own = Draft {
            send_as: String::new(),
            ..d
        };
        let sent = headers(build(&a, &own, false)?);
        assert!(sent.contains("Disposition-Notification-To: <me@example.com>"));
        assert!(sent.contains("Reply-To: me@example.com"), "{sent}");
        Ok(())
    }

    /// A message's custom headers go with it, encoded where they aren't
    /// ASCII; none can break a line to add a header of its own, or stand
    /// in for one of Picacho's.
    #[test]
    fn custom_headers_go_as_written_and_no_further() -> Result<()> {
        use crate::manage::custom_headers::CustomHeader;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        let header = |name: &str, value: &str| CustomHeader {
            name: name.into(),
            value: value.into(),
        };
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            headers: vec![header("X-Ticket", "T-42"), header("X-Note", "Café")],
            ..Draft::default()
        };
        let text = String::from_utf8(build(&a, &d, false)?.formatted()?)?;
        let head = text.split("\r\n\r\n").next().unwrap_or_default();
        assert!(head.contains("\r\nX-Ticket: T-42\r\n"), "{head}");
        assert!(head.contains("X-Note: =?utf-8?b?"), "{head}");
        for bad in [
            header("X-Evil", "a\r\nBcc: spy@example.com"),
            header("Bcc", "spy@example.com"),
            header("X-Picacho-Draft", "other"),
        ] {
            let d = Draft {
                headers: vec![bad],
                ..d.clone()
            };
            assert!(build(&a, &d, false).is_err());
            // A draft's copy leaves out what can't be sent, rather than
            // failing to be kept.
            let copy = String::from_utf8(build(&a, &d, true)?.formatted()?)?;
            assert!(!copy.contains("spy@"), "{copy}");
            assert!(!copy.contains("X-Evil"), "{copy}");
        }
        Ok(())
    }

    /// A draft's copy notes what the message doesn't show (its receipts
    /// and which headers are the sender's own), read back as it was.
    #[test]
    fn draft_copies_keep_the_messages_own_options() -> Result<()> {
        use crate::manage::custom_headers::CustomHeader;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        a.read_receipts = true;
        let d = Draft {
            id: "d1".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            read_receipt: Some(false),
            delivery_receipt: Some(true),
            headers: vec![CustomHeader {
                name: "X-Ticket".into(),
                value: "T-42".into(),
            }],
            spell_language: "fr_FR".into(),
            ..Draft::default()
        };
        let copy = String::from_utf8(build(&a, &d, true)?.formatted()?)?;
        // Read back as another device would, the header unfolded.
        let (parsed, _) = mailparse::parse_headers(copy.as_bytes())?;
        let options = mailparse::MailHeaderMap::get_first_value(parsed.as_slice(), OPTIONS_HEADER)
            .unwrap_or_default();
        assert_eq!(
            read_draft_options(&options),
            (Some(false), Some(true), vec!["X-Ticket".into()]),
            "{copy}"
        );
        assert_eq!(read_draft_spelling(&options), "fr_FR", "{copy}");
        assert_eq!(
            read_draft_spelling("headers=X-A; spelling = fr_FR"),
            "fr_FR"
        );
        assert_eq!(read_draft_spelling("spelling=../x"), "");
        assert_eq!(read_draft_spelling("read-receipt=no"), "");
        // A draft asks no one for a receipt.
        assert!(!copy.contains("Disposition-Notification-To"), "{copy}");
        assert_eq!(
            read_draft_options("read-receipt=no; delivery-receipt=yes; headers=X-Ticket, X-B"),
            (
                Some(false),
                Some(true),
                vec!["X-Ticket".into(), "X-B".into()]
            )
        );
        assert_eq!(read_draft_options(""), (None, None, vec![]));
        assert_eq!(
            read_draft_options("read-receipt=maybe; junk; =; headers="),
            (None, None, vec![])
        );
        // Following the account: nothing noted.
        let plain = Draft {
            read_receipt: None,
            delivery_receipt: None,
            headers: vec![],
            spell_language: String::new(),
            ..d
        };
        let copy = String::from_utf8(build(&a, &plain, true)?.formatted()?)?;
        assert!(!copy.contains("X-Picacho-Options"), "{copy}");
        Ok(())
    }

    /// HTML written by hand goes as written, style sheets and all, with
    /// its pictures from the draft's files by Content-ID; scripts and
    /// event handlers, and the names of files it doesn't have, don't go.
    /// A large file is encoded into the message only as it's written, as
    /// lettre would have encoded it; small ones are held as before.
    #[test]
    fn large_attachments_are_encoded_as_written() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("picacho-defer-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let big: Vec<u8> = (0..DEFER_FROM as usize * 3 + 7)
            .map(|i| (i * 31 % 251) as u8)
            .collect();
        let big_path = dir.join("big.bin");
        std::fs::write(&big_path, &big)?;
        let small_path = dir.join("small.bin");
        std::fs::write(&small_path, b"\x00\x01 small")?;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Files".into(),
            body: "Here".into(),
            attachments: vec![small_path, big_path],
            ..Draft::default()
        };
        let built = build(&a, &d, false)?;
        assert_eq!(built.deferred.len(), 1, "only the large file waits");
        let raw = built.formatted()?;
        assert!(!memchr::memmem::find(&raw, b"PICACHO-DEFERRED").is_some());
        // Its base64 exactly as lettre writes a body.
        let lettre = lettre::message::Body::new_with_encoding(
            big.clone(),
            header::ContentTransferEncoding::Base64,
        )
        .expect("base64 takes anything");
        assert!(memchr::memmem::find(&raw, lettre.as_ref()).is_some());
        assert_eq!(base64_lines_len(big.len()), lettre.len());
        let parsed = mailparse::parse_mail(&raw)?;
        let bodies: Vec<Vec<u8>> = parsed
            .subparts
            .iter()
            .skip(1)
            .map(|p| p.get_body_raw())
            .collect::<Result<_, _>>()?;
        assert_eq!(bodies, vec![b"\x00\x01 small".to_vec(), big]);
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn hand_written_html_is_sent_as_written() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("picacho-source-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        let picture = dir.join("logo.png");
        std::fs::write(&picture, b"\x89PNG\r\n\x1a\nnot really")?;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        let html = "<style>.big{font-size:30px}</style>\
<table><tr><td class=\"big\" onclick=\"steal()\">Sale</td></tr></table>\
<script>alert(1)</script><img src=\"file:logo.png\" alt=\"Logo\">\
<img src=\"file:secret-plans.png\" alt=\"Plans\"><a href=\"javascript:go()\">x</a>";
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            body: "Sale".into(),
            formatted: true,
            html: html.into(),
            html_source: true,
            attachments: vec![picture],
            ..Draft::default()
        };
        let raw = build(&a, &d, false)?.formatted()?;
        let parsed = mailparse::parse_mail(&raw)?;
        let mut html_part = None;
        let mut picture_part = false;
        let mut walk = vec![&parsed];
        while let Some(p) = walk.pop() {
            if p.ctype.mimetype == "text/html" {
                html_part = Some(p.get_body()?);
            }
            if p.ctype.mimetype == "image/png" {
                picture_part = true;
            }
            walk.extend(p.subparts.iter());
        }
        let sent = html_part.expect("an HTML part");
        assert!(
            sent.contains("<style>.big{font-size:30px}</style>"),
            "{sent}"
        );
        assert!(sent.contains("<td class=\"big\">Sale</td>"), "{sent}");
        assert!(sent.contains("src=\"cid:"), "{sent}");
        assert!(!sent.contains("file:"), "{sent}");
        assert!(sent.contains("Plans"), "{sent}");
        assert!(!sent.contains("secret-plans"), "{sent}");
        for gone in ["<script", "onclick", "javascript:", "alert(1)"] {
            assert!(!sent.contains(gone), "{gone} in {sent}");
        }
        assert!(picture_part);
        // Its draft copy says so, to be read back as hand-written HTML.
        let copy = String::from_utf8_lossy(&build(&a, &d, true)?.formatted()?).into_owned();
        assert!(copy.contains("X-Picacho-Format: html-source"), "{copy}");
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// Sent as one of the account's other addresses: it is in From, its
    /// own Reply-To is used (not the account's), and read receipts come
    /// back to it.
    /// A plus tag puts the plus address in From (and in the read receipt
    /// request), on the account's address or another of its addresses;
    /// the envelope keeps the mailbox's own address, for the server's
    /// checks, the keys and bounces. An alias takes no tag, and a tag that
    /// can't go is refused rather than sent as something else.
    #[test]
    fn plus_tags_go_in_from_and_the_envelope_keeps_the_mailbox() -> Result<()> {
        use crate::manage::model::Identity;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        a.read_receipts = true;
        a.identities = vec![Identity {
            id: "desk".into(),
            email: "desk@shop.example".into(),
            ..Default::default()
        }];
        let d = Draft {
            to: "ana@example.org".into(),
            cc: "bo@example.org, ana@example.org".into(),
            bcc: "cy@example.org".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            plus_tag: "shop".into(),
            ..Draft::default()
        };
        let headers = |m: &Built| {
            let text = String::from_utf8_lossy(&m.formatted().unwrap()).into_owned();
            text.split("\r\n\r\n").next().unwrap_or_default().to_owned()
        };
        let m = build(&a, &d, false)?;
        let h = headers(&m);
        assert!(h.contains("From: Me <me+shop@example.com>"), "{h}");
        assert!(h.contains("Disposition-Notification-To: <me+shop@example.com>"));
        assert_eq!(
            m.envelope().from().map(|f| f.to_string()).as_deref(),
            Some("me@example.com")
        );
        let to: Vec<String> = m.envelope().to().iter().map(|t| t.to_string()).collect();
        assert_eq!(to, ["ana@example.org", "bo@example.org", "cy@example.org"]);
        assert!(!h.contains("Bcc:"), "{h}");
        assert_eq!(from_address(&a, &d)?, "me+shop@example.com");
        assert_eq!(mailbox_address(&a, &d)?, "me@example.com");
        // A Bcc recipient's own copy: the envelope names them alone.
        let alone = build_to(&a, &d, false, Some("cy@example.org"), None)?;
        assert_eq!(
            alone.envelope().from().map(|f| f.to_string()).as_deref(),
            Some("me@example.com")
        );
        // A draft's copy names the plus address too.
        let draft = build(&a, &d, true)?;
        assert!(headers(&draft).contains("me+shop@example.com"));
        // On another of the account's addresses.
        let desk = Draft {
            identity: "desk".into(),
            ..d.clone()
        };
        let m = build(&a, &desk, false)?;
        assert!(headers(&m).contains("desk+shop@shop.example"));
        assert_eq!(
            m.envelope().from().map(|f| f.to_string()).as_deref(),
            Some("desk@shop.example")
        );
        // Sent as an alias: the alias, untagged.
        let alias = Draft {
            send_as: "x@alias.example".into(),
            ..d.clone()
        };
        assert_eq!(from_address(&a, &alias)?, "x@alias.example");
        assert!(!headers(&build(&a, &alias, false)?).contains("+shop"));
        // Nothing but a tag gets into From.
        for bad in ["a b", "x\r\nBcc: z@evil.example", "a+b", "a@b", "\"q\""] {
            let d = Draft {
                plus_tag: bad.into(),
                ..d.clone()
            };
            assert!(build(&a, &d, false).is_err(), "{bad:?}");
        }
        // An address with a "+" of its own can't take one.
        a.email = "me+work@example.com".into();
        assert!(build(&a, &d, false).is_err());
        Ok(())
    }

    #[test]
    fn other_addresses_send_as_themselves() -> Result<()> {
        use crate::manage::model::Identity;
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        a.name = "Me".into();
        a.read_receipts = true;
        a.reply_to = "me@example.com".into();
        a.identities = vec![Identity {
            id: "desk".into(),
            email: "desk@shop.example".into(),
            name: "Shop Desk".into(),
            reply_to: "help@shop.example".into(),
            smtp: None,
            ..Default::default()
        }];
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            identity: "desk".into(),
            ..Draft::default()
        };
        let m = build(&a, &d, false)?;
        assert_eq!(
            m.envelope().from().map(|f| f.to_string()).as_deref(),
            Some("desk@shop.example")
        );
        let text = String::from_utf8_lossy(&m.formatted()?).into_owned();
        let headers = text.split("\r\n\r\n").next().unwrap_or_default();
        assert!(
            headers.contains("From: \"Shop Desk\" <desk@shop.example>")
                || headers.contains("From: Shop Desk <desk@shop.example>"),
            "{headers}"
        );
        assert!(headers.contains("Reply-To: help@shop.example"), "{headers}");
        assert!(headers.contains("Disposition-Notification-To: <desk@shop.example>"));
        assert!(!headers.contains("me@example.com"), "{headers}");
        // An address since removed: not sent as the account by mistake.
        a.identities.clear();
        assert!(build(&a, &d, false).is_err());
        Ok(())
    }

    #[test]
    fn ehlo_limits_and_attachment_types() {
        let limits = server_limits(
            [
                "PIPELINING",
                "SIZE 35882577",
                "DSN",
                "8BITMIME",
                "AUTH PLAIN",
            ]
            .into_iter(),
        );
        assert_eq!(limits.size, Some(35882577));
        assert!(limits.dsn && limits.eight_bit && !limits.utf8);
        assert_eq!(server_limits(["SIZE 0"].into_iter()).size, None);
        assert!(limits.pipelining && !limits.chunking && !limits.require_tls);
        assert_eq!(limits.auth, ["PLAIN"]);
        let modern = server_limits(
            [
                "CHUNKING",
                "REQUIRETLS",
                "AUTH=LOGIN",
                "AUTH SCRAM-SHA-256 plain",
                "STARTTLS",
            ]
            .into_iter(),
        );
        assert!(modern.chunking && modern.require_tls && modern.starttls);
        assert_eq!(modern.auth, ["LOGIN", "SCRAM-SHA-256", "PLAIN"]);
        let limited = server_limits(
            [
                "ENHANCEDSTATUSCODES",
                "LIMITS RCPTMAX=50 MAILMAX=0 RCPTDOMAINMAX=5",
            ]
            .into_iter(),
        );
        assert!(limited.enhanced && !modern.enhanced);
        assert_eq!((limited.rcpt_max, limited.mail_max), (Some(50), None));
        let ty = |name: &str| format!("{:?}", content_type(std::path::Path::new(name)));
        assert!(
            ty("photo.JPG").contains("image/jpeg"),
            "{}",
            ty("photo.JPG")
        );
        assert!(ty("report.pdf").contains("application/pdf"));
        assert!(ty("notes").contains("application/octet-stream"));
        assert_eq!(xtext("a+b=c d"), "a+2Bb+3Dc+20d");
    }

    /// A stream whose replies are scripted and whose writes are kept.
    struct Scripted {
        replies: std::io::Cursor<Vec<u8>>,
        written: Vec<u8>,
    }
    impl Read for Scripted {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.replies.read(buf)
        }
    }
    impl Write for Scripted {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.written.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl Patience for Scripted {
        fn wait_for(&mut self, _: Option<Duration>) {}
    }
    fn scripted(replies: &str) -> Session<Scripted> {
        Session::new(Scripted {
            replies: std::io::Cursor::new(replies.as_bytes().to_vec()),
            written: Vec::new(),
        })
    }

    /// An account with a client certificate signs in with it (SASL
    /// EXTERNAL, as itself) where the server offers that, before its
    /// password; without one, EXTERNAL is never chosen.
    #[test]
    fn a_client_certificate_signs_in_with_external() {
        let ehlo = "250-fixture\r\n250-AUTH PLAIN EXTERNAL\r\n250 ENHANCEDSTATUSCODES\r\n";
        let mut endpoint = Endpoint {
            host: "mail.example".into(),
            port: 587,
            user: "me".into(),
            oauth: false,
            implicit_tls: false,
            kerberos: false,
            client_certificate: Some("account".into()),
            route: None,
            act_as: String::new(),
            submitter: "me@mail.example".into(),
        };
        let mut s = scripted(&format!("{ehlo}235 2.7.0 Accepted\r\n"));
        let limits = s.ehlo().unwrap();
        s.authenticate(&endpoint, &limits, "pw").unwrap();
        let written = String::from_utf8(s.reader.get_ref().written.clone()).unwrap();
        assert!(written.ends_with("AUTH EXTERNAL =\r\n"), "{written}");
        endpoint.client_certificate = None;
        let mut s = scripted(&format!("{ehlo}235 2.7.0 Accepted\r\n"));
        let limits = s.ehlo().unwrap();
        s.authenticate(&endpoint, &limits, "pw").unwrap();
        let written = String::from_utf8(s.reader.get_ref().written.clone()).unwrap();
        assert!(written.contains("AUTH PLAIN "), "{written}");
        assert!(s.authenticated);
    }

    /// RFC 4422 §2 and RFC 4616 §2: an account acting as another
    /// identity sends it as PLAIN's authzid, and never signs in with a
    /// mechanism that can't carry it (LOGIN here), which would reach the
    /// user's own mailbox. MAIL FROM's AUTH= (RFC 4954 §5) then names who
    /// submits: the identity acted as where it is an address.
    #[test]
    fn acting_as_another_identity_signs_in_with_it() {
        let ehlo = "250-fixture\r\n250-AUTH LOGIN PLAIN\r\n250 ENHANCEDSTATUSCODES\r\n";
        let mut endpoint = Endpoint {
            host: "mail.example".into(),
            port: 587,
            user: "me".into(),
            oauth: false,
            implicit_tls: false,
            kerberos: false,
            client_certificate: None,
            route: None,
            act_as: "desk@mail.example".into(),
            submitter: "me@mail.example".into(),
        };
        let mut s = scripted(&format!("{ehlo}235 2.7.0 Accepted\r\n"));
        let limits = s.ehlo().unwrap();
        s.authenticate(&endpoint, &limits, "pw").unwrap();
        let written = String::from_utf8(s.reader.get_ref().written.clone()).unwrap();
        let sent = sasl::encode(b"desk@mail.example\0me\0pw");
        assert!(
            written.ends_with(&format!("AUTH PLAIN {sent}\r\n")),
            "{written}"
        );
        assert_eq!(
            auth_parameter(&endpoint, true).as_deref(),
            Some(" AUTH=desk@mail.example")
        );
        // Only LOGIN offered: refused before anything is sent.
        let ehlo = "250-fixture\r\n250 AUTH LOGIN\r\n";
        let mut s = scripted(ehlo);
        let limits = s.ehlo().unwrap();
        let e = format!(
            "{:#}",
            s.authenticate(&endpoint, &limits, "pw").unwrap_err()
        );
        assert!(e.contains("act as desk@mail.example"), "{e}");
        assert!(!s.authenticated);
        // A name that isn't an address: the account's own is the submitter;
        // `+` and `=` escaped as xtext; neither an address: unknown.
        endpoint.act_as = "desk".into();
        endpoint.submitter = "me+x=y@mail.example".into();
        assert_eq!(
            auth_parameter(&endpoint, true).as_deref(),
            Some(" AUTH=me+2Bx+3Dy@mail.example")
        );
        endpoint.submitter = "josé@mail.example".into();
        assert_eq!(auth_parameter(&endpoint, true).as_deref(), Some(" AUTH=<>"));
        // Not signed in: no AUTH= at all.
        assert_eq!(auth_parameter(&endpoint, false), None);
    }

    /// RFC 4468 §3: a server refusing to fetch the URL is told apart from
    /// other failures (nothing was delivered, so it can be sent as itself),
    /// and an accepted BURL is an ordinary reply.
    #[test]
    fn refused_burl_is_its_own_error() {
        let mut s = scripted("554 5.7.0 URL not authorized\r\n");
        let e = s
            .burl(
                "imap://ana@imap.example/Sent;UIDVALIDITY=1/;UID=2;urlauth=submit+ana:internal:00",
            )
            .unwrap_err();
        assert!(e.downcast_ref::<BurlRefused>().is_some(), "{e:#}");
        assert!(
            format!("{e:#}").contains("couldn't fetch the message"),
            "{e:#}"
        );
        let mut s = scripted("250 2.0.0 Queued\r\n");
        assert!(s.burl("imap://x").is_ok());
        // Any other refusal isn't one.
        let mut s = scripted("554 5.3.4 Too big\r\n");
        assert!(
            s.data(b"x")
                .unwrap_err()
                .downcast_ref::<BurlRefused>()
                .is_none()
        );
    }

    /// RFC 2034 and RFC 3463: once EHLO offers ENHANCEDSTATUSCODES, every
    /// refusal (a command, the sign-in, DATA and its end, BDAT) says what
    /// its code means; a code repeated on each line shows once; and from a
    /// server that didn't offer them, a code-like text is only text.
    #[test]
    fn enhanced_codes_are_read_everywhere_a_server_refuses() {
        let ehlo = "250-fixture\r\n250 ENHANCEDSTATUSCODES\r\n";
        let text = |e: anyhow::Error| format!("{e:#}");
        // A plain command.
        let mut s = scripted(&format!("{ehlo}550-5.7.1 Relaying\r\n550 5.7.1 denied\r\n"));
        s.ehlo().unwrap();
        let e = text(s.expect("RSET", "Refused").unwrap_err());
        assert_eq!(
            e,
            "Refused: The server refused this by its policy (550 5.7.1 Relaying denied)"
        );
        // DATA refused before the message.
        let mut s = scripted(&format!("{ehlo}554 5.3.4 Too big\r\n"));
        s.ehlo().unwrap();
        let e = text(s.data(b"x").unwrap_err());
        assert!(
            e.contains("The message is too large (554 5.3.4 Too big)"),
            "{e}"
        );
        // DATA refused after it: no longer taken as accepted.
        let mut s = scripted(&format!("{ehlo}354 go\r\n550 5.7.26 DMARC\r\n"));
        s.ehlo().unwrap();
        let e = text(s.data(b"x").unwrap_err());
        assert!(e.contains("sender checks (550 5.7.26 DMARC)"), "{e}");
        // BDAT.
        let mut s = scripted(&format!("{ehlo}552 5.2.2 Mailbox full\r\n"));
        s.ehlo().unwrap();
        let e = text(s.bdat(b"x", false).unwrap_err());
        assert!(e.contains("That mailbox is full (552 5.2.2"), "{e}");
        // The sign-in.
        let mut s = scripted(&format!("{ehlo}535 5.7.8 Bad credentials\r\n"));
        let limits = ServerLimits {
            auth: vec!["PLAIN".into()],
            ..s.ehlo().unwrap()
        };
        let endpoint = Endpoint {
            host: "mail.example".into(),
            port: 587,
            user: "me".into(),
            oauth: false,
            implicit_tls: false,
            kerberos: false,
            client_certificate: None,
            route: None,
            act_as: String::new(),
            submitter: "me@mail.example".into(),
        };
        let e = text(s.authenticate(&endpoint, &limits, "pw").unwrap_err());
        assert_eq!(
            e,
            "mail.example refused the sign-in with PLAIN: The sign-in wasn't accepted (535 5.7.8 Bad credentials)"
        );
        // Without ENHANCEDSTATUSCODES: the text as it is.
        let mut s = scripted("250-fixture\r\n250 SIZE\r\n550 5.1.1 is just text\r\n");
        s.ehlo().unwrap();
        let e = text(s.expect("RSET", "Refused").unwrap_err());
        assert_eq!(e, "Refused: 550 5.1.1 is just text");
    }

    #[test]
    fn enhanced_codes_explain_refusals() {
        let reply = |code, line: &str| Reply {
            code,
            lines: vec![line.to_owned()],
            enhanced: true,
        };
        let gone = reply(550, "5.1.1 <x@example.com>: Recipient address rejected");
        assert_eq!(gone.enhanced(), Some((5, 1, 1)));
        assert!(
            gone.explained()
                .starts_with("That mailbox doesn't exist (550 5.1.1")
        );
        let plain = reply(550, "No such user here");
        assert_eq!(plain.enhanced(), None);
        assert_eq!(plain.explained(), "550 No such user here");
        assert!(reply(452, "4.5.3 Too many recipients").too_many_recipients());
        assert!(reply(452, "Too many recipients").too_many_recipients());
        assert!(!reply(452, "4.2.2 Mailbox full").too_many_recipients());
        assert!(!reply(550, "5.7.1 Relaying denied").too_many_recipients());
        assert_eq!(enhanced_code("2.0.0 OK"), Some((2, 0, 0)));
        assert_eq!(enhanced_code("1.2.3 no"), None);
    }

    #[test]
    fn recipients_go_in_as_many_transactions_as_the_server_needs() {
        let a: lettre::Address = "a@x.org".parse().unwrap();
        let b: lettre::Address = "b@x.org".parse().unwrap();
        let script = "250 2.1.0 OK\r\n250 2.1.5 OK\r\n452 4.5.3 Too many recipients\r\n";
        let mut session = scripted(script);
        session.enhanced = true;
        let rcpt = |t: &lettre::Address| {
            format!(
                "RCPT TO:<{t}> ORCPT=rfc822;{}",
                xtext(AsRef::<str>::as_ref(t))
            )
        };
        let replies =
            transaction(&mut session, "MAIL FROM:<me@x.org>", &[&a, &b], &rcpt, true).unwrap();
        assert_eq!(replies.len(), 3);
        assert!(replies[1].positive() && replies[2].too_many_recipients());
        let written = String::from_utf8(session.reader.into_inner().written).unwrap();
        assert_eq!(
            written,
            "MAIL FROM:<me@x.org>\r\nRCPT TO:<a@x.org> ORCPT=rfc822;a@x.org\r\nRCPT TO:<b@x.org> ORCPT=rfc822;b@x.org\r\n"
        );
    }

    /// RFC 5322 §3.6.4: every sent message has a Message-ID at the
    /// sender's domain (the alias's, sent as one), random each time, and
    /// never the computer's name.
    #[test]
    fn message_ids_use_the_senders_domain() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            ..Draft::default()
        };
        let id = |m: &Built| message_id_of(m);
        let first = id(&build(&a, &d, false)?);
        let second = id(&build(&a, &d, false)?);
        assert!(
            first.starts_with('<') && first.ends_with("@example.com>"),
            "{first}"
        );
        assert_ne!(first, second);
        assert_eq!(first.len(), "<@example.com>".len() + 32);
        let host = std::fs::read_to_string("/etc/hostname").unwrap_or_default();
        if !host.trim().is_empty() {
            assert!(!first.contains(host.trim()), "{first}");
        }
        let alias = Draft {
            send_as: "shop@alias.example".into(),
            ..d.clone()
        };
        assert!(id(&build(&a, &alias, false)?).ends_with("@alias.example>"));
        // Drafts saved on the server get none: their sent message will.
        assert!(id(&build(&a, &d, true)?).is_empty());
        assert!(new_message_id("ana@bücher.example").ends_with("@xn--bcher-kva.example>"));
        assert!(new_message_id("odd").ends_with("@localhost>"));
        Ok(())
    }

    /// A patch series chooses its Message-IDs before sending, so each
    /// patch can answer the first message; one that isn't a Message-ID
    /// (or would add a header) is replaced by a new one.
    #[test]
    fn a_chosen_message_id_is_sent_when_well_formed() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let d = |id: &str| Draft {
            to: "ana@example.com".into(),
            subject: "Hi".into(),
            message_id: id.into(),
            ..Draft::default()
        };
        let id = |d: Draft| -> Result<String> { Ok(message_id_of(&build(&a, &d, false)?)) };
        assert_eq!(id(d("<cover.1@example.com>"))?, "<cover.1@example.com>");
        for bad in [
            "cover@example.com",
            "<a b@example.com>",
            "<x@y>\r\nBcc: z@q",
            "<>",
        ] {
            let got = id(d(bad))?;
            assert!(
                got.ends_with("@example.com>") && got.len() > 40,
                "{bad}: {got}"
            );
        }
        Ok(())
    }

    /// Verbatim text (a patch) isn't format=flowed: long lines aren't
    /// wrapped, nor trailing spaces dropped, nor lines space-stuffed.
    #[test]
    fn verbatim_text_goes_as_written() -> Result<()> {
        let mut a = Account::new(crate::manage::model::Provider::Imap);
        a.email = "me@example.com".into();
        let long = format!("+{}", "word ".repeat(40));
        let body = format!("Fix it\n---\n {long}\n-gone  \nFrom here\n");
        let d = Draft {
            to: "ana@example.com".into(),
            subject: "[PATCH] Fix it".into(),
            body: body.clone(),
            verbatim: true,
            ..Draft::default()
        };
        let raw = build(&a, &d, false)?.formatted()?;
        let parsed = mailparse::parse_mail(&raw)?;
        assert_eq!(parsed.ctype.mimetype, "text/plain");
        assert!(!parsed.ctype.params.contains_key("format"));
        // lettre ends a body with a line break of its own.
        let got = parsed.get_body()?.replace("\r\n", "\n");
        assert_eq!(got.strip_suffix('\n'), Some(body.as_str()));
        Ok(())
    }

    #[test]
    fn recipient_fields_parse_names_and_allow_empty() {
        assert!(recipients("  ").unwrap().is_empty());
        let r = recipients("Ana <ana@example.com>, bo@example.com").unwrap();
        assert_eq!(r[0], (Some("Ana".into()), "ana@example.com".into()));
        assert_eq!(r[1].1, "bo@example.com");
    }

    #[test]
    fn submitter_tracking_rrvs_and_conversion() {
        let limits =
            server_limits(["SUBMITTER", "MTRK", "RRVS", "CONPERM", "ETRN", "ATRN"].into_iter());
        assert!(
            limits.submitter
                && limits.mtrk
                && limits.rrvs
                && limits.conperm
                && limits.etrn
                && limits.atrn
        );
        // RFC 4407: Sender before From.
        assert_eq!(
            responsible_address(
                b"From: Ana <ana@example.com>\r\nSender: Assistant <pa@example.com>\r\n\r\nx"
            )
            .as_deref(),
            Some("pa@example.com")
        );
        assert_eq!(
            responsible_address(b"From: Ana <ana@example.com>\r\n\r\nx").as_deref(),
            Some("ana@example.com")
        );
        // RFC 3885 §3.1: B = SHA1(A), base64.
        use base64::Engine as _;
        let (envid, secret) = tracking_secret("d1", "ana@example.com");
        assert_eq!(envid, "d1@example.com");
        // Too long for ENVID: the domain's SHA-1 instead (§3.2).
        let long = format!("{}.example.com", "x".repeat(100));
        let (envid, _) = tracking_secret("d1", &format!("ana@{long}"));
        assert_eq!(
            envid,
            format!(
                "d1@{}",
                base64::engine::general_purpose::STANDARD_NO_PAD
                    .encode(openssl::sha::sha1(long.as_bytes()))
            )
        );
        let a = base64::engine::general_purpose::STANDARD
            .decode(&secret)
            .unwrap();
        assert_eq!(a.len(), 32);
        assert_eq!(
            tracking_certifier(&secret),
            base64::engine::general_purpose::STANDARD.encode(openssl::sha::sha1(&a))
        );
        assert_eq!(rrvs_time(1_700_000_000), "2023-11-14T22:13:20Z");
        assert!(converts(b"Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: image/tiff\r\nContent-Convert: image/jpeg\r\n\r\nx\r\n--b--\r\n"));
        assert!(!converts(
            b"Content-Type: text/plain\r\n\r\nContent-Convert is just words\r\n"
        ));
    }

    #[test]
    fn solicitations_name_only_well_formed_keywords() {
        assert!(server_limits(["NO-SOLICITING net.example:ADV"].into_iter()).no_soliciting);
        assert!(!server_limits(["SIZE 10"].into_iter()).no_soliciting);
        assert_eq!(
            solicitation(
                b"solicitation: net.example:ADV,\r\n Net.Example:adv, 9bad, x y, org.example:ADV\r\n\r\nBody"
            )
            .as_deref(),
            Some("net.example:ADV,org.example:ADV")
        );
        assert_eq!(
            solicitation(b"Subject: Hi\r\n\r\nSolicitation: a\r\n"),
            None
        );
        let many: Vec<String> = (0..40).map(|n| format!("k{n}.example:ADV")).collect();
        let header = format!("Solicitation: {}\r\n\r\n", many.join(","));
        let value = solicitation(header.as_bytes()).unwrap();
        assert_eq!(value.split(',').count(), MAX_SOLICIT_KEYWORDS);
        assert!(value.len() <= MAX_SOLICIT);
        let long = format!("Solicitation: a{}\r\n\r\n", "b".repeat(MAX_SOLICIT_KEYWORD));
        assert_eq!(solicitation(long.as_bytes()), None);
    }
}
