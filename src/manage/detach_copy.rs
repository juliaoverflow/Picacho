//! The copy without attachments, at a service with an API of its own
//! (`detach`): added, read back, and only then put in the original's place,
//! which goes to the account's Trash, never for good.
//!
//! Some services keep the source they're given (JMAP, Gmail, Pinal's
//! zero-access mail). The others make the message anew from its pieces and
//! give back another source, so what each would lose is refused before
//! anything is added (`kept_whole`), and the copy is compared by what it
//! holds (`sync::mime::stored`). One that isn't the same is taken away
//! again.
use super::*;
use crate::sync::mime::{collect_leaves, stored, strip};
use mailparse::{DispositionType, MailHeaderMap as _, ParsedMail};

impl Backend {
    /// `replace_source` through the account's API: the copy's id.
    pub(super) fn replace_through_api(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let m = &if a.ews() {
            self.ews_current(a, m)
        } else {
            m.clone()
        };
        let id = {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.add_copy(a, m, raw)?
        };
        let row = self.rewritten_row(a, m, raw, &id, m.uid)?;
        let stands = self
            .copy_is_kept(a, &row, raw)
            .and_then(|()| self.save_rewritten(&row, raw))
            .and_then(|()| self.mark_copy(a, m, &row));
        if let Err(e) = stands {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let removed = self.delete_api(a, std::slice::from_ref(&row));
            let _ = self.store.commit_changes(std::slice::from_ref(&row), true);
            return Err(e.context(match removed {
                Ok(()) => t!("manage-detach-the-copy-wasnt-kept-whole"),
                Err(_) => t!("manage-detach-the-copy-is-left-beside"),
            }));
        }
        self.change_many(a, std::slice::from_ref(m), Change::Move(Folder::Trash))
            .context(t!("manage-detach-the-copy-without-attachments-was-added"))?;
        Ok(id)
    }

    /// Adds `raw` where `m` is, and gives its row's id: never `m`'s, which
    /// a service that has the message already may answer. Callers hold the
    /// account's lock.
    fn add_copy(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = if a.provider == Provider::Jmap {
            jmap::row_id(a, &self.copy_jmap(a, m, raw)?)
        } else if a.gmail_api() {
            gmail::row_id(a, &self.copy_gmail(a, m, raw)?)
        } else if a.graph() {
            graph::row_id(a, &self.copy_graph(a, m, raw)?)
        } else if a.ews() {
            ews::row_id(a, &self.copy_ews(a, m, raw)?)
        } else if a.zero_access() {
            zero_access::row_id(a, &self.copy_za(a, m, raw)?)
        } else if a.provider == Provider::Proton {
            proton::row_id(a, &self.copy_proton(a, m, raw)?)
        } else if a.tuta() {
            tuta::row_id(a, &self.copy_tuta(a, m, raw)?)
        } else {
            bail!(t!(
                "manage-connection-this-isnt-available-for-accounts",
                service = a.service_label()
            ));
        };
        ensure!(
            id != m.id,
            t!("manage-detach-the-server-kept-the-original-message")
        );
        Ok(id)
    }

    /// Reads the copy `row` back from its service: whether it holds what
    /// `raw` does.
    fn copy_is_kept(&self, a: &Account, row: &Mail, raw: &[u8]) -> Result<()> {
        let missing = || t!("manage-detach-this-message-isnt-from-this-account");
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let there = if a.provider == Provider::Jmap {
            let id = jmap::jmap_id(a, row).with_context(missing)?;
            self.with_jmap(a, |s| s.source(id, MOST))?
        } else if a.gmail_api() {
            let id = gmail::gmail_id(a, row).with_context(missing)?;
            self.with_gmail(a, |s| s.raw(id))?
        } else if a.graph() {
            let id = graph::graph_id(a, row).with_context(missing)?;
            self.with_graph(a, |s| s.raw(id))?
        } else if a.ews() {
            let id = ews::ews_id(a, row).with_context(missing)?;
            self.with_ews(a, |s| s.mime(id))?
        } else if a.provider == Provider::Proton {
            let id = proton::proton_id(a, row).with_context(missing)?;
            self.with_proton(a, |s| s.literal(id))?
        } else if a.tuta() {
            let id = tuta::tuta_id(a, row).with_context(missing)?;
            self.with_tuta(a, |s| s.literal(&id))?
        } else {
            // Pinal's zero-access mail: `copy_za` opens what it stored.
            return Ok(());
        };
        ensure!(stored::same(raw, &there), t!("manage-detach-copy-differs"));
        Ok(())
    }

