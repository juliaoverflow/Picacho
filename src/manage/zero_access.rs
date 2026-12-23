//! Zero-access Pinal Mail: what the account operations do when a Pinal
//! account's mail is sealed to its own keys (Private or Open mode at Pinal
//! Accounts) and this device was granted them (`sync::za`).
//!
//! Picacho Server can't read the mail, so it isn't read over IMAP: Pinal
//! Mail's REST API lists each mailbox's messages with their sealed content
//! keys and indexes, which are opened here into rows; a message's source
//! downloads sealed and is opened here when it's read. Flags, mailboxes
//! and mod-sequences stay readable at the server, so marking, moving and
//! deleting are plain requests. What Picacho stores itself (Sent copies,
//! drafts) it seals before upload, with an index as the server would make
//! it; what it sends goes to `/za/send` as plaintext over TLS, as mail
//! arriving does, and the server keeps none of it once delivered.
//!
//! A message keeps its server id wherever it goes, so it is one row here
//! (`{account}:za:{id}`), in the mailbox its folder says; what the server
//! said about it beyond its row (UID, flags, key version) is in the
//! store's `za_messages`. Each mailbox is listed newest first the first
//! time (so recent mail shows at once), then by mod-sequence: only what
//! changed, and the UIDs gone.
//!
//! The keys live in the keychain with the account's tokens (`Secret`);
//! opened indexes and sources are kept in the cache like any other mail
//! (encrypted where Settings → Privacy encrypts it).
//!
//! Folder keys (ZERO-ACCESS.md §3): the server may seal a mailbox's mail
//! (`m<id>`), or a calendar's or address book's objects (`c<id>`), to a
//! folder key whose private half is sealed to the service key in its
//! record. Records are listed only when a message or object names a folder
//! key this device hasn't opened, and opened keys are kept in memory per
//! account (`ZaFolders`), never in the cache or the keychain. A record is
//! read with once its sealed key opens and matches its `pub`; content is
//! sealed to it only when its MAC is right too and it was made under the
//! current service key. Where the server says what a mailbox's or
//! collection's content is sealed to (`sealTo`) and it has no folder key,
//! this device makes one (`za_make_folder_keys`, a few each check) and
//! registers it with a proof of the service key. After a move the server
//! asks for the content key to be sealed again to the new mailbox's key;
//! after a rotation, what's sealed to an old service key, or to a folder
//! key made under one, is sealed again before the old key is retired.
use super::*;
use crate::manage::keywords::Keywords;
use crate::manage::store::ZaRow;
use crate::sync::za::api::{self, Api, Listed, RemoteMailbox};
use crate::sync::za::crypto::{self, KeyRef, KeyRing};
use crate::sync::za::index::{self, Flags, Index};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// How a row's id names its server message.
const ROW: &str = ":za:";
/// The most folder keys made for mailboxes and collections in one check.
pub(super) const MAKE_PER_CHECK: usize = 4;

/// An account's folder keys opened from their records: the keys, and for
/// each the service key version it was made under and whether its MAC is
/// right (only then is content sealed to it). Memory only.
#[derive(Clone, Default)]
pub(super) struct ZaFolders {
    ring: KeyRing,
    made: BTreeMap<(String, u64), (u64, bool)>,
}
/// The most messages of one mailbox gone through to empty it or mark it read.
const MOST: usize = 50_000;

/// A zero-access draft, as a `RemoteDraft`: its server id after `za:`.
fn za_remote(id: &str) -> RemoteDraft {
    RemoteDraft {
        mailbox: format!("za:{id}"),
        validity: 0,
        uid: 0,
    }
}
fn za_draft(r: &RemoteDraft) -> Option<&str> {
    r.mailbox
        .strip_prefix("za:")
        .filter(|id| api::valid_id(id, 'e'))
}

/// The server id of one of our rows.
pub(super) fn za_id<'a>(a: &Account, m: &'a Mail) -> Option<&'a str> {
    m.id.strip_prefix(&a.id)?
        .strip_prefix(ROW)
        .filter(|id| api::valid_id(id, 'e'))
}
pub(super) fn row_id(a: &Account, id: &str) -> String {
    format!("{}{ROW}{id}", a.id)
}

/// Where a server mailbox is shown: one of the standard folders (by its
/// role, else its usual name), or one of the account's own.
pub(super) fn location(mb: &RemoteMailbox) -> Folder {
    match mb.role.as_str() {
        "inbox" => return Folder::Inbox,
        "sent" => return Folder::Sent,
        "drafts" => return Folder::Drafts,
        "trash" => return Folder::Trash,
        "junk" => return Folder::Junk,
        "archive" => return Folder::Archive,
        _ => {}
    }
    if mb.name.eq_ignore_ascii_case("INBOX") {
        Folder::Inbox
    } else {
        Folder::Other
    }
}

/// The server mailbox behind `mailbox`: a standard folder by role (or a
/// mailbox named as one, where none has the role), else by name.
pub(super) fn mailbox_for<'a>(
    boxes: &'a [RemoteMailbox],
    mailbox: &Mailbox,
) -> Option<&'a RemoteMailbox> {
    match mailbox {
        Mailbox::Standard(Folder::Other)
        | Mailbox::Standard(Folder::All)
        | Mailbox::Standard(Folder::Starred) => None,
        Mailbox::Standard(folder) => boxes.iter().find(|b| location(b) == *folder).or_else(|| {
            let names: &[&str] = match folder {
                Folder::Sent => &["Sent", "Sent Items", "Sent Messages"],
                Folder::Drafts => &["Drafts"],
                Folder::Trash => &["Trash", "Deleted Items", "Deleted Messages"],
                Folder::Junk => &["Junk", "Spam"],
                Folder::Archive => &["Archive"],
                _ => &[],
            };
            boxes
                .iter()
                .find(|b| b.role.is_empty() && names.iter().any(|n| b.name.eq_ignore_ascii_case(n)))
        }),
        Mailbox::Remote(name) => boxes.iter().find(|b| &b.name == name),
    }
}

/// The folder a listed message shows in, and its server name.
fn shown_in(boxes: &[RemoteMailbox], mb: &RemoteMailbox) -> (Folder, String) {
    let folder = location(mb);
    // A mailbox named as a standard one stands in for it where none has the role.
    if folder == Folder::Other {
        for standard in [
            Folder::Sent,
            Folder::Drafts,
            Folder::Trash,
            Folder::Junk,
            Folder::Archive,
        ] {
            if mailbox_for(boxes, &Mailbox::Standard(standard)).is_some_and(|b| b.id == mb.id) {
                return (standard, mb.name.clone());
            }
        }
    }
    (folder, mb.name.clone())
}

/// The account's own folders, as the folder list shows them.
pub(super) fn remote_folders(boxes: &[RemoteMailbox]) -> Vec<RemoteFolder> {
    let mut folders: Vec<RemoteFolder> = boxes
        .iter()
        .filter(|b| shown_in(boxes, b).0 == Folder::Other)
        .map(|b| RemoteFolder {
            name: b.name.clone(),
            label: b.name.rsplit('/').next().unwrap_or(&b.name).to_owned(),
            depth: b.name.matches('/').count(),
            nestable: true,
            subscribed: None,
        })
        .collect();
    folders.sort_by(|a, b| a.name.cmp(&b.name));
    folders
}

/// How far a server mailbox has been listed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Listing {
    /// The mailbox's UIDVALIDITY: a new one starts the listing over.
    validity: i64,
    /// Everything up to this mod-sequence is here (changes after it are
    /// asked for next); 0 before the first listing.
    modseq: i64,
    /// The UID older messages are listed below (`catalog`); 0 when all are.
    before: i64,
    /// The sync window (days) it was listed with.
    days: u32,
}

/// One operation's way in: Pinal Mail's API with a fresh token, and the
/// keys the grant gave.
pub(super) struct ZaSession {
    pub(super) api: Api,
    /// The service keys, and the folder keys opened so far.
    ring: std::cell::RefCell<KeyRing>,
    /// Each opened folder key's service key version, and whether its MAC is right.
    made: std::cell::RefCell<BTreeMap<(String, u64), (u64, bool)>>,
    /// The folder key records were listed this session (once at most).
    folders_listed: std::cell::Cell<bool>,
    /// What the server said of each record, as last listed.
    folder_states: std::cell::RefCell<Vec<api::FolderState>>,
    /// Folder keys whose records are sealed to a newer service key than
    /// this device was granted (as the server says): a fresh grant opens them.
    not_granted: std::cell::RefCell<std::collections::HashSet<(String, u64)>>,
    /// The account's calendars and address books, as last listed.
    collections: std::cell::RefCell<Option<Vec<api::Collection>>>,
    /// The account's id here (whose `ZaFolders` this session adds to).
    account: String,
    /// The account's number at the server (what content keys are bound to).
    pub(super) server_account: i64,
    /// The key version Picacho seals to.
    pub(super) version: u64,
    boxes: std::cell::RefCell<Option<Vec<RemoteMailbox>>>,
    /// What the server last said of Mail's mode and key version.
    keys: std::cell::Cell<(Option<crate::sync::za::grant::Mode>, Option<u64>)>,
}

impl ZaSession {
    /// The account's mailboxes (asked once per session).
    pub(super) fn boxes(&self) -> Result<Vec<RemoteMailbox>> {
        if let Some(b) = self.boxes.borrow().as_ref() {
            return Ok(b.clone());
        }
        let list = self.api.mailboxes()?;
        ensure!(
            list.account == self.server_account,
            t!("zero-access-unexpected-answer")
        );
        self.keys.set((list.mode, list.version));
        *self.boxes.borrow_mut() = Some(list.boxes.clone());
        Ok(list.boxes)
    }
    fn reload(&self) {
        self.boxes.borrow_mut().take();
    }
    /// The current service key's public half: new content goes to it
    /// where no folder key is to be sealed to.
    pub(super) fn public(&self) -> Result<[u8; 32]> {
        self.ring.borrow().public(self.version)
    }
    /// The keys (service and folder keys opened so far).
    pub(super) fn ring(&self) -> std::cell::Ref<'_, KeyRing> {
        self.ring.borrow()
    }
    /// Whether `key` is the current service key, or a folder key made
    /// under it: nothing to reseal before an old version is retired.
    fn current(&self, key: &KeyRef) -> bool {
        match key {
            KeyRef::Service(v) => *v == self.version,
            KeyRef::Folder(f, v) => self
                .made
                .borrow()
                .get(&(f.clone(), *v))
                .is_some_and(|(under, _)| *under == self.version),
        }
    }
    /// A page of a listing, which must be this account's: content keys
    /// are bound to its number, and a page of another's isn't taken in.
    fn checked(&self, page: api::Page) -> Result<api::Page> {
        ensure!(
            api::account_number(&page.account_id)? == self.server_account,
            t!("zero-access-unexpected-answer")
        );
        Ok(page)
    }
    fn newest(&self, mailbox: &str, before: i64, limit: usize) -> Result<api::Page> {
        self.checked(self.api.newest(mailbox, before, limit)?)
    }
    fn changes(&self, mailbox: &str, since: i64, cursor: Option<&str>) -> Result<api::Page> {
        self.checked(self.api.changes(mailbox, since, cursor)?)
    }
    /// `needs_new_grant`, and for a folder key whose record only a newer
    /// service key than this device's opens, the same: sign in again.
    fn needs_new_grant(&self, key: &KeyRef, e: anyhow::Error) -> anyhow::Error {
        let not_granted = e.downcast_ref::<crypto::UnknownFolderKey>().is_some()
            && key.folder().is_some_and(|f| {
                self.not_granted
                    .borrow()
                    .contains(&(f.to_owned(), key.version()))
            });
        if not_granted {
            return anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("zero-access-keys-rotated"));
        }
        needs_new_grant(e)
    }
}

/// Keys this device has none for: a rotation it wasn't granted. Signing in
/// again (a fresh grant) gives them.
fn needs_new_grant(e: anyhow::Error) -> anyhow::Error {
    if e.downcast_ref::<crypto::UnknownVersion>().is_some() {
        anyhow::Error::new(AccessFailure::Authentication).context(t!("zero-access-keys-rotated"))
    } else {
        e
    }
}

