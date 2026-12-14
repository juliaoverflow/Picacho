//! `mail_move` for sources reached through their APIs (Gmail's, Microsoft
//! Graph, Exchange Web Services, JMAP, Proton, Tuta and zero-access Pinal
//! Mail): their folders,
//! each folder's message ids, those messages' marks and keys, their
//! sources, and taking them out once copied. Ids are the provider's own;
//! a folder's `remote` is its id there (a Gmail label's, `""` for All
//! Mail; a well-known or distinguished name for Microsoft's standard
//! folders).
use super::*;
use crate::sync::gmail::label as gmail_label;
use protected_email_bridge::api::types::label_id as proton_label;
use safe_email_bridge::mail::MailSetKind;

/// Message ids a folder lists at most.
const MOST: usize = crate::sync::jmap::MAX_LISTED_IDS;
/// Proton's and JMAP's page of ids.
const PAGE: usize = 150;

/// A folder of the source's own, from its path ("Work/Clients"): the
/// inbox's name left off the front, as IMAP's `INBOX.` is.
fn own_folder(remote: String, path: &str, inbox: Option<&str>, tag: bool) -> Option<SourceFolder> {
    let mut parts: Vec<String> = path
        .split('/')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    if parts.len() > 1 && inbox.is_some_and(|i| parts[0].eq_ignore_ascii_case(i)) {
        parts.remove(0);
    }
    (!parts.is_empty()).then_some(SourceFolder {
        remote,
        path: parts,
        standard: None,
        catch_all: false,
        tag,
    })
}

fn standard_folder(remote: &str, folder: Folder, catch_all: bool) -> SourceFolder {
    SourceFolder {
        remote: remote.to_owned(),
        path: vec![folder.label().to_owned()],
        standard: Some(folder),
        catch_all,
        tag: false,
    }
}

/// The standard folders a Microsoft folder's well-known (Graph) or
/// distinguished (EWS) name stands for; Drafts and Outbox aren't moved.
fn microsoft_standard(name: &str) -> Option<Folder> {
    Some(match name {
        "inbox" => Folder::Inbox,
        "sentitems" => Folder::Sent,
        "archive" => Folder::Archive,
        "junkemail" => Folder::Junk,
        "deleteditems" => Folder::Trash,
        _ => return None,
    })
}

/// A Proton account's folders a move offers: Proton's own, then the
/// person's folders and labels (labels as `tag`s).
fn proton_folders(folders: &[crate::sync::proton::Folder]) -> Vec<SourceFolder> {
    let mut out: Vec<SourceFolder> = [
        (proton_label::INBOX, Folder::Inbox),
        (proton_label::SENT, Folder::Sent),
        (proton_label::ARCHIVE, Folder::Archive),
        (proton_label::SPAM, Folder::Junk),
        (proton_label::TRASH, Folder::Trash),
    ]
    .into_iter()
    .map(|(id, folder)| standard_folder(id, folder, false))
    .collect();
    // Proton's Snoozed and Scheduled are its own: their mail moves from
    // where it belongs.
    for f in folders.iter().filter(|f| !f.proton_place()) {
        out.extend(own_folder(f.id.clone(), &f.path, None, !f.exclusive));
    }
    out
}

/// A Tuta mailbox's folders a move offers: Tuta's own it has, then the
/// person's folders and labels (labels as `tag`s).
fn tuta_folders(folders: &[crate::sync::tuta::Folder]) -> Vec<SourceFolder> {
    let mut out = Vec::new();
    for (kind, folder) in [
        (MailSetKind::Inbox, Folder::Inbox),
        (MailSetKind::Sent, Folder::Sent),
        (MailSetKind::Archive, Folder::Archive),
        (MailSetKind::Spam, Folder::Junk),
        (MailSetKind::Trash, Folder::Trash),
    ] {
        if let Some(f) = folders.iter().find(|f| f.kind == Some(kind)) {
            out.push(standard_folder(
                &crate::sync::tuta::mail_key(&f.id),
                folder,
                false,
            ));
        }
    }
    // A shared mailbox is others' mail too: not moved with the account's.
    for f in folders.iter().filter(|f| f.shared.is_none()) {
        let tag = match f.kind {
            Some(MailSetKind::Custom) => false,
            Some(MailSetKind::Label) => true,
            _ => continue,
        };
        out.extend(own_folder(
            crate::sync::tuta::mail_key(&f.id),
            &f.path,
            None,
            tag,
        ));
    }
    out
}