    /// Puts on the copy `row` the marks and labels of `m` its service
    /// doesn't take with it.
    fn mark_copy(&self, a: &Account, m: &Mail, row: &Mail) -> Result<()> {
        let labels = m
            .labels()
            .iter()
            .map(|l| Change::Label(l.to_string(), true));
        let mut changes: Vec<Change> = Vec::new();
        if a.provider == Provider::Proton || a.graph() || a.ews() {
            // Proton adds mail read and unstarred, Exchange unflagged.
            if a.provider == Provider::Proton && m.unread {
                changes.push(Change::Read(false));
            }
            if !a.graph() && m.starred {
                changes.push(Change::Star(true));
            }
            if m.answered {
                changes.push(Change::Mark(Mark::Answered));
            }
            if m.forwarded {
                changes.push(Change::Mark(Mark::Forwarded));
            }
            changes.extend(labels);
        } else if a.tuta() {
            changes.extend(labels);
        }
        for change in changes {
            self.change_many(a, std::slice::from_ref(row), change)?;
        }
        Ok(())
    }

    fn copy_jmap(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = jmap::jmap_id(a, m)
            .with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?
            .to_owned();
        self.with_jmap(a, |s| {
            let current = s
                .emails(std::slice::from_ref(&id))?
                .into_iter()
                .next()
                .with_context(|| t!("manage-large-message-no-longer-exists-on-the"))?;
            let mut mailboxes: Vec<String> = current
                .mailbox_ids
                .iter()
                .filter(|(_, on)| **on)
                .map(|(mailbox, _)| mailbox.clone())
                .collect();
            if mailboxes.is_empty() {
                let places = self.jmap_places(a, s, false)?;
                mailboxes.push(jmap::mailbox_id(&places, &m.mailbox())?);
            }
            mailboxes.sort();
            let mut keywords: Vec<&str> = current
                .keywords
                .iter()
                .filter(|(_, on)| **on)
                .map(|(k, _)| k.as_str())
                .collect();
            keywords.sort_unstable();
            let mailboxes: Vec<&str> = mailboxes.iter().map(String::as_str).collect();
            added(s.import_received(raw, &mailboxes, &keywords, current.received_at.as_deref())?)
        })
    }

    fn copy_gmail(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        use crate::sync::gmail::label;
        gmail::gmail_id(a, m)
            .with_context(|| t!("manage-detach-this-message-isnt-from-this-account"))?;
        self.with_gmail(a, |s| {
            let labels = s.labels()?;
            // Where it is (Archive and All Mail are no label), its marks,
            // and the person's labels on it.
            let (place, _) = gmail::listing(&labels, &m.mailbox(), 0).unwrap_or_default();
            let mut on: Vec<String> = place.into_iter().filter(|l| l != label::STARRED).collect();
            if m.unread {
                on.push(label::UNREAD.into());
            }
            if m.starred {
                on.push(label::STARRED.into());
            }
            for name in m.labels() {
                let known = labels
                    .iter()
                    .find(|l| !l.system && (l.name.eq_ignore_ascii_case(name) || &l.id == name));
                on.push(
                    known
                        .with_context(|| t!("manage-detach-the-copy-wasnt-kept-whole"))?
                        .id
                        .clone(),
                );
            }
            on.sort();
            on.dedup();
            let on: Vec<&str> = on.iter().map(String::as_str).collect();
            added(s.insert(raw, &on)?)
        })
    }

