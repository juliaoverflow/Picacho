//! Exchange accounts reached through Exchange ActiveSync
//! (`sync/ews/activesync.rs`), where the server has ActiveSync and no EWS:
//! what the account operations of `ews.rs` do for them, each of those
//! handing over here when `Account::activesync` says so.
//!
//! A message is a row (`{account}:ews:{folder}/{id}`, both percent-encoded)
//! in the folder ActiveSync lists it in. Its id changes when it moves, as
//! EWS's does, and the same table of moved ids serves undo. Mail is listed
//! by Sync, which hands out changes since the folder's last key; the keys,
//! the device's id and the policy key are kept in the `activesync:` preference
//! (this device's alone: never backed up). Categories are labels and a
//! follow-up flag is Starred. What ActiveSync can't do stays on this device:
//! pins, the replied and forwarded marks Picacho sets, drafts; and imports,
//! sent copies of mail sent elsewhere, server search, rules, calendars and
//! contacts aren't offered.
use super::*;
use crate::sync::ews::activesync::{
    self as eas, Delta, Edit, Folder as EasFolder, Item, Session, State,
};

/// The most rounds of changes one check reads of a folder.
const ROUNDS: usize = 20;
/// The most rounds one catalog step reads.
const CATALOG_ROUNDS: usize = 8;
/// Names Exchange gives the folders ActiveSync lists as any other, in the
/// languages its mailboxes are most often set up in.
const JUNK_NAMES: &[&str] = &["Junk Email", "Junk E-mail", "Junk", "Spam", "Junk Mail"];
const ARCHIVE_NAMES: &[&str] = &["Archive", "Archives"];

fn enc(s: &str) -> String {
    s.replace('%', "%25").replace('/', "%2F")
}
fn dec(s: &str) -> String {
    s.replace("%2F", "/").replace("%25", "%")
}
pub(super) fn row_id(a: &Account, folder: &str, id: &str) -> String {
    ews::row_id(a, &format!("{}/{}", enc(folder), enc(id)))
}
/// A row's folder and item id at the server.
pub(super) fn item_of(a: &Account, m: &Mail) -> Option<(String, String)> {
    let (folder, id) = ews::ews_id(a, m)?.split_once('/')?;
    Some((dec(folder), dec(id)))
}

/// ActiveSync's FilterType for the account's sync window: mail can be
/// listed from a day, three days, a week, two weeks or a month ago, or all
/// of it (a longer window lists all of it).
fn filter_of(a: &Account) -> u8 {
    match a.sync.days {
        0 => 0,
        1 => 1,
        2..=3 => 2,
        4..=7 => 3,
        8..=14 => 4,
        15..=31 => 5,
        _ => 0,
    }
}