impl Backend {
    /// The zero-access session for `a`: its keys from the keychain, a
    /// fresh access token, and its number at the server (asked once, then
    /// kept in the account).
    pub(super) fn za_session(&self, a: &Account) -> Result<ZaSession> {
        let za = a
            .zero_access
            .clone()
            .filter(|_| a.zero_access())
            .with_context(|| t!("zero-access-not-zero-access"))?;
        let secret = self.credentials(a)?;
        ensure!(
            !secret.za_keys.is_empty(),
            anyhow::Error::new(AccessFailure::Authentication).context(t!("zero-access-no-keys"))
        );
        let ring = KeyRing::from_json(&secret.za_keys)?;
        ensure!(
            ring.private(za.version).is_ok(),
            anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("zero-access-keys-rotated"))
        );
        let api = Api::new(&self.za_base(), &secret.access_token, self.tls_connector()?)?;
        // Folder keys opened before, in this process.
        let mut ring = ring;
        let mut made = BTreeMap::new();
        if let Some(f) = self.za_folders.lock().unwrap().get(&a.id) {
            ring.merge(&f.ring);
            made = f.made.clone();
        }
        let mut session = ZaSession {
            api,
            ring: std::cell::RefCell::new(ring),
            made: std::cell::RefCell::new(made),
            folders_listed: std::cell::Cell::new(false),
            folder_states: std::cell::RefCell::new(Vec::new()),
            not_granted: std::cell::RefCell::new(std::collections::HashSet::new()),
            collections: std::cell::RefCell::new(None),
            account: a.id.clone(),
            server_account: za.server_account,
            version: za.version,
            boxes: std::cell::RefCell::new(None),
            keys: std::cell::Cell::new((None, None)),
        };
        if session.server_account <= 0 {
            let list = session.api.mailboxes()?;
            session.server_account = list.account;
            session.keys.set((list.mode, list.version));
            *session.boxes.borrow_mut() = Some(list.boxes);
            self.update_za(a, |z| z.server_account = list.account)?;
        }
        Ok(session)
    }
    /// Takes in what the server said of Mail's keys: its mode (shown in
    /// Settings), and a newer key version than this device was granted,
    /// which new mail is sealed to: then the account asks to sign in
    /// again, for a fresh grant, before any of it fails to open.
    fn za_keys_said(&self, a: &Account, s: &ZaSession) -> Result<()> {
        let (mode, version) = s.keys.get();
        if let Some(mode) = mode {
            self.update_za(a, |z| z.mode = mode)?;
        }
        if version.is_some_and(|v| v > s.version && s.ring().private(v).is_err()) {
            return Err(anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("zero-access-keys-rotated")));
        }
        Ok(())
    }
    /// Where Pinal Accounts is, for retiring keys (the loopback server in tests).
    fn za_accounts(&self) -> String {
        #[cfg(test)]
        if let Some(base) = self.test_za_base.lock().unwrap().clone() {
            return base;
        }
        crate::sync::oauth::pinal_origin()
    }
    /// Where Pinal Mail's API is (a loopback server in tests).
    fn za_base(&self) -> String {
        #[cfg(test)]
        if let Some(base) = self.test_za_base.lock().unwrap().clone() {
            return base;
        }
        api::base()
    }
    /// Changes the account's saved zero-access state.
    pub(super) fn update_za(
        &self,
        a: &Account,
        change: impl FnOnce(&mut ZeroAccess),
    ) -> Result<()> {
        let Some(mut saved) = self.store.accounts()?.into_iter().find(|x| x.id == a.id) else {
            return Ok(());
        };
        if let Some(z) = saved.zero_access.as_mut() {
            let before = z.clone();
            change(z);
            if *z != before {
                self.store.save_account(&saved)?;
            }
        }
        Ok(())
    }

    /// Lists the account's folder key records (once a session) and opens
    /// those not opened yet with the service keys: each checked
    /// (`crypto::check_record`), kept in the session and in memory for the
    /// account. Calendars' and contacts' records need their scopes: without
    /// them, mail's alone.
    fn za_list_folders(&self, s: &ZaSession) -> Result<()> {
        if s.folders_listed.replace(true) {
            return Ok(());
        }
        let mut lists = vec![s.api.folders(api::Folders::Mail)?];
        match s.api.folders(api::Folders::Dav) {
            Ok(l) => lists.push(l),
            Err(e) => {
                eprintln!("Picacho: calendars' and contacts' folder keys aren't listed: {e:#}")
            }
        }
        let mut states = Vec::new();
        for list in lists {
            for record in &list.records {
                let (Some(folder), Some(version)) = (
                    record.get("folder").and_then(|v| v.as_str()),
                    record.get("version").and_then(Value::as_u64),
                ) else {
                    continue;
                };
                let key = KeyRef::Folder(folder.to_owned(), version);
                if s.ring().has(&key) {
                    continue;
                }
                let checked = crypto::check_record(&s.ring(), folder, version, record);
                match checked {
                    crypto::RecordCheck::Opened {
                        private,
                        under,
                        verified,
                    } => {
                        if !verified {
                            eprintln!(
                                "Picacho: folder key {folder}.{version}'s record doesn't check out; it's read with, never sealed to"
                            );
                        }
                        s.ring.borrow_mut().insert_folder(folder, version, private);
                        s.made
                            .borrow_mut()
                            .insert((folder.to_owned(), version), (under, verified));
                    }
                    crypto::RecordCheck::Forged => {
                        eprintln!(
                            "Picacho: folder key {folder}.{version}'s record wasn't made with this account's key; it isn't used"
                        );
                        // Known, so a mailbox sealed to it gets a new one.
                        s.made
                            .borrow_mut()
                            .insert((folder.to_owned(), version), (0, false));
                    }
                    crypto::RecordCheck::Unopened => {
                        // Proven under a service key newer than this
                        // device's: what's sealed to it needs a fresh grant.
                        let newer = list.states.iter().any(|st| {
                            st.folder == folder
                                && st.version == version
                                && st.service_version.is_some_and(|v| v > s.version)
                        });
                        if newer {
                            s.not_granted
                                .borrow_mut()
                                .insert((folder.to_owned(), version));
                        }
                    }
                }
            }
            states.extend(list.states);
        }
        *s.folder_states.borrow_mut() = states;
        let mut cache = self.za_folders.lock().unwrap();
        let kept = cache.entry(s.account.clone()).or_default();
        let ring = s.ring();
        for (folder, version) in ring.folder_keys() {
            let key = KeyRef::Folder(folder.to_owned(), version);
            if let Ok(k) = ring.private_for(&key) {
                kept.ring
                    .insert_folder(folder, version, zeroize::Zeroizing::new(*k));
            }
        }
        kept.made
            .extend(s.made.borrow().iter().map(|(k, v)| (k.clone(), *v)));
        Ok(())
    }

    /// The keys, with `key` among them where its record opens (listed once
    /// a session when a folder key isn't opened yet).
    fn za_ring<'s>(&self, s: &'s ZaSession, key: &KeyRef) -> Result<std::cell::Ref<'s, KeyRing>> {
        if key.folder().is_some() && !s.ring().has(key) && !s.folders_listed.get() {
            self.za_list_folders(s)?;
        }
        Ok(s.ring.borrow())
    }

    /// What content of a mailbox or collection whose server says `seal_to`
    /// is sealed to here, and its public key: that folder key where it's
    /// opened, its MAC is right and it was made under the current service
    /// key; else the current service key.
    fn za_target(
        &self,
        s: &ZaSession,
        seal_to: Option<&api::SealTo>,
    ) -> Result<(KeyRef, [u8; 32])> {
        if let Some(key) = seal_to
            .and_then(|t| t.key().ok())
            .filter(|k| k.folder().is_some())
        {
            let ring = self.za_ring(s, &key)?;
            let usable = s
                .made
                .borrow()
                .get(&(key.folder().unwrap_or_default().to_owned(), key.version()))
                .is_some_and(|(under, verified)| *verified && *under == s.version);
            if usable && let Ok(private) = ring.private_for(&key) {
                return Ok((key.clone(), crypto::public_of(private)?));
            }
        }
        Ok((KeyRef::Service(s.version), s.public()?))
    }

    /// A stored message, opened with the key its header names.
    pub(super) fn za_open_message(
        &self,
        s: &ZaSession,
        blob_id: &str,
        data: &[u8],
    ) -> Result<Vec<u8>> {
        let (key, _, _) = crypto::message_header(data)?;
        crypto::open_message(&*self.za_ring(s, &key)?, s.server_account, blob_id, data)
            .map_err(|e| s.needs_new_grant(&key, e))
    }
    fn za_open_message_prefix(&self, s: &ZaSession, blob_id: &str, data: &[u8]) -> Result<Vec<u8>> {
        let (key, _, _) = crypto::message_header(data)?;
        crypto::open_message_prefix(&*self.za_ring(s, &key)?, s.server_account, blob_id, data)
            .map_err(|e| s.needs_new_grant(&key, e))
    }
    /// A sealed calendar object or card, opened with the key it names.
    fn za_open_dav(&self, s: &ZaSession, data: &[u8]) -> Result<Vec<u8>> {
        let key = crypto::dav_key(data)?;
        crypto::open_dav(&*self.za_ring(s, &key)?, data).map_err(|e| s.needs_new_grant(&key, e))
    }

    /// Seals a message's content key (`row`'s, sealed to its `fv` and
    /// `folder`) again to what its mailbox's `seal_to` says, as the server
    /// asks after a move: the row then names its new key.
    fn za_rekey_row(
        &self,
        s: &ZaSession,
        id: &str,
        row: &mut ZaRow,
        seal_to: Option<&api::SealTo>,
    ) -> Result<()> {
        if row.ek.is_empty() || !api::valid_blob_id(&row.blob) {
            return Ok(());
        }
        let from = KeyRef::from_parts(
            row.fv,
            (!row.folder.is_empty()).then_some(row.folder.as_str()),
        )?;
        let (to, public) = self.za_target(s, seal_to)?;
        if from == to {
            return Ok(());
        }
        let resealed = crypto::reseal_key(
            &*self.za_ring(s, &from)?,
            &from,
            &crypto::unb64(&row.ek)?,
            s.server_account,
            &row.blob,
            &public,
        )
        .map_err(needs_new_grant)?;
        s.api.rekey(id, &to, &resealed)?;
        row.fv = to.version();
        row.folder = to.folder().unwrap_or_default().to_owned();
        row.ek = crypto::b64(&resealed);
        Ok(())
    }

    /// Moves message `id` (`row`) to mailbox `mb`, with `flags` where they
    /// change too, and seals its content key again where the server asks.
    /// A reseal that fails leaves it sealed to the key it had, which still
    /// opens here: the move stands.
    fn za_move(
        &self,
        s: &ZaSession,
        id: &str,
        row: &mut ZaRow,
        mb: &RemoteMailbox,
        flags: Option<&[String]>,
    ) -> Result<()> {
        let patched = s.api.patch(id, flags, Some(&mb.id))?;
        row.mailbox = mb.id.clone();
        // Its UID there is the server's to say (the next listing).
        row.uid = 0;
        if patched.rekey {
            let seal_to = patched.seal_to.as_ref().or(mb.seal_to.as_ref());
            if let Err(e) = self.za_rekey_row(s, id, row, seal_to) {
                eprintln!("Picacho: a moved zero-access message ({id}) keeps its key: {e:#}");
            }
        }
        Ok(())
    }

    /// Makes and registers folder keys for the mailboxes or collections
    /// `wanting` (their folder names: `m<id>`, `c<id>`), at most
    /// `MAKE_PER_CHECK`: each a fresh keypair whose private half is sealed
    /// to the current service key in its record, with its MAC, registered
    /// with the answer to the server's challenge. Best effort: one that
    /// fails is tried again next check, and none of it stops the check.
    fn za_make_folder_keys(&self, s: &ZaSession, wanting: &[String]) {
        if wanting.is_empty() {
            return;
        }
        if let Err(e) = self.za_list_folders(s) {
            eprintln!("Picacho: folder keys aren't made now: {e:#}");
            return;
        }
        for folder in wanting
            .iter()
            .filter(|f| crypto::valid_folder(f))
            .take(MAKE_PER_CHECK)
        {
            if let Err(e) = self.za_make_folder_key(s, folder) {
                eprintln!("Picacho: no folder key for {folder} yet: {e:#}");
                // The server's key version or this sign-in's scopes: the
                // rest would fail alike.
                if e.downcast_ref::<AccessFailure>().is_some()
                    || e.downcast_ref::<crypto::Unopenable>().is_some()
                {
                    return;
                }
            }
        }
    }
    fn za_make_folder_key(&self, s: &ZaSession, folder: &str) -> Result<()> {
        // The next version of this folder's records.
        let version = s
            .folder_states
            .borrow()
            .iter()
            .filter(|st| st.folder == folder)
            .map(|st| st.version)
            .chain(
                s.made
                    .borrow()
                    .keys()
                    .filter(|(f, _)| f == folder)
                    .map(|(_, v)| *v),
            )
            .max()
            .unwrap_or(0)
            + 1;
        ensure!(
            version <= crypto::MOST_VERSION,
            "too many folder key versions"
        );
        let created = chrono::Utc::now().timestamp();
        let (record, private) =
            crypto::make_record(&s.ring(), s.version, folder, version, created)?;
        let challenge = s.api.folder_challenge(folder, version)?;
        // Sealed to the key this device seals to: else it's behind (or
        // ahead of) the server, and a fresh grant comes first.
        ensure!(challenge.service_version == s.version, crypto::Unopenable);
        let aad = crypto::challenge_aad(
            s.server_account,
            folder,
            version,
            s.version,
            challenge.expires,
        );
        let proof = crypto::answer_challenge(
            s.ring().private(s.version)?,
            &challenge.sealed,
            &aad,
            challenge.expires,
        )?;
        s.api.put_folder(folder, version, &record, &proof)?;
        s.ring
            .borrow_mut()
            .insert_folder(folder, version, private.clone());
        s.made
            .borrow_mut()
            .insert((folder.to_owned(), version), (s.version, true));
        let mut cache = self.za_folders.lock().unwrap();
        let kept = cache.entry(s.account.clone()).or_default();
        kept.ring.insert_folder(folder, version, private);
        kept.made
            .insert((folder.to_owned(), version), (s.version, true));
        Ok(())
    }

    /// The folder names of those of `of` (folder name, what the server
    /// says it seals to) that want a folder key made here: sealed to the
    /// service key, or to a folder key opened here that isn't sealed to
    /// (its MAC wrong, made under an older service key, or not made with
    /// this account's key). One sealed to a folder key not opened here
    /// yet (made by another device) is left. A server that says nothing
    /// (an older one) gets none.
    fn za_wanting<'a>(
        &self,
        s: &ZaSession,
        of: impl Iterator<Item = (String, Option<&'a api::SealTo>)>,
    ) -> Vec<String> {
        let made = s.made.borrow();
        of.filter_map(|(folder, seal_to)| match seal_to?.key().ok()? {
            KeyRef::Service(_) => Some(folder),
            KeyRef::Folder(f, v) => match made.get(&(f, v)) {
                Some((under, verified)) if !(*verified && *under == s.version) => Some(folder),
                _ => None,
            },
        })
        .collect()
    }

    /// A listed message's index, opened. None for one not sealed yet; a
    /// row saying it can't be opened for one that doesn't open (tampered
    /// with, or sealed to keys this device hasn't).
    pub(super) fn za_index(&self, s: &ZaSession, l: &Listed) -> Result<Option<Index>> {
        if !l.sealed {
            return Ok(None);
        }
        let (Some(key), Some(ek), Some(idx)) = (l.key(), l.ek.as_deref(), l.idx.as_deref()) else {
            return Ok(Some(unopenable()));
        };
        if !api::valid_blob_id(&l.blob_id) {
            return Ok(Some(unopenable()));
        }
        let (Ok(ek), Ok(idx)) = (crypto::unb64(ek), crypto::unb64(idx)) else {
            return Ok(Some(unopenable()));
        };
        if idx.len() > index::MOST_INDEX + 64 {
            return Ok(Some(unopenable()));
        }
        let opened = self.za_ring(s, &key).and_then(|ring| {
            crypto::open_index(&ring, s.server_account, &l.blob_id, &key, &ek, &idx)
        });
        match opened.map_err(|e| s.needs_new_grant(&key, e)) {
            Ok(json) => Ok(Some(Index::parse(&json).unwrap_or_else(|_| unopenable()))),
            Err(e) if e.downcast_ref::<AccessFailure>().is_some() => Err(e),
            Err(e) => {
                eprintln!(
                    "Picacho: a zero-access message ({}) doesn't open: {e:#}",
                    l.id
                );
                Ok(Some(unopenable()))
            }
        }
    }

    /// A row for a listed message: the cached one with its flags and
    /// folder brought up to date, or a new one from its index.
    fn za_mail(
        &self,
        a: &Account,
        boxes: &[RemoteMailbox],
        mb: &RemoteMailbox,
        l: &Listed,
        index: &Index,
        pre: Option<&Prefetched>,
    ) -> Result<Mail> {
        let id = row_id(a, &l.id);
        let (folder, remote) = shown_in(boxes, mb);
        let received = l.received();
        let mut mail = match Prefetched::cached(pre, &self.store, &id)? {
            Some(cached) => cached,
            None => {
                let meta = index.meta();
                let first = meta.from.first();
                let mut m = Mail {
                    id,
                    account: a.id.as_str().into(),
                    from: first.map(|f| f.email.clone()).unwrap_or_default().into(),
                    sender: first
                        .map(|f| match f.name.as_deref().map(str::trim) {
                            Some(n) if !n.is_empty() => n.to_owned(),
                            _ => f.email.clone(),
                        })
                        .unwrap_or_default()
                        .into(),
                    to: index::shown(&meta.to).into(),
                    reply_to: index::shown(&meta.reply_to).into(),
                    subject: meta.subject.clone(),
                    snippet: meta.preview.clone(),
                    date: meta.sent.filter(|t| *t > 0).unwrap_or(received),
                    message_id: meta
                        .msgid
                        .as_deref()
                        .filter(|m| !m.is_empty())
                        .map(|m| format!("<{m}>"))
                        .unwrap_or_default(),
                    has_attachments: meta.has_attachment,
                    ..Default::default()
                };
                let refs: Vec<String> = if meta.references.is_empty() {
                    meta.in_reply_to.clone()
                } else {
                    meta.references.clone()
                };
                if !refs.is_empty() {
                    m.set_references(
                        refs.iter()
                            .map(|r| format!("<{}>", r.trim_matches(['<', '>'])))
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
                m.set_cc(index::shown(&meta.cc));
                m.set_bcc(index::shown(&meta.bcc));
                m
            }
        };
        if mail.date <= 0 {
            mail.date = received;
        }
        let flags = Flags(l.flags.clone());
        mail.folder = folder;
        mail.remote_folder = remote.into();
        mail.uid = u32::try_from(l.uid).unwrap_or(0);
        mail.unread = !flags.has("\\Seen");
        mail.starred = flags.has("\\Flagged");
        mail.set_pinned(flags.has(crate::sync::transport::PINNED_KEYWORD));
        mail.answered = flags.has("\\Answered");
        mail.forwarded = flags.has("$Forwarded");
        mail.mdn_sent = flags.has("$MDNSent");
        crate::manage::keywords::read(
            &mut mail,
            crate::manage::keywords::Keywords::from_names(l.flags.iter().map(String::as_str)),
            crate::manage::keywords::attachment_hint(l.flags.iter().map(String::as_str)),
        );
        mail.size = u32::try_from(l.size.max(0)).unwrap_or(u32::MAX);
        if !l.thread_id.is_empty() {
            mail.set_thread_id(format!("za:{}", l.thread_id));
        }
        mail.set_labels(flags.labels());
        Ok(mail)
    }

    /// Saves the rows of one page of a listing (and what the server said
    /// about each); how many were saved, and whether any wasn't sealed yet.
    /// Messages older than `since` that aren't cached are left out.
    fn za_save_page(
        &self,
        a: &Account,
        s: &ZaSession,
        boxes: &[RemoteMailbox],
        mb: &RemoteMailbox,
        listed: &[Listed],
        since: Option<i64>,
    ) -> Result<(usize, bool)> {
        let pre = Prefetched::new(
            &self.store,
            listed.iter().map(|l| row_id(a, &l.id)).collect(),
        )?;
        let mut rows = Vec::with_capacity(listed.len());
        let mut kept = Vec::with_capacity(listed.len());
        let mut unsealed = false;
        for l in listed {
            let Some(index) = self.za_index(s, l)? else {
                unsealed = true;
                continue;
            };
            let id = row_id(a, &l.id);
            if since.is_some_and(|since| l.received() > 0 && l.received() < since)
                && !self.store.has_message(&id)?
            {
                continue;
            }
            rows.push(self.za_mail(a, boxes, mb, l, &index, Some(&pre))?);
            kept.push(ZaRow {
                id,
                mailbox: mb.id.clone(),
                uid: l.uid,
                flags: l.flags.join(" "),
                fv: l.fv.unwrap_or(0),
                folder: l.folder.clone().unwrap_or_default(),
                ek: l.ek.clone().unwrap_or_default(),
                blob: l.blob_id.clone(),
                structure: index.bodystructure.clone(),
            });
        }
        self.store.save_messages(&rows)?;
        self.store.save_za_rows(&a.id, &kept)?;
        Ok((rows.len(), unsealed))
    }

    fn za_listing(&self, a: &Account, mb: &RemoteMailbox) -> Option<Listing> {
        self.store
            .za_mailbox_state(&a.id, &mb.id)
            .ok()
            .flatten()
            .and_then(|d| serde_json::from_str(&d).ok())
    }
    fn save_za_listing(&self, a: &Account, mb: &RemoteMailbox, l: &Listing) -> Result<()> {
        self.store
            .save_za_mailbox_state(&a.id, &mb.id, Some(&serde_json::to_string(l)?))
    }

    /// Brings one server mailbox up to date: its newest `limit` messages
    /// the first time, then what changed since.
    fn sync_za_mailbox(
        &self,
        a: &Account,
        s: &ZaSession,
        boxes: &[RemoteMailbox],
        mb: &RemoteMailbox,
        limit: usize,
    ) -> Result<()> {
        let since = (a.sync.days > 0)
            .then(|| chrono::Utc::now().timestamp() - i64::from(a.sync.days) * 86_400);
        let saved = self.za_listing(a, mb);
        let fresh = saved
            .clone()
            .filter(|l| l.validity == mb.uid_validity && l.days == a.sync.days && l.modseq > 0);
        let Some(mut listing) = fresh else {
            // A new UIDVALIDITY: what was listed before is another mailbox's.
            if saved.is_some_and(|l| l.validity != mb.uid_validity) {
                let ids: Vec<String> = self
                    .store
                    .za_rows_in(&a.id, &mb.id)?
                    .into_iter()
                    .map(|r| r.id)
                    .collect();
                self.store.delete_ids(&a.id, &ids)?;
            }
            // Newest first, down to `limit` or the sync window.
            let baseline = mb.modseq;
            let mut before = i64::from(u32::MAX) + 1;
            let mut listed = 0;
            let mut unsealed = false;
            loop {
                let page = s.newest(&mb.id, before, (limit - listed).clamp(1, api::PAGE))?;
                let older = since.is_some_and(|since| {
                    page.messages
                        .last()
                        .is_some_and(|l| l.received() > 0 && l.received() < since)
                });
                let (saved, waiting) = self.za_save_page(a, s, boxes, mb, &page.messages, since)?;
                unsealed |= waiting;
                listed += saved;
                before = page.before.unwrap_or(0);
                if before == 0 || older || listed >= limit {
                    if older {
                        before = 0;
                    }
                    break;
                }
            }
            if !unsealed {
                self.save_za_listing(
                    a,
                    mb,
                    &Listing {
                        validity: mb.uid_validity,
                        modseq: baseline,
                        before,
                        days: a.sync.days,
                    },
                )?;
            }
            return Ok(());
        };
        // Nothing changed in it since.
        if listing.modseq >= mb.modseq {
            return Ok(());
        }
        let mut cursor: Option<String> = None;
        let mut first = None;
        let mut unsealed = false;
        loop {
            let page = s.changes(&mb.id, listing.modseq, cursor.as_deref())?;
            if page.uid_validity != listing.validity {
                // Changed under us: start over next time.
                self.store.save_za_mailbox_state(&a.id, &mb.id, None)?;
                return Ok(());
            }
            if first.is_none() {
                first = Some(page.modseq);
                // Gone from it (deleted, or moved elsewhere).
                let gone = self.store.za_ids_by_uid(&a.id, &mb.id, &page.vanished)?;
                if !gone.is_empty() {
                    self.store.delete_ids(&a.id, &gone)?;
                    let gone: HashSet<&String> = gone.iter().collect();
                    self.readable
                        .lock()
                        .unwrap()
                        .retain(|id, _| !gone.contains(id));
                }
            }
            let (_, waiting) = self.za_save_page(a, s, boxes, mb, &page.messages, since)?;
            unsealed |= waiting;
            match page.cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        // Taken before the first page: anything changed while paging is
        // asked for again next time rather than missed.
        if !unsealed && let Some(modseq) = first {
            listing.modseq = modseq.max(listing.modseq);
            self.save_za_listing(a, mb, &listing)?;
        }
        Ok(())
    }

    /// Brings a mailbox up to date (every mailbox for All Mail and Starred).
    pub(super) fn sync_za(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        // Drafts are kept on this computer (`sync_drafts_za`), as with IMAP.
        if mailbox.folder() == Folder::Drafts {
            return Ok(vec![]);
        }
        // Changes made while offline reach the server before anything is read.
        self.replay_offline_za(a)?;
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        self.za_keys_said(a, &s)?;
        let _ = self.store.save_folders(&a.id, &remote_folders(&boxes));
        // Folder keys for mailboxes the server seals to the service key.
        let wanting = self.za_wanting(&s, boxes.iter().map(|b| (b.id.clone(), b.seal_to.as_ref())));
        if !wanting.is_empty() {
            self.za_make_folder_keys(&s, &wanting);
            s.reload();
        }
        let targets: Vec<&RemoteMailbox> = match mailbox.folder() {
            Folder::All | Folder::Starred => boxes
                .iter()
                .filter(|b| shown_in(&boxes, b).0 != Folder::Drafts)
                .collect(),
            _ => vec![
                mailbox_for(&boxes, mailbox)
                    .with_context(|| t!("zero-access-no-such-mailbox", name = mailbox.key()))?,
            ],
        };
        for mb in targets {
            self.sync_za_mailbox(a, &s, &boxes, mb, limit)
                .map_err(needs_new_grant)?;
        }
        // Old keys' messages resealed to the new key, a little each time.
        if let Err(e) = self.reseal_za(a, &s) {
            eprintln!("Picacho: resealing zero-access mail to the new key paused: {e:#}");
        }
        self.store.newest(&a.id, mailbox.clone(), limit)
    }

    /// Lists `batch` more of a mailbox's older messages, newest first.
    pub(super) fn catalog_za(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        batch: usize,
    ) -> Result<Catalog> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let Some(mb) = mailbox_for(&boxes, mailbox) else {
            return Ok(Catalog::default());
        };
        let total = usize::try_from(mb.total.max(0)).unwrap_or(0);
        let cached = self.store.count_messages(&a.id, mailbox.clone())?;
        let Some(mut listing) = self
            .za_listing(a, mb)
            .filter(|l| l.validity == mb.uid_validity)
        else {
            // Not listed at all yet: the next sync does it.
            return Ok(Catalog {
                cataloged: cached,
                total: total.max(cached),
                ..Default::default()
            });
        };
        if listing.before <= 0 {
            return Ok(Catalog {
                cataloged: total.max(cached),
                total: total.max(cached),
                ..Default::default()
            });
        }
        let since = (a.sync.days > 0)
            .then(|| chrono::Utc::now().timestamp() - i64::from(a.sync.days) * 86_400);
        let page = s.newest(&mb.id, listing.before, batch.clamp(1, api::PAGE))?;
        let ids: Vec<String> = page.messages.iter().map(|l| row_id(a, &l.id)).collect();
        let older = since.is_some_and(|since| {
            page.messages
                .last()
                .is_some_and(|l| l.received() > 0 && l.received() < since)
        });
        let (_, unsealed) = self.za_save_page(a, &s, &boxes, mb, &page.messages, since)?;
        if !unsealed {
            listing.before = if older { 0 } else { page.before.unwrap_or(0) };
            self.save_za_listing(a, mb, &listing)?;
        }
        let added: Vec<Mail> = self.store.messages_by_ids(&ids)?.into_values().collect();
        let cataloged = self.store.count_messages(&a.id, mailbox.clone())?;
        let done = listing.before <= 0;
        Ok(Catalog {
            cataloged: if done {
                total.max(cataloged)
            } else {
                cataloged
            },
            total: total.max(cataloged),
            added,
            layout: None,
        })
    }

    /// Downloads one message, opens it, and caches its source.
    pub(super) fn download_za(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let raw = self.fetch_za(a, m)?;
        self.store.save_raw(&m.id, &raw)?;
        Ok(raw)
    }
    /// `download_za` without caching it.
    fn fetch_za(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let id = za_id(a, m).with_context(|| t!("zero-access-not-from-this-account"))?;
        let row = self
            .store
            .za_row(&m.id)?
            .with_context(|| t!("zero-access-not-listed-yet"))?;
        ensure!(
            api::valid_blob_id(&row.blob),
            t!("zero-access-not-listed-yet")
        );
        let s = self.za_session(a)?;
        let sealed = s.api.blob(id)?;
        self.note_traffic(a, sealed.len());
        let raw = self.za_open_message(&s, &row.blob, &sealed)?;
        ensure!(
            raw.len() <= large::MAX_DOWNLOAD.max(MAX_MESSAGE),
            t!("zero-access-message-too-large")
        );
        Ok(raw)
    }

    /// Background downloads: up to `max` messages only listed so far.
    pub(super) fn download_batch_za(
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
            // Someone is opening a message: let them go first.
            if stored > 0 && self.someone_waiting(&a.id) {
                break;
            }
            // Mail with attachments: its text alone now, the attachments
            // when it is opened (`Prefetch::Text`).
            let raw = if plan.prefetch_of(&m) == Prefetch::Text && m.has_attachments {
                match self.za_text_ahead(a, &m)? {
                    ZaAhead::Whole(raw) => raw,
                    ZaAhead::Text(next) => {
                        if let Some(row) = text_only_row(&m, *next) {
                            self.store.save_messages(std::slice::from_ref(&row))?;
                            stored += 1;
                        }
                        continue;
                    }
                    ZaAhead::Later => continue,
                }
            } else {
                self.fetch_za(a, &m)?
            };
            let row = crate::sync::mime::parse_message_summary(
                &raw,
                a,
                &m.id,
                m.folder,
                &m.remote_folder,
                m.uid,
            )
            .ok()
            .map(|parsed| Mail {
                unread: m.unread,
                starred: m.starred,
                size: m.size,
                answered: m.answered,
                forwarded: m.forwarded,
                mdn_sent: m.mdn_sent,
                ..parsed
            })
            .map(|mut next| {
                next.set_shared_labels(m.labels());
                next.set_thread_id(m.thread_id().to_owned());
                next.set_pinned(m.pinned());
                next.set_keywords(m.keywords());
                next
            });
            saving.push(&m.id, raw, row)?;
            stored += 1;
        }
        saving.finish()?;
        Ok(stored)
    }

    /// Reads a message with attachments ahead of time without them, where
    /// it can: its structure (from its sealed index) says how far into it
    /// its text ends, and only the chunks up to there download (a byte
    /// range; each chunk opens alone). The text is kept only where it ends,
    /// a delimiter after it, inside what downloaded and opened.
    pub(super) fn za_text_ahead(&self, a: &Account, m: &Mail) -> Result<ZaAhead> {
        use crate::sync::transport::{Leaf, carries_files, leaves_of_text};
        let id = za_id(a, m).with_context(|| t!("zero-access-not-from-this-account"))?;
        let row = self
            .store
            .za_row(&m.id)?
            .with_context(|| t!("zero-access-not-listed-yet"))?;
        ensure!(
            api::valid_blob_id(&row.blob),
            t!("zero-access-not-listed-yet")
        );
        // Without its structure, nothing says where its text is.
        let Some(leaves) = leaves_of_text(&row.structure) else {
            return Ok(ZaAhead::Later);
        };
        if !carries_files(&leaves) {
            return Ok(ZaAhead::Whole(self.fetch_za(a, m)?));
        }
        let text = |l: &Leaf| !l.attachment && l.filename.is_none() && l.mime.starts_with("text/");
        let Some(last) = leaves
            .iter()
            .rposition(|l| text(l) && matches!(l.mime.as_str(), "text/plain" | "text/html"))
        else {
            return Ok(ZaAhead::Later);
        };
        // What comes before the end of its text: the parts up to there,
        // their headers and delimiters, and the message's own header.
        let estimate =
            leaves[..=last].iter().map(|l| l.size).sum::<usize>() + 32 * 1024 + 1024 * (last + 1);
        let ek = crypto::unb64(&row.ek).map(|k| k.len()).unwrap_or(256);
        let key = KeyRef::from_parts(
            row.fv,
            (!row.folder.is_empty()).then_some(row.folder.as_str()),
        )
        .unwrap_or(KeyRef::Service(row.fv));
        let s = self.za_session(a)?;
        for want in [estimate, estimate.saturating_mul(4)] {
            if want > MOST_AHEAD {
                break;
            }
            let bytes =
                (crypto::message_header_len(&key, ek) + crypto::file_bytes_for(want)) as u64;
            let (data, total) = s.api.blob_prefix(id, bytes)?;
            self.note_traffic(a, data.len());
            if data.len() as u64 >= total {
                let raw = self.za_open_message(&s, &row.blob, &data)?;
                return Ok(ZaAhead::Whole(raw));
            }
            let plain = self.za_open_message_prefix(&s, &row.blob, &data)?;
            if let Some(next) = text_of_prefix(a, m, &plain, &leaves)? {
                return Ok(ZaAhead::Text(Box::new(next)));
            }
        }
        Ok(ZaAhead::Later)
    }

    /// Makes a change at the server: flags (all of a message's, as they
    /// are kept), or a move.    /// Makes a change at the server: flags (all of a message's, as they
    /// are kept), or a move.
    pub(super) fn change_za(&self, a: &Account, current: &[Mail], change: &Change) -> Result<()> {
        if current.iter().all(|m| za_id(a, m).is_none()) {
            return Ok(());
        }
        let s = self.za_session(a)?;
        let target = match change {
            Change::Move(folder) => Some(
                mailbox_for(&s.boxes()?, &Mailbox::Standard(*folder))
                    .cloned()
                    .with_context(|| t!("zero-access-no-such-mailbox", name = folder.label()))?,
            ),
            Change::MoveTo(name) => Some(
                mailbox_for(&s.boxes()?, &Mailbox::Remote(name.clone()))
                    .cloned()
                    .with_context(|| t!("zero-access-no-such-mailbox", name = name))?,
            ),
            Change::Label(label, _) => {
                ensure!(
                    index::valid_label(label),
                    t!("zero-access-label-not-allowed", label = label)
                );
                None
            }
            _ => None,
        };
        for m in current {
            let Some(id) = za_id(a, m) else { continue };
            let Some(mut row) = self.store.za_row(&m.id)? else {
                continue;
            };
            if let Some(mb) = &target {
                if row.mailbox == mb.id {
                    continue;
                }
                // A pin stays with its folder: unpinned as it moves.
                let mut flags = Flags::parse(&row.flags);
                let unpinned = flags.has(crate::sync::transport::PINNED_KEYWORD);
                if unpinned {
                    flags.set(crate::sync::transport::PINNED_KEYWORD, false);
                }
                self.za_move(&s, id, &mut row, mb, unpinned.then_some(&flags.0))?;
                if unpinned {
                    row.flags = flags.joined();
                }
            } else {
                let mut flags = Flags::parse(&row.flags);
                match change {
                    Change::Read(read) => flags.set("\\Seen", *read),
                    Change::Star(star) => {
                        flags.set("\\Flagged", *star);
                        // RFC 9979 §3.2: the flag's color goes with it.
                        for k in Keywords::FLAG_COLOR.names().filter(|_| !star) {
                            flags.set(k, false);
                        }
                    }
                    Change::Keywords { add, remove } => {
                        for k in remove.names() {
                            flags.set(k, false);
                        }
                        for k in add.names() {
                            flags.set(k, true);
                        }
                    }
                    Change::Pin(pin) => flags.set(crate::sync::transport::PINNED_KEYWORD, *pin),
                    Change::Label(label, add) => flags.set(label, *add),
                    Change::Mark(Mark::Answered) => flags.set("\\Answered", true),
                    Change::Mark(Mark::Forwarded) => flags.set("$Forwarded", true),
                    Change::Mark(Mark::ReceiptHandled) => flags.set("$MDNSent", true),
                    Change::Move(_) | Change::MoveTo(_) => {}
                }
                let joined = flags.joined();
                if joined == row.flags {
                    continue;
                }
                s.api.patch(id, Some(&flags.0), None)?;
                row.flags = joined;
            }
            self.store.save_za_rows(&a.id, std::slice::from_ref(&row))?;
        }
        Ok(())
    }
    pub(super) fn replay_offline_za(&self, a: &Account) -> Result<()> {
        self.replay_offline_with(a, |mails, change| self.change_za(a, mails, change))
    }

    /// Deletes messages for good at the server.
    pub(super) fn delete_za(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        if mails.iter().any(|m| za_id(a, m).is_some()) {
            let s = self.za_session(a)?;
            for m in mails {
                if let Some(id) = za_id(a, m) {
                    s.api.delete(id)?;
                }
            }
        }
        self.store.commit_changes(mails, true)
    }

    /// Goes through a server mailbox's messages newest first, one page at
    /// a time (never the whole mailbox in memory), up to `MOST`; whether
    /// it went through all of them.
    pub(super) fn za_each_page(
        &self,
        s: &ZaSession,
        mb: &RemoteMailbox,
        mut each: impl FnMut(&[Listed]) -> Result<()>,
    ) -> Result<bool> {
        let mut seen = 0;
        let mut before = i64::from(u32::MAX) + 1;
        loop {
            if seen >= MOST {
                return Ok(false);
            }
            let page = s.newest(&mb.id, before, api::PAGE)?;
            seen += page.messages.len();
            each(&page.messages)?;
            match page.before {
                Some(next) => before = next,
                None => return Ok(true),
            }
        }
    }

    /// Deletes everything in Trash or Spam for good.
    pub(super) fn empty_za(&self, a: &Account, folder: Folder) -> Result<usize> {
        let mailbox = Mailbox::Standard(folder);
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let mut count = 0;
        if let Some(mb) = mailbox_for(&boxes, &mailbox) {
            // Paged by UID, below what was deleted: deleting doesn't move
            // the pages still to come.
            self.za_each_page(&s, mb, |page| {
                for l in page {
                    s.api.delete(&l.id)?;
                    count += 1;
                }
                Ok(())
            })?;
        }
        // Deleted where they are, without reading them.
        self.store.delete_mailbox(&a.id, mailbox)?;
        Ok(count)
    }

    /// Marks everything unread in a mailbox read at the server, listed here or not.
    pub(super) fn mark_all_read_za(&self, a: &Account, mailbox: &Mailbox) -> Result<()> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let targets: Vec<&RemoteMailbox> = match mailbox.folder() {
            Folder::All => boxes.iter().collect(),
            _ => mailbox_for(&boxes, mailbox).into_iter().collect(),
        };
        for mb in targets {
            self.za_each_page(&s, mb, |page| {
                for l in page {
                    let mut flags = Flags(l.flags.clone());
                    if flags.has("\\Seen") {
                        continue;
                    }
                    flags.set("\\Seen", true);
                    s.api.patch(&l.id, Some(&flags.0), None)?;
                    if let Some(mut row) = self.store.za_row(&row_id(a, &l.id))? {
                        row.flags = flags.joined();
                        self.store.save_za_rows(&a.id, std::slice::from_ref(&row))?;
                    }
                }
                Ok(())
            })?;
        }
        self.store.mark_mailbox_read(&a.id, mailbox.clone())
    }

    /// Seals `raw` and stores it in server mailbox `mb` with `flags`; its
    /// server id.
    pub(super) fn append_za(
        &self,
        s: &ZaSession,
        mb: &RemoteMailbox,
        raw: &[u8],
        flags: &[String],
    ) -> Result<String> {
        self.append_za_as(s, mb, raw, flags, &crypto::blob_id())
    }
    /// `append_za`, sealed under `blob_id`, which opens it again.
    fn append_za_as(
        &self,
        s: &ZaSession,
        mb: &RemoteMailbox,
        raw: &[u8],
        flags: &[String],
        blob_id: &str,
    ) -> Result<String> {
        ensure!(
            raw.len() <= MAX_MESSAGE,
            t!("zero-access-message-too-large")
        );
        let index = Index::of(raw);
        // To the mailbox's folder key where there's one to seal to.
        let (key, public) = self.za_target(s, mb.seal_to.as_ref())?;
        let sealed =
            crypto::seal_message(&public, s.server_account, blob_id, raw, &index.to_json())?;
        let (msgid, refs) = index.hashes(s.server_account);
        let received = index
            .meta()
            .sent
            .filter(|t| *t > 0)
            .unwrap_or_else(|| chrono::Utc::now().timestamp());
        let appended = s.api.append(&api::Append {
            mailbox: &mb.id,
            blob_id,
            key: &key,
            ek: &sealed.ek,
            idx: &sealed.idx,
            file: &sealed.file,
            flags,
            received_at: received,
            message_id_hash: &msgid,
            reference_hashes: &refs,
        })?;
        Ok(appended.id)
    }

    /// Saves a sealed copy of a sent message in Sent.
    pub(super) fn file_sent_copy_za(&self, a: &Account, raw: &[u8]) -> Result<()> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let sent = mailbox_for(&boxes, &Mailbox::Standard(Folder::Sent))
            .with_context(|| t!("zero-access-no-such-mailbox", name = Folder::Sent.label()))?;
        self.append_za(&s, sent, raw, &["\\Seen".to_owned()])
            .map(|_| ())
    }
    fn file_queued_sent_copies_za(&self, a: &Account) -> Result<usize> {
        self.file_queued_sent_copies_with(a, |raw| self.file_sent_copy_za(a, raw))
    }

    /// Hands a finished message to the server to deliver.
    pub(super) fn send_za(
        &self,
        a: &Account,
        from: &str,
        to: &[String],
        raw: &[u8],
        hold_until: Option<i64>,
    ) -> Result<()> {
        let s = self.za_session(a)?;
        s.api.send_message(from, to, raw, a.require_tls, hold_until)
    }

    /// Keeps the account's drafts and the server's Drafts in step, as for
    /// Proton (`sync_drafts_proton`): drafts written here are sealed and
    /// uploaded (replacing their earlier copy), drafts written elsewhere
    /// appear here, and drafts sent or deleted on either side go from the
    /// other. A draft changed here since its last upload is never thrown away.
    pub(super) fn sync_drafts_za(&self, a: &Account) -> Result<usize> {
        let _ = self.file_queued_sent_copies_za(a);
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let Some(drafts_box) = mailbox_for(&boxes, &Mailbox::Standard(Folder::Drafts)).cloned()
        else {
            return Ok(0);
        };
        // Drafts sent or deleted here: their copies at the server go.
        let pending = self.draft_removals(&a.id);
        for id in pending.iter().filter_map(za_draft) {
            if let Err(e) = s.api.delete(id)
                && crate::sync::retry::later(&e)
            {
                return Err(e);
            }
        }
        self.clear_draft_removals(&a.id, &pending)?;
        // Only what's needed of each: its id and blob.
        let mut listed: Vec<(String, String, bool)> = Vec::new();
        let complete = self.za_each_page(&s, &drafts_box, |page| {
            listed.extend(
                page.iter()
                    .map(|l| (l.id.clone(), l.blob_id.clone(), l.sealed)),
            );
            Ok(())
        })?;
        let on_server: HashSet<&str> = listed.iter().map(|(id, _, _)| id.as_str()).collect();
        let mut changed = 0;
        let mut locals = self.store.drafts(&a.id)?;
        // Copies gone from the server: unchanged drafts go here too;
        // changed ones upload again.
        for d in &mut locals {
            let Some(id) = d.remote.as_ref().and_then(za_draft) else {
                continue;
            };
            if !complete || on_server.contains(id) {
                continue;
            }
            if d.uploaded == d.fingerprint() {
                self.store.delete_draft(&d.id)?;
                let _ = crate::sys::fs::remove_dir_all(self.draft_files(&d.id));
                d.id.clear();
                changed += 1;
            } else {
                d.remote = None;
            }
        }
        locals.retain(|d| !d.id.is_empty());
        // Drafts written elsewhere.
        let claimed: HashSet<String> = locals
            .iter()
            .filter_map(|d| d.remote.as_ref().and_then(za_draft).map(str::to_owned))
            .collect();
        for (id, blob, sealed) in &listed {
            if claimed.contains(id) || !sealed || !api::valid_blob_id(blob) {
                continue;
            }
            let stored = s.api.blob(id)?;
            let raw = self.za_open_message(&s, blob, &stored)?;
            ensure!(
                raw.len() <= MAX_MESSAGE,
                t!("zero-access-message-too-large")
            );
            let mut d = self.draft_from(a, &uuid::Uuid::new_v4().to_string(), &raw)?;
            d.remote = Some(za_remote(id));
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
            // A draft to be encrypted without a key of yours stays here.
            if d.encrypt && self.draft_seal(a, d)?.is_none() {
                if let Some(old) = d.remote.as_ref().and_then(za_draft) {
                    if let Err(e) = s.api.delete(old)
                        && crate::sync::retry::later(&e)
                    {
                        return Err(e);
                    }
                    self.keep_draft_here(d)?;
                }
                continue;
            }
            let raw = crate::sync::smtp::build(a, d, true)?.formatted()?;
            let id = self.append_za(
                &s,
                &drafts_box,
                &raw,
                &["\\Draft".to_owned(), "\\Seen".to_owned()],
            )?;
            if let Some(old) = d.remote.as_ref().and_then(za_draft) {
                let _ = s.api.delete(old);
            }
            if !self.finish_draft_upload(d, za_remote(&id), fingerprint)?
                && s.api.delete(&id).is_err()
            {
                // Discarded while uploading: its new copy goes too.
                self.queue_draft_removal(&a.id, za_remote(&id))?;
            }
        }
        Ok(changed)
    }

    // Folders.

    pub(super) fn create_folder_za(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        let leaf = leaf.trim();
        ensure!(
            !leaf.is_empty() && !leaf.contains('/') && !leaf.chars().any(char::is_control),
            t!("zero-access-folder-name-not-allowed")
        );
        let s = self.za_session(a)?;
        let name = match parent {
            Some(p) => format!("{p}/{leaf}"),
            None => leaf.to_owned(),
        };
        s.api.create_mailbox(&name)?;
        s.reload();
        let folders = remote_folders(&s.boxes()?);
        self.store.save_folders(&a.id, &folders)?;
        Ok(FolderChange {
            moved: Vec::new(),
            folders,
        })
    }

    pub(super) fn rename_folder_za(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let leaf = leaf.trim();
        ensure!(
            !leaf.is_empty() && !leaf.contains('/') && !leaf.chars().any(char::is_control),
            t!("zero-access-folder-name-not-allowed")
        );
        let s = self.za_session(a)?;
        let before = s.boxes()?;
        let mb = mailbox_for(&before, &Mailbox::Remote(name.to_owned()))
            .with_context(|| t!("zero-access-no-such-mailbox", name = name))?;
        let renamed = match name.rsplit_once('/') {
            Some((parent, _)) => format!("{parent}/{leaf}"),
            None => leaf.to_owned(),
        };
        s.api.rename_mailbox(&mb.id, &renamed)?;
        s.reload();
        let after = s.boxes()?;
        // The folder and those inside it, by id: (old name, new name).
        let moved: Vec<(String, String)> = before
            .iter()
            .filter_map(|old| {
                let new = after.iter().find(|n| n.id == old.id)?;
                (new.name != old.name).then(|| (old.name.clone(), new.name.clone()))
            })
            .collect();
        let folders = remote_folders(&after);
        self.store.save_folders(&a.id, &folders)?;
        // Rows keep their ids; only the folder they show in is renamed.
        self.store.rename_remotes(&a.id, &moved)?;
        Ok(FolderChange { moved, folders })
    }

    pub(super) fn delete_folder_za(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let mb = mailbox_for(&boxes, &Mailbox::Remote(name.to_owned()))
            .with_context(|| t!("zero-access-no-such-mailbox", name = name))?;
        s.api.delete_mailbox(&mb.id)?;
        self.store.save_za_mailbox_state(&a.id, &mb.id, None)?;
        s.reload();
        let folders = remote_folders(&s.boxes()?);
        self.store.save_folders(&a.id, &folders)?;
        self.store
            .delete_mailbox(&a.id, Mailbox::Remote(name.to_owned()))?;
        Ok(folders)
    }

    /// Checks a zero-access sign-in: its keys are there, and the server
    /// knows the account as zero-access and lists its mailboxes.
    pub(super) fn check_za(&self, secret: &Secret) -> Result<()> {
        let ring = KeyRing::from_json(&secret.za_keys)?;
        ensure!(!ring.is_empty(), t!("zero-access-no-keys"));
        let api = Api::new(&self.za_base(), &secret.access_token, self.tls_connector()?)?;
        api.mailboxes()?;
        Ok(())
    }

    /// Signs in to Pinal Accounts in the browser, asking for a key grant
    /// (`sync::za::grant`): the account as Pinal issues it (reconnecting
    /// keeps its place, settings and names), its tokens, and, where Mail
    /// is zero-access, its keys, checked and kept with the tokens. `extra`:
    /// scopes asked for on top of mail's (calendars and contacts).
    pub(super) fn pinal_sign_in(
        &self,
        account: &Account,
        extra: &[&str],
        cancel: &Arc<AtomicBool>,
    ) -> Result<(Account, Secret)> {
        use crate::sync::za::grant;
        let key = grant::SignInKey::new();
        let previous = (!account.id.is_empty())
            .then(|| self.saved_credentials(&account.id).ok())
            .flatten();
        // Access given before (calendars, contacts) is asked for again.
        let mut asked: Vec<String> = extra.iter().map(|s| (*s).to_owned()).collect();
        if let Some(p) = &previous {
            for s in p.extra_scopes.split_whitespace() {
                if crate::sync::oauth::PINAL_PIM_SCOPES.contains(&s)
                    && !asked.iter().any(|a| a == s)
                {
                    asked.push(s.to_owned());
                }
            }
        }
        let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
        let zk_pub = key.zk_pub();
        *self.sign_in_code.lock().unwrap() = Some(key.code());
        let signed = crate::sync::oauth::pinal(
            &account.email,
            crate::sync::oauth::PinalAsk {
                zk_pub: Some(&zk_pub),
                extra: &asked,
            },
            cancel.clone(),
            &|| self.step(cancel, SignInStep::Finishing),
        );
        self.sign_in_code.lock().unwrap().take();
        let signed = signed?;
        ensure!(
            account.email.is_empty() || account.email.eq_ignore_ascii_case(&signed.who.email),
            t!("manage-backend-choose-the-same-email-address-to")
        );
        let issued = crate::sync::oauth::pinal_account(&signed.who.email, &signed.who.name);
        let mut next = Account {
            id: account.id.clone(),
            sync: account.sync,
            nickname: account.nickname.clone(),
            identities: account.identities.clone(),
            reply_to: account.reply_to.clone(),
            read_receipts: account.read_receipts,
            delivery_receipts: account.delivery_receipts,
            name: if account.name.is_empty() || account.name == account.email {
                issued.name.clone()
            } else {
                account.name.clone()
            },
            ..issued
        };
        let pinned: Option<[u8; 32]> = previous
            .as_ref()
            .and_then(|p| crypto::unb64(&p.za_identity).ok())
            .and_then(|k| k.try_into().ok());
        let found = grant::fetch(
            &crate::sync::oauth::pinal_origin(),
            &key,
            &crate::sync::oauth::pinal_client_id(),
            &signed.secret.access_token,
            &signed.subject,
            pinned.as_ref(),
        )?;
        ensure!(
            !cancel.load(Ordering::Relaxed),
            t!("manage-backend-sign-in-cancelled")
        );
        let mut secret = signed.secret;
        secret.za_identity = previous
            .as_ref()
            .map(|p| p.za_identity.clone())
            .unwrap_or_default();
        if let Some(g) = found {
            let old = account.zero_access.clone().unwrap_or_default();
            // Keys granted before (older versions not yet resealed away) stay.
            let mut ring = previous
                .as_ref()
                .filter(|p| !p.za_keys.is_empty())
                .and_then(|p| KeyRing::from_json(&p.za_keys).ok())
                .unwrap_or_default();
            ring.merge(&g.ring);
            ring.forget(&old.retired);
            secret.za_keys = ring.to_json().to_string();
            // Folder keys are opened again with the keys this grant gave.
            self.za_folders.lock().unwrap().remove(&account.id);
            secret.za_identity = crypto::b64(&g.identity);
            next.zero_access = Some(ZeroAccess {
                mode: g.mode,
                version: g.version,
                server_account: old.server_account,
                app_password: false,
                retired: old.retired.into_iter().filter(|v| *v < g.version).collect(),
            });
            // Pinal Accounts has the keys, but the mail server doesn't know
            // the account as zero-access yet (nothing has arrived since):
            // IMAP still reads it. Signing in again once it does switches.
            if let Err(e) = self.check_za(&secret)
                && e.downcast_ref::<api::NotZeroAccess>().is_some()
            {
                next.zero_access = None;
            }
        }
        Ok((next, secret))
    }

    /// Open mode: reads a zero-access account over IMAP and SMTP with an
    /// app password made in Pinal's Privacy tab, as other mail apps do,
    /// instead of opening it here. Its tokens and keys stay in the keychain
    /// for calendars, contacts and going back (`connect`, signing in again).
    pub fn use_pinal_app_password(&self, a: &Account, password: &str) -> Result<Account> {
        let za = a
            .zero_access
            .clone()
            .filter(|_| a.service == Service::Pinal)
            .with_context(|| t!("zero-access-not-zero-access"))?;
        // The mode kept here is the last grant's; the server says whether
        // Mail is in Open mode now, by taking the app password or not.
        let password = password.trim();
        ensure!(
            api::looks_like_app_password(password),
            t!("zero-access-not-an-app-password")
        );
        let next = Account {
            oauth: false,
            zero_access: Some(ZeroAccess {
                app_password: true,
                mode: crate::sync::za::grant::Mode::Open,
                ..za
            }),
            ..a.clone()
        };
        let mut secret = self.credentials(a)?;
        secret.password = password.to_owned();
        // The mailbox opens with it before anything is saved.
        self.check_login(&next, &mut secret)
            .map_err(|e| e.context(t!("zero-access-app-passwords-need-open-mode")))?;
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.save_credentials(&a.id, &secret)?;
            self.store.save_account(&next)?;
        }
        self.forget_reached_mail(&next)?;
        Ok(next)
    }

    /// Forgets the mail cached the way an account reached its mailbox
    /// before (its messages have other ids now); the next check lists it
    /// again. Drafts are kept and upload the new way.
    pub(super) fn forget_reached_mail(&self, a: &Account) -> Result<()> {
        self.stop_watching(&a.id);
        self.disconnect(&a.id);
        self.layouts
            .lock()
            .unwrap()
            .retain(|(account, _), _| account != &a.id);
        self.store.forget_mail(&a.id)?;
        let mine = format!("{}:", a.id);
        self.readable
            .lock()
            .unwrap()
            .retain(|_, m| m.account != a.id);
        self.readable_order
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        self.layouts_changed(&a.id);
        Ok(())
    }

    // Key rotation.

    /// After a key rotation (a newer version granted), reseals the content
    /// keys of messages sealed to older versions, or to folder keys made
    /// under them (whose records only an old key opens), to what their
    /// mailbox's content is sealed to now, a few pages each time; once a
    /// pass over every mailbox (and the calendars and contacts, where this
    /// sign-in reaches them) finds nothing sealed so, has Pinal Accounts
    /// retire the old versions, and forgets their keys.
    ///
    /// Retiring deletes the keys for good, so the pass that resealed isn't
    /// taken as proof: mail moved meanwhile may have kept its old key in a
    /// mailbox already done.
    fn reseal_za(&self, a: &Account, s: &ZaSession) -> Result<()> {
        let za = a.zero_access.clone().unwrap_or_default();
        let old: Vec<u64> = s
            .ring()
            .versions()
            .filter(|v| *v < s.version && !za.retired.contains(v))
            .collect();
        // The server caches the version it seals to for a minute: until it
        // says the new one, mail still arrives sealed to the old.
        let behind = s.keys.get().1.is_some_and(|v| v < s.version);
        if old.is_empty() || behind {
            return Ok(());
        }
        // Which folder keys were made under which service key.
        self.za_list_folders(s)?;
        let key = format!("za_reseal:{}", a.id);
        #[derive(Default, Serialize, Deserialize)]
        struct Progress {
            version: u64,
            done: Vec<String>,
            before: i64,
            dav: bool,
            #[serde(default)]
            resealed: bool,
            /// When a pass found nothing left, seconds since the epoch.
            #[serde(default)]
            clean: i64,
        }
        let now = chrono::Utc::now().timestamp();
        let mut progress: Progress = self
            .store
            .preference(&key)
            .and_then(|p| serde_json::from_str(&p).ok())
            .filter(|p: &Progress| p.version == s.version)
            // Pinal Accounts refused for long: look again before asking.
            .filter(|p| p.clean == 0 || now - p.clean < 3600)
            .unwrap_or_else(|| Progress {
                version: s.version,
                ..Default::default()
            });
        let boxes = s.boxes()?;
        // A few pages each time: the next sync carries on.
        let mut pages = 0;
        for mb in &boxes {
            if progress.done.contains(&mb.id) {
                continue;
            }
            if progress.before <= 0 {
                progress.before = i64::from(u32::MAX) + 1;
            }
            loop {
                if pages >= 4 {
                    self.store
                        .set_preference(&key, &serde_json::to_string(&progress)?)?;
                    return Ok(());
                }
                pages += 1;
                let page = s.newest(&mb.id, progress.before, api::PAGE)?;
                let (to, public) = self.za_target(s, mb.seal_to.as_ref())?;
                for l in &page.messages {
                    let (Some(from), Some(ek)) = (l.key(), l.ek.as_deref()) else {
                        continue;
                    };
                    if s.current(&from) || !api::valid_blob_id(&l.blob_id) {
                        continue;
                    }
                    let resealed = crypto::reseal_key(
                        &*self.za_ring(s, &from)?,
                        &from,
                        &crypto::unb64(ek)?,
                        s.server_account,
                        &l.blob_id,
                        &public,
                    )?;
                    s.api.rekey(&l.id, &to, &resealed)?;
                    progress.resealed = true;
                    if let Some(mut row) = self.store.za_row(&row_id(a, &l.id))? {
                        row.fv = to.version();
                        row.folder = to.folder().unwrap_or_default().to_owned();
                        row.ek = crypto::b64(&resealed);
                        self.store.save_za_rows(&a.id, std::slice::from_ref(&row))?;
                    }
                }
                match page.before {
                    Some(next) => progress.before = next,
                    None => break,
                }
            }
            progress.done.push(mb.id.clone());
            progress.before = 0;
        }
        // Calendars and contacts are sealed to the same keys.
        if !progress.dav {
            match self.reseal_za_dav(s) {
                Ok(resealed) => {
                    progress.dav = true;
                    progress.resealed |= resealed;
                }
                Err(e) => {
                    // Without calendar and contacts access, nothing old can
                    // be said to be gone: the old keys stay.
                    self.store
                        .set_preference(&key, &serde_json::to_string(&progress)?)?;
                    return Err(e);
                }
            }
        }
        if progress.resealed {
            progress = Progress {
                version: s.version,
                ..Default::default()
            };
        } else if progress.clean == 0 {
            progress.clean = now;
        }
        self.store
            .set_preference(&key, &serde_json::to_string(&progress)?)?;
        if progress.clean == 0 {
            return Ok(());
        }
        let secret = self.credentials(a)?;
        crate::sync::za::grant::retire(&self.za_accounts(), &secret.access_token, s.version)?;
        // The retired keys are forgotten here too (tests keep theirs: the
        // keychain is the system's).
        let mut kept = KeyRing::from_json(&secret.za_keys)?;
        kept.forget(&old);
        let mut next = secret;
        next.za_keys = kept.to_json().to_string();
        #[cfg(test)]
        let keep = self.test_secret.is_none();
        #[cfg(not(test))]
        let keep = true;
        if keep {
            self.save_credentials(&a.id, &next)?;
        }
        self.update_za(a, |z| z.retired.extend(old.iter().copied()))?;
        self.store.remove_preference(&key)?;
        Ok(())
    }

    /// Reseals every calendar object and card sealed to an older key (or a
    /// folder key made under one) to what its collection's objects are
    /// sealed to now. Whether there were any.
    fn reseal_za_dav(&self, s: &ZaSession) -> Result<bool> {
        let mut resealed = false;
        let (number, collections) = s.api.collections()?;
        for c in collections {
            let extension = if c.kind == "calendar" { ".ics" } else { ".vcf" };
            let (to, public) = self.za_target(s, c.seal_to.as_ref())?;
            let mut after: Option<String> = None;
            loop {
                let page = s.api.objects(&c.id, 0, after.as_deref())?;
                for o in &page.objects {
                    if !api::valid_object_name(&o.name, extension) {
                        continue;
                    }
                    let data = match o.data.as_deref() {
                        Some(d) => {
                            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, d)?
                        }
                        None if o.sealed == Some(false) => continue,
                        None => s.api.object(&c.id, &o.name)?,
                    };
                    if s.current(&crypto::dav_key(&data)?) {
                        continue;
                    }
                    let plain = self.za_open_dav(s, &data)?;
                    let text = String::from_utf8_lossy(&plain);
                    let uid = dav_uid(&text);
                    let comp = dav_component(&text, &c.kind);
                    let sealed = crypto::seal_dav(&public, &to, &plain)?;
                    s.api.put_object(
                        &c.id,
                        &o.name,
                        &sealed,
                        &crypto::hash_uid(number, &uid),
                        &comp,
                        Some(&o.etag),
                    )?;
                    resealed = true;
                }
                match page.after {
                    Some(next) => after = Some(next),
                    None => break,
                }
            }
        }
        Ok(resealed)
    }
}

