//! Sending through Tuta with what its own apps offer beyond sending now
//! (§11.8, §11.10):
//!
//! - Scheduled sending: `send at` files the mail in Tuta's Scheduled folder
//!   and Tuta sends it then, Picacho running or not. Only plans with
//!   scheduled mail have it (`schedules_mail`, the plan's configuration).
//! - Undo: `allow undo` has Tuta hold the mail briefly before delivering
//!   it; `unschedule` with the send job takes it back to Drafts.
//! - Password-protected mail to recipients without Tuta keys: each gets a
//!   mailbox of their own at Tuta, opened with a password given to them
//!   another way. The password typed with the message, else the one kept
//!   with the recipient's contact (where the account uses those).
//! - Opening such a mailbox from its link (`open_external`), for mail sent
//!   that way to one of the person's other addresses.
use super::{Explained, Session, block_on, explain};
use anyhow::{Context, Result, anyhow, ensure};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::external::ExternalRecipient;
use safe_email_bridge::mail::send::{Recipient, SendOptions};
use safe_email_bridge::mail::{MailAddress, MailDetails, MailSetKind};
use safe_email_bridge::mime::canonical_email;
use safe_email_bridge::smtp::{parse, pipeline};
use zeroize::Zeroizing;

/// The shortest password a password-protected message takes.
pub const MIN_PASSWORD: usize = 8;
/// The longest password taken (Argon2id hashes it; this bounds the work).
pub const MAX_PASSWORD: usize = 1024;
/// How long Tuta holds a mail sent with `allow undo` before delivering it,
/// in seconds. Tuta's API doesn't say; its apps offer Undo this long.
pub const UNDO_SECONDS: u32 = 10;
/// The most mails of an outside recipient's mailbox looked through for the
/// one a link was sent about.
const MAX_EXTERNAL_MAILS: usize = 200;
/// Recipients' keys asked for at once while sending.
const KEY_LOOKUPS_AT_ONCE: usize = 8;
/// How much of a message's text is looked through for a link.
const MAX_SCANNED: usize = 512 * 1024;
/// The longest link taken.
const MAX_LINK: usize = 512;
/// Where Tuta's notifications link to, besides the API's own host.
const LINK_HOSTS: [&str; 4] = [
    "app.tuta.com",
    "mail.tutanota.com",
    "app.tutanota.com",
    "tutanota.com",
];

/// How a message goes through Tuta.
#[derive(Clone, Default)]
pub struct SendHow {
    /// Tuta holds it in Scheduled and sends it then (Unix seconds).
    pub send_at: Option<i64>,
    /// Tuta holds it for `UNDO_SECONDS` so it can be taken back.
    pub allow_undo: bool,
    /// For recipients without Tuta keys: the message's own password.
    pub password: Option<Zeroizing<String>>,
    /// For recipients without Tuta keys: the passwords kept with their
    /// contacts at Tuta, where the message has none of its own.
    pub contact_passwords: bool,
}
impl std::fmt::Debug for SendHow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SendHow")
            .field("send_at", &self.send_at)
            .field("allow_undo", &self.allow_undo)
            .field("password", &self.password.is_some())
            .field("contact_passwords", &self.contact_passwords)
            .finish()
    }
}

/// What Tuta made of a send: the mail (in Sent, or in Scheduled), and the
/// job delivering it while it can still be taken back.
#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    pub mail: IdTuple,
    pub send_job: Option<IdTuple>,
}

/// A recipient's password: (the contact's addresses, canonical; password).
pub(crate) type ContactPassword = (Vec<String>, Zeroizing<String>);

/// The outside recipients of a message (those without Tuta keys) with the
/// password each opens it with: the message's own where it has one, else
/// their contact's. `None` when one of them has neither, so it can't go
/// password-protected.
pub(crate) fn external_recipients(
    without_keys: &[String],
    password: Option<&str>,
    contacts: &[ContactPassword],
) -> Option<Vec<ExternalRecipient>> {
    let password = password.filter(|p| !p.is_empty());
    without_keys
        .iter()
        .map(|address| {
            let canonical = canonical_email(address);
            let chosen = password.or_else(|| {
                contacts
                    .iter()
                    .find(|(addresses, _)| addresses.contains(&canonical))
                    .map(|(_, p)| p.as_str())
            })?;
            Some(ExternalRecipient::new(address.clone(), chosen))
        })
        .collect()
}