    fn copy_graph(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        self.with_graph(a, |s| {
            let folders = s.folders()?;
            let folder = match graph::listing(&folders, &m.mailbox())? {
                graph::Listing::Folder(folder) => folder,
                graph::Listing::Everywhere(_) => {
                    bail!(t!("manage-proton-choose-one-of-the-accounts-folders"))
                }
            };
            added(s.import(raw, &folder, !m.unread, m.starred)?)
        })
    }

    fn copy_ews(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        self.with_ews(a, |s| {
            let folder = ews::listing(&s.folders()?, &m.mailbox())?;
            added(s.import(raw, &folder, !m.unread)?)
        })
    }

    fn copy_proton(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        self.with_proton(a, |s| {
            let label = proton::label_for(&s.folders(), &m.mailbox())?;
            added(s.import(raw, &label, m.folder == Folder::Sent)?)
        })
    }

    /// Imported read or unread and answered or forwarded as `m` is. One
    /// Tuta hasn't filed in time isn't waited for, and the original stays.
    fn copy_tuta(
        &self,
        a: &Account,
        m: &Mail,
        raw: &[u8],
    ) -> Result<safe_email_bridge::ids::IdTuple> {
        self.with_tuta(a, |s| {
            let folder = tuta::folder_for(&s.folders(), &m.mailbox())?;
            let reply_type = u64::from(m.answered) | (u64::from(m.forwarded) << 1);
            s.import_as(raw, &folder, m.folder == Folder::Sent, m.unread, reply_type)?
                .with_context(|| t!("manage-detach-tuta-copy-not-filed-yet"))
        })
    }
}

fn added(id: String) -> Result<String> {
    ensure!(
        !id.is_empty(),
        t!("manage-detach-the-server-kept-the-original-message")
    );
    Ok(id)
}

/// `raw` as it's given to `a`'s service. Tuta takes a text that isn't an
/// attachment for the message's own: the notes on files removed are sent
/// it as attachments.
pub(super) fn for_service(a: &Account, raw: Vec<u8>) -> Result<Vec<u8>> {
    if !a.tuta() {
        return Ok(raw);
    }
    const INLINE: &[u8] = b"Content-Disposition: inline;";
    let places: Vec<usize> = {
        let parsed = mailparse::parse_mail(&raw)?;
        let mut leaves = Vec::new();
        collect_leaves(&parsed, &mut leaves);
        leaves
            .iter()
            .filter(|l| strip::is_removed(&l.ctype.mimetype))
            .filter_map(|l| {
                let start = l.raw_bytes.as_ptr() as usize - raw.as_ptr() as usize;
                let end = memchr::memmem::find(l.raw_bytes, b"\r\n\r\n")?;
                memchr::memmem::find(&l.raw_bytes[..end], INLINE).map(|at| start + at)
            })
            .collect()
    };
    let mut out = Vec::with_capacity(raw.len() + 8 * places.len());
    let mut from = 0;
    for at in places {
        out.extend_from_slice(&raw[from..at]);
        out.extend_from_slice(b"Content-Disposition: attachment;");
        from = at + INLINE.len();
    }
    out.extend_from_slice(&raw[from..]);
    Ok(out)
}

/// Refuses a message `a`'s service wouldn't keep whole: what each importer
/// takes, as it's written (`sync::graph`'s `import`; `safe_email_bridge`'s
/// `smtp::parse` and `import` for Tuta).
pub(super) fn kept_whole(a: &Account, raw: &[u8]) -> Result<()> {
    if !a.graph() && !a.tuta() {
        return Ok(());
    }
    let parsed = mailparse::parse_mail(raw)?;
    let kept = if a.graph() {
        graph_keeps_header(&parsed) && graph_keeps_parts(&parsed)
    } else {
        tuta_keeps(&parsed)
    };
    ensure!(kept, lost(a));
    Ok(())
}

/// `kept_whole` by a message's header alone, before it's downloaded.
pub(super) fn header_kept(a: &Account, head: &[u8]) -> bool {
    !a.graph() || mailparse::parse_mail(head).is_ok_and(|p| graph_keeps_header(&p))
}