// What other features need of a zero-access account: changes heard about,
// server search, rewritten and imported messages, Picacho's notes and
// snoozed mail.
impl Backend {
    /// What changes when the inbox does (its UIDVALIDITY and mod-sequence),
    /// asked every half minute in place of IDLE (`watch`).
    pub(super) fn za_signature(&self, a: &Account) -> Result<String> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let inbox = mailbox_for(&boxes, &Mailbox::Standard(Folder::Inbox))
            .with_context(|| t!("zero-access-no-such-mailbox", name = Folder::Inbox.label()))?;
        Ok(format!("{}:{}", inbox.uid_validity, inbox.modseq))
    }

    /// Server search, as Pinal Mail can't (it can't read the mail): every
    /// message of the mailbox is listed (up to `MOST`) and its index opened
    /// and matched here. Matches not yet listed here are kept like any
    /// other listed mail.
    pub(super) fn search_za(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
    ) -> Result<ServerResults> {
        let search =
            crate::manage::search::Search::parse(query).with_accounts(std::slice::from_ref(a));
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let targets: Vec<&RemoteMailbox> = match mailbox.folder() {
            Folder::All | Folder::Starred => boxes
                .iter()
                .filter(|b| shown_in(&boxes, b).0 != Folder::Drafts)
                .collect(),
            _ => mailbox_for(&boxes, mailbox).into_iter().collect(),
        };
        let mut out = ServerResults::default();
        let mut found_rows = Vec::new();
        for mb in targets {
            self.za_each_page(&s, mb, |chunk| {
                let pre = Prefetched::new(
                    &self.store,
                    chunk.iter().map(|l| row_id(a, &l.id)).collect(),
                )?;
                for l in chunk {
                    let Some(index) = self.za_index(&s, l)? else {
                        continue;
                    };
                    let row = self.za_mail(a, &boxes, mb, l, &index, Some(&pre))?;
                    if mailbox.folder() == Folder::Starred && !row.starred {
                        continue;
                    }
                    if search.matches(&row) {
                        out.total += 1;
                        if out.mails.len() < limit {
                            found_rows.push(ZaRow {
                                id: row.id.clone(),
                                mailbox: mb.id.clone(),
                                uid: l.uid,
                                flags: l.flags.join(" "),
                                fv: l.fv.unwrap_or(0),
                                folder: l.folder.clone().unwrap_or_default(),
                                ek: l.ek.clone().unwrap_or_default(),
                                blob: l.blob_id.clone(),
                                structure: index.bodystructure.clone(),
                            });
                            out.mails.push(row);
                        }
                    }
                }
                Ok(())
            })?;
        }
        self.store.save_messages(&out.mails)?;
        self.store.save_za_rows(&a.id, &found_rows)?;
        out.mails.sort_by(Mail::newest_first);
        Ok(out)
    }

    /// Adds `raw`, a copy of `m` without its attachments, where `m` is,
    /// with its flags; its id, once what was stored opens as what was sent.
    pub(super) fn copy_za(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<String> {
        let id = za_id(a, m).with_context(|| t!("zero-access-not-from-this-account"))?;
        let row = self
            .store
            .za_row(&m.id)?
            .with_context(|| t!("zero-access-not-listed-yet"))?;
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let mb = boxes
            .iter()
            .find(|b| b.id == row.mailbox)
            .with_context(|| {
                t!(
                    "zero-access-no-such-mailbox",
                    name = m.remote_folder.clone()
                )
            })?;
        let flags = Flags::parse(&row.flags);
        let blob = crypto::blob_id();
        let copy = self.append_za_as(&s, mb, raw, &flags.0, &blob)?;
        let stored = s
            .api
            .blob(&copy)
            .and_then(|sealed| self.za_open_message(&s, &blob, &sealed));
        if !stored.is_ok_and(|stored| stored == raw) {
            // The copy's id: never the original's, which stays.
            if copy != id {
                let _ = s.api.delete(&copy);
            }
            bail!(t!("manage-detach-copy-differs"));
        }
        self.store.save_za_rows(
            &a.id,
            &[ZaRow {
                id: row_id(a, &copy),
                mailbox: mb.id.clone(),
                uid: 0,
                flags: flags.joined(),
                fv: s.version,
                folder: String::new(),
                ek: String::new(),
                blob: String::new(),
                structure: String::new(),
            }],
        )?;
        Ok(copy)
    }

    /// Adds a message to `mailbox` (an import, or a message from another
    /// account), sealed, with `flags`.
    pub(super) fn import_za(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        raw: &[u8],
        flags: &[String],
    ) -> Result<()> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let mb = mailbox_for(&boxes, mailbox)
            .with_context(|| t!("zero-access-no-such-mailbox", name = mailbox.key()))?;
        self.append_za(&s, mb, raw, flags).map(|_| ())
    }

    /// Picacho's folder at the server (made with `create`).
    pub(super) fn picacho_mailbox_za(
        &self,
        a: &Account,
        s: &ZaSession,
        create: bool,
    ) -> Result<Option<RemoteMailbox>> {
        let parent = super::snooze::PARENT;
        let find = |boxes: &[RemoteMailbox]| {
            boxes
                .iter()
                .find(|b| b.name.eq_ignore_ascii_case(parent))
                .cloned()
        };
        if let Some(found) = find(&s.boxes()?) {
            return Ok(Some(found));
        }
        if !create {
            return Ok(None);
        }
        s.api.create_mailbox(parent)?;
        s.reload();
        let boxes = s.boxes()?;
        let _ = self.store.save_folders(&a.id, &remote_folders(&boxes));
        Ok(find(&boxes))
    }

    /// The notes in Picacho's folder, by server id.
    pub(super) fn read_notes_za(
        &self,
        a: &Account,
        kind: &str,
    ) -> Result<super::notes::NoteSources> {
        let s = self.za_session(a)?;
        let Some(folder) = self.picacho_mailbox_za(a, &s, false)? else {
            return Ok(None);
        };
        let mut out = Vec::new();
        // Notes are few: the newest page is all of them.
        let page = s.newest(&folder.id, i64::from(u32::MAX) + 1, 50)?;
        for l in &page.messages {
            let Some(index) = self.za_index(&s, l)? else {
                continue;
            };
            if !super::notes::titled(&index.subject, kind) || !api::valid_blob_id(&l.blob_id) {
                continue;
            }
            let sealed = s.api.blob(&l.id)?;
            let raw = self.za_open_message(&s, &l.blob_id, &sealed)?;
            out.push((l.id.clone(), raw));
        }
        Ok(Some(out))
    }

    /// Puts a note in Picacho's folder (made if missing), sealed, then
    /// deletes the notes `old`.
    pub(super) fn write_note_za(&self, a: &Account, raw: &[u8], old: &[String]) -> Result<()> {
        let s = self.za_session(a)?;
        let folder = self
            .picacho_mailbox_za(a, &s, true)?
            .with_context(|| t!("zero-access-no-such-mailbox", name = super::snooze::PARENT))?;
        self.append_za(&s, &folder, raw, &["\\Seen".to_owned()])?;
        for id in old.iter().filter(|id| api::valid_id(id, 'e')) {
            s.api.delete(id)?;
        }
        Ok(())
    }

    /// Picacho's Snoozed folder at the server, made where missing: its name.
    pub(super) fn snooze_folder_za(&self, a: &Account) -> Result<String> {
        let s = self.za_session(a)?;
        let parent = self
            .picacho_mailbox_za(a, &s, true)?
            .with_context(|| t!("zero-access-no-such-mailbox", name = super::snooze::PARENT))?;
        let inside = format!("{}/{}", parent.name, super::snooze::FOLDER);
        if let Some(found) = s
            .boxes()?
            .iter()
            .find(|b| b.name.eq_ignore_ascii_case(&inside))
        {
            return Ok(found.name.clone());
        }
        let made = s.api.create_mailbox(&inside)?;
        s.reload();
        let _ = self.store.save_folders(&a.id, &remote_folders(&s.boxes()?));
        Ok(made.name)
    }

    /// Moves a snoozed message back to the inbox, unread, if it's still in
    /// `folder` as the server last said. Whether it was.
    pub(super) fn wake_za(&self, a: &Account, ids: &[String], folder: &str) -> Result<bool> {
        let s = self.za_session(a)?;
        let boxes = s.boxes()?;
        let (Some(snoozed), Some(inbox)) = (
            mailbox_for(&boxes, &Mailbox::Remote(folder.to_owned())),
            mailbox_for(&boxes, &Mailbox::Standard(Folder::Inbox)),
        ) else {
            return Ok(false);
        };
        let mut woke = Vec::new();
        for id in ids.iter().filter(|id| api::valid_id(id, 'e')) {
            let Some(mut row) = self.store.za_row(&row_id(a, id))? else {
                continue;
            };
            if row.mailbox != snoozed.id {
                continue;
            }
            let mut flags = Flags::parse(&row.flags);
            flags.set("\\Seen", false);
            self.za_move(&s, id, &mut row, inbox, Some(&flags.0))?;
            row.flags = flags.joined();
            self.store.save_za_rows(&a.id, std::slice::from_ref(&row))?;
            if let Some(m) = self.store.message(&row.id)? {
                woke.push(Mail {
                    folder: Folder::Inbox,
                    remote_folder: inbox.name.as_str().into(),
                    unread: true,
                    ..m
                });
            }
        }
        if woke.is_empty() {
            return Ok(false);
        }
        self.store.commit_changes(&woke, false)?;
        Ok(true)
    }
}

