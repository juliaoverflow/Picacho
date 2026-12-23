//! Drafts written without a window (`picacho draft create`, `draft
//! update`, `automation::drafts`): a new message, or a reply to one,
//! started as the window's Reply and Reply All start it (who it goes from,
//! who it goes to, its subject, threading, encryption, signature and
//! quote, as Settings → Composing has them), then saved in Drafts. Nothing
//! here sends: a draft waits for the person, and its copy reaches the
//! server's Drafts folder at the account's next draft sync
//! (`sync_drafts`), which the process that wrote it asks for.
//!
//! Files a program attaches are copied among the draft's own files
//! (`keep_draft_files`, sealed while the database is encrypted): a program
//! often writes them somewhere temporary, and the draft keeps them for as
//! long as it lasts, whatever becomes of the originals. Each is copied
//! from the file as opened under the rules for programs' paths
//! (`attachment_files::Rules::open_attachable`, with the store's own
//! folders and those the person allowed: `automation::path_rules`), so
//! what was checked is what's copied, and changing the original later
//! changes nothing the draft sends.
//!
//! Drafts written here are plain text: the formatted composer's document
//! is the window's to build, so a program's text is never turned into
//! HTML it didn't write.
// Phones have no command line: only it writes drafts here.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::*;
use crate::manage::composing::{self, ComposeOptions, Signature};
use crate::manage::forwarding;
use std::path::PathBuf;

/// The most of a message's text quoted in a reply written here, in bytes:
/// past it, the quote is cut (at a line where it can be) and says so.
pub const MAX_QUOTE: usize = 512 * 1024;

/// What a program writes in a draft (`Backend::write_draft`).
#[derive(Clone, Debug, Default)]
pub struct DraftText {
    /// Recipients beyond those a reply finds.
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    /// The subject; a reply's "Re: …" when `None`.
    pub subject: Option<String>,
    /// What it says, put where the person's replies are written (above or
    /// below the quote) with the signature.
    pub body: String,
    pub attachments: Vec<PathBuf>,
}

/// The message a draft answers (`Backend::write_draft`).
pub struct Answering<'a> {
    pub mail: &'a Mail,
    /// To everyone it went to, as Reply All.
    pub all: bool,
    /// Its text to quote, where Settings quotes the original and it may be
    /// read (never mail kept only in memory); `None` quotes nothing.
    pub quote: Option<String>,
}

impl Backend {
    /// A new draft from `a`, answering `answering` if given, saying `text`:
    /// built, not saved (the caller saves it). It is never to be sent from
    /// here: no schedule, no Outbox.
    pub fn write_draft(
        &self,
        a: &Account,
        answering: Option<Answering<'_>>,
        text: DraftText,
    ) -> Result<Draft> {
        let options: ComposeOptions = self
            .store
            .preference(composing::PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let services = forwarding::load(&self.store);
        let accounts = self.store.accounts()?;
        let mut draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: a.id.clone(),
            ..Draft::default()
        };
        let mut quote = String::new();
        let reply = answering.is_some();
        if let Some(answer) = answering {
            quote = self.start_reply(&mut draft, a, &answer, &options, &services, &accounts);
        }
        if let Some(subject) = text.subject {
            draft.subject = subject;
        }
        draft.to = with_addresses(&draft.to, &text.to);
        draft.cc = with_addresses(&draft.cc, &text.cc);
        draft.bcc = with_addresses(&draft.bcc, &text.bcc);
        // A mailbox kept to its aliases writes as one of them.
        if draft.send_as.is_empty()
            && draft.identity.is_empty()
            && let Some(alias) = forwarding::default_alias(&services, &accounts, &a.id)
        {
            draft.send_as = alias;
        }
        // An alias is an address of its own: no plus tag goes with it.
        if !draft.send_as.is_empty() {
            draft.plus_tag.clear();
        }
        let signature = sign(&mut draft, a, &options, reply);
        let parts = composing::arrange(
            &options,
            text.body,
            quote,
            !signature.text.is_empty(),
            false,
        );
        draft.body = composing::render_parts(&parts, &signature, options.signature_delimiter);
        // The sender's automatic Cc and Bcc, in their fields to be seen.
        let (cc, bcc) = crate::manage::auto_copies::of_sender(Some(a), &draft);
        crate::manage::auto_copies::apply(&mut draft, cc, bcc);
        draft.attachments = self.keep_draft_files(&draft.id, &text.attachments)?;
        Ok(draft)
    }