fn named(f: &EasFolder, names: &[&str]) -> bool {
    (f.kind == 12 || f.kind == 1)
        && f.parent == "0"
        && names.iter().any(|n| f.name.eq_ignore_ascii_case(n))
}
fn standard(f: &EasFolder) -> Option<Folder> {
    Some(match f.kind {
        2 => Folder::Inbox,
        3 => Folder::Drafts,
        4 => Folder::Trash,
        5 => Folder::Sent,
        _ if named(f, JUNK_NAMES) => Folder::Junk,
        _ if named(f, ARCHIVE_NAMES) => Folder::Archive,
        _ => return None,
    })
}
fn folder_for(folders: &[EasFolder], folder: Folder) -> Option<&EasFolder> {
    folders.iter().find(|f| standard(f) == Some(folder))
}
/// Mail folders of the account's own: not standard ones, not Outbox.
fn own(folders: &[EasFolder]) -> impl Iterator<Item = &EasFolder> {
    folders
        .iter()
        .filter(|f| f.holds_mail() && f.kind != 6 && standard(f).is_none())
}
fn by_path<'a>(folders: &'a [EasFolder], path: &str) -> Result<&'a EasFolder> {
    own(folders)
        .find(|f| f.path(folders) == path)
        .with_context(|| t!("manage-proton-the-folder-no-longer-exists-at", name = path))
}
fn listing<'a>(folders: &'a [EasFolder], mailbox: &Mailbox) -> Result<&'a EasFolder> {
    match mailbox {
        Mailbox::Standard(folder) => folder_for(folders, *folder)
            .with_context(|| t!("manage-proton-choose-one-of-the-accounts-folders")),
        Mailbox::Remote(path) => by_path(folders, path),
    }
}
/// Where a folder's mail shows: a standard mailbox, or its path.
fn location(f: &EasFolder, folders: &[EasFolder]) -> (Folder, String) {
    match standard(f) {
        Some(folder) => (folder, f.name.clone()),
        None => (Folder::Other, f.path(folders)),
    }
}
fn mailbox_of(f: &EasFolder, folders: &[EasFolder]) -> Mailbox {
    match location(f, folders) {
        (Folder::Other, path) => Mailbox::Remote(path),
        (folder, _) => Mailbox::Standard(folder),
    }
}
pub(super) fn remote_folders(folders: &[EasFolder]) -> Vec<RemoteFolder> {
    let mut out: Vec<RemoteFolder> = own(folders)
        .map(|f| {
            let path = f.path(folders);
            RemoteFolder {
                depth: path.matches('/').count(),
                name: path,
                label: f.name.clone(),
                nestable: true,
                subscribed: None,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

impl Backend {
    fn eas_key(a: &Account) -> String {
        format!("activesync:{}", a.id)
    }
    /// The device's ActiveSync state for the account: a new device id the
    /// first time, kept at once so it never changes.
    fn eas_state(&self, a: &Account) -> State {
        if let Some(state) = self
            .store
            .preference(&Self::eas_key(a))
            .and_then(|v| serde_json::from_str::<State>(&v).ok())
            .filter(|s| !s.device_id.is_empty())
        {
            return state;
        }
        let state = State::new();
        if let Ok(json) = serde_json::to_string(&state) {
            let _ = self.store.set_preference(&Self::eas_key(a), &json);
        }
        state
    }
    fn open_eas(&self, a: &Account, secret: &Secret) -> Result<Session> {
        let store = self.store.clone();
        let key = Self::eas_key(a);
        let user = if a.sso.is_some() { &a.email } else { a.login() };
        Session::open(
            &a.ews_endpoint(),
            user,
            ews::auth(a, secret),
            self.token_tls(a, secret)?,
            self.eas_state(a),
            move |state| {
                if let Ok(json) = serde_json::to_string(state) {
                    let _ = store.set_preference(&key, &json);
                }
            },
        )
    }
    fn eas_session(&self, a: &Account) -> Result<Arc<Session>> {
        let _route = crate::sync::proxy::scope(&a.id);
        let now = chrono::Utc::now().timestamp();
        if let Some((s, expires)) = self.eas.lock().unwrap().get(&a.id)
            && *expires > now + 120
        {
            return Ok(s.clone());
        }
        let secret = self.credentials(a)?;
        let session = Arc::new(self.open_eas(a, &secret)?);
        let expires = if a.sso.is_some() && secret.expires_at > 0 {
            secret.expires_at
        } else {
            i64::MAX
        };
        self.eas
            .lock()
            .unwrap()
            .insert(a.id.clone(), (session.clone(), expires));
        Ok(session)
    }
    /// Runs `work` with the account's session. A refused sign-in drops it;
    /// a folder list changed at the server is read again, and `work` runs
    /// once more.
    pub(super) fn with_eas<T>(
        &self,
        a: &Account,
        work: impl Fn(&Session) -> Result<T>,
    ) -> Result<T> {
        let _route = crate::sync::proxy::scope(&a.id);
        let session = self.eas_session(a)?;
        let mut result = work(&session);
        if result
            .as_ref()
            .err()
            .is_some_and(|e| e.downcast_ref::<eas::FoldersChanged>().is_some())
        {
            result = session.folder_sync().and_then(|folders| {
                let _ = self.store.save_folders(&a.id, &remote_folders(&folders));
                work(&session)
            });
        }
        if let Err(e) = &result {
            if e.downcast_ref::<AccessFailure>().is_some() {
                self.eas.lock().unwrap().remove(&a.id);
            }
            self.note_limit(a, e);
        }
        result
    }
    /// Signs in to check the account: its folders are listed, accepting
    /// the organization's policy first where it asks.
    pub(super) fn check_eas(&self, a: &Account, secret: &Secret) -> Result<()> {
        let _route = crate::sync::proxy::scope(&a.id);
        let s = self.open_eas(a, secret)?;
        s.version()?;
        s.folder_sync()?;
        Ok(())
    }
    fn eas_folders(&self, a: &Account, s: &Session, reload: bool) -> Result<Vec<EasFolder>> {
        let folders = if reload || s.folders().is_empty() {
            s.folder_sync()?
        } else {
            s.folders()
        };
        if reload {
            let _ = self.store.save_folders(&a.id, &remote_folders(&folders));
        }
        Ok(folders)
    }

    fn eas_mail(
        &self,
        a: &Account,
        (folder, remote): (Folder, &str),
        folder_id: &str,
        item: &Item,
        pre: Option<&Prefetched>,
    ) -> Result<Mail> {
        let id = row_id(a, folder_id, &item.id);
        let mut mail = match Prefetched::cached(pre, &self.store, &id)? {
            Some(cached) => cached,
            None => {
                let from = mailparse::addrparse(&item.from)
                    .ok()
                    .and_then(|list| list.extract_single_info());
                let (name, address) = from
                    .map(|f| (f.display_name.unwrap_or_default(), f.addr))
                    .unwrap_or_else(|| (String::new(), item.from.clone()));
                Mail {
                    id,
                    account: a.id.as_str().into(),
                    from: address.as_str().into(),
                    sender: if name.trim().is_empty() {
                        address.as_str().into()
                    } else {
                        name.trim().to_owned().into()
                    },
                    to: if item.to.is_empty() {
                        item.display_to.as_str().into()
                    } else {
                        item.to.as_str().into()
                    },
                    subject: if item.subject.is_empty() {
                        "(No subject)".into()
                    } else {
                        item.subject.clone()
                    },
                    snippet: item
                        .preview
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" "),
                    date: item.received,
                    has_attachments: item.attachments,
                    ..Default::default()
                }
            }
        };
        if mail.date <= 0 {
            mail.date = item.received;
        }
        if mail.cc().is_empty() && !item.cc.is_empty() {
            mail.set_cc(item.cc.clone());
        }
        if !item.conversation.is_empty() {
            mail.set_thread_id(format!("eas:{}", item.conversation));
        }
        if crate::sync::mime::automatic_class(&item.class) {
            mail.set_automatic(true);
        }
        let importance = match item.importance {
            Some(0) => "Low",
            Some(2) => "High",
            _ => "Normal",
        };
        mail.set_priority(crate::sync::mime::priority_of(&|name| {
            if name.eq_ignore_ascii_case("Importance") {
                importance.to_owned()
            } else {
                String::new()
            }
        }));
        mail.folder = folder;
        mail.remote_folder = remote.into();
        mail.unread = !item.read;
        mail.starred = item.flagged;
        if let Some(verb) = item.verb {
            mail.answered = matches!(verb, 1 | 2);
            mail.forwarded = verb == 3;
        }
        if item.size > 0 {
            mail.size = u32::try_from(item.size).unwrap_or(u32::MAX);
        }
        let mut labels = item.categories.clone();
        labels.sort();
        mail.set_labels(labels);
        Ok(mail)
    }

    /// Keeps what a Sync answer said of `folder`: the rows it added or
    /// changed, those it removed, and (a folder listed again) those it no
    /// longer has. The rows added.
    fn apply_eas(
        &self,
        a: &Account,
        folders: &[EasFolder],
        folder: &EasFolder,
        delta: &Delta,
    ) -> Result<Vec<Mail>> {
        let (kind, remote) = location(folder, folders);
        let ids: Vec<String> = delta
            .added
            .iter()
            .map(|i| &i.id)
            .chain(delta.changed.iter().map(|c| &c.id))
            .map(|id| row_id(a, &folder.id, id))
            .collect();
        let pre = Prefetched::new(&self.store, ids)?;
        let mut added = Vec::with_capacity(delta.added.len());
        for item in &delta.added {
            added.push(self.eas_mail(a, (kind, &remote), &folder.id, item, Some(&pre))?);
        }
        let mut rows = added.clone();
        for c in &delta.changed {
            let id = row_id(a, &folder.id, &c.id);
            let Some(mut m) = Prefetched::cached(Some(&pre), &self.store, &id)? else {
                continue;
            };
            if let Some(read) = c.read {
                m.unread = !read;
            }
            if let Some(flagged) = c.flagged {
                m.starred = flagged;
            }
            if let Some(categories) = &c.categories {
                let mut labels = categories.clone();
                labels.sort();
                m.set_labels(labels);
            }
            if let Some(verb) = c.verb {
                m.answered = matches!(verb, 1 | 2);
                m.forwarded = verb == 3;
            }
            rows.push(m);
        }
        self.store.save_messages(&rows)?;
        let mut gone: Vec<String> = delta
            .deleted
            .iter()
            .map(|id| row_id(a, &folder.id, id))
            .collect();
        if let Some(all) = &delta.relisted {
            let kept: HashSet<String> = all.iter().map(|id| row_id(a, &folder.id, id)).collect();
            gone.extend(
                self.store
                    .summaries(&a.id, mailbox_of(folder, folders))?
                    .into_iter()
                    .filter(|m| item_of(a, m).is_some_and(|(f, _)| f == folder.id))
                    .filter(|m| !kept.contains(&m.id))
                    .map(|m| m.id),
            );
        }
        if !gone.is_empty() {
            self.store.delete_ids(&a.id, &gone)?;
            let gone: HashSet<&String> = gone.iter().collect();
            self.readable
                .lock()
                .unwrap()
                .retain(|id, _| !gone.contains(id));
        }
        Ok(added)
    }

    /// Reads up to `rounds` Sync answers of `mailbox`'s folder, stopping
    /// once `enough` messages were added: those added, and whether more wait.
    fn sync_rounds(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        rounds: usize,
        enough: usize,
        reload: bool,
    ) -> Result<(Vec<Mail>, bool)> {
        let filter = filter_of(a);
        self.with_eas(a, |s| {
            let folders = self.eas_folders(a, s, reload)?;
            let folder = listing(&folders, mailbox)?.clone();
            let mut added = Vec::new();
            for _ in 0..rounds {
                let delta = s.sync(&folder.id, filter)?;
                added.extend(self.apply_eas(a, &folders, &folder, &delta)?);
                if !delta.more {
                    return Ok((added, false));
                }
                if added.len() >= enough || (!added.is_empty() && self.someone_waiting(&a.id)) {
                    break;
                }
            }
            Ok((added, true))
        })
    }

    pub(super) fn sync_eas(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        if mailbox.folder() == Folder::Drafts {
            return Ok(vec![]);
        }
        if mailbox.folder().is_virtual() {
            self.with_eas(a, |s| self.eas_folders(a, s, true).map(drop))?;
            return self.store.newest(&a.id, mailbox.clone(), limit);
        }
        self.sync_rounds(a, mailbox, ROUNDS, limit.max(1), true)?;
        self.store.newest(&a.id, mailbox.clone(), limit)
    }

    /// Lists more of a folder whose first listing isn't done.
    pub(super) fn catalog_eas(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        batch: usize,
    ) -> Result<Catalog> {
        if mailbox.folder().is_virtual() || mailbox.folder() == Folder::Drafts {
            let cached = self.store.count_messages(&a.id, mailbox.clone())?;
            return Ok(Catalog {
                cataloged: cached,
                total: cached,
                ..Default::default()
            });
        }
        let (added, more) = self.sync_rounds(a, mailbox, CATALOG_ROUNDS, batch.max(1), false)?;
        let cataloged = self.store.count_messages(&a.id, mailbox.clone())?;
        Ok(Catalog {
            cataloged,
            total: if more {
                cataloged + eas::WINDOW
            } else {
                cataloged
            },
            added,
            layout: None,
        })
    }

    pub(super) fn download_eas(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let (folder, id) =
            item_of(a, m).with_context(|| t!("manage-gmail-this-message-isnt-from-this-gmail"))?;
        let raw = self.with_eas(a, |s| s.mime(&folder, &id))?;
        ensure!(
            raw.len() <= large::MAX_DOWNLOAD,
            t!("manage-proton-message-exceeds-the-download-limit")
        );
        self.note_traffic(a, raw.len());
        self.store.save_raw(&m.id, &raw)?;
        Ok(raw)
    }

    pub(super) fn download_batch_eas(
        &self,
        a: &Account,
        max: usize,
        plan: &crate::manage::offline_policy::Plan,
    ) -> Result<usize> {
        // As many as come to about 12 MB at most (one, if it's larger), as
        // EWS's batches.
        const BATCH_BYTES: usize = 12 * 1024 * 1024;
        let missing = self
            .store
            .missing_planned(&a.id, MAX_MESSAGE, max.min(20), plan)?;
        let mut bytes = 0;
        let missing: Vec<Mail> = missing
            .into_iter()
            .take_while(|m| {
                let first = bytes == 0;
                bytes += m.size.max(1) as usize;
                first || bytes <= BATCH_BYTES
            })
            .collect();
        let wanted: Vec<(String, String)> = missing.iter().filter_map(|m| item_of(a, m)).collect();
        if wanted.is_empty() {
            return Ok(0);
        }
        let got = self.with_eas(a, |s| s.mimes(&wanted))?;
        let mut stored = 0;
        for (key, raw) in got {
            if raw.len() > large::MAX_DOWNLOAD {
                continue;
            }
            if let Some(m) = missing
                .iter()
                .find(|m| item_of(a, m).as_ref() == Some(&key))
            {
                self.note_traffic(a, raw.len());
                self.keep_source(a, m, &raw)?;
                stored += 1;
            }
        }
        Ok(stored)
    }

    /// A message's text and files, for one too large to read whole.
    pub(super) fn eas_parts(&self, a: &Account, m: &Mail) -> Result<crate::sync::apart::Parts> {
        let (folder, id) =
            item_of(a, m).with_context(|| t!("manage-gmail-this-message-isnt-from-this-gmail"))?;
        self.with_eas(a, |s| s.parts(&folder, &id))
    }
    pub(super) fn eas_attachment(&self, a: &Account, reference: &str) -> Result<Vec<u8>> {
        self.with_eas(a, |s| s.attachment(reference))
    }

    /// Makes a change at the server. A move gives the rows their new ids
    /// here (saying so); other changes are committed by the caller. Pins and
    /// the replied and forwarded marks stay on this device.
    pub(super) fn change_eas(
        &self,
        a: &Account,
        current: &[Mail],
        change: &Change,
    ) -> Result<bool> {
        let mut by_folder: Vec<(String, Vec<(&Mail, String)>)> = Vec::new();
        for m in current {
            let Some((folder, id)) = item_of(a, m) else {
                continue;
            };
            match by_folder.iter_mut().find(|(f, _)| *f == folder) {
                Some((_, list)) => list.push((m, id)),
                None => by_folder.push((folder, vec![(m, id)])),
            }
        }
        if by_folder.is_empty() {
            return Ok(false);
        }
        let ids = |list: &[(&Mail, String)]| -> Vec<String> {
            list.iter().map(|(_, id)| id.clone()).collect()
        };
        match change {
            Change::Read(read) => self.with_eas(a, |s| {
                for (folder, list) in &by_folder {
                    s.edit(folder, &ids(list), &Edit::Read(*read))?;
                }
                Ok(false)
            }),
            Change::Star(star) => self.with_eas(a, |s| {
                for (folder, list) in &by_folder {
                    s.edit(folder, &ids(list), &Edit::Flag(*star))?;
                }
                Ok(false)
            }),
            Change::Pin(_) | Change::Mark(_) | Change::Keywords { .. } => Ok(false),
            Change::Label(name, on) => self.with_eas(a, |s| {
                for (folder, list) in &by_folder {
                    // Messages ending with the same categories go together.
                    let mut groups: Vec<(Vec<String>, Vec<String>)> = Vec::new();
                    for (m, id) in list {
                        let mut labels: Vec<String> = m
                            .labels()
                            .iter()
                            .filter(|l| !l.eq_ignore_ascii_case(name))
                            .map(|l| l.to_string())
                            .collect();
                        if *on {
                            labels.push(name.clone());
                        }
                        match groups.iter_mut().find(|(l, _)| *l == labels) {
                            Some((_, ids)) => ids.push(id.clone()),
                            None => groups.push((labels, vec![id.clone()])),
                        }
                    }
                    for (labels, ids) in groups {
                        s.edit(folder, &ids, &Edit::Categories(labels))?;
                    }
                }
                Ok(false)
            }),
            Change::Move(_) | Change::MoveTo(_) => self.move_eas(a, &by_folder, change),
        }
    }

    fn move_eas(
        &self,
        a: &Account,
        by_folder: &[(String, Vec<(&Mail, String)>)],
        change: &Change,
    ) -> Result<bool> {
        let (target, folders) = self.with_eas(a, |s| {
            let folders = self.eas_folders(a, s, false)?;
            let target = match change {
                Change::Move(f) => folder_for(&folders, *f)
                    .with_context(|| {
                        t!("manage-gmail-gmail-doesnt-move-mail-to", label = f.label())
                    })?
                    .clone(),
                Change::MoveTo(path) => match by_path(&folders, path) {
                    Ok(f) => f.clone(),
                    Err(_) => {
                        let folders = s.folder_sync()?;
                        by_path(&folders, path)?.clone()
                    }
                },
                _ => unreachable!("a move"),
            };
            Ok((target, folders))
        })?;
        let moving: Vec<(String, String)> = by_folder
            .iter()
            .flat_map(|(folder, list)| list.iter().map(|(_, id)| (folder.clone(), id.clone())))
            .filter(|(folder, _)| *folder != target.id)
            .collect();
        if moving.is_empty() {
            return Ok(false);
        }
        let new_ids = self.with_eas(a, |s| s.move_items(&moving, &target.id))?;
        let (folder, remote) = location(&target, &folders);
        let mut moved: Vec<(String, String)> = self
            .store
            .preference(&Self::ews_moved_key(a))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default();
        let mut rows = Vec::new();
        let mut gone = Vec::new();
        let mut renamed = Vec::new();
        for ((from, id), new) in moving.iter().zip(new_ids) {
            let Some(m) = by_folder
                .iter()
                .find(|(f, _)| f == from)
                .and_then(|(_, list)| list.iter().find(|(_, i)| i == id))
                .map(|(m, _)| *m)
            else {
                continue;
            };
            gone.push(m.id.clone());
            if new.is_empty() {
                continue;
            }
            let mut row = m.clone();
            row.id = row_id(a, &target.id, &new);
            row.folder = folder;
            row.set_pinned(false);
            row.remote_folder = remote.as_str().into();
            renamed.push((m.id.clone(), row.id.clone()));
            moved.push((m.id.clone(), row.id.clone()));
            rows.push(row);
        }
        let skip = moved.len().saturating_sub(500);
        moved.drain(..skip);
        self.store
            .set_preference(&Self::ews_moved_key(a), &serde_json::to_string(&moved)?)?;
        // As for EWS: the new rows, their sources copied, then the old rows
        // gone.
        self.store.save_messages(&rows)?;
        self.store.copy_sources(&renamed)?;
        self.store.delete_ids(&a.id, &gone)?;
        Ok(true)
    }

    /// Deletes for good.
    pub(super) fn delete_eas(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        let mut by_folder: HashMap<String, Vec<String>> = HashMap::new();
        for (folder, id) in mails.iter().filter_map(|m| item_of(a, m)) {
            by_folder.entry(folder).or_default().push(id);
        }
        if !by_folder.is_empty() {
            self.with_eas(a, |s| {
                for (folder, ids) in &by_folder {
                    s.delete(folder, ids, false)?;
                }
                Ok(())
            })?;
        }
        self.store.commit_changes(mails, true)
    }

    /// Empties a standard folder: by ActiveSync's EmptyFolderContents where
    /// the server does it (Deleted Items, at Exchange), else by deleting
    /// what is listed here.
    pub(super) fn empty_eas(&self, a: &Account, folder: Folder) -> Result<usize> {
        let mailbox = Mailbox::Standard(folder);
        let listed = self.store.summaries(&a.id, mailbox.clone())?;
        self.with_eas(a, |s| {
            let folders = self.eas_folders(a, s, false)?;
            let target = folder_for(&folders, folder)
                .with_context(|| t!("manage-proton-choose-one-of-the-accounts-folders"))?;
            if s.empty(&target.id)? {
                return Ok(());
            }
            let ids: Vec<String> = listed
                .iter()
                .filter_map(|m| item_of(a, m))
                .filter(|(f, _)| *f == target.id)
                .map(|(_, id)| id)
                .collect();
            s.delete(&target.id, &ids, false)
        })?;
        self.store.delete_mailbox(&a.id, mailbox)?;
        Ok(listed.len())
    }

    /// Marks read what is unread in a mailbox, as listed here.
    pub(super) fn mark_all_read_eas(&self, a: &Account, mailbox: &Mailbox) -> Result<()> {
        let unread: Vec<Mail> = self
            .store
            .summaries(&a.id, mailbox.clone())?
            .into_iter()
            .filter(|m| m.unread)
            .collect();
        self.change_eas(a, &unread, &Change::Read(true))?;
        self.store.mark_mailbox_read(&a.id, mailbox.clone())
    }

    /// Sends through the server, which keeps the copy in Sent Items.
    /// ActiveSync can't hold a message until later, nor save the copy in a
    /// shared mailbox's Sent Items (the note returned says so).
    pub(super) fn send_eas(
        &self,
        a: &Account,
        d: &Draft,
        raw: &[u8],
        hold_until: Option<i64>,
    ) -> Result<Option<String>> {
        ensure!(hold_until.is_none(), t!("manage-activesync-cant-hold"));
        let raw = crate::sync::smtp::with_bcc(raw.to_vec(), d)?;
        self.with_eas(a, |s| s.send(&raw))?;
        Ok(crate::manage::delegation::copy_to(a, d)
            .map(|m| t!("manage-delegation-copy-unreachable", mailbox = m.to_owned())))
    }

    pub(super) fn create_folder_eas(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        let folders = self.with_eas(a, |s| {
            let folders = self.eas_folders(a, s, false)?;
            let parent = match parent {
                Some(p) => by_path(&folders, p)?.id.clone(),
                None => "0".to_owned(),
            };
            s.create_folder(&parent, leaf)?;
            Ok(remote_folders(&s.folders()))
        })?;
        self.store.save_folders(&a.id, &folders)?;
        Ok(FolderChange {
            moved: Vec::new(),
            folders,
        })
    }
    pub(super) fn rename_folder_eas(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let change = self.with_eas(a, |s| {
            let before = self.eas_folders(a, s, false)?;
            let id = by_path(&before, name)?.id.clone();
            s.rename_folder(&id, leaf)?;
            let after = s.folders();
            let moved = own(&before)
                .filter_map(|old| {
                    let new = after.iter().find(|n| n.id == old.id)?;
                    let (from, to) = (old.path(&before), new.path(&after));
                    (from != to).then_some((from, to))
                })
                .collect();
            Ok(FolderChange {
                moved,
                folders: remote_folders(&after),
            })
        })?;
        self.store.save_folders(&a.id, &change.folders)?;
        self.store.rename_remotes(&a.id, &change.moved)?;
        Ok(change)
    }
    pub(super) fn delete_folder_eas(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        let folders = self.with_eas(a, |s| {
            let folders = self.eas_folders(a, s, false)?;
            s.delete_folder(&by_path(&folders, name)?.id)?;
            Ok(remote_folders(&s.folders()))
        })?;
        self.store.save_folders(&a.id, &folders)?;
        self.store
            .delete_mailbox(&a.id, Mailbox::Remote(name.to_owned()))?;
        Ok(folders)
    }

    fn eas_inbox(&self, a: &Account, s: &Session) -> Result<EasFolder> {
        let folders = self.eas_folders(a, s, false)?;
        folder_for(&folders, Folder::Inbox)
            .cloned()
            .with_context(|| t!("manage-proton-choose-one-of-the-accounts-folders"))
    }
    /// Something that changes when the inbox does: its key and how many
    /// changes wait there.
    pub(super) fn eas_signature(&self, a: &Account) -> Result<String> {
        let filter = filter_of(a);
        self.with_eas(a, |s| {
            let inbox = self.eas_inbox(a, s)?;
            s.estimate(&inbox.id, filter)
        })
    }
    /// Waits for news of the inbox (Ping): whether it changed.
    pub(super) fn eas_ping(
        &self,
        a: &Account,
        stop: &std::sync::atomic::AtomicBool,
    ) -> Result<bool> {
        self.with_eas(a, |s| {
            let inbox = self.eas_inbox(a, s)?;
            s.ping(&inbox.id, stop)
        })
    }
}