/// What changed in a sealed calendar or address book since a sync token.
pub(super) struct DavDelta {
    /// The token to ask with next time (unchanged where something wasn't
    /// sealed yet, so it is asked for again).
    pub(super) token: i64,
    /// Every object listed anew (all of them when `whole`): name, ETag and
    /// opened text.
    pub(super) changed: Vec<(String, String, String)>,
    pub(super) deleted: Vec<String>,
    /// Listed from the start: what isn't in `changed` is gone.
    pub(super) whole: bool,
}

/// A zero-access calendar's or address book's id from its href (`za:c12`).
pub(super) fn dav_collection(href: &str) -> Result<&str> {
    href.strip_prefix("za:")
        .map(|h| h.split('/').next().unwrap_or(h))
        .filter(|id| api::valid_id(id, 'c'))
        .with_context(|| t!("zero-access-not-a-pinal-collection"))
}
/// An object's (collection id, name) from its href (`za:c12/<name>`).
pub(super) fn dav_object(href: &str, extension: &str) -> Option<(String, String)> {
    let (collection, name) = href.strip_prefix("za:")?.split_once('/')?;
    (api::valid_id(collection, 'c') && api::valid_object_name(name, extension))
        .then(|| (collection.to_owned(), name.to_owned()))
}
/// A new object's name: random, as names are readable at the server.
pub(super) fn new_object_name(extension: &str) -> String {
    format!("{}{extension}", uuid::Uuid::new_v4().simple())
}