    /// Copies `files` (a program's) among draft `id`'s own files, each
    /// under its own name (made distinct among those there), returning
    /// where each is: each opened as the rules for programs' paths allow
    /// (`automation::opened_files`: never a link, hidden, hard-linked, the
    /// system's or Picacho's own, `MAX_ATTACH_TOTAL` together) and copied
    /// from what was opened, at most the size it had. A copy that fails
    /// takes back those made before it.
    pub fn keep_draft_files(&self, id: &str, files: &[PathBuf]) -> Result<Vec<PathBuf>> {
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let rules = crate::manage::automation::path_rules(&self.store);
        let opened =
            crate::manage::automation::opened_files(&rules, files.to_vec()).map_err(|reply| {
                match reply {
                    crate::manage::automation::Reply::Failed { error, detail } => {
                        anyhow::anyhow!("{}: {detail}", error.code())
                    }
                    _ => anyhow::anyhow!("attachments"),
                }
            })?;
        let dir = self.draft_files(id);
        crate::sys::fs::create_dir_all(&dir)?;
        let mut used: std::collections::HashSet<String> = crate::sys::fs::read_dir(&dir)?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_lowercase())
            .collect();
        let mut kept = Vec::with_capacity(opened.len());
        for (file, found) in opened {
            let name = found
                .path
                .file_name()
                .map(|n| opened::safe_file_name(&n.to_string_lossy()))
                .unwrap_or_else(|| opened::safe_file_name(""));
            let target = dir.join(distinct_name(&name, &mut used));
            if let Err(e) = crate::manage::sealed_files::copy_file_into(file, &target, found.size) {
                for made in &kept {
                    let _ = crate::sys::fs::remove_file(made);
                }
                return Err(e.context(t!("manage-headless-drafts-couldnt-attach", name = name)));
            }
            kept.push(target);
        }
        Ok(kept)
    }

    /// Removes those of draft `id`'s own files it doesn't attach (any of
    /// them, when it's gone): after its files were replaced, or a draft
    /// that couldn't be saved.
    pub fn prune_draft_files(&self, id: &str) {
        let dir = self.draft_files(id);
        let attached: Vec<PathBuf> = match self.store.draft(id) {
            Ok(Some(d)) => d.attachments,
            Ok(None) => Vec::new(),
            // Unknown: nothing is removed.
            Err(_) => return,
        };
        let Ok(entries) = crate::sys::fs::read_dir(&dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !attached.iter().any(|a| a == &path) {
                let _ = crate::sys::fs::remove_file(&path);
            }
        }
        // Gone when empty.
        let _ = crate::sys::fs::remove_dir(&dir);
    }

    /// Starts `draft` as the window's Reply (Reply All with
    /// `answer.all`) starts an answer to `answer.mail` from `a`: subject,
    /// the address of yours it was sent to, recipients, threading and
    /// encryption. Returns the quote, as Settings → Composing writes it.
    fn start_reply(
        &self,
        draft: &mut Draft,
        a: &Account,
        answer: &Answering<'_>,
        options: &ComposeOptions,
        services: &[forwarding::ForwardingAccount],
        accounts: &[Account],
    ) -> String {
        let m = answer.mail;
        // RFC 9788 §6.1: the real subject, not a hidden one's "...".
        draft.subject = composing::reply_subject(&self.real_subject(m), false);
        // Marked answered once this is sent.
        draft.original = m.id.clone();
        // RFC 9788 §6.1: as protected as what it answers.
        let start = self.answering(m).start();
        if start.encrypt {
            draft.encrypt = true;
            draft.encrypt_subject = start.hide_subject;
        }
        self.label_answer(draft, m);
        // Answer as the alias the message was sent to.
        let aliases = forwarding::sendable(services);
        if let Some(alias) = composing::alias_addressed(m, &aliases) {
            draft.send_as = alias.email.clone();
        }
        // Sent to one of the account's other addresses: answer as it.
        if draft.send_as.is_empty()
            && let Some(i) = composing::identity_addressed(m, a)
        {
            draft.identity = i.id.clone();
        }
        // Sent to a plus address of yours: answer from it.
        if draft.send_as.is_empty()
            && let Some((identity, tag)) = crate::manage::subaddress::reply_tag(m, a)
        {
            draft.identity = identity;
            draft.plus_tag = tag;
        }
        // A mailbox kept to its aliases answers as the alias that stands
        // for it in the message, and nothing quoted names the mailbox.
        let sent = m.folder == Folder::Sent || m.from.eq_ignore_ascii_case(&a.email);
        let mask = forwarding::requires_alias(services, accounts, &a.id)
            .then(|| {
                sent.then(|| {
                    let routes = forwarding::routes(&self.store);
                    forwarding::sent_as(&m.from, &m.to, m.cc(), services, &routes)
                })
                .flatten()
                .or_else(|| {
                    composing::alias_addressed(m, &aliases).map(|alias| alias.email.clone())
                })
            })
            .flatten();
        if draft.send_as.is_empty()
            && let Some(alias) = &mask
        {
            draft.send_as = alias.clone();
        }
        let masked = |text: &str| match &mask {
            Some(alias) => forwarding::mask_address(text, &a.email, alias).into_owned(),
            None => text.to_owned(),
        };
        let sender = match &mask {
            Some(alias) if sent => {
                forwarding::alias_name(services, alias).unwrap_or_else(|| alias.clone())
            }
            _ => m.sender.to_string(),
        };
        // None of the account's own addresses answer themselves, nor do
        // their plus addresses.
        let mut mine = vec![a.email.as_str(), draft.send_as.as_str()];
        mine.extend(a.identities.iter().map(|i| i.email.as_str()));
        let mut mailboxes = vec![a.email.as_str()];
        mailboxes.extend(a.identities.iter().map(|i| i.email.as_str()));
        let (to, cc) = composing::reply_recipients(m, answer.all, &mine, &mailboxes);
        // Reverse aliases show as the contacts they stand for, as the
        // window shows them (those known here); sending routes them
        // through the alias again.
        let (to, cc) = if mask.is_some() {
            let contacts = forwarding::reverse_contacts(&self.store);
            (
                forwarding::unreverse(&to, &contacts).into_owned(),
                forwarding::unreverse(&cc, &contacts).into_owned(),
            )
        } else {
            (to, cc)
        };
        draft.to = to;
        draft.cc = cc;
        draft.reply_id = m.message_id.clone();
        draft.references = format!("{} {}", m.references(), m.message_id)
            .trim()
            .to_string();
        match answer.quote.as_deref().filter(|_| options.quote_original) {
            Some(text) => quoted(&masked(&bounded_quote(text)), m.date, &sender),
            None => String::new(),
        }
    }
}

