//! Tuta Mail: what the account operations do when an account talks to
//! Tuta's API (`sync/tuta.rs`) instead of IMAP/SMTP.
//!
//! A Tuta mail keeps its id wherever it goes, so it is one row here
//! (`{account}:tuta:{list}/{element}`), in the mailbox its folder says, with
//! Tuta's labels as the row's labels. Moving a mail moves it at Tuta and
//! changes its row. Tuta has no starred state: stars stay on this computer.
//!
//! Opened mails are decrypted on this computer and cached as standard MIME,
//! so search, attachments and offline reading work as for other accounts.
//! Drafts sync with Tuta's Drafts as Proton's do; a mail's thread is its
//! Tuta conversation (`tuta:{conversation list}`).
use super::*;
use crate::sync::tuta::{self, Session};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::mail::{Mail as TutaMail, MailSetKind};

/// A Tuta sign-in between its steps.
pub(super) struct TutaLogin {
    account: Account,
    taken: Vec<String>,
    login: tuta::Login,
}

/// The most messages of one mailbox a server search goes through.
const SEARCH_MOST: usize = 20_000;

pub(super) fn tuta_id(a: &Account, m: &Mail) -> Option<IdTuple> {
    tuta::parse_key(m.id.strip_prefix(&a.id)?.strip_prefix(":tuta:")?)
}
pub(super) fn row_id(a: &Account, id: &IdTuple) -> String {
    format!("{}:tuta:{}", a.id, tuta::mail_key(id))
}
/// A Tuta draft, as a `RemoteDraft` (which IMAP fills with its mailbox,
/// UIDVALIDITY and UID): `tuta:` and the draft's id.
fn tuta_remote(id: &IdTuple) -> RemoteDraft {
    RemoteDraft {
        mailbox: format!("tuta:{}", tuta::mail_key(id)),
        validity: 0,
        uid: 0,
    }
}
fn tuta_draft(r: &RemoteDraft) -> Option<IdTuple> {
    tuta::parse_key(r.mailbox.strip_prefix("tuta:")?)
}
fn ids(a: &Account, mails: &[Mail]) -> Vec<IdTuple> {
    mails.iter().filter_map(|m| tuta_id(a, m)).collect()
}

fn kind_of(folder: Folder) -> Option<MailSetKind> {
    Some(match folder {
        Folder::Inbox => MailSetKind::Inbox,
        Folder::Sent => MailSetKind::Sent,
        Folder::Drafts => MailSetKind::Drafts,
        Folder::Archive => MailSetKind::Archive,
        Folder::Junk => MailSetKind::Spam,
        Folder::Trash => MailSetKind::Trash,
        Folder::Starred | Folder::All | Folder::Other => return None,
    })
}

/// The Tuta folder behind a mailbox.
pub(super) fn folder_for(folders: &[tuta::Folder], mailbox: &Mailbox) -> Result<IdTuple> {
    let found = match mailbox {
        Mailbox::Standard(folder) => {
            let kind = kind_of(*folder)
                .with_context(|| t!("manage-proton-choose-one-of-the-accounts-folders"))?;
            folders.iter().find(|f| f.kind == Some(kind))
        }
        Mailbox::Remote(name) => folders
            .iter()
            .find(|f| f.kind == Some(MailSetKind::Custom) && &f.path == name),
    };
    found.map(|f| f.id.clone()).with_context(|| {
        t!(
            "manage-tuta-the-folder-no-longer-exists-at",
            name = match mailbox {
                Mailbox::Standard(f) => f.label().to_owned(),
                Mailbox::Remote(n) => n.clone(),
            }
        )
    })
}

/// Where a mail is, from its sets: (folder, its name).
pub(super) fn location(sets: &[IdTuple], folders: &[tuta::Folder]) -> (Folder, String) {
    let folder = sets
        .iter()
        .filter_map(|s| folders.iter().find(|f| f.id.element_id == s.element_id))
        .find(|f| f.exclusive() && f.kind != Some(MailSetKind::All));
    match folder.and_then(|f| f.kind.map(|k| (k, f))) {
        Some((MailSetKind::Inbox, _)) => (Folder::Inbox, "Inbox".into()),
        Some((MailSetKind::Sent, _)) => (Folder::Sent, "Sent".into()),
        Some((MailSetKind::Drafts, _)) => (Folder::Drafts, "Drafts".into()),
        Some((MailSetKind::Trash, _)) => (Folder::Trash, "Trash".into()),
        Some((MailSetKind::Spam, _)) => (Folder::Junk, "Spam".into()),
        Some((MailSetKind::Custom, f)) => (Folder::Other, f.path.clone()),
        _ => (Folder::Archive, "Archive".into()),
    }
}

/// The mailbox a Tuta folder is, if it is one here (labels and All Mail
/// aren't).
pub(super) fn mailbox_of(f: &tuta::Folder) -> Option<Mailbox> {
    Some(match f.kind? {
        MailSetKind::Inbox => Mailbox::Standard(Folder::Inbox),
        MailSetKind::Sent => Mailbox::Standard(Folder::Sent),
        MailSetKind::Drafts => Mailbox::Standard(Folder::Drafts),
        MailSetKind::Trash => Mailbox::Standard(Folder::Trash),
        MailSetKind::Spam => Mailbox::Standard(Folder::Junk),
        MailSetKind::Archive => Mailbox::Standard(Folder::Archive),
        MailSetKind::Custom => Mailbox::Remote(f.path.clone()),
        _ => return None,
    })
}

/// The account's own folders, as the folder list shows them.
pub(super) fn remote_folders(folders: &[tuta::Folder]) -> Vec<RemoteFolder> {
    folders
        .iter()
        .filter(|f| f.kind == Some(MailSetKind::Custom))
        .map(|f| RemoteFolder {
            name: f.path.clone(),
            label: f.path.rsplit('/').next().unwrap_or(&f.path).to_owned(),
            depth: f.depth,
            // A shared mailbox's Inbox, Sent… hold no folders here.
            nestable: !f.system,
            subscribed: None,
        })
        .collect()
}

fn address(a: &safe_email_bridge::mail::MailAddress) -> String {
    if a.name.trim().is_empty() {
        a.address.clone()
    } else {
        format!("{} <{}>", a.name.trim(), a.address)
    }
}