impl Backend {
    /// Asks Pinal, in the browser, for calendar and contacts access on top
    /// of mail, where this sign-in doesn't have it, keeping the new tokens
    /// (and keys) as the account's.
    pub(super) fn grant_pinal_pim(&self, a: &Account, cancel: Arc<AtomicBool>) -> Result<()> {
        ensure!(a.zero_access(), t!("zero-access-not-zero-access"));
        let secret = self.credentials(a)?;
        let granted = |s: &Secret| {
            crate::sync::oauth::PINAL_PIM_SCOPES
                .iter()
                .all(|want| s.extra_scopes.split_whitespace().any(|g| g == *want))
        };
        if granted(&secret) {
            return Ok(());
        }
        let (next, signed) =
            self.pinal_sign_in(a, &crate::sync::oauth::PINAL_PIM_SCOPES, &cancel)?;
        ensure!(
            next.email.eq_ignore_ascii_case(&a.email),
            t!("manage-backend-choose-the-same-email-address-to")
        );
        ensure!(granted(&signed), t!("zero-access-calendar-access-refused"));
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.save_credentials(&a.id, &signed)?;
        if let Some(z) = next.zero_access {
            self.update_za(a, |saved| {
                saved.mode = z.mode;
                saved.version = z.version;
            })?;
        }
        Ok(())
    }