/// The signature `draft` (a reply's when `reply`) goes with, kept with it
/// as the window keeps it: the sending address's, its mailbox's, or
/// everyone's; none on replies when Settings says so.
fn sign(draft: &mut Draft, a: &Account, options: &ComposeOptions, reply: bool) -> Signature {
    if reply && !options.signature_on_replies {
        return Signature::default();
    }
    let address = if !draft.send_as.is_empty() {
        draft.send_as.clone()
    } else {
        a.identities
            .iter()
            .find(|i| i.id == draft.identity)
            .map(|i| i.email.clone())
            .unwrap_or_else(|| a.email.clone())
    };
    let signature = options.signature(&draft.account, &address);
    draft.signature_html = signature.html.clone();
    draft.signature = signature.text.clone();
    signature
}

/// `text` within `MAX_QUOTE` bytes: cut at the last line break before it
/// where there is one, and said to be cut.
fn bounded_quote(text: &str) -> std::borrow::Cow<'_, str> {
    if text.len() <= MAX_QUOTE {
        return text.into();
    }
    let mut end = MAX_QUOTE;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let cut = text[..end].rfind('\n').unwrap_or(end);
    format!("{}\n[…]", text[..cut].trim_end()).into()
}

/// `text` quoted under the attribution ("On …, Ana wrote:"), in the
/// language of mail Picacho writes, each line behind `>` (nested quotes
/// kept compact: ">>", not "> >"), as the window quotes.
pub(crate) fn quoted(text: &str, date: i64, sender: &str) -> String {
    let intro = crate::i18n::in_outgoing(|| {
        let when = chrono::DateTime::from_timestamp(date, 0)
            .map(|d| crate::i18n::dates::format(&d.with_timezone(&chrono::Local), t!("dates-full")))
            .unwrap_or_default();
        t!("outgoing-wrote", date = when, name = sender)
    });
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if l.is_empty() || l.starts_with('>') {
                format!(">{l}")
            } else {
                format!("> {l}")
            }
        })
        .collect();
    format!("{intro}\n{}", lines.join("\n"))
}

/// The address list `list` ("a, B <b@x>") with `more` added, each address
/// once (case aside): those already there are left out.
pub(crate) fn with_addresses(list: &str, more: &[String]) -> String {
    let email_of = |entry: &str| {
        crate::sync::smtp::recipients(entry)
            .ok()
            .and_then(|r| r.into_iter().next())
            .map_or_else(|| entry.trim().to_lowercase(), |(_, e)| e.to_lowercase())
    };
    let mut seen: std::collections::HashSet<String> = crate::sync::smtp::recipients(list)
        .unwrap_or_default()
        .into_iter()
        .map(|(_, e)| e.to_lowercase())
        .collect();
    let mut out: Vec<String> = Some(list.trim())
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .into_iter()
        .collect();
    for entry in more.iter().map(|e| e.trim()).filter(|e| !e.is_empty()) {
        if seen.insert(email_of(entry)) {
            out.push(entry.to_owned());
        }
    }
    out.join(", ")
}

#[cfg(test)]
#[path = "headless_drafts_tests.rs"]
mod tests;