fn jmap_keyword(email: &crate::sync::jmap::Email, k: &str) -> bool {
    email.keywords.get(k).copied().unwrap_or(false)
}

impl Backend {
    /// The folders a move out of an API account can take, standard first.
    pub(super) fn api_folders(&self, a: &Account) -> Result<Vec<SourceFolder>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut out: Vec<SourceFolder> = Vec::new();
        if a.zero_access() {
            let boxes = self.za_session(a)?.boxes()?;
            for folder in [
                Folder::Inbox,
                Folder::Sent,
                Folder::Archive,
                Folder::Junk,
                Folder::Trash,
            ] {
                let mailbox = Mailbox::Standard(folder);
                if let Some(mb) = super::zero_access::mailbox_for(&boxes, &mailbox) {
                    out.push(standard_folder(&mb.id, folder, false));
                }
            }
            for r in super::zero_access::remote_folders(&boxes) {
                if let Some(mb) = boxes.iter().find(|b| b.name == r.name) {
                    out.extend(own_folder(mb.id.clone(), &r.name, None, false));
                }
            }
        } else if a.gmail_api() {
            let labels = self.with_gmail(a, |s| s.reload_labels())?;
            for (id, folder, catch_all) in [
                (gmail_label::INBOX, Folder::Inbox, false),
                (gmail_label::SENT, Folder::Sent, false),
                ("", Folder::Archive, true),
                (gmail_label::SPAM, Folder::Junk, false),
                (gmail_label::TRASH, Folder::Trash, true),
            ] {
                out.push(standard_folder(id, folder, catch_all));
            }
            for l in labels.iter().filter(|l| !l.system) {
                out.extend(own_folder(l.id.clone(), &l.name, None, false));
            }
        } else if a.graph() {
            let folders = self.with_graph(a, |s| s.reload_folders())?;
            let inbox = folders
                .iter()
                .find(|f| f.well_known.as_deref() == Some("inbox"))
                .map(|f| f.name.clone());
            for f in &folders {
                if let Some(folder) = f.well_known.as_deref().and_then(microsoft_standard) {
                    out.push(standard_folder(&f.id, folder, false));
                }
            }
            out.sort_by_key(|f| f.standard.map(|s| s as u8));
            for r in super::graph::remote_folders(&folders) {
                if let Some(f) = folders.iter().find(|f| f.path == r.name) {
                    out.extend(own_folder(f.id.clone(), &r.name, inbox.as_deref(), false));
                }
            }
        } else if a.ews() {
            let folders = self.with_ews(a, |s| s.reload_folders())?;
            let inbox = folders
                .iter()
                .find(|f| f.distinguished.as_deref() == Some("inbox"))
                .map(|f| f.name.clone());
            for f in &folders {
                if let Some(folder) = f.distinguished.as_deref().and_then(microsoft_standard) {
                    out.push(standard_folder(&f.id, folder, false));
                }
            }
            out.sort_by_key(|f| f.standard.map(|s| s as u8));
            for r in super::ews::remote_folders(&folders) {
                if let Some(f) = folders.iter().find(|f| f.path == r.name) {
                    out.extend(own_folder(f.id.clone(), &r.name, inbox.as_deref(), false));
                }
            }
        } else if a.provider == Provider::Jmap {
            let places = self.with_jmap(a, |s| self.jmap_places(a, s, true))?;
            let inbox = places
                .iter()
                .find(|p| p.folder == Some(Folder::Inbox))
                .map(|p| p.path.clone());
            for p in &places {
                match p.folder {
                    Some(Folder::Drafts) => {}
                    Some(folder) => out.push(standard_folder(&p.id, folder, false)),
                    None => {}
                }
            }
            out.sort_by_key(|f| f.standard.map(|s| s as u8));
            for p in places
                .iter()
                .filter(|p| p.folder.is_none() && !p.collection)
            {
                out.extend(own_folder(p.id.clone(), &p.path, inbox.as_deref(), false));
            }
        } else if a.provider == Provider::Proton {
            let folders = self.with_proton(a, |s| {
                s.reload_folders()?;
                Ok(s.folders())
            })?;
            out = proton_folders(&folders);
        } else if a.tuta() {
            let folders = self.with_tuta(a, |s| {
                s.reload_folders()?;
                Ok(s.folders())
            })?;
            out = tuta_folders(&folders);
        } else {
            bail!(t!("manage-mail-move-source-unsupported"));
        }
        Ok(out)
    }

    /// The ids of every message in `folder`, oldest first where the
    /// server says; and those already described by the listing (zero-access
    /// Pinal Mail's, whose listing is all there is).
    pub(super) fn api_ids(
        &self,
        a: &Account,
        folder: &SourceFolder,
    ) -> Result<(Vec<String>, HashMap<String, Listed>)> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let remote = folder.remote.as_str();
        let mut prelisted = HashMap::new();
        let mut ids: Vec<String> = if a.zero_access() {
            let s = self.za_session(a)?;
            let mb = s
                .boxes()?
                .into_iter()
                .find(|b| b.id == remote)
                .with_context(|| {
                    t!(
                        "manage-proton-the-folder-no-longer-exists-at",
                        name = folder.label()
                    )
                })?;
            let mut out = Vec::new();
            self.za_each_page(&s, &mb, |page| {
                for l in page {
                    // Not sealed yet (just arrived): left for a later run.
                    let Some(index) = self.za_index(&s, l)? else {
                        continue;
                    };
                    let flags = crate::sync::za::index::Flags(l.flags.clone());
                    prelisted.insert(
                        l.id.clone(),
                        Listed {
                            id: l.id.clone(),
                            key: index.meta().msgid.as_deref().and_then(message_id_key),
                            marks: ServerMarks {
                                read: flags.has("\\Seen"),
                                answered: flags.has("\\Answered"),
                                flagged: flags.has("\\Flagged"),
                            },
                            at: Some(l.received()).filter(|t| *t > 0),
                            size: u64::try_from(l.size).ok(),
                            draft: flags.has("\\Draft"),
                            shared: false,
                            blob: Some(l.blob_id.clone()),
                        },
                    );
                    out.push(l.id.clone());
                }
                Ok(())
            })?;
            out
        } else if a.gmail_api() {
            let label = (!remote.is_empty()).then_some(remote);
            self.with_gmail(a, |s| s.list_all(label, "", MOST))?
        } else if a.graph() {
            self.with_graph(a, |s| s.ids_newest_first(remote, MOST))?
        } else if a.ews() {
            self.with_ews(a, |s| s.ids_in(remote, false, MOST))?
        } else if a.provider == Provider::Jmap {
            self.with_jmap(a, |s| {
                let filter = serde_json::json!({ "inMailbox": remote });
                let mut out = Vec::new();
                while out.len() < MOST {
                    let page = s.query_ids_after(
                        &filter,
                        out.last().map(String::as_str),
                        out.len(),
                        PAGE,
                    )?;
                    let last = page.len() < PAGE;
                    out.extend(page);
                    if last {
                        break;
                    }
                }
                Ok(out)
            })?
        } else if a.provider == Provider::Proton {
            self.with_proton(a, |s| {
                let mut out = Vec::new();
                for page in 0..MOST / PAGE {
                    let listed = s.list(remote, page, PAGE)?;
                    let last = listed.len() < PAGE;
                    out.extend(listed.into_iter().map(|m| m.id));
                    if last {
                        break;
                    }
                }
                Ok(out)
            })?
        } else if a.tuta() {
            let id = crate::sync::tuta::parse_key(remote)
                .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?;
            self.with_tuta(a, |s| {
                let (mails, _) = s.list_all(&id, MOST, None)?;
                Ok(mails
                    .iter()
                    .map(|m| crate::sync::tuta::mail_key(&m.id))
                    .collect())
            })?
        } else {
            bail!(t!("manage-mail-move-source-unsupported"));
        };
        // Listed newest first: copied oldest first, as they arrived.
        ids.reverse();
        let mut seen = HashSet::new();
        ids.retain(|id| seen.insert(id.clone()));
        Ok((ids, prelisted))
    }

    /// What `ids` of `folder` are, in their order; those gone are left out.
    pub(super) fn api_listed(
        &self,
        a: &Account,
        folder: &SourceFolder,
        ids: &[String],
    ) -> Result<Vec<Listed>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let positive = |t: i64| (t > 0).then_some(t);
        let mut listed: Vec<Listed> = if a.gmail_api() {
            self.with_gmail(a, |s| s.metadata(ids))?
                .into_iter()
                .map(|m| Listed {
                    key: key_of(&m.header_block()),
                    marks: ServerMarks {
                        read: !m.has(gmail_label::UNREAD),
                        answered: false,
                        flagged: m.has(gmail_label::STARRED),
                    },
                    at: positive(m.received),
                    size: Some(m.size),
                    draft: m.has(gmail_label::DRAFT),
                    shared: false,
                    blob: None,
                    id: m.id,
                })
                .collect()
        } else if a.graph() {
            self.with_graph(a, |s| s.messages(ids))?
                .into_iter()
                .map(|m| Listed {
                    key: message_id_key(&m.message_id),
                    marks: ServerMarks {
                        read: m.read,
                        answered: matches!(m.last_verb, Some(102 | 103)),
                        flagged: m.flagged,
                    },
                    at: positive(m.received),
                    size: (m.size > 0).then_some(m.size),
                    draft: m.draft,
                    shared: false,
                    blob: None,
                    id: m.id,
                })
                .collect()
        } else if a.ews() {
            self.with_ews(a, |s| s.messages(ids))?
                .into_iter()
                .map(|m| Listed {
                    key: message_id_key(&m.message_id),
                    marks: ServerMarks {
                        read: m.read,
                        answered: matches!(m.last_verb, Some(102 | 103)),
                        flagged: m.flagged,
                    },
                    at: positive(m.received),
                    size: (m.size > 0).then_some(m.size),
                    draft: false,
                    shared: false,
                    blob: None,
                    id: m.id,
                })
                .collect()
        } else if a.provider == Provider::Jmap {
            self.with_jmap(a, |s| s.emails(ids))?
                .into_iter()
                .map(|e| Listed {
                    key: e
                        .message_id
                        .as_ref()
                        .and_then(|l| l.first())
                        .and_then(|m| message_id_key(m)),
                    marks: ServerMarks {
                        read: jmap_keyword(&e, "$seen"),
                        answered: jmap_keyword(&e, "$answered"),
                        flagged: jmap_keyword(&e, "$flagged"),
                    },
                    at: e
                        .received_at
                        .as_deref()
                        .and_then(crate::sync::jmap::timestamp),
                    size: Some(e.size),
                    draft: jmap_keyword(&e, "$draft"),
                    shared: e
                        .mailbox_ids
                        .iter()
                        .any(|(m, on)| *on && m != &folder.remote),
                    blob: None,
                    id: e.id,
                })
                .collect()
        } else if a.provider == Provider::Proton {
            self.with_proton(a, |s| s.metadata(ids))?
                .into_iter()
                .map(|m| Listed {
                    key: message_id_key(&m.external_id),
                    marks: ServerMarks {
                        read: !m.unread,
                        answered: m.is_replied || m.is_replied_all,
                        flagged: m.is_starred(),
                    },
                    at: positive(m.time),
                    size: u64::try_from(m.size).ok(),
                    draft: m
                        .label_ids
                        .iter()
                        .any(|l| l == proton_label::DRAFTS || l == proton_label::ALL_DRAFTS),
                    shared: false,
                    blob: None,
                    id: m.id,
                })
                .collect()
        } else if a.tuta() {
            let keys: Vec<_> = ids
                .iter()
                .filter_map(|id| crate::sync::tuta::parse_key(id))
                .collect();
            self.with_tuta(a, |s| s.mails(&keys))?
                .into_iter()
                .map(|m| Listed {
                    id: crate::sync::tuta::mail_key(&m.id),
                    // Tuta lists no headers: told apart by its source.
                    key: None,
                    marks: ServerMarks {
                        read: !m.unread,
                        answered: m.reply_type & 1 != 0,
                        flagged: false,
                    },
                    at: positive(m.received_ms / 1000),
                    size: None,
                    draft: false,
                    shared: false,
                    blob: None,
                })
                .collect()
        } else {
            bail!(t!("manage-mail-move-source-unsupported"));
        };
        let order: HashMap<&str, usize> = ids
            .iter()
            .enumerate()
            .map(|(n, id)| (id.as_str(), n))
            .collect();
        listed.retain(|l| order.contains_key(l.id.as_str()));
        listed.sort_by_key(|l| order[l.id.as_str()]);
        Ok(listed)
    }

    /// The sources of `wanted`, by id; those that can't be read are left
    /// out (and counted as left out).
    pub(super) fn api_sources(
        &self,
        a: &Account,
        wanted: &[&Listed],
    ) -> Result<HashMap<String, Vec<u8>>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let ids: Vec<String> = wanted.iter().map(|l| l.id.clone()).collect();
        let mut out = HashMap::new();
        if a.zero_access() {
            let s = self.za_session(a)?;
            for l in wanted {
                let Some(blob) = l
                    .blob
                    .as_deref()
                    .filter(|b| crate::sync::za::api::valid_blob_id(b))
                else {
                    continue;
                };
                let sealed = match s.api.blob(&l.id) {
                    Ok(sealed) => sealed,
                    Err(e)
                        if crate::sync::transport::throttled(&e)
                            || crate::sync::retry::later(&e) =>
                    {
                        return Err(e);
                    }
                    Err(_) => continue,
                };
                if let Ok(raw) = self.za_open_message(&s, blob, &sealed) {
                    out.insert(l.id.clone(), raw);
                }
            }
        } else if a.ews() {
            for (id, raw) in self.with_ews(a, |s| s.mimes(&ids))? {
                out.insert(id, raw);
            }
        } else if a.provider == Provider::Proton {
            let read = self.with_proton(a, |s| Ok(s.literals(&ids)))?;
            for (id, raw) in ids.into_iter().zip(read) {
                if let Ok(raw) = raw {
                    out.insert(id, raw);
                }
            }
        } else if a.tuta() {
            let keys: Vec<_> = ids
                .iter()
                .filter_map(|id| crate::sync::tuta::parse_key(id))
                .collect();
            let read = self.with_tuta(a, |s| Ok(s.literals(&keys)))?;
            for (key, raw) in keys.iter().zip(read) {
                if let Ok(raw) = raw {
                    out.insert(crate::sync::tuta::mail_key(key), raw);
                }
            }
        } else {
            for id in ids {
                let raw = if a.gmail_api() {
                    self.with_gmail(a, |s| s.raw(&id))
                } else if a.graph() {
                    self.with_graph(a, |s| s.raw(&id))
                } else if a.provider == Provider::Jmap {
                    self.with_jmap(a, |s| s.source(&id, MAX_IMPORT))
                } else {
                    bail!(t!("manage-mail-move-source-unsupported"));
                };
                match raw {
                    Ok(raw) => {
                        out.insert(id, raw);
                    }
                    // Waited for and asked again by the caller.
                    Err(e)
                        if crate::sync::transport::throttled(&e)
                            || crate::sync::retry::later(&e) =>
                    {
                        return Err(e);
                    }
                    Err(_) => {}
                }
            }
        }
        let bytes: usize = out.values().map(Vec::len).sum();
        self.note_traffic(a, bytes);
        Ok(out)
    }

    /// Takes `gone` out of `folder` once copied: Gmail's labels come off
    /// (All Mail's go to Trash; Sent's stay until All Mail's turn), JMAP's
    /// messages in other mailboxes too leave this one only, labels
    /// (Proton's, Tuta's) are left as they are, and the rest is deleted.
    pub(super) fn api_remove(
        &self,
        a: &Account,
        folder: &SourceFolder,
        gone: &[&Listed],
    ) -> Result<()> {
        if folder.tag || gone.is_empty() {
            return Ok(());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let ids: Vec<String> = gone.iter().map(|l| l.id.clone()).collect();
        let remote = folder.remote.as_str();
        if a.zero_access() {
            let s = self.za_session(a)?;
            for id in &ids {
                s.api.delete(id)?;
            }
            return Ok(());
        }
        if a.gmail_api() {
            return self.with_gmail(a, |s| match remote {
                "" => s.modify(&ids, &[gmail_label::TRASH], &[]),
                gmail_label::SENT => Ok(()),
                gmail_label::SPAM | gmail_label::TRASH => s.delete(&ids),
                label => s.modify(&ids, &[], &[label]),
            });
        }
        if a.graph() {
            return self.with_graph(a, |s| s.delete(&ids));
        }
        if a.ews() {
            return self.with_ews(a, |s| s.delete(&ids));
        }
        if a.provider == Provider::Jmap {
            return self.with_jmap(a, |s| {
                let (shared, alone): (Vec<&&Listed>, Vec<&&Listed>) =
                    gone.iter().partition(|l| l.shared);
                if !shared.is_empty() {
                    let mut patches = serde_json::Map::new();
                    for l in shared {
                        let mut patch = serde_json::Map::new();
                        patch.insert(format!("mailboxIds/{remote}"), serde_json::Value::Null);
                        patches.insert(l.id.clone(), serde_json::Value::Object(patch));
                    }
                    s.update(patches)?;
                }
                let alone: Vec<String> = alone.iter().map(|l| l.id.clone()).collect();
                if alone.is_empty() {
                    Ok(())
                } else {
                    s.destroy(&alone)
                }
            });
        }
        if a.provider == Provider::Proton {
            return self.with_proton(a, |s| s.delete(&ids));
        }
        if a.tuta() {
            let keys: Vec<_> = ids
                .iter()
                .filter_map(|id| crate::sync::tuta::parse_key(id))
                .collect();
            return self.with_tuta(a, |s| s.delete(&keys));
        }
        bail!(t!("manage-mail-move-source-unsupported"))
    }

    /// An API destination's own folders as its server lists them now;
    /// `None` for an account this doesn't know. Callers hold the lock.
    pub(super) fn api_destination_folders(
        &self,
        to: &Account,
    ) -> Result<Option<Vec<RemoteFolder>>> {
        Ok(Some(if to.zero_access() {
            super::zero_access::remote_folders(&self.za_session(to)?.boxes()?)
        } else if to.gmail_api() {
            self.with_gmail(to, |s| {
                Ok(super::gmail::remote_folders(&s.reload_labels()?))
            })?
        } else if to.graph() {
            self.with_graph(to, |s| {
                Ok(super::graph::remote_folders(&s.reload_folders()?))
            })?
        } else if to.ews() {
            self.with_ews(to, |s| Ok(super::ews::remote_folders(&s.reload_folders()?)))?
        } else if to.provider == Provider::Jmap && !to.zero_access() {
            self.with_jmap(to, |s| {
                Ok(super::jmap::remote_folders(&self.jmap_places(to, s, true)?))
            })?
        } else if to.provider == Provider::Proton {
            self.with_proton(to, |s| {
                s.reload_folders()?;
                Ok(super::proton::remote_folders(&s.folders()))
            })?
        } else if to.tuta() {
            self.with_tuta(to, |s| {
                s.reload_folders()?;
                Ok(super::tuta::remote_folders(&s.folders()))
            })?
        } else {
            return Ok(None);
        }))
    }

    /// The keys of what an API destination keeps in `mailbox`, asked of
    /// its server; `None` where it can't be (Tuta lists no Message-IDs).
    pub(super) fn api_keys_in(
        &self,
        to: &Account,
        mailbox: &Mailbox,
    ) -> Result<Option<HashSet<String>>> {
        let ids: Vec<String> = if to.zero_access() {
            let s = self.za_session(to)?;
            let boxes = s.boxes()?;
            let Some(mb) = super::zero_access::mailbox_for(&boxes, mailbox).cloned() else {
                return Ok(Some(HashSet::new()));
            };
            let mut out = Vec::new();
            self.za_each_page(&s, &mb, |page| {
                for l in page {
                    if let Some(id) = self.za_index(&s, l)?.and_then(|i| i.meta().msgid) {
                        out.push(id);
                    }
                }
                Ok(())
            })?;
            out
        } else if to.gmail_api() {
            return self
                .with_gmail(to, |s| {
                    let labels = s.labels()?;
                    let (label, query) = super::gmail::listing(&labels, mailbox, 0)?;
                    let ids = s.list_all(label.as_deref(), &query, MOST)?;
                    let mut keys = HashSet::new();
                    for chunk in ids.chunks(LISTING) {
                        keys.extend(
                            s.metadata(chunk)?
                                .iter()
                                .filter_map(|m| key_of(&m.header_block())),
                        );
                    }
                    Ok(keys)
                })
                .map(Some);
        } else if to.graph() {
            self.with_graph(to, |s| {
                let folders = s.folders()?;
                match super::graph::listing(&folders, mailbox)? {
                    super::graph::Listing::Folder(id) => s.message_ids_in(&id, MOST),
                    super::graph::Listing::Everywhere(_) => Ok(Vec::new()),
                }
            })?
        } else if to.ews() {
            self.with_ews(to, |s| {
                let folders = s.folders()?;
                let id = super::ews::listing(&folders, mailbox)?;
                s.message_ids_in(&id, MOST)
            })?
        } else if to.provider == Provider::Proton {
            self.with_proton(to, |s| {
                let label = super::proton::label_for(&s.folders(), mailbox)?;
                let mut out = Vec::new();
                for page in 0..MOST / PAGE {
                    let listed = s.list(&label, page, PAGE)?;
                    let last = listed.len() < PAGE;
                    out.extend(listed.into_iter().map(|m| m.external_id));
                    if last {
                        break;
                    }
                }
                Ok(out)
            })?
        } else {
            return Ok(None);
        };
        Ok(Some(ids.iter().filter_map(|m| message_id_key(m)).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proton_and_tuta_labels_are_offered_as_tags() {
        let proton = proton_folders(&[
            crate::sync::proton::Folder {
                id: "f1".into(),
                path: "Work/Clients".into(),
                depth: 1,
                exclusive: true,
            },
            crate::sync::proton::Folder {
                id: "l1".into(),
                path: "Taxes".into(),
                depth: 0,
                exclusive: false,
            },
        ]);
        let shown: Vec<(&str, Vec<&str>, bool)> = proton
            .iter()
            .skip(5)
            .map(|f| {
                (
                    f.remote.as_str(),
                    f.path.iter().map(String::as_str).collect(),
                    f.tag,
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("f1", vec!["Work", "Clients"], false),
                ("l1", vec!["Taxes"], true)
            ]
        );
        assert_eq!(proton[0].remote, proton_label::INBOX);

        let folder = |list: &str, kind, path: &str| crate::sync::tuta::Folder {
            id: safe_email_bridge::ids::IdTuple::new(list, "e"),
            path: path.into(),
            depth: 0,
            kind: Some(kind),
            entries: String::new(),
            shared: None,
            system: false,
        };
        let tuta = tuta_folders(&[
            folder("in", MailSetKind::Inbox, ""),
            folder("dr", MailSetKind::Drafts, ""),
            folder("cu", MailSetKind::Custom, "Receipts"),
            folder("la", MailSetKind::Label, "Family"),
        ]);
        let shown: Vec<(String, bool, Option<Folder>)> = tuta
            .iter()
            .map(|f| (f.label(), f.tag, f.standard))
            .collect();
        assert_eq!(
            shown,
            [
                (Folder::Inbox.label().to_owned(), false, Some(Folder::Inbox)),
                ("Receipts".to_owned(), false, None),
                ("Family".to_owned(), true, None),
            ]
        );
        assert_eq!(tuta[0].remote, "in/e");
    }
}