/// Whether a password is one a message can be protected with.
pub fn password_problem(password: &str) -> Option<String> {
    let count = password.chars().count();
    if count < MIN_PASSWORD {
        Some(t!("sync-tuta-password-too-short", least = MIN_PASSWORD).to_owned())
    } else if count > MAX_PASSWORD {
        Some(t!("sync-tuta-password-too-long").to_owned())
    } else {
        None
    }
}

fn mail_address(r: &Recipient) -> MailAddress {
    MailAddress {
        name: r.name.clone(),
        address: r.address.clone(),
        contact: None,
    }
}

/// Tuta's refusal, said for a send.
fn send_error(e: safe_email_bridge::Error) -> anyhow::Error {
    match e {
        safe_email_bridge::Error::Recipients(who) => anyhow!(t!(
            "sync-tuta-these-addresses-dont-exist",
            addresses = who.join(", ")
        )),
        safe_email_bridge::Error::KeyVerification(who) => anyhow!(t!(
            "sync-tuta-recipient-keys-changed",
            addresses = who.join(", ")
        )),
        e => explain(e),
    }
}

/// Whether Tuta refused a send outright, so the draft made for it was
/// left unsent (rather than the answer being lost on the way).
fn refused(e: &safe_email_bridge::Error) -> bool {
    matches!(
        e,
        safe_email_bridge::Error::Recipients(_) | safe_email_bridge::Error::KeyVerification(_)
    ) || e.status().is_some_and(|s| (400..500).contains(&s))
}

impl Session {
    /// Sends a finished MIME message from one of the account's addresses
    /// (a shared mailbox's sends from that mailbox), as `how` says. Tuta
    /// encrypts it end to end for Tuta users, and for everyone else too
    /// where each has a password (`external_recipients`); otherwise it
    /// leaves Tuta as from Tuta's own apps.
    pub fn send_with(
        &self,
        from: &str,
        recipients: &[String],
        raw: &[u8],
        how: &SendHow,
    ) -> Result<Sent> {
        let mailbox = self
            .mailbox_of(from)
            .with_context(|| t!("sync-tuta-isnt-one-of-this-tuta", from = from))?
            .clone();
        let recipients: Vec<String> = recipients
            .iter()
            .map(|r| r.trim().to_owned())
            .filter(|r| !r.is_empty())
            .collect();
        ensure!(
            !recipients.is_empty(),
            t!("manage-proton-add-at-least-one-recipient")
        );
        ensure!(
            raw.len() as u64 <= safe_email_bridge::config::limits::SMTP_MAX_MESSAGE,
            t!("sync-tuta-message-too-large")
        );
        if let Some(p) = how.password.as_deref()
            && let Some(problem) = password_problem(p)
        {
            return Err(anyhow!(problem));
        }
        let started = std::time::Instant::now();
        ensure!(
            self.ctx.smtp_throttle.lock().unwrap().check(started),
            t!("sync-tuta-too-many-failed-sends")
        );
        let result = block_on(self.send_inner(&mailbox, from, &recipients, raw, how));
        self.ctx
            .smtp_throttle
            .lock()
            .unwrap()
            .record(started, result.is_err());
        result
    }