impl Backend {
    /// Starts a Tuta sign-in with the password. Returns what Tuta needs
    /// next; the sign-in is kept here between steps.
    pub fn tuta_begin(
        &self,
        account: &Account,
        password: String,
        taken: &[String],
        cancel: Arc<AtomicBool>,
    ) -> Result<ProtonNext> {
        let _route = crate::sync::proxy::scope(&account.id);
        self.tuta_abandon();
        ensure!(tuta::available(), "{}", tuta::unavailable());
        ensure!(
            !password.is_empty(),
            t!("manage-tuta-enter-your-tuta-password")
        );
        account.validate()?;
        self.step(&cancel, SignInStep::Mailbox);
        let login = tuta::Login::begin(account.login(), &password)?;
        ensure!(
            !cancel.load(Ordering::Relaxed),
            t!("manage-proton-sign-in-cancelled")
        );
        self.tuta_advance(
            TutaLogin {
                account: account.clone(),
                taken: taken.to_vec(),
                login,
            },
            &cancel,
        )
    }
    /// The code from an authenticator app.
    pub fn tuta_code(&self, code: String, cancel: Arc<AtomicBool>) -> Result<ProtonNext> {
        let mut p = self
            .tuta_login
            .lock()
            .unwrap()
            .take()
            .with_context(|| t!("manage-proton-this-sign-in-has-ended-start"))?;
        let _route = crate::sync::proxy::scope(&p.account.id);
        if let Err(e) = p.login.submit_code(&code) {
            if !p.login.ended() {
                *self.tuta_login.lock().unwrap() = Some(p);
            }
            return Err(e);
        }
        self.tuta_advance(p, &cancel)
    }
    /// Gives up on the sign-in in progress, ending its session at Tuta.
    pub fn tuta_abandon(&self) {
        drop(self.tuta_login.lock().unwrap().take());
    }
    fn tuta_advance(&self, mut p: TutaLogin, cancel: &AtomicBool) -> Result<ProtonNext> {
        match p.login.next()? {
            tuta::Next::Code => {
                *self.tuta_login.lock().unwrap() = Some(p);
                Ok(ProtonNext::SecondFactor {
                    code: true,
                    key: false,
                })
            }
            tuta::Next::Ready => {
                let signed = p.login.finish()?;
                self.save_tuta(p, signed, cancel)
                    .map(|a| ProtonNext::Done(Box::new(a)))
            }
        }
    }
    /// Saves the signed-in account, with its session in the keychain.
    fn save_tuta(
        &self,
        p: TutaLogin,
        signed: tuta::SignedIn,
        cancel: &AtomicBool,
    ) -> Result<Account> {
        let TutaLogin {
            mut account, taken, ..
        } = p;
        if cancel.load(Ordering::Relaxed) {
            tuta::sign_out(&signed.saved);
            bail!(t!("manage-proton-sign-in-cancelled"));
        }
        let existing = self
            .store
            .accounts()?
            .into_iter()
            .find(|x| x.id == account.id);
        let owned = |email: &str| {
            signed
                .addresses
                .iter()
                .any(|x| x.eq_ignore_ascii_case(email))
        };
        if !owned(&account.email) {
            if existing.is_some() || signed.addresses.is_empty() {
                tuta::sign_out(&signed.saved);
                bail!(t!(
                    "manage-tuta-that-tuta-account-doesnt-have",
                    email = account.email
                ));
            }
            account.email = signed.addresses[0].clone();
        }
        if account.name.is_empty() || account.name == account.email {
            account.name = if signed.name.is_empty() {
                account.email.clone()
            } else {
                signed.name.clone()
            };
        }
        let result = (|| {
            account.validate()?;
            ensure!(
                !taken.iter().any(|e| e.eq_ignore_ascii_case(&account.email)),
                t!("manage-proton-is-already-added", email = account.email)
            );
            let lock = self.account_lock(&account.id);
            let _operation = lock.lock().unwrap();
            let previous = existing
                .as_ref()
                .and_then(|_| self.saved_credentials(&account.id).ok())
                .map(|s| s.tuta());
            let mut secret = Secret::default();
            let mut saved = signed.saved.clone();
            // Identity keys seen before stay known across a new sign-in.
            if let Some(previous) = &previous {
                saved.trust = previous.trust.clone();
            }
            secret.set_tuta(&saved);
            self.save_credentials(&account.id, &secret)?;
            self.store.save_account(&account)?;
            self.tuta
                .lock()
                .unwrap()
                .insert(account.id.clone(), Arc::new(signed.session));
            if let Some(previous) =
                previous.filter(|p| p.access_token != saved.access_token && !p.user_id.is_empty())
            {
                tuta::sign_out(&previous);
            }
            Ok(())
        })();
        if let Err(e) = result {
            tuta::sign_out(&signed.saved);
            return Err(e);
        }
        Ok(account)
    }
    /// The account's Tuta session, resumed on first use, then kept.
    pub(super) fn tuta_session(&self, a: &Account) -> Result<Arc<Session>> {
        if let Some(s) = self.tuta.lock().unwrap().get(&a.id) {
            return Ok(s.clone());
        }
        let secret = self.credentials(a)?;
        let session = Arc::new(Session::open(&secret.tuta(), &a.email)?);
        Ok(self
            .tuta
            .lock()
            .unwrap()
            .entry(a.id.clone())
            .or_insert(session)
            .clone())
    }
    /// Runs `work` with the account's session, then saves the recipients'
    /// identity keys it learned meanwhile.
    pub(super) fn with_tuta<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&Session) -> Result<T>,
    ) -> Result<T> {
        let _route = crate::sync::proxy::scope(&a.id);
        let session = self.tuta_session(a)?;
        let result = work(&session);
        if let Some(trust) = session.trust() {
            #[cfg(test)]
            let skip = self.test_secret.is_some();
            #[cfg(not(test))]
            let skip = false;
            if !skip && let Ok(mut secret) = self.saved_credentials(&a.id) {
                secret.tuta_trust = trust;
                let _ = self.save_credentials(&a.id, &secret);
            }
        }
        if let Err(e) = &result
            && e.downcast_ref::<AccessFailure>().is_some()
        {
            self.tuta.lock().unwrap().remove(&a.id);
        }
        result
    }
    /// `with_tuta` with the account's lock, for work that doesn't start
    /// from a mail operation (contacts, calendars).
    pub(super) fn with_tuta_locked<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&Session) -> Result<T>,
    ) -> Result<T> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, work)
    }
    /// Ends the account's Tuta session (it is being removed).
    pub(super) fn forget_tuta(&self, a: &Account) {
        // Its push identifier first, while the session can still remove it.
        self.tuta_push_forget(a);
        self.forget_tuta_subscriptions(&a.id);
        self.tuta.lock().unwrap().remove(&a.id);
        if let Ok(secret) = self.saved_credentials(&a.id) {
            tuta::sign_out(&secret.tuta());
        }
    }

    /// A row for a listed mail: the cached one with its flags, folder and
    /// labels brought up to date, or a new one from the listing.
    fn tuta_mail(
        &self,
        a: &Account,
        folders: &[tuta::Folder],
        m: &TutaMail,
        pre: Option<&Prefetched>,
    ) -> Result<Mail> {
        let id = row_id(a, &m.id);
        let (folder, remote) = location(&m.sets, folders);
        let mut mail = match Prefetched::cached(pre, &self.store, &id)? {
            Some(cached) => cached,
            None => Mail {
                id,
                account: a.id.as_str().into(),
                from: m.sender.address.as_str().into(),
                sender: if m.sender.name.trim().is_empty() {
                    m.sender.address.as_str().into()
                } else {
                    m.sender.name.trim().to_owned().into()
                },
                to: m
                    .first_recipient
                    .as_ref()
                    .map(address)
                    .unwrap_or_default()
                    .into(),
                subject: m.subject.clone(),
                date: m.received_ms / 1000,
                has_attachments: !m.attachments.is_empty(),
                ..Default::default()
            },
        };
        if mail.date <= 0 {
            mail.date = m.received_ms / 1000;
        }
        mail.folder = folder;
        mail.remote_folder = remote.into();
        mail.unread = m.unread;
        mail.answered = m.reply_type & 1 != 0;
        mail.forwarded = m.reply_type & 2 != 0;
        let mut labels: Vec<String> = m
            .sets
            .iter()
            .filter_map(|s| {
                folders
                    .iter()
                    .find(|f| !f.exclusive() && f.id.element_id == s.element_id)
                    .map(|f| f.path.clone())
            })
            .collect();
        labels.sort();
        mail.set_labels(labels);
        if let Some(entry) = &m.conversation_entry {
            mail.set_thread_id(format!("tuta:{}", entry.list_id));
        }
        Ok(mail)
    }
    /// The rows of mails by id, as Tuta has them now (and saved so); those
    /// gone are left out.
    fn tuta_rows(&self, a: &Account, ids: &[IdTuple]) -> Result<Vec<Mail>> {
        let rows = self.with_tuta(a, |s| {
            let folders = s.folders();
            s.mails(ids)?
                .iter()
                .map(|m| self.tuta_mail(a, &folders, m, None))
                .collect::<Result<Vec<_>>>()
        })?;
        self.store.save_messages(&rows)?;
        Ok(rows)
    }
    /// The mails of a Tuta conversation, as rows (not saved), for
    /// follow-up reminders.
    pub(super) fn tuta_conversation(&self, a: &Account, list: &str) -> Result<Vec<Mail>> {
        self.with_tuta(a, |s| {
            let folders = s.folders();
            s.conversation(list)?
                .iter()
                .map(|m| self.tuta_mail(a, &folders, m, None))
                .collect()
        })
    }

    /// Brings a mailbox up to date: lists its newest `limit` mails, and asks
    /// again about cached ones that weren't listed (moved or deleted).
    pub(super) fn sync_tuta(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        if mailbox.folder() == Folder::Drafts {
            return Ok(vec![]);
        }
        self.replay_offline_tuta(a)?;
        self.with_tuta(a, |s| {
            s.reload_folders()?;
            let folders = s.folders();
            let _ = self.store.save_folders(&a.id, &remote_folders(&folders));
            // Starred and All Mail are assembled from the other mailboxes.
            if mailbox.folder().is_virtual() {
                return self.store.newest(&a.id, mailbox.clone(), limit);
            }
            let folder = folder_for(&folders, mailbox)?;
            let since = (a.sync.days > 0)
                .then(|| chrono::Utc::now().timestamp() - i64::from(a.sync.days) * 86_400);
            let (mut listed, mut complete) = s.list_all(&folder, limit, since)?;
            // New mail Tuta left for a client to sort (inbox rules, spam):
            // sorted here while this client leads, then listed again.
            if listed.iter().any(|m| m.process_needed) && s.processes_inbox() {
                let contacts: std::collections::HashSet<String> = self
                    .contact_emails()
                    .into_iter()
                    .map(|e| e.trim().to_lowercase())
                    .collect();
                if s.process_inbox(Some(&contacts)).unwrap_or(0) > 0 {
                    (listed, complete) = s.list_all(&folder, limit, since)?;
                }
                self.populate_tuta_spam_training(a);
            }
            let pre = Prefetched::new(
                &self.store,
                listed.iter().map(|m| row_id(a, &m.id)).collect(),
            )?;
            let mut rows = Vec::with_capacity(listed.len());
            for m in &listed {
                rows.push(self.tuta_mail(a, &folders, m, Some(&pre))?);
            }
            let oldest = listed
                .iter()
                .map(|m| m.received_ms / 1000)
                .filter(|&t| t > 0)
                .min()
                .unwrap_or(i64::MIN);
            let listed_ids: std::collections::HashSet<&str> =
                rows.iter().map(|m| m.id.as_str()).collect();
            let unlisted: Vec<Mail> = self
                .store
                .cached_since(
                    &a.id,
                    mailbox.clone(),
                    if complete { i64::MIN } else { oldest },
                )?
                .into_iter()
                .filter(|m| tuta_id(a, m).is_some() && !listed_ids.contains(m.id.as_str()))
                .filter(|m| complete || m.date >= oldest)
                .collect();
            if !unlisted.is_empty() {
                let current = s.mails(&ids(a, &unlisted))?;
                let still: std::collections::HashSet<String> =
                    current.iter().map(|m| row_id(a, &m.id)).collect();
                let pre = Prefetched::new(&self.store, still.iter().cloned().collect())?;
                for m in &current {
                    rows.push(self.tuta_mail(a, &folders, m, Some(&pre))?);
                }
                let gone: Vec<String> = unlisted
                    .iter()
                    .map(|m| m.id.clone())
                    .filter(|id| !still.contains(id))
                    .collect();
                if !gone.is_empty() {
                    self.store.delete_ids(&a.id, &gone)?;
                    let gone: std::collections::HashSet<&String> = gone.iter().collect();
                    self.readable
                        .lock()
                        .unwrap()
                        .retain(|id, _| !gone.contains(id));
                }
            }
            self.store.save_messages(&rows)?;
            self.store.newest(&a.id, mailbox.clone(), limit)
        })
    }

    /// Lists `batch` more of a mailbox's mails beyond those cached.
    pub(super) fn catalog_tuta(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        batch: usize,
    ) -> Result<Catalog> {
        self.with_tuta(a, |s| {
            let cached = self.store.count_messages(&a.id, mailbox.clone())?;
            if mailbox.folder().is_virtual() || mailbox.folder() == Folder::Drafts {
                return Ok(Catalog {
                    cataloged: cached,
                    total: cached,
                    ..Default::default()
                });
            }
            let folders = s.folders();
            let folder = folder_for(&folders, mailbox)?;
            let since = (a.sync.days > 0)
                .then(|| chrono::Utc::now().timestamp() - i64::from(a.sync.days) * 86_400);
            let (listed, complete) = s.list_all(&folder, cached + batch, since)?;
            let mut added = Vec::new();
            for m in &listed {
                if added.len() >= batch {
                    break;
                }
                if !self.store.has_message(&row_id(a, &m.id))? {
                    added.push(self.tuta_mail(a, &folders, m, None)?);
                }
            }
            self.store.save_messages(&added)?;
            let cataloged = cached + added.len();
            let total = if complete {
                listed.len().max(cataloged)
            } else {
                // More than listed: at least one more page.
                cataloged + tuta::PAGE
            };
            Ok(Catalog {
                cataloged: if added.is_empty() { total } else { cataloged },
                total,
                added,
                layout: None,
            })
        })
    }

    /// Downloads and decrypts one mail as MIME, and caches it.
    pub(super) fn download_tuta(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let raw = self.fetch_tuta(a, m)?;
        self.store.save_raw(&m.id, &raw)?;
        Ok(raw)
    }
    fn fetch_tuta(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let id = tuta_id(a, m).with_context(|| t!("manage-tuta-this-message-isnt-from-tuta"))?;
        let raw = self.with_tuta(a, |s| s.literal(&id))?;
        ensure!(
            raw.len() <= large::MAX_DOWNLOAD,
            t!("manage-proton-message-exceeds-the-download-limit")
        );
        self.note_traffic(a, raw.len());
        Ok(raw)
    }
    /// Downloads several mails' sources at once, for `download_for_parcels`.
    pub(super) fn fetch_sources_tuta(
        &self,
        a: &Account,
        mails: &[Mail],
        cancel: &AtomicBool,
    ) -> Result<usize> {
        const AT_ONCE: usize = 8;
        let mut stored = 0;
        let mut last_error = None;
        for chunk in mails.chunks(AT_ONCE) {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let asked: Vec<(&Mail, IdTuple)> = chunk
                .iter()
                .filter_map(|m| Some((m, tuta_id(a, m)?)))
                .collect();
            let waiting = self.wait_for(&a.id);
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            drop(waiting);
            let ids: Vec<IdTuple> = asked.iter().map(|(_, id)| id.clone()).collect();
            let got = self.with_tuta(a, |s| Ok(s.literals(&ids)))?;
            for ((m, _), raw) in asked.iter().zip(got) {
                match raw {
                    Ok(raw) if raw.len() <= large::MAX_DOWNLOAD => {
                        self.note_traffic(a, raw.len());
                        self.keep_source(a, m, &raw)?;
                        stored += 1;
                    }
                    Ok(_) => {}
                    Err(e) => last_error = Some(e),
                }
            }
        }
        match last_error {
            Some(e) if stored == 0 => Err(e),
            _ => Ok(stored),
        }
    }
    /// A mail's text alone, and its attachments each when saved.
    pub(super) fn read_tuta_parts(&self, a: &Account, m: &Mail) -> Result<Mail> {
        let id = tuta_id(a, m).with_context(|| t!("manage-tuta-this-message-isnt-from-tuta"))?;
        let (text, attachments) = self.with_tuta(a, |s| s.text_only(&id))?;
        let mut next = parse_message(&text, a, &m.id, m.folder, &m.remote_folder, m.uid)?;
        next.set_attachments(
            attachments
                .into_iter()
                .enumerate()
                .map(|(i, (id, name, size, mime))| Attachment {
                    name,
                    size,
                    mime,
                    part: 10_000 + i,
                    section: id,
                    encoding: String::new(),
                })
                .collect(),
        );
        next.has_attachments = !next.attachments().is_empty();
        next.partial = true;
        next.unread = m.unread;
        next.starred = m.starred;
        next.size = m.size;
        next.set_shared_labels(m.labels());
        Ok(next)
    }
    pub(super) fn tuta_attachment(&self, a: &Account, m: &Mail, section: &str) -> Result<Vec<u8>> {
        let id = tuta_id(a, m).with_context(|| t!("manage-tuta-this-message-isnt-from-tuta"))?;
        self.with_tuta(a, |s| s.attachment(&id, section))
    }
    /// Background downloads: up to `max` mails only listed so far.
    pub(super) fn download_batch_tuta(
        &self,
        a: &Account,
        max: usize,
        plan: &crate::manage::offline_policy::Plan,
    ) -> Result<usize> {
        let mut stored = 0;
        let mut saving = self.store.source_batch();
        for m in self
            .store
            .missing_planned(&a.id, MAX_MESSAGE, max.min(20), plan)?
        {
            if stored > 0 && self.someone_waiting(&a.id) {
                break;
            }
            if plan.prefetch_of(&m) == Prefetch::Text && m.has_attachments {
                let next = self.read_tuta_parts(a, &m)?;
                if let Some(row) = text_only_row(&m, next) {
                    self.store.save_messages(std::slice::from_ref(&row))?;
                    stored += 1;
                    continue;
                }
            }
            let raw = self.fetch_tuta(a, &m)?;
            let row = proton::with_source_headers(a, &m, &raw);
            saving.push(&m.id, raw, row)?;
            stored += 1;
        }
        saving.finish()?;
        Ok(stored)
    }

    /// Makes a change at Tuta.
    pub(super) fn change_tuta(&self, a: &Account, current: &[Mail], change: &Change) -> Result<()> {
        let ids = ids(a, current);
        if ids.is_empty() {
            return Ok(());
        }
        self.with_tuta(a, |s| match change {
            Change::Read(read) => s.mark_read(&ids, *read),
            Change::Move(folder) => {
                let kind = match folder {
                    Folder::Inbox => MailSetKind::Inbox,
                    Folder::Archive => MailSetKind::Archive,
                    Folder::Junk => MailSetKind::Spam,
                    Folder::Trash => MailSetKind::Trash,
                    other => bail!(t!(
                        "manage-tuta-tuta-doesnt-move-mail-to",
                        label = other.label()
                    )),
                };
                s.move_to_kind(kind, &ids)
            }
            Change::MoveTo(name) => {
                let target = folder_for(&s.folders(), &Mailbox::Remote(name.clone()))?;
                s.move_to(&target, &ids)
            }
            Change::Label(name, add) => {
                let found = s
                    .folders()
                    .into_iter()
                    .find(|f| !f.exclusive() && f.path.eq_ignore_ascii_case(name))
                    .map(|f| f.id);
                let id = match (found, add) {
                    (Some(id), _) => id,
                    (None, true) => {
                        let id = s.create_label(name)?;
                        s.reload_folders()?;
                        id
                    }
                    (None, false) => return Ok(()),
                };
                s.label(&id, &ids, *add)
            }
            Change::Mark(Mark::Forwarded) | Change::Mark(Mark::Answered) => {
                let mails = s.mails(&ids)?;
                let forwarded = matches!(change, Change::Mark(Mark::Forwarded));
                s.set_reply_type(&mails, !forwarded, forwarded)
            }
            // Tuta has no starred state, no flag for read receipts, nor
            // pins: these stay on this computer.
            Change::Star(_) | Change::Mark(_) | Change::Pin(_) => Ok(()),
        })
    }
    /// Sends queued changes to Tuta, oldest first. Callers hold the lock.
    pub(super) fn replay_offline_tuta(&self, a: &Account) -> Result<()> {
        self.replay_offline_with(a, |mails, change| self.change_tuta(a, mails, change))
    }
    pub(super) fn delete_tuta(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        let ids = ids(a, mails);
        if !ids.is_empty() {
            self.with_tuta(a, |s| s.delete(&ids))?;
        }
        self.store.commit_changes(mails, true)
    }
    /// Deletes everything in Trash or Spam for good.
    pub(super) fn empty_tuta(&self, a: &Account, folder: Folder) -> Result<usize> {
        let mailbox = Mailbox::Standard(folder);
        let count = self.with_tuta(a, |s| {
            let target = folder_for(&s.folders(), &mailbox)?;
            let mut count = 0;
            // Bounded: a mailbox refilling as it empties can't keep this going.
            for _ in 0..1000 {
                let page: Vec<IdTuple> = s
                    .list(&target, None, tuta::PAGE)?
                    .into_iter()
                    .map(|(_, m)| m.id)
                    .collect();
                if page.is_empty() {
                    break;
                }
                s.delete(&page)?;
                count += page.len();
            }
            Ok(count)
        })?;
        self.store.delete_mailbox(&a.id, mailbox)?;
        Ok(count)
    }
    /// Server search: Tuta's server can't read mail, so every mail of the
    /// mailbox is listed (up to `SEARCH_MOST`) and matched here.
    pub(super) fn search_tuta(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
    ) -> Result<ServerResults> {
        let search =
            crate::manage::search::Search::parse(query).with_accounts(std::slice::from_ref(a));
        self.with_tuta(a, |s| {
            let folders = s.folders();
            let folder = folder_for(&folders, mailbox)?;
            let (listed, _) = s.list_all(&folder, SEARCH_MOST, None)?;
            let mut out = ServerResults::default();
            for page in listed.chunks(PREFETCH_PAGE) {
                let pre =
                    Prefetched::new(&self.store, page.iter().map(|m| row_id(a, &m.id)).collect())?;
                for m in page {
                    let row = self.tuta_mail(a, &folders, m, Some(&pre))?;
                    if search.matches(&row) {
                        out.total += 1;
                        if out.mails.len() < limit {
                            out.mails.push(row);
                        }
                    }
                }
            }
            self.store.save_messages(&out.mails)?;
            out.mails.sort_by(Mail::newest_first);
            Ok(out)
        })
    }
    /// Marks everything unread in a mailbox read at Tuta, listed or not.
    pub(super) fn mark_all_read_tuta(&self, a: &Account, mailbox: &Mailbox) -> Result<()> {
        if !mailbox.folder().is_virtual() {
            self.with_tuta(a, |s| {
                let folder = folder_for(&s.folders(), mailbox)?;
                let (listed, _) = s.list_all(&folder, usize::MAX, None)?;
                let unread: Vec<IdTuple> = listed
                    .into_iter()
                    .filter(|m| m.unread)
                    .map(|m| m.id)
                    .collect();
                if !unread.is_empty() {
                    s.mark_read(&unread, true)?;
                }
                Ok(())
            })?;
        }
        self.store.mark_mailbox_read(&a.id, mailbox.clone())
    }
    /// Files a copy of a message sent through another server in Sent.
    pub(super) fn file_sent_copy_tuta(&self, a: &Account, raw: &[u8]) -> Result<()> {
        self.with_tuta(a, |s| {
            let sent = folder_for(&s.folders(), &Mailbox::Standard(Folder::Sent))?;
            s.import(raw, &sent, true).map(drop)
        })
    }
    /// Keeps the account's drafts and Tuta's Drafts in step, as Proton's
    /// are: drafts written here are uploaded (replacing their earlier copy),
    /// drafts written elsewhere appear here, and drafts sent or deleted on
    /// either side go from the other. A draft changed here since its last
    /// upload is never thrown away. Returns how many drafts changed here.
    pub(super) fn sync_drafts_tuta(&self, a: &Account) -> Result<usize> {
        // Copies for Sent that couldn't be filed when sent go first; a
        // failure leaves them for the next check.
        let _ = self.file_queued_sent_copies_with(a, |raw| self.file_sent_copy_tuta(a, raw));
        self.with_tuta(a, |s| {
            let pending = self.draft_removals(&a.id);
            let gone: Vec<IdTuple> = pending.iter().filter_map(tuta_draft).collect();
            if !gone.is_empty()
                && let Err(e) = s.delete(&gone)
                && crate::sync::retry::later(&e)
            {
                return Err(e);
            }
            self.clear_draft_removals(&a.id, &pending)?;
            // Only a complete listing shows that a draft missing from it is gone.
            const MOST: usize = 20_000;
            let drafts = s.folder_of_kind(MailSetKind::Drafts)?;
            let (listed, complete) = s.list_all(&drafts, MOST, None)?;
            let on_server: Vec<IdTuple> = listed.into_iter().map(|m| m.id).collect();
            let mut changed = 0;
            let mut locals = self.store.drafts(&a.id)?;
            // Copies gone from Tuta (sent or deleted elsewhere): unchanged
            // drafts go here too; changed ones upload again.
            for d in &mut locals {
                let Some(id) = d.remote.as_ref().and_then(tuta_draft) else {
                    continue;
                };
                if !complete || on_server.contains(&id) {
                    continue;
                }
                if d.uploaded == d.fingerprint() {
                    self.store.delete_draft(&d.id)?;
                    let _ = std::fs::remove_dir_all(self.draft_files(&d.id));
                    d.id.clear();
                    changed += 1;
                } else {
                    d.remote = None;
                }
            }
            locals.retain(|d| !d.id.is_empty());
            // Drafts written elsewhere.
            let claimed: Vec<IdTuple> = locals
                .iter()
                .filter_map(|d| d.remote.as_ref().and_then(tuta_draft))
                .collect();
            for id in &on_server {
                if claimed.contains(id) {
                    continue;
                }
                let raw = s.literal(id)?;
                ensure!(
                    raw.len() <= MAX_MESSAGE,
                    t!("manage-tuta-a-draft-at-tuta-is-too")
                );
                let mut d = self.draft_from(a, &uuid::Uuid::new_v4().to_string(), &raw)?;
                d.remote = Some(tuta_remote(id));
                d.uploaded = d.fingerprint();
                self.store.save_draft(&d)?;
                locals.push(d);
                changed += 1;
            }
            // Drafts written or changed here.
            for d in &locals {
                let fingerprint = d.fingerprint();
                if d.remote.is_some() && d.uploaded == fingerprint {
                    continue;
                }
                // Drafts to be encrypted without a key of yours stay here.
                if d.encrypt && self.draft_seal(a, d)?.is_none() {
                    if let Some(old) = d.remote.as_ref().and_then(tuta_draft) {
                        if let Err(e) = s.delete(&[old])
                            && crate::sync::retry::later(&e)
                        {
                            return Err(e);
                        }
                        self.keep_draft_here(d)?;
                    }
                    continue;
                }
                let raw = crate::sync::smtp::build(a, d, true)?.formatted()?;
                let id = s.save_draft(&raw)?;
                if let Some(old) = d.remote.as_ref().and_then(tuta_draft) {
                    let _ = s.delete(&[old]);
                }
                if !self.finish_draft_upload(d, tuta_remote(&id), fingerprint)?
                    && s.delete(std::slice::from_ref(&id)).is_err()
                {
                    // Discarded while uploading: its new copy goes too.
                    self.queue_draft_removal(&a.id, tuta_remote(&id))?;
                }
            }
            Ok(changed)
        })
    }
    /// Sends a finished message through Tuta, which files it in Sent.
    pub(super) fn send_tuta(
        &self,
        a: &Account,
        from: &str,
        to: &[String],
        raw: &[u8],
    ) -> Result<()> {
        ensure!(
            !to.is_empty(),
            t!("manage-proton-add-at-least-one-recipient")
        );
        let chosen = message_id_of(raw);
        let wanted = crate::manage::patch_series::sent_id_wanted(&chosen);
        self.with_tuta(a, |s| {
            let sent = s.send(from, to, raw)?;
            // Tuta writes its own Message-ID; a patch series answers its
            // first message by it. Sent already: not knowing isn't a failure.
            if wanted && let Ok(id) = s.sent_message_id(&sent) {
                crate::manage::patch_series::note_sent_id(&chosen, &id);
            }
            Ok(())
        })
    }

    pub(super) fn create_folder_tuta(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        self.with_tuta(a, |s| {
            let folders = s.folders();
            let parent = match parent {
                Some(p) => Some(folder_for(&folders, &Mailbox::Remote(p.to_owned()))?),
                None => None,
            };
            s.create_folder(leaf, parent.as_ref())?;
            s.reload_folders()?;
            let folders = remote_folders(&s.folders());
            self.store.save_folders(&a.id, &folders)?;
            Ok(FolderChange {
                moved: Vec::new(),
                folders,
            })
        })
    }
    pub(super) fn rename_folder_tuta(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let change = self.with_tuta(a, |s| {
            let before = s.folders();
            let id = folder_for(&before, &Mailbox::Remote(name.to_owned()))?;
            s.rename(&id, leaf)?;
            s.reload_folders()?;
            let after = s.folders();
            let moved: Vec<(String, String)> = before
                .iter()
                .filter(|f| f.kind == Some(MailSetKind::Custom))
                .filter_map(|old| {
                    let new = after.iter().find(|n| n.id == old.id)?;
                    (new.path != old.path).then(|| (old.path.clone(), new.path.clone()))
                })
                .collect();
            let folders = remote_folders(&after);
            self.store.save_folders(&a.id, &folders)?;
            Ok(FolderChange { moved, folders })
        })?;
        self.store.rename_remotes(&a.id, &change.moved)?;
        Ok(change)
    }
    pub(super) fn delete_folder_tuta(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        let folders = self.with_tuta(a, |s| {
            let folders = s.folders();
            let id = folder_for(&folders, &Mailbox::Remote(name.to_owned()))?;
            let folder = folders
                .iter()
                .find(|f| f.id == id)
                .cloned()
                .with_context(|| t!("manage-proton-choose-one-of-the-accounts-folders"))?;
            s.delete_folder(&folder)?;
            s.reload_folders()?;
            Ok(remote_folders(&s.folders()))
        })?;
        self.store.save_folders(&a.id, &folders)?;
        self.store
            .delete_mailbox(&a.id, Mailbox::Remote(name.to_owned()))?;
        Ok(folders)
    }
}