    /// The account's sealed calendars (`kind` "calendar") or address books
    /// ("addressbook"), with the session that reaches them.
    pub(super) fn za_collections(
        &self,
        a: &Account,
        kind: &str,
    ) -> Result<(ZaSession, i64, Vec<api::Collection>)> {
        let s = self.za_session(a)?;
        let (number, mut list) = s.api.collections()?;
        ensure!(
            number == s.server_account,
            t!("zero-access-unexpected-answer")
        );
        // Folder keys for calendars or address books the server seals to
        // the service key (this sign-in may write them: it asked for them).
        let wanting = self.za_wanting(
            &s,
            list.iter()
                .filter(|c| c.kind == kind)
                .map(|c| (c.id.clone(), c.seal_to.as_ref())),
        );
        if !wanting.is_empty() {
            self.za_make_folder_keys(&s, &wanting);
            list = s.api.collections()?.1;
        }
        *s.collections.borrow_mut() = Some(list.clone());
        let list = list.into_iter().filter(|c| c.kind == kind).collect();
        Ok((s, number, list))
    }

    /// What changed in collection `c` since `since` (0: everything), its
    /// objects opened. A token the server no longer knows lists it whole.
    pub(super) fn za_dav_changes(
        &self,
        s: &ZaSession,
        c: &api::Collection,
        since: i64,
    ) -> Result<DavDelta> {
        let extension = if c.kind == "calendar" { ".ics" } else { ".vcf" };
        let mut since = since.max(0);
        'start: loop {
            let mut delta = DavDelta {
                token: since,
                changed: Vec::new(),
                deleted: Vec::new(),
                whole: since == 0,
            };
            let mut after: Option<String> = None;
            let mut first = None;
            let mut waiting = false;
            loop {
                let page = match s.api.objects(&c.id, since, after.as_deref()) {
                    Err(e) if e.downcast_ref::<api::StartOver>().is_some() && since > 0 => {
                        since = 0;
                        continue 'start;
                    }
                    page => page?,
                };
                first.get_or_insert(page.sync_token);
                for o in page.objects {
                    if !api::valid_object_name(&o.name, extension) {
                        continue;
                    }
                    let sealed = match (o.data.as_deref(), o.sealed) {
                        (_, Some(false)) => {
                            waiting = true;
                            continue;
                        }
                        (Some(d), _) => {
                            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, d)?
                        }
                        (None, _) => s.api.object(&c.id, &o.name)?,
                    };
                    ensure!(
                        sealed.len() as u64 <= api::MOST_OBJECT,
                        t!("zero-access-answer-too-large")
                    );
                    let text = match self.za_open_dav(s, &sealed) {
                        Ok(plain) => String::from_utf8_lossy(&plain).into_owned(),
                        // Keys this device wasn't granted: sign in again.
                        Err(e) if e.downcast_ref::<AccessFailure>().is_some() => return Err(e),
                        Err(e) => {
                            eprintln!(
                                "Picacho: a sealed calendar item or contact ({}) doesn't open: {e:#}",
                                o.name
                            );
                            continue;
                        }
                    };
                    delta.changed.push((o.name, o.etag, text));
                }
                delta.deleted.extend(
                    page.deleted
                        .into_iter()
                        .filter(|n| api::valid_object_name(n, extension)),
                );
                match page.after {
                    Some(next) => after = Some(next),
                    None => break,
                }
            }
            if !waiting {
                delta.token = first.unwrap_or(since);
            }
            return Ok(delta);
        }
    }

    /// Seals `text` and stores it as object `name` of collection `c`
    /// (`etag`: the one it had when read; None for a new one): its new ETag.
    pub(super) fn za_dav_put(
        &self,
        s: &ZaSession,
        collection: &str,
        kind: &str,
        name: &str,
        text: &str,
        etag: Option<&str>,
    ) -> Result<String> {
        // To the collection's folder key where there's one to seal to.
        if s.collections.borrow().is_none() {
            *s.collections.borrow_mut() = Some(s.api.collections()?.1);
        }
        let seal_to = s
            .collections
            .borrow()
            .iter()
            .flatten()
            .find(|c| c.id == collection)
            .and_then(|c| c.seal_to.clone());
        let (key, public) = self.za_target(s, seal_to.as_ref())?;
        let sealed = crypto::seal_dav(&public, &key, text.as_bytes())?;
        ensure!(
            sealed.len() as u64 <= api::MOST_OBJECT,
            t!("zero-access-object-too-large")
        );
        let uid = dav_uid(text);
        ensure!(!uid.is_empty(), t!("zero-access-object-without-uid"));
        s.api.put_object(
            collection,
            name,
            &sealed,
            &crypto::hash_uid(s.server_account, &uid),
            &dav_component(text, kind),
            etag,
        )
    }
}

