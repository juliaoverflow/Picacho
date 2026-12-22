//! Redirect (also called Bounce or Resend): sends a message on to other
//! people as it is, with its original sender, headers and body. The
//! recipients see it as from whoever wrote it; the Resent- fields put in
//! front (RFC 5322 §3.6.6) say who sent it on, to whom, and when. The
//! original's DKIM signature stays valid, since none of what it signed
//! changes.
//!
//! Only an envelope can send a message to people its own headers don't
//! name, so this needs an outgoing server that takes one: SMTP (the
//! account's own, or a sending address's), or JMAP's EmailSubmission,
//! whose envelope may be given (RFC 8621 §7). Gmail's and Microsoft's
//! APIs, Exchange Web Services and Proton's API take a message's
//! recipients from its headers, so there the message is sent as an
//! attachment instead, and the caller told so (`Redirected::attached`).
use super::rule_ops::{DraftFiles, forward_subject};
use super::*;

/// The most addresses one redirect goes to. Most servers take 100
/// recipients a transaction at least (RFC 5321 §4.5.3.1.8), and those that
/// take fewer get more transactions (`smtp::deliver_raw`); more than this
/// is a mailing list's job.
pub const MAX_REDIRECT_RECIPIENTS: usize = 50;

/// Header fields left out of a message being redirected:
/// - Return-Path: added by the last server on delivery (RFC 5321
///   §4.4); the next one adds its own, and a message submitted with one
///   is refused by some.
/// - Bcc: a copy in Sent may keep it, and those recipients weren't meant
///   to be seen (RFC 5322 §3.6.3).
/// - Content-Length, Lines, Status, X-Status, X-Keywords, X-UID: mbox
///   and mail server bookkeeping, true only of the stored copy.
///
/// None of these is ever signed by DKIM (RFC 6376 §5.4.1 advises against
/// Return-Path and Bcc; the rest are added after signing).
const DROPPED: &[&str] = &[
    "return-path",
    "bcc",
    "content-length",
    "lines",
    "status",
    "x-status",
    "x-keywords",
    "x-uid",
];

/// How a message is redirected from an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RedirectRoute {
    /// Through an SMTP server, as itself: the account's own, or the
    /// sending address `identity`'s (its id) own server.
    Smtp { identity: Option<String> },
    /// Through the JMAP server, as itself, with an envelope of its own.
    Jmap,
    /// The service takes recipients from the message's own headers: sent
    /// as an attachment of a new message instead.
    Attachment,
}

/// A redirect that was sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redirected {
    /// Where it went, each address checked.
    pub to: Vec<String>,
    /// It went as an attachment of a new message, the account's service
    /// being unable to redirect (`RedirectRoute::Attachment`), or a
    /// recipient rule requiring it encrypted (`encrypted`).
    pub attached: bool,
    /// It went attached to an encrypted message, as a recipient rule
    /// requires of mail to someone it went to.
    pub encrypted: bool,
}

/// The addresses a redirect goes to, from what was typed: a list of
/// addresses, with or without names, each a plain address (an @, a
/// domain, nothing that could make more recipients of one), duplicates
/// once, at most `MAX_REDIRECT_RECIPIENTS`.
pub fn redirect_recipients(list: &str) -> Result<Vec<String>> {
    // Typed on one line: a line break or other control character is never
    // meant, and could make an address of what looked like a name. The
    // length bound keeps parsing of pasted text cheap.
    ensure!(
        !list.chars().any(char::is_control) && list.len() <= MAX_REDIRECT_RECIPIENTS * 2 * 256,
        t!("manage-redirect-type-valid-addresses")
    );
    let found = crate::sync::smtp::recipients(list)
        .map_err(|_| anyhow::anyhow!(t!("manage-redirect-type-valid-addresses")))?;
    ensure!(
        !found.is_empty(),
        t!("manage-redirect-type-valid-addresses")
    );
    let mut out: Vec<String> = Vec::new();
    for (_, address) in found {
        let address = address.trim().to_owned();
        let valid = address.len() <= 254
            && !address.chars().any(|c| c.is_control() || c.is_whitespace())
            && !address.contains(['<', '>', ',', ';', '"', '(', ')', '\\'])
            && address.matches('@').count() == 1
            && address.rsplit_once('@').is_some_and(|(local, domain)| {
                !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
            });
        ensure!(
            valid,
            t!(
                "manage-redirect-isnt-a-valid-address",
                address = address.as_str()
            )
        );
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&address)) {
            out.push(address);
        }
    }
    ensure!(
        out.len() <= MAX_REDIRECT_RECIPIENTS,
        t!(
            "manage-redirect-too-many-addresses",
            count = MAX_REDIRECT_RECIPIENTS
        )
    );
    Ok(out)
}