    async fn send_inner(
        &self,
        mailbox: &safe_email_bridge::gateway::MailboxContext,
        from: &str,
        recipients: &[String],
        raw: &[u8],
        how: &SendHow,
    ) -> Result<Sent> {
        let m = parse::parse_message(raw, false)
            .map_err(|_| anyhow!(t!("sync-tuta-the-message-couldnt-be-read")))?;
        let (mut content, conversation, previous) = pipeline::draft_content(mailbox, &m, from)
            .map_err(|_| anyhow!(t!("sync-tuta-isnt-one-of-this-tuta", from = from)))?;
        // Envelope recipients missing from To and Cc are blind copies.
        let listed: Vec<String> = content
            .to
            .iter()
            .chain(&content.cc)
            .chain(&content.bcc)
            .map(|r| canonical_email(&r.address))
            .collect();
        for r in recipients {
            if !listed.contains(&canonical_email(r)) {
                content.bcc.push(Recipient::new("", r.clone()));
            }
        }
        let client = self.ctx.mail();
        let addresses: Vec<String> = content
            .to
            .iter()
            .chain(&content.cc)
            .chain(&content.bcc)
            .map(|r| r.address.clone())
            .collect();
        // A few at a time: one request each, which a long list would
        // otherwise wait on one after another.
        use futures::StreamExt;
        let found: Vec<_> = futures::stream::iter(addresses.iter())
            .map(|a| client.public_keys(a))
            .buffered(KEY_LOOKUPS_AT_ONCE)
            .collect()
            .await;
        let mut without_keys = Vec::new();
        for (a, keys) in addresses.iter().zip(found) {
            if keys.explained()?.is_none() {
                without_keys.push(a.clone());
            }
        }
        let mut external = Vec::new();
        if !without_keys.is_empty() {
            let own = mailbox.mail_group == self.mailbox.mail_group;
            let typed = how.password.as_deref().map(String::as_str);
            // Tuta doesn't let a shared mailbox send password-protected mail.
            ensure!(
                own || typed.is_none(),
                t!("sync-tuta-no-passwords-from-shared")
            );
            let contacts = if how.contact_passwords && own && typed.is_none() {
                self.contact_passwords().await?
            } else {
                Vec::new()
            };
            if let Some(found) = external_recipients(&without_keys, typed, &contacts) {
                external = found;
            }
        }
        content.confidential = without_keys.is_empty() || !external.is_empty();
        let draft = client
            .create_draft(
                &mailbox.mail_group,
                &content,
                conversation,
                previous.as_deref(),
            )
            .await
            .explained()?;
        let details = MailDetails {
            to: content.to.iter().map(mail_address).collect(),
            cc: content.cc.iter().map(mail_address).collect(),
            bcc: content.bcc.iter().map(mail_address).collect(),
            ..Default::default()
        };
        let options = SendOptions {
            language: self.ctx.settings.language.clone(),
            plaintext: m.mime_type == "text/plain",
            // Tuta's dates are milliseconds.
            send_at: how.send_at.map(|t| t.saturating_mul(1000)),
            allow_undo: how.allow_undo && how.send_at.is_none(),
            external_recipients: external,
        };
        let sent = client.send_draft(&draft, &details, &options).await;
        // Into `Kept`, in memory, which can't fail; `with_tuta` saves it.
        let _ = self.ctx.save_trust();
        match sent {
            Ok(sent) => Ok(Sent {
                mail: sent.sent_mail.unwrap_or(draft),
                send_job: sent.send_job,
            }),
            Err(e) => {
                if let safe_email_bridge::Error::KeyVerification(who) = &e {
                    self.note_key_changes(who);
                }
                // Refused: the draft made for it goes, so Drafts doesn't
                // fill with copies of a message that wasn't sent. An answer
                // lost on the way may have sent it: that one stays.
                if refused(&e) {
                    let _ = client
                        .delete_mails(std::slice::from_ref(&draft), None)
                        .await;
                }
                Err(send_error(e))
            }
        }
    }

    /// Every contact's pre-shared password, with its addresses.
    async fn contact_passwords(&self) -> Result<Vec<ContactPassword>> {
        let contacts = safe_email_bridge::contacts::book::ContactClient::new(&self.ctx.entities)
            .contacts()
            .await
            .explained()?;
        Ok(contacts
            .into_iter()
            .filter_map(|s| {
                let password = s.contact.pre_shared_password.filter(|p| !p.is_empty())?;
                let addresses = s
                    .contact
                    .mail_addresses
                    .iter()
                    .map(|m| canonical_email(&m.value))
                    .collect();
                Some((addresses, Zeroizing::new(password)))
            })
            .collect())
    }

    /// Whether the account's plan has scheduled mail; asked once a session.
    pub fn schedules_mail(&self) -> Result<bool> {
        if let Some(known) = *self.schedules.lock().unwrap() {
            return Ok(known);
        }
        let plan = block_on(
            safe_email_bridge::billing::BillingClient::new(&self.ctx.entities).plan_config(),
        )
        .explained()?;
        *self.schedules.lock().unwrap() = Some(plan.scheduled_mails);
        Ok(plan.scheduled_mails)
    }

    /// Takes back a mail Tuta holds (scheduled, or with its undo job): it
    /// is a draft again, in Drafts.
    pub fn unschedule(&self, mail: &IdTuple, send_job: Option<&IdTuple>) -> Result<()> {
        block_on(self.ctx.mail().unschedule(mail, send_job)).map_err(|e| {
            if matches!(e.status(), Some(404 | 409 | 410 | 412)) {
                anyhow!(t!("sync-tuta-too-late-to-take-back"))
            } else {
                explain(e)
            }
        })
    }

