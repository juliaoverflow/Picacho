//! What rules do that needs the account's server beyond marks and moves
//! (`manage::rule_effects` decides when): copies into a folder, deleting
//! for good, forwarding, redirecting and automatic replies.
//!
//! Mail a rule sends is marked as sent automatically (RFC 3834 §5's
//! Auto-Submitted), and its draft (files and all) is never kept: it is
//! built, sent and forgotten.
use super::archive::Imported;
use super::*;

/// How much of a message's source is read for its headers.
const HEAD: u64 = 256 * 1024;

/// A rule's draft files, removed however its sending ends.
pub(super) struct DraftFiles(pub(super) std::path::PathBuf);
impl Drop for DraftFiles {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

/// The account's own addresses, lowercase: its own and its other
/// sending addresses.
pub(crate) fn own_addresses(a: &Account) -> Vec<String> {
    std::iter::once(a.email.as_str())
        .chain(a.identities.iter().map(|i| i.email.as_str()))
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty())
        .collect()
}

/// "Fwd: …", unless it says so already.
pub(crate) fn forward_subject(subject: &str) -> String {
    let lower = subject.trim_start().to_lowercase();
    if lower.starts_with("fwd:") || lower.starts_with("fw:") {
        subject.to_owned()
    } else {
        format!("Fwd: {subject}")
    }
}

/// A forward's text: the forwarded message's header lines, in the
/// language of mail Picacho writes, then its text.
pub(crate) fn forward_text(m: &Mail) -> String {
    let date = chrono::DateTime::from_timestamp(m.date, 0)
        .map(|d| crate::i18n::dates::format(&d.with_timezone(&chrono::Local), t!("dates-full")))
        .unwrap_or_default();
    let header = crate::i18n::in_outgoing(|| {
        let mut lines = vec![
            t!("outgoing-forwarded-message").to_owned(),
            t!(
                "outgoing-forward-header",
                name = m.sender.clone(),
                address = m.from.clone(),
                date = date.clone(),
                subject = m.subject.clone(),
                to = m.to.clone(),
            ),
        ];
        if !m.cc().is_empty() {
            lines.push(t!("outgoing-forward-cc", cc = m.cc()));
        }
        lines.join("\n")
    });
    let text = m.body.as_deref().unwrap_or(&m.snippet);
    format!("{header}\n\n{text}")
}