/// The sending address of `a` that `m` was sent to (To or Cc), which
/// the redirect is then from; `None` for the account's own address.
pub fn redirecting_identity<'a>(
    a: &'a Account,
    m: &Mail,
) -> Option<&'a crate::manage::model::Identity> {
    let addressed: Vec<String> = [m.to.as_str(), m.cc()]
        .into_iter()
        .flat_map(crate::manage::categories::addresses_in)
        .collect();
    a.identities.iter().find(|i| {
        let email = i.email.trim().to_lowercase();
        !email.is_empty() && email != a.email.trim().to_lowercase() && addressed.contains(&email)
    })
}

/// How `m` is redirected from `a` (see the module's notes).
pub fn redirect_route(a: &Account, m: &Mail) -> RedirectRoute {
    let identity = redirecting_identity(a, m);
    if let Some(i) = identity.filter(|i| i.smtp.is_some()) {
        return RedirectRoute::Smtp {
            identity: Some(i.id.clone()),
        };
    }
    if !a.api_sending() {
        return RedirectRoute::Smtp {
            identity: identity.map(|i| i.id.clone()),
        };
    }
    if a.provider == Provider::Jmap {
        return RedirectRoute::Jmap;
    }
    RedirectRoute::Attachment
}

/// `raw` ready to be sent on: an mbox "From " line and the `DROPPED`
/// fields left out, everything else byte for byte (lines ending in a bare
/// LF, as some stores keep them, end in CRLF as SMTP needs).
#[cfg(test)]
pub fn for_resending(raw: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(raw.len());
    for_resending_into(raw, &mut out)?;
    Ok(out)
}

/// Whether `raw` has a line ending in a bare LF.
fn bare_lf(raw: &[u8]) -> bool {
    memchr::memchr_iter(b'\n', raw).any(|i| i == 0 || raw[i - 1] != b'\r')
}

/// `for_resending`, appended to `out`, so the message is copied once
/// after the Resent- fields rather than built apart and joined.
fn for_resending_into(raw: &[u8], out: &mut Vec<u8>) -> Result<()> {
    let converted;
    let mut raw = if bare_lf(raw) {
        converted = archive::crlf(raw);
        &converted[..]
    } else {
        raw
    };
    // An mbox separator line isn't part of the message.
    if raw.starts_with(b"From ") {
        let end = memchr::memmem::find(raw, b"\r\n").map_or(raw.len(), |i| i + 2);
        raw = &raw[end..];
    }
    let (head, body) = match memchr::memmem::find(raw, b"\r\n\r\n") {
        Some(i) => (&raw[..i + 2], &raw[i + 2..]),
        // Only header fields: the blank line that ends them is added.
        None if raw.ends_with(b"\r\n") => (raw, &b"\r\n"[..]),
        None => bail!(t!("manage-redirect-not-a-message")),
    };
    ensure!(
        !head.is_empty() && !matches!(head[0], b' ' | b'\t' | b'\r'),
        t!("manage-redirect-not-a-message")
    );
    let start = out.len();
    out.reserve(raw.len());
    let mut keep = true;
    let mut fields = 0usize;
    for line in head.split_inclusive(|&b| b == b'\n') {
        let folded = matches!(line.first(), Some(b' ' | b'\t'));
        if !folded {
            let name = line.iter().position(|&b| b == b':').map(|i| &line[..i]);
            let valid = name.is_some_and(|name| {
                !name.is_empty() && name.iter().all(|&b| (33..=126).contains(&b))
            });
            if !valid {
                out.truncate(start);
                bail!(t!("manage-redirect-not-a-message"));
            }
            let name = name.unwrap_or_default();
            keep = !DROPPED
                .iter()
                .any(|d| name.eq_ignore_ascii_case(d.as_bytes()));
            fields += 1;
        }
        if keep {
            out.extend_from_slice(line);
        }
    }
    if fields == 0 {
        out.truncate(start);
        bail!(t!("manage-redirect-not-a-message"));
    }
    out.extend_from_slice(body);
    Ok(())
}