/// The most of a message downloaded ahead of time for its text alone.
const MOST_AHEAD: usize = 2 * 1024 * 1024;

/// What reading a message ahead of time without its attachments found.
pub(super) enum ZaAhead {
    /// It was small enough to read whole: its source.
    Whole(Vec<u8>),
    /// Its text alone, as a row: its attachments are listed, and download
    /// with it when it's opened.
    Text(Box<Mail>),
    /// Neither: its text is read when it's opened.
    Later,
}

/// A message's text from the first bytes of its source (`plain`), as
/// `large::read_parts_of` reads it from a server: its header, its first
/// plain and HTML text, and its other parts listed as attachments. None
/// where the header or a text part doesn't end within `plain`.
fn text_of_prefix(
    a: &Account,
    m: &Mail,
    plain: &[u8],
    leaves: &[crate::sync::transport::Leaf],
) -> Result<Option<Mail>> {
    use crate::sync::za::summary;
    let root = summary::parse(plain);
    // A header with no blank line after it within `plain` isn't whole.
    if root.body_start >= plain.len() || !root.is_multipart() {
        return Ok(None);
    }
    let mut next = parse_message(
        &plain[..root.body_start],
        a,
        &m.id,
        m.folder,
        &m.remote_folder,
        m.uid,
    )?;
    let (mut body, mut html) = (None, None);
    let mut attachments = Vec::new();
    for (index, leaf) in leaves.iter().enumerate() {
        if crate::sync::mime::strip::is_removed(&leaf.mime) {
            continue;
        }
        let text = !leaf.attachment && leaf.filename.is_none();
        let wanted = text
            && ((leaf.mime == "text/plain" && body.is_none())
                || (leaf.mime == "text/html" && html.is_none()));
        if wanted {
            let path: Option<Vec<usize>> =
                leaf.section.split('.').map(|n| n.parse().ok()).collect();
            let Some(part) = path.and_then(|p| summary::find_part(&root, &p)) else {
                return Ok(None);
            };
            // Ended by a delimiter inside `plain`: whole. One cut off runs
            // to the end of what was read.
            if part.end >= plain.len() || part.body_start > part.end {
                return Ok(None);
            }
            let decoded =
                crate::sync::transport::decode_part(part.body_bytes(plain), &leaf.encoding)?;
            let read = super::large::decode_text(&decoded, leaf);
            if leaf.mime == "text/plain" {
                body = Some(read);
            } else {
                html = Some(read);
            }
        } else if !text || !leaf.mime.starts_with("text/") {
            attachments.push(Attachment {
                name: leaf
                    .filename
                    .clone()
                    .unwrap_or_else(|| format!("attachment-{}", index + 1)),
                // Base64 takes four bytes for every three.
                size: if leaf.encoding == "base64" {
                    leaf.size / 4 * 3
                } else {
                    leaf.size
                },
                mime: leaf.mime.clone(),
                part: index,
                // Sealed whole, a part can't be fetched alone: the message
                // downloads whole when it's opened.
                section: String::new(),
                encoding: leaf.encoding.clone(),
            });
        }
    }
    if body.is_none()
        && let Some(html) = &html
    {
        body = Some(crate::sync::mime::html_to_text(html));
    }
    next.snippet = body
        .as_deref()
        .map(crate::sync::mime::snippet)
        .unwrap_or_default();
    next.body = body.or_else(|| Some(String::new())).into();
    next.html = html.into();
    next.has_attachments = !attachments.is_empty();
    next.set_attachments(attachments);
    next.partial = true;
    Ok(Some(next))
}