pub(super) fn lost(a: &Account) -> String {
    t!(
        "manage-detach-service-wouldnt-keep-it-whole",
        service = a.service_label()
    )
    .to_string()
}

/// Graph takes these fields of a message made from its parts, and no
/// others: not the threading of a reply, a list's, or how it was delivered.
/// Mail received from elsewhere always has some of those.
fn graph_keeps_header(message: &ParsedMail<'_>) -> bool {
    let mut seen = std::collections::HashSet::new();
    message.headers.iter().all(|h| {
        let name = h.get_key().to_ascii_lowercase();
        matches!(
            name.as_str(),
            "from"
                | "to"
                | "cc"
                | "bcc"
                | "reply-to"
                | "subject"
                | "date"
                | "message-id"
                | "mime-version"
                | "content-type"
                | "content-transfer-encoding"
        ) && seen.insert(name)
    })
}

/// Of the parts, Graph takes one text (its HTML, else its plain text) and
/// the files and pictures that have a name or a Content-ID.
fn graph_keeps_parts(message: &ParsedMail<'_>) -> bool {
    let kind = message.ctype.mimetype.to_ascii_lowercase();
    // Signed mail goes as MIME, which Graph makes a draft.
    if kind == "multipart/signed" || kind == "multipart/encrypted" || kind.contains("pkcs7") {
        return false;
    }
    let mut leaves = Vec::new();
    collect_leaves(message, &mut leaves);
    let mut texts = 0;
    leaves.iter().all(|leaf| {
        let root = std::ptr::eq(*leaf, message);
        let fields = |h: &mailparse::MailHeader<'_>| {
            let name = h.get_key().to_ascii_lowercase();
            matches!(
                name.as_str(),
                "content-type"
                    | "content-transfer-encoding"
                    | "content-disposition"
                    | "content-id"
                    // Of our own notes, which say the same in words.
                    | "x-mozilla-altered"
            )
        };
        if !root && !leaf.headers.iter().all(fields) {
            return false;
        }
        let known = |allowed: &[&str]| {
            leaf.ctype
                .params
                .keys()
                .all(|k| allowed.contains(&k.to_ascii_lowercase().as_str()))
        };
        if file_name(leaf).is_some()
            || leaf.get_content_disposition().disposition == DispositionType::Attachment
        {
            return known(&["name", "charset"]);
        }
        match leaf.ctype.mimetype.to_ascii_lowercase().as_str() {
            "text/plain" | "text/html" => {
                texts += 1;
                texts == 1 && known(&["charset"])
            }
            _ => leaf.headers.get_first_value("Content-ID").is_some() && known(&["charset"]),
        }
    })
}

/// Tuta takes the whole header, one text (all of the HTML, or all of the
/// plain text) and everything that is an attachment or no text.
fn tuta_keeps(message: &ParsedMail<'_>) -> bool {
    let kind = message.ctype.mimetype.to_ascii_lowercase();
    if kind == "multipart/signed" || kind == "multipart/encrypted" || kind.contains("pkcs7") {
        return false;
    }
    let mut leaves = Vec::new();
    collect_leaves(message, &mut leaves);
    let mut texts = 0;
    leaves.iter().all(|leaf| {
        let mime = leaf.ctype.mimetype.to_ascii_lowercase();
        if strip::is_removed(&mime)
            || !mime.starts_with("text/")
            || mime == "text/calendar"
            || leaf.get_content_disposition().disposition == DispositionType::Attachment
        {
            return true;
        }
        texts += 1;
        texts == 1
            && matches!(mime.as_str(), "text/plain" | "text/html")
            && file_name(leaf).is_none()
    })
}

fn file_name(leaf: &ParsedMail<'_>) -> Option<String> {
    let disposition = leaf.get_content_disposition();
    let name = disposition.params.get("filename");
    name.or_else(|| leaf.ctype.params.get("name")).cloned()
}

#[cfg(test)]
#[path = "detach_copy_tests.rs"]
mod tests;