impl Backend {
    /// Puts a copy of each of `mails` in the account's folder `name`; the
    /// messages stay where they are. Gmail's folders are labels: the label
    /// is added. IMAP servers copy (UID COPY); other services are given the
    /// message as imports are.
    pub fn copy_to_folder(&self, a: &Account, mails: &[Mail], name: &str) -> Result<()> {
        ensure!(
            Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        let name = name.trim();
        ensure!(
            !name.is_empty(),
            t!("manage-organize-name-the-folder-or-label")
        );
        let mails: Vec<Mail> = mails
            .iter()
            .filter(|m| {
                m.account == a.id && !(m.folder == Folder::Other && m.remote_folder == name)
            })
            .cloned()
            .collect();
        if mails.is_empty() {
            return Ok(());
        }
        if a.provider == Provider::Gmail {
            return self.change_many(a, &mails, Change::Label(name.to_owned(), true));
        }
        if a.imap() {
            return self.copy_imap(a, &mails, name);
        }
        let target = Mailbox::Remote(name.to_owned());
        let mut failed = None;
        for m in &mails {
            let copied = self.portable(a, m).and_then(|raw| {
                self.import_one(
                    a,
                    &target,
                    &Imported::of_mail(m, archive::into_crlf(raw), false),
                )
            });
            if let Err(e) = copied {
                failed.get_or_insert(e);
            }
        }
        failed.map_or(Ok(()), Err)
    }

    /// UID COPY into `name`, one command per mailbox and chunk.
    fn copy_imap(&self, a: &Account, mails: &[Mail], name: &str) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            // Listed afresh: the folder may have gone since the last sync.
            let names = c.names(true)?;
            ensure!(
                custom_folders(names).iter().any(|f| f.name == name),
                t!(
                    "manage-backend-the-folder-is-no-longer-on",
                    folder = decode_name(name)
                )
            );
            c.require_rights(name, "i", t!("manage-backend-put-messages"))?;
            let target = c.mailbox(name)?;
            let mut groups: Vec<Vec<&Mail>> = Vec::new();
            for m in mails.iter().filter(|m| m.uid > 0) {
                match groups
                    .iter_mut()
                    .find(|g| g[0].remote_folder == m.remote_folder && same_validity(g[0], m))
                {
                    Some(group) => group.push(m),
                    None => groups.push(vec![m]),
                }
            }
            for group in groups {
                let (_, group) = c.all_here(&group)?;
                let uids: Vec<u32> = group.iter().map(|m| m.uid).collect();
                // RFC 9738: no more in one command than the server takes.
                let batch = c.batch(200, true);
                for chunk in uids.chunks(batch) {
                    c.heard(&format!("UID COPY {} {target}", uid_set(chunk)))?;
                }
            }
            Ok(())
        })
    }

    /// Deletes `mails` for good, as a rule asks; Gmail, which deletes only
    /// from Trash and Spam, moves the rest to Trash (emptied after 30 days).
    pub fn delete_by_rule(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        let mails: Vec<Mail> = mails
            .iter()
            .filter(|m| m.account == a.id)
            .cloned()
            .collect();
        if mails.is_empty() {
            return Ok(());
        }
        if a.provider == Provider::Gmail {
            let (gone, elsewhere): (Vec<Mail>, Vec<Mail>) = mails
                .into_iter()
                .partition(|m| matches!(m.folder, Folder::Trash | Folder::Junk));
            self.change_many(a, &elsewhere, Change::Move(Folder::Trash))?;
            return self.delete_forever(a, &gone);
        }
        self.delete_forever(a, &mails)
    }

    /// Forwards `m` to `to` from the account, as Forward would: its text
    /// under the forwarded header lines, its attachments, and protected as
    /// it came (an encrypted message is forwarded encrypted, or not at
    /// all). Marks it forwarded once sent.
    pub fn forward_by_rule(&self, a: &Account, m: &Mail, to: &[String]) -> Result<()> {
        ensure!(
            m.account == a.id,
            t!("manage-backend-message-belongs-to-another-account")
        );
        let read = self.read(a, m)?;
        let protection = self.answering(m).start();
        let id = uuid::Uuid::new_v4().to_string();
        let _files = DraftFiles(self.draft_files(&id));
        let attachments = if read.has_attachments() {
            self.forward_files(a, m, &id)?
        } else {
            Vec::new()
        };
        let mut draft = Draft {
            account: a.id.clone(),
            to: to.join(", "),
            subject: forward_subject(&self.real_subject(m)),
            body: forward_text(&read),
            attachments,
            original: m.id.clone(),
            forwarding: true,
            encrypt: protection.encrypt,
            encrypt_subject: protection.hide_subject,
            auto_submitted: "auto-generated".into(),
            id,
            ..Draft::default()
        };
        self.label_forward(&mut draft, m);
        self.send(a, &draft)
    }

    /// Forwards a message just sent (`sent`, read from `plain`, its source
    /// as sent) to `to`.
    pub fn forward_source_by_rule(
        &self,
        a: &Account,
        sent: &Mail,
        plain: &[u8],
        to: &[String],
    ) -> Result<()> {
        let id = uuid::Uuid::new_v4().to_string();
        let _files = DraftFiles(self.draft_files(&id));
        let attachments = if sent.has_attachments() {
            self.source_files(a, plain, sent, &id)?
        } else {
            Vec::new()
        };
        let mut draft = Draft {
            account: a.id.clone(),
            to: to.join(", "),
            subject: forward_subject(&sent.subject),
            body: forward_text(sent),
            attachments,
            auto_submitted: "auto-generated".into(),
            id,
            ..Draft::default()
        };
        self.label_forward(&mut draft, sent);
        self.send(a, &draft)
    }

    /// Redirects `m` to `to` (`redirect_source`). False when it wasn't
    /// sent: it was redirected by the account before (a loop).
    pub fn redirect_by_rule(&self, a: &Account, m: &Mail, to: &[String]) -> Result<bool> {
        ensure!(
            m.account == a.id,
            t!("manage-backend-message-belongs-to-another-account")
        );
        ensure!(
            m.size as usize <= large::MAX_DOWNLOAD,
            t!("manage-extras-this-message-is-too-large-to")
        );
        let raw = self.portable(a, m)?;
        self.redirect_source(a, &raw, &self.real_subject(m), to)
    }

    /// Sends `raw` on to `to` unchanged, with the Resent- fields in front
    /// (RFC 5322 §3.6.6), through the account's outgoing server, the
    /// envelope naming only `to`. Services that send through an API take
    /// a message's own recipients from it, so there it is forwarded as an
    /// attachment instead. False when it wasn't sent: the account resent
    /// it before (it came back: a loop).
    pub fn redirect_source(
        &self,
        a: &Account,
        raw: &[u8],
        subject: &str,
        to: &[String],
    ) -> Result<bool> {
        ensure!(!to.is_empty(), t!("sync-smtp-add-at-least-one-recipient"));
        let raw = archive::crlf(raw);
        let own = own_addresses(a);
        if crate::manage::rule_effects::resent_by(&raw, &own) {
            return Ok(false);
        }
        // To someone a recipient rule requires encrypting mail to, a
        // message that isn't itself encrypted goes attached to one that is
        // (`send` encrypts it), rather than resent as it came.
        let protect = !super::rules_enforcement::encrypted_already(&raw)
            && self.rules_require_encryption_to(a, &a.email, to);
        if a.api_sending() || protect {
            let id = uuid::Uuid::new_v4().to_string();
            let files = DraftFiles(self.draft_files(&id));
            crate::sys::fs::create_dir_all(&files.0)?;
            let path = files.0.join("message.eml");
            crate::manage::sealed_files::write(&path, &raw)?;
            let draft = Draft {
                account: a.id.clone(),
                to: to.join(", "),
                subject: forward_subject(subject),
                body: crate::i18n::in_outgoing(|| t!("outgoing-rule-attached").to_owned()),
                attachments: vec![path],
                auto_submitted: "auto-generated".into(),
                id,
                ..Draft::default()
            };
            self.send(a, &draft)?;
            return Ok(true);
        }
        let message_id = crate::sync::smtp::new_message_id(&a.email);
        let resent = crate::manage::rule_effects::resent(
            &raw,
            &a.email,
            to,
            &chrono::Local::now().to_rfc2822(),
            &message_id,
        )?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let s = self.credentials(a)?;
        let secret = if a.oauth { s.access_token } else { s.password };
        crate::sync::smtp::deliver_raw(
            a,
            &a.email,
            to,
            &resent,
            &crate::sync::smtp::Endpoint::of(a),
            &secret,
            &self.tls_connector()?,
        )?;
        Ok(true)
    }

    /// Where an automatic reply to `m` would go, if it may have one at all
    /// (`rule_effects::reply_address`): its headers are read, downloading
    /// the message if need be. `None` when they can't be read.
    pub fn auto_reply_address(&self, a: &Account, m: &Mail) -> Result<Option<String>> {
        let head = match self.store.raw_head(&m.id, HEAD)? {
            Some(head) => head,
            None => {
                self.read(a, m)?;
                match self.store.raw_head(&m.id, HEAD)? {
                    Some(head) => head,
                    None => return Ok(None),
                }
            }
        };
        Ok(crate::manage::rule_effects::reply_address(
            &head,
            m,
            &own_addresses(a),
        ))
    }

    /// Answers `m` with `template` (its placeholders filled in), to
    /// `address`, from the address it was sent to where that is one of
    /// the account's.
    pub fn send_auto_reply(
        &self,
        a: &Account,
        m: &Mail,
        address: &str,
        template: &crate::manage::composing::Template,
    ) -> Result<()> {
        use crate::manage::composing::{Placeholders, fill_placeholders};
        let addressed: Vec<String> = [m.to.as_str(), m.cc()]
            .into_iter()
            .flat_map(|list| crate::sync::smtp::recipients(list).unwrap_or_default())
            .map(|(_, email)| email.to_lowercase())
            .collect();
        let identity = a
            .identities
            .iter()
            .find(|i| addressed.contains(&i.email.trim().to_lowercase()));
        let (my_name, my_email) = match identity {
            Some(i) if !i.name.trim().is_empty() => (i.name.trim().to_owned(), i.email.clone()),
            Some(i) => (a.name.clone(), i.email.clone()),
            None => (a.name.clone(), a.email.clone()),
        };
        let now = chrono::Local::now();
        let p = Placeholders {
            name: m.sender.trim().trim_matches('"').to_owned(),
            email: address.to_owned(),
            my_name,
            my_email,
            date: crate::i18n::in_outgoing(|| {
                crate::i18n::dates::format(&now, t!("dates-month-name-day-year"))
            }),
            time: crate::i18n::in_outgoing(|| crate::i18n::dates::format(&now, t!("dates-time"))),
            weekday: crate::i18n::in_outgoing(|| crate::i18n::dates::format(&now, "%A")),
            subject: m.subject.clone(),
        };
        let subject = match fill_placeholders(template.subject.trim(), &p) {
            s if s.trim().is_empty() => {
                let real = self.real_subject(m);
                if real.trim_start().to_lowercase().starts_with("re:") {
                    real
                } else {
                    format!("Re: {real}")
                }
            }
            s => s,
        };
        let draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: a.id.clone(),
            identity: identity.map(|i| i.id.clone()).unwrap_or_default(),
            to: address.to_owned(),
            // One line: the subject can't add headers.
            subject: subject.replace(['\r', '\n'], " "),
            body: fill_placeholders(&template.body, &p),
            reply_id: m.message_id.clone(),
            references: format!("{} {}", m.references(), m.message_id)
                .trim()
                .to_owned(),
            auto_submitted: "auto-replied".into(),
            ..Draft::default()
        };
        self.send(a, &draft)
    }
}