/// The row a message that doesn't open shows as.
fn unopenable() -> Index {
    Index {
        subject: t!("zero-access-unopenable-subject").to_owned(),
        ..Default::default()
    }
}

/// An iCalendar object's or vCard's UID (its first), unfolded.
pub(super) fn dav_uid(text: &str) -> String {
    let unfolded = text
        .replace("\r\n ", "")
        .replace("\r\n\t", "")
        .replace("\n ", "");
    unfolded
        .lines()
        .find_map(|l| {
            let (name, value) = l.split_once(':')?;
            name.split(';')
                .next()?
                .eq_ignore_ascii_case("UID")
                .then(|| value.trim().to_owned())
        })
        .unwrap_or_default()
}
/// The component a calendar object holds (`VEVENT`, `VTODO`, `VJOURNAL`);
/// empty for a card.
pub(super) fn dav_component(text: &str, kind: &str) -> String {
    if kind != "calendar" {
        return String::new();
    }
    // The first component begun on a line of its own: text inside a
    // property (a note quoting iCalendar) is escaped onto its line.
    text.lines()
        .filter_map(|l| {
            let (name, value) = l.trim_end().split_once(':')?;
            name.eq_ignore_ascii_case("BEGIN")
                .then(|| value.to_ascii_uppercase())
        })
        .find(|comp| matches!(comp.as_str(), "VEVENT" | "VTODO" | "VJOURNAL"))
        .unwrap_or_else(|| "VEVENT".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mailbox(id: &str, name: &str, role: &str) -> RemoteMailbox {
        RemoteMailbox {
            id: id.into(),
            name: name.into(),
            role: role.into(),
            uid_validity: 1,
            uid_next: 1,
            modseq: 1,
            total: 0,
            unread: 0,
            seal_to: None,
        }
    }

    #[test]
    fn mailboxes_map_to_folders() {
        let boxes = vec![
            mailbox("m1", "INBOX", "inbox"),
            mailbox("m2", "Sent", "sent"),
            mailbox("m3", "Spam", ""),
            mailbox("m4", "Projects/2026", ""),
            mailbox("m5", "Projects", ""),
        ];
        assert_eq!(
            mailbox_for(&boxes, &Mailbox::Standard(Folder::Inbox))
                .unwrap()
                .id,
            "m1"
        );
        assert_eq!(
            mailbox_for(&boxes, &Mailbox::Standard(Folder::Junk))
                .unwrap()
                .id,
            "m3"
        );
        assert!(mailbox_for(&boxes, &Mailbox::Standard(Folder::Trash)).is_none());
        assert_eq!(
            mailbox_for(&boxes, &Mailbox::Remote("Projects/2026".into()))
                .unwrap()
                .id,
            "m4"
        );
        assert_eq!(shown_in(&boxes, &boxes[2]).0, Folder::Junk);
        let folders = remote_folders(&boxes);
        assert_eq!(
            folders.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
            vec!["Projects", "Projects/2026"]
        );
        assert_eq!(folders[1].label, "2026");
        assert_eq!(folders[1].depth, 1);
    }

    #[test]
    fn rows_and_drafts_know_their_ids() {
        let a = Account {
            id: "acc".into(),
            ..Account::new(Provider::Imap)
        };
        let m = Mail {
            id: row_id(&a, "e12"),
            ..Default::default()
        };
        assert_eq!(za_id(&a, &m), Some("e12"));
        let forged = Mail {
            id: "acc:za:e1/../x".into(),
            ..Default::default()
        };
        assert_eq!(za_id(&a, &forged), None);
        assert_eq!(za_draft(&za_remote("e3")), Some("e3"));
        assert_eq!(za_draft(&RemoteDraft::default()), None);
    }

    #[test]
    fn calendar_objects_name_their_uid_and_kind() {
        let text =
            "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:abc-\r\n 123\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        assert_eq!(dav_uid(text), "abc-123");
        assert_eq!(dav_component(text, "calendar"), "VTODO");
        assert_eq!(dav_component("BEGIN:VCARD", "addressbook"), "");
        let note = "BEGIN:VCALENDAR\r\nBEGIN:VJOURNAL\r\nUID:n1\r\nDESCRIPTION:paste BEGIN:VEVENT here\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n";
        assert_eq!(dav_component(note, "calendar"), "VJOURNAL");
        assert_eq!(dav_uid("BEGIN:VCARD\r\nUID;VALUE=text:c1\r\n"), "c1");
    }
}