impl Backend {
    /// Redirects `m` to `to` (a typed list of addresses): sent on as it
    /// is, from its original sender, with Resent- fields saying the
    /// account sent it on (`redirect_route`). No copy is kept in Sent: it
    /// would be the original again, under its own Message-ID. `m` is
    /// marked forwarded once sent.
    pub fn redirect(&self, a: &Account, m: &Mail, to: &str) -> Result<Redirected> {
        ensure!(
            m.account == a.id,
            t!("manage-backend-message-belongs-to-another-account")
        );
        ensure!(
            m.folder != Folder::Drafts,
            t!("manage-redirect-cant-redirect-a-draft")
        );
        // A message too large to keep whole was never downloaded whole.
        ensure!(
            !m.partial && m.size as usize <= large::MAX_DOWNLOAD,
            t!("manage-extras-this-message-is-too-large-to")
        );
        let to = redirect_recipients(to)?;
        let route = redirect_route(a, m);
        if route == RedirectRoute::Attachment {
            self.redirect_as_attachment(a, m, &to)?;
            return Ok(Redirected {
                to,
                attached: true,
                encrypted: false,
            });
        }
        let identity = match &route {
            RedirectRoute::Smtp { identity: Some(id) } => a.identity(id),
            _ => redirecting_identity(a, m),
        };
        let from = identity
            .map(|i| i.email.trim().to_owned())
            .unwrap_or_else(|| a.email.trim().to_owned());
        // To someone a recipient rule requires encrypting mail to, a
        // message that isn't itself encrypted can't go on as it came: it
        // goes attached to a new, encrypted one (`send` enforces the rule).
        if self.rules_require_encryption_to(a, &from, &to) {
            let raw = self.portable(a, m)?;
            if !super::rules_enforcement::encrypted_already(&raw) {
                self.redirect_as_attachment(a, m, &to)?;
                return Ok(Redirected {
                    to,
                    attached: true,
                    encrypted: true,
                });
            }
        }
        // The Resent- fields (checked), then the message, read before the
        // account is locked (reading may lock it) and copied once.
        let mut resent = crate::manage::rule_effects::resent(
            &[],
            &from,
            &to,
            &chrono::Local::now().to_rfc2822(),
            &crate::sync::smtp::new_message_id(&from),
        )?;
        {
            let raw = self.portable(a, m)?;
            ensure!(
                raw.len() <= large::MAX_DOWNLOAD,
                t!("manage-extras-this-message-is-too-large-to")
            );
            for_resending_into(&raw, &mut resent)?;
        }
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            match route {
                RedirectRoute::Jmap => {
                    let options = crate::sync::jmap::SendOptions {
                        require_tls: a.require_tls,
                        keep_no_copy: true,
                        deliver_by: crate::sync::smtp::DeliverBy::of(a),
                        ..Default::default()
                    };
                    self.send_jmap(a, &from, &to, &resent, &options)?;
                }
                RedirectRoute::Smtp { identity: id } => {
                    use crate::sync::smtp::Endpoint;
                    let own = id
                        .as_deref()
                        .and_then(|id| a.identity(id))
                        .and_then(|i| Endpoint::of_identity(i).map(|e| (i, e.routed(&a.id))));
                    let (endpoint, secret) = match own {
                        Some((i, endpoint)) => (endpoint, self.identity_secret(i)?.password),
                        None => {
                            let s = self.credentials(a)?;
                            (
                                Endpoint::of(a),
                                if a.oauth { s.access_token } else { s.password },
                            )
                        }
                    };
                    crate::sync::smtp::deliver_raw(
                        a,
                        &from,
                        &to,
                        &resent,
                        &endpoint,
                        &secret,
                        &self.tls_connector()?,
                    )?;
                }
                RedirectRoute::Attachment => unreachable!("sent as an attachment above"),
            }
        }
        // Sent: marking it is a nicety, done once the lock is free.
        let _ = self.change_many(a, std::slice::from_ref(m), Change::Mark(Mark::Forwarded));
        Ok(Redirected {
            to,
            attached: false,
            encrypted: false,
        })
    }

    /// Sends `m` to `to` as an attachment of a new message (a forward as
    /// attachment), protected as it came, where the service can't
    /// redirect. Marks it forwarded once sent.
    fn redirect_as_attachment(&self, a: &Account, m: &Mail, to: &[String]) -> Result<()> {
        let id = uuid::Uuid::new_v4().to_string();
        let _files = DraftFiles(self.draft_files(&id));
        let attachment = self.forward_as_attachment(a, m, &id)?;
        let protection = self.answering(m).start();
        let mut draft = Draft {
            account: a.id.clone(),
            to: to.join(", "),
            subject: forward_subject(&self.real_subject(m)),
            body: crate::i18n::in_outgoing(|| t!("outgoing-redirect-attached").to_owned()),
            attachments: vec![attachment],
            identity: redirecting_identity(a, m)
                .map(|i| i.id.clone())
                .unwrap_or_default(),
            original: m.id.clone(),
            forwarding: true,
            encrypt: protection.encrypt,
            encrypt_subject: protection.hide_subject,
            id,
            ..Draft::default()
        };
        self.label_forward(&mut draft, m);
        self.send(a, &draft)
    }
}