// Tuta's shared mailboxes.
impl Backend {
    /// The shared mailboxes the account's user is a member of: the name
    /// each is listed by among the folders, and its addresses.
    pub fn tuta_shared_mailboxes(&self, a: &Account) -> Result<Vec<(String, Vec<String>)>> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_tuta(a, |s| Ok(s.shared_mailboxes()))
    }
}

// Snoozing, and Picacho's notes (`snooze`, `notes`).
impl Backend {
    /// Picacho's folder at Tuta, or one inside it (`inside`), made with
    /// `create`: its path.
    fn picacho_folder_tuta(
        &self,
        a: &Account,
        s: &Session,
        inside: Option<&str>,
        create: bool,
    ) -> Result<Option<String>> {
        let parent = super::snooze::PARENT;
        let custom = |s: &Session| -> Vec<tuta::Folder> {
            s.folders()
                .into_iter()
                .filter(|f| f.kind == Some(MailSetKind::Custom))
                .collect()
        };
        let top = custom(s)
            .into_iter()
            .find(|f| f.depth == 0 && f.path.eq_ignore_ascii_case(parent));
        let top = match top {
            Some(f) => f,
            None if create => {
                s.create_folder(parent, None)?;
                s.reload_folders()?;
                custom(s)
                    .into_iter()
                    .find(|f| f.depth == 0 && f.path.eq_ignore_ascii_case(parent))
                    .with_context(|| t!("manage-snooze-proton-didnt-keep-the-new-folder"))?
            }
            None => return Ok(None),
        };
        let path = match inside {
            None => top.path,
            Some(leaf) => {
                let wanted = format!("{}/{leaf}", top.path);
                let find = |s: &Session| {
                    custom(s)
                        .into_iter()
                        .find(|f| f.path.eq_ignore_ascii_case(&wanted))
                        .map(|f| f.path)
                };
                match find(s) {
                    Some(p) => p,
                    None if create => {
                        s.create_folder(leaf, Some(&top.id))?;
                        s.reload_folders()?;
                        find(s)
                            .with_context(|| t!("manage-snooze-proton-didnt-keep-the-new-folder"))?
                    }
                    None => return Ok(None),
                }
            }
        };
        if create {
            let _ = self
                .store
                .save_folders(&a.id, &remote_folders(&s.folders()));
        }
        Ok(Some(path))
    }
    /// Snoozed mail waits in Picacho/Snoozed at Tuta, made if missing; the
    /// times are kept on this computer, with the mails' ids, which stay the
    /// same when they move.
    pub(super) fn snooze_tuta(&self, a: &Account, current: &[Mail], until: i64) -> Result<String> {
        let folder = self.with_tuta(a, |s| {
            self.picacho_folder_tuta(a, s, Some(super::snooze::FOLDER), true)?
                .with_context(|| t!("manage-snooze-proton-didnt-keep-the-new-folder"))
        })?;
        let moving: Vec<Mail> = current
            .iter()
            .filter(|m| !(m.folder == Folder::Other && m.remote_folder == folder))
            .cloned()
            .collect();
        if !moving.is_empty() {
            let change = Change::MoveTo(folder.clone());
            self.change_tuta(a, &moving, &change)?;
            self.commit_change(&moving, change, false)?;
        }
        let mut list = self.snoozed(&a.id);
        for m in current {
            list.retain(|s| s.message_id != m.message_id);
            list.push(super::snooze::Snoozed {
                message_id: m.message_id.trim().to_owned(),
                subject: m.subject.clone(),
                sender: m.sender.to_string(),
                until,
                folder: folder.clone(),
                ids: tuta_id(a, m)
                    .map(|id| tuta::mail_key(&id))
                    .into_iter()
                    .collect(),
                changed: 0,
                by_server: false,
            });
        }
        self.save_snoozed(None, &a.id, &list)?;
        Ok(folder)
    }
    /// Brings back the snoozed mails whose time has come.
    pub(super) fn wake_due_tuta(&self, a: &Account) -> Result<Vec<super::snooze::Snoozed>> {
        let now = chrono::Utc::now().timestamp();
        let (due, waiting): (Vec<_>, Vec<_>) = self
            .snoozed(&a.id)
            .into_iter()
            .partition(|s| s.until <= now);
        if due.is_empty() {
            return Ok(vec![]);
        }
        let mut woken = Vec::new();
        let mut kept = waiting;
        let mut due = due.into_iter();
        for s in due.by_ref() {
            match self.wake_tuta(a, &s) {
                Ok(true) => woken.push(s),
                // Moved out of Snoozed by hand, or its folder is gone.
                Ok(false) => {}
                Err(e) if crate::sync::retry::later(&e) => {
                    kept.push(s);
                    kept.extend(due);
                    self.save_snoozed(None, &a.id, &kept)?;
                    return Err(e);
                }
                Err(_) => {}
            }
        }
        self.save_snoozed(None, &a.id, &kept)?;
        Ok(woken)
    }
    /// Moves one snoozed mail back to the inbox, unread. Whether it was
    /// still in the Snoozed folder.
    fn wake_tuta(&self, a: &Account, s: &super::snooze::Snoozed) -> Result<bool> {
        let ids: Vec<IdTuple> = if s.ids.is_empty() {
            // Snoozed on another computer (the shared list): by Message-ID.
            self.store
                .summaries(&a.id, Mailbox::Remote(s.folder.clone()))?
                .iter()
                .filter(|m| m.message_id.trim() == s.message_id)
                .filter_map(|m| tuta_id(a, m))
                .collect()
        } else {
            s.ids.iter().filter_map(|k| tuta::parse_key(k)).collect()
        };
        if ids.is_empty() {
            return Ok(false);
        }
        let still: Vec<Mail> = self
            .tuta_rows(a, &ids)?
            .into_iter()
            .filter(|m| m.folder == Folder::Other && m.remote_folder == s.folder)
            .collect();
        if still.is_empty() {
            return Ok(false);
        }
        for change in [Change::Move(Folder::Inbox), Change::Read(false)] {
            self.change_tuta(a, &still, &change)?;
        }
        let rows: Vec<Mail> = still
            .into_iter()
            .map(|mut m| {
                m.folder = Folder::Inbox;
                m.remote_folder = "Inbox".into();
                m.unread = true;
                m
            })
            .collect();
        self.store.save_messages(&rows)?;
        Ok(true)
    }
    /// The notes in Picacho's folder, by mail id.
    pub(super) fn read_notes_tuta(
        &self,
        a: &Account,
        kind: &str,
    ) -> Result<super::notes::NoteSources> {
        self.with_tuta(a, |s| {
            let Some(path) = self.picacho_folder_tuta(a, s, None, false)? else {
                return Ok(None);
            };
            let folder = folder_for(&s.folders(), &Mailbox::Remote(path))?;
            let (listed, _) = s.list_all(&folder, 50, None)?;
            let mut out = Vec::new();
            for m in listed {
                if super::notes::titled(&m.subject, kind) {
                    out.push((tuta::mail_key(&m.id), s.literal(&m.id)?));
                }
            }
            Ok(Some(out))
        })
    }
    /// Puts a note in Picacho's folder, then deletes `old` once Tuta has
    /// filed the new one (imports are filed on Tuta's own time; until then
    /// the old note stays, and the next write removes it).
    pub(super) fn write_note_tuta(&self, a: &Account, raw: &[u8], old: &[String]) -> Result<()> {
        self.with_tuta(a, |s| {
            let path = self
                .picacho_folder_tuta(a, s, None, true)?
                .with_context(|| t!("manage-snooze-proton-didnt-keep-the-new-folder"))?;
            let folder = folder_for(&s.folders(), &Mailbox::Remote(path))?;
            let filed = s.import(raw, &folder, false)?;
            let old: Vec<IdTuple> = old.iter().filter_map(|k| tuta::parse_key(k)).collect();
            if filed.is_some() && !old.is_empty() {
                s.delete(&old)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: &str, path: &str, kind: MailSetKind) -> tuta::Folder {
        tuta::Folder {
            id: IdTuple::new("sets", id),
            path: path.into(),
            depth: path.matches('/').count(),
            kind: Some(kind),
            entries: format!("entries-{id}"),
            shared: None,
            system: false,
        }
    }
    fn folders() -> Vec<tuta::Folder> {
        vec![
            folder("in", "", MailSetKind::Inbox),
            folder("tr", "", MailSetKind::Trash),
            folder("all", "", MailSetKind::All),
            folder("w", "Work/Clients", MailSetKind::Custom),
            folder("l", "Later", MailSetKind::Label),
        ]
    }
    fn sets(ids: &[&str]) -> Vec<IdTuple> {
        ids.iter().map(|i| IdTuple::new("sets", *i)).collect()
    }

    #[test]
    fn location_is_the_mails_folder() {
        let f = folders();
        assert_eq!(location(&sets(&["all", "in", "l"]), &f).0, Folder::Inbox);
        assert_eq!(
            location(&sets(&["l", "w"]), &f),
            (Folder::Other, "Work/Clients".to_owned())
        );
        // Labels alone don't make a folder.
        assert_eq!(location(&sets(&["l"]), &f).0, Folder::Archive);
    }

    #[test]
    fn mailboxes_map_to_folders() {
        let f = folders();
        assert_eq!(
            folder_for(&f, &Folder::Trash.into()).unwrap().element_id,
            "tr"
        );
        assert_eq!(
            folder_for(&f, &Mailbox::Remote("Work/Clients".into()))
                .unwrap()
                .element_id,
            "w"
        );
        // A label isn't a folder to list.
        assert!(folder_for(&f, &Mailbox::Remote("Later".into())).is_err());
        assert!(folder_for(&f, &Folder::Starred.into()).is_err());
        assert_eq!(remote_folders(&f).len(), 1);
    }

    /// The event channel names folders by their entries lists: each maps to
    /// the mailbox shown here, and labels and All Mail to none.
    #[test]
    fn folders_are_mailboxes_here() {
        let f = folders();
        let by = |id: &str| f.iter().find(|x| x.id.element_id == id).unwrap();
        assert_eq!(mailbox_of(by("in")), Some(Mailbox::Standard(Folder::Inbox)));
        assert_eq!(
            mailbox_of(by("w")),
            Some(Mailbox::Remote("Work/Clients".into()))
        );
        assert_eq!(mailbox_of(by("l")), None);
        assert_eq!(mailbox_of(by("all")), None);
    }

    #[test]
    fn drafts_remember_their_tuta_ids() {
        let id = IdTuple::new("L1", "E1");
        assert_eq!(tuta_draft(&tuta_remote(&id)), Some(id));
        let proton = RemoteDraft {
            mailbox: "proton:abc".into(),
            validity: 0,
            uid: 0,
        };
        assert_eq!(tuta_draft(&proton), None);
    }

    #[test]
    fn rows_know_their_tuta_ids() {
        let mut a = Account::new(Provider::Tuta);
        a.id = "acct".into();
        let id = IdTuple::new("L1", "E1");
        let m = Mail {
            id: row_id(&a, &id),
            ..Default::default()
        };
        assert_eq!(tuta_id(&a, &m), Some(id));
        let other = Mail {
            id: "acct:proton:abc".into(),
            ..Default::default()
        };
        assert_eq!(tuta_id(&a, &other), None);
    }
}