    /// Whether a mail is in Tuta's Scheduled folder now.
    pub fn is_scheduled(&self, mail: &IdTuple) -> Result<bool> {
        let Some(scheduled) = self.mailbox.set_of_kind(MailSetKind::Scheduled) else {
            return Ok(false);
        };
        Ok(self.mails(std::slice::from_ref(mail))?.iter().any(|m| {
            m.sets
                .iter()
                .any(|s| s.element_id == scheduled.id.element_id)
        }))
    }
}

/// A link in a message's text or HTML to a password-protected message
/// sent through Tuta (its outside recipient's mailbox), if it has one.
pub fn external_link(text: &str) -> Option<String> {
    let text = match text.char_indices().nth(MAX_SCANNED) {
        Some((at, _)) => &text[..at],
        None => text,
    };
    let api = super::api_host();
    text.match_indices("https://")
        .filter_map(|(at, _)| {
            let rest = &text[at..];
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')'))
                .unwrap_or(rest.len());
            let link = &rest[..end];
            (link.len() <= MAX_LINK && external_fragment(link, &api).is_some())
                .then(|| link.to_owned())
        })
        .next()
}

/// The mailbox a link names, where it is one of Tuta's.
fn external_fragment(link: &str, api_host: &str) -> Option<safe_email_bridge::auth::ExternalLink> {
    let url = url::Url::parse(link).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    if !LINK_HOSTS.contains(&host.as_str()) && host != api_host {
        return None;
    }
    safe_email_bridge::auth::parse_external_link(url.fragment()?).ok()
}

/// Opens the outside recipient's mailbox a link names with its password
/// and gives the mail in it nearest `near` (Unix seconds: when the link's
/// message came), as MIME. The session is ended before returning; nothing
/// is kept.
pub fn open_external(link: &str, password: &str, near: i64) -> Result<Vec<u8>> {
    ensure!(super::available(), "{}", super::unavailable());
    ensure!(
        !password.is_empty() && password.chars().count() <= MAX_PASSWORD,
        t!("sync-tuta-wrong-external-password")
    );
    let named = external_fragment(link, &super::api_host())
        .with_context(|| t!("sync-tuta-not-a-protected-link"))?;
    let rest = super::rest_client(crate::sync::proxy::Route::ambient())?;
    let pending = block_on(safe_email_bridge::auth::login_external(
        rest,
        &named,
        password,
        &super::client_name(),
        false,
    ))
    .map_err(|e| {
        if matches!(e.status(), Some(401 | 404)) {
            anyhow!(t!("sync-tuta-wrong-external-password"))
        } else {
            explain(e)
        }
    })?;
    if pending.needs_second_factor() {
        super::runtime().spawn(async move {
            let _ = pending.cancel().await;
        });
        return Err(anyhow!(t!("sync-tuta-wrong-external-password")));
    }
    let session = block_on(pending.finish(None)).map_err(|e| match e.status() {
        Some(401 | 404) => anyhow!(t!("sync-tuta-wrong-external-password")),
        // The mailbox's password changed since the link was sent.
        Some(471) => anyhow!(t!("sync-tuta-link-outdated")),
        _ => explain(e),
    })?;
    let session = std::sync::Arc::new(session);
    let read = (|| {
        let opened = Session::install(session.clone(), &super::Saved::default(), "")?;
        let inbox = opened.folder_of_kind(MailSetKind::Inbox)?;
        let (mails, _) = opened.list_all(&inbox, MAX_EXTERNAL_MAILS, None)?;
        let nearest = mails
            .iter()
            .min_by_key(|m| (m.received_ms / 1000).abs_diff(near))
            .with_context(|| t!("sync-tuta-this-message-is-no-longer"))?;
        opened.literal(&nearest.id)
    })();
    // Not persistent: ended now, whatever came of reading it (the session
    // opened over it is gone by now, so this is the last reference).
    if let Ok(session) = std::sync::Arc::try_unwrap(session) {
        let _ = block_on(session.logout(None));
    }
    read
}

#[cfg(test)]
#[path = "sending_tests.rs"]
mod tests;
