//! Zero-access calendars and address books between people: sharing one's
//! own, using those others share, and keeping their names from the server
//! (`sync::za::share`).
//!
//! **Sharing.** A collection is shared by sealing its folder key (each
//! version of it, so older items open too) to the other person's service
//! key. What's sealed to the owner's service key is sealed again to the
//! folder key first, as the other person can't open it otherwise. The
//! other person's key comes from the server, which could name another: its
//! fingerprint is shown before sharing, and the key shared with is pinned
//! (`PINS`). Where the server later names another key for them, nothing
//! more is sealed to it until the owner chooses to.
//!
//! **Taking someone off.** The server stops serving them at once, but they
//! may have kept the folder key, so the collection gets a new one: shared
//! with those left, and everything sealed to it again. What's left to do is
//! kept (`DUE`) and carried on with the next sync, so a lost connection
//! doesn't leave it half done.
//!
//! **Shared with the account.** Each folder key opens with this account's
//! service key and joins the ones in memory (`ZaFolders`). A collection the
//! account has a folder key record of its own for is never taken as
//! someone else's: the server could otherwise have the account's own items
//! sealed to a key it made.
use super::*;
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, FoundPrincipal, plain_address};
use crate::sync::za::share::{self, Person, Sharee};

/// The keys collections were shared with, by the other account's number.
fn pins_key(account: &str) -> String {
    format!("za_share_pins:{account}")
}
/// Collections whose folder keys up to a version someone taken off may
/// have kept, or that those they're shared with don't all have.
fn due_key(account: &str) -> String {
    format!("za_share_due:{account}")
}
/// This account's own key's fingerprint, for others to compare.
fn fingerprint_key(account: &str) -> String {
    format!("za_fingerprint:{account}")
}
/// Whether names are sealed: "1" or "0", and when the server last said.
fn seals_key(account: &str) -> String {
    format!("za_seals_names:{account}")
}
/// How long what the server said of sealing names is believed (another
/// device may change it).
const SEALS_BELIEVED: i64 = 86_400;
/// The most characters of a name someone else gave a collection.
const MOST_NAME: usize = 256;

type Pins = BTreeMap<i64, Person>;
/// Someone's key: its version and public half.
type Key = (u64, [u8; 32]);

/// How someone is named to the Share panel: `za:a<account>` once their key
/// is pinned, else with the key to pin (`:<version>:<public key>`).
fn principal(p: &Person, pinned: bool) -> String {
    if pinned {
        format!("za:a{}", p.account)
    } else {
        format!("za:a{}:{}:{}", p.account, p.version, crypto::b64(&p.public))
    }
}
/// The account a principal names, and the key with it where there is one.
fn read_principal(text: &str) -> Option<(i64, Option<Key>)> {
    let mut parts = text.strip_prefix("za:")?.split(':');
    let account = api::account_number(parts.next()?).ok()?;
    let key = match (parts.next(), parts.next()) {
        (None, _) => None,
        (Some(v), Some(k)) => Some((v.parse().ok()?, crypto::unb64(k).ok()?.try_into().ok()?)),
        _ => return None,
    };
    parts.next().is_none().then_some((account, key))
}
/// The fingerprint of the key a principal carries: of someone the account
/// hasn't shared with yet, or whose key isn't the one it shared with.
pub(crate) fn offered_fingerprint(principal: &str) -> Option<String> {
    let (_, key) = read_principal(principal)?;
    key.map(|(_, public)| share::fingerprint(&public))
}

/// A name someone gave a collection, fit to show on a line.
fn shown_name(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(MOST_NAME)
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Backend {
    fn za_pins(&self, account: &str) -> Pins {
        self.store
            .preference(&pins_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn za_pin(&self, account: &str, person: &Person) -> Result<()> {
        let mut pins = self.za_pins(account);
        if pins.get(&person.account) != Some(person) {
            pins.insert(person.account, person.clone());
            self.store
                .set_preference(&pins_key(account), &serde_json::to_string(&pins)?)?;
        }
        Ok(())
    }
    fn za_due(&self, account: &str) -> BTreeMap<String, u64> {
        self.store
            .preference(&due_key(account))
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default()
    }
    fn set_za_due(&self, account: &str, id: &str, after: Option<u64>) -> Result<()> {
        let mut due = self.za_due(account);
        match after {
            Some(v) => {
                let kept = due.entry(id.to_owned()).or_insert(v);
                *kept = (*kept).max(v);
            }
            None => {
                due.remove(id);
            }
        }
        self.store
            .set_preference(&due_key(account), &serde_json::to_string(&due)?)
    }

    /// Keeps this account's key's fingerprint, for Settings.
    pub(super) fn za_note_fingerprint(&self, a: &Account, s: &ZaSession) -> Result<()> {
        let shown = share::fingerprint(&s.public()?);
        let key = fingerprint_key(&a.id);
        if self.store.preference(&key).as_deref() != Some(shown.as_str()) {
            self.store.set_preference(&key, &shown)?;
        }
        Ok(())
    }
    /// The fingerprint of `account`'s own key, for someone about to share
    /// with it to compare.
    pub fn pinal_fingerprint(&self, account: &str) -> Option<String> {
        self.store
            .preference(&fingerprint_key(account))
            .filter(|f| !f.is_empty())
    }

    /// Takes in the collections others share with the account: their
    /// folder keys opened, their names too. One none of whose keys opens
    /// here is left out.
    pub(super) fn za_take_shared(
        &self,
        s: &ZaSession,
        shared: Vec<api::Collection>,
    ) -> Result<Vec<api::Collection>> {
        let known = |c: &api::Collection| {
            c.keys
                .iter()
                .all(|k| s.shared_keys.borrow().contains(&(c.id.clone(), k.version)))
        };
        if !shared.iter().all(known) {
            // Which folders have records of the account's own.
            self.za_list_folders(s)?;
        }
        let mut out = Vec::new();
        for mut c in shared {
            let Some(owner) = c.owner_number() else {
                continue;
            };
            let own = s
                .made
                .borrow()
                .iter()
                .any(|((f, _), (_, verified))| *f == c.id && *verified);
            if own {
                eprintln!(
                    "Picacho: {} is this account's own; it isn't taken as shared",
                    c.id
                );
                continue;
            }
            for key in c.keys.iter().take(share::MOST_KEYS) {
                let name = (c.id.clone(), key.version);
                if s.shared_keys.borrow().contains(&name) {
                    continue;
                }
                let opened = share::open_key(&s.ring(), owner, &c.id, s.server_account, key);
                match opened {
                    Ok(private) => {
                        s.ring
                            .borrow_mut()
                            .insert_folder(&c.id, key.version, private.clone());
                        s.shared_keys.borrow_mut().insert(name.clone());
                        let mut cache = self.za_folders.lock().unwrap();
                        let kept = cache.entry(s.account.clone()).or_default();
                        kept.ring.insert_folder(&c.id, key.version, private);
                        kept.shared.insert(name);
                    }
                    Err(e) => eprintln!(
                        "Picacho: a key of shared collection {} doesn't open: {e:#}",
                        c.id
                    ),
                }
            }
            if s.shared_newest(&c.id).is_none() {
                continue;
            }
            s.shared.borrow_mut().insert(c.id.clone(), owner);
            self.za_open_props(s, &mut c);
            c.name = shown_name(&c.name);
            if c.name.is_empty() {
                c.name = shown_name(&c.owner_address);
            }
            out.push(c);
        }
        Ok(out)
    }

    /// Opens a collection's sealed name, colour and description.
    pub(super) fn za_open_props(&self, s: &ZaSession, c: &mut api::Collection) {
        for (prop, sealed) in c.sealed_props.clone() {
            let text = match prop.as_str() {
                "name" => &mut c.name,
                "color" => &mut c.color,
                "description" => &mut c.description,
                _ => continue,
            };
            match share::sealed_prop(&sealed).and_then(|data| self.za_open_dav(s, &data)) {
                Ok(plain) => *text = String::from_utf8_lossy(&plain).trim().to_owned(),
                Err(e) => eprintln!("Picacho: {}'s sealed {prop} doesn't open: {e:#}", c.id),
            }
        }
        if c.name.is_empty() && c.sealed_props.contains_key("name") {
            c.name = t!("zero-access-sealed-name").to_owned();
        }
    }

    /// Whether the account's calendars' and address books' names are kept
    /// sealed, as the server last said.
    pub fn pinal_seals_names(&self, account: &str) -> bool {
        self.store
            .preference(&seals_key(account))
            .is_some_and(|v| v.starts_with('1'))
    }
    fn note_seals_names(&self, account: &str, on: bool) -> Result<()> {
        self.store.set_preference(
            &seals_key(account),
            &format!("{} {}", u8::from(on), chrono::Utc::now().timestamp()),
        )
    }
    /// Asks the server again whether names are sealed, once a day.
    fn za_check_seals(&self, a: &Account, s: &ZaSession) -> Result<()> {
        let asked: i64 = self
            .store
            .preference(&seals_key(&a.id))
            .and_then(|v| v.split_once(' ')?.1.parse().ok())
            .unwrap_or(0);
        if chrono::Utc::now().timestamp() - asked < SEALS_BELIEVED {
            return Ok(());
        }
        self.note_seals_names(&a.id, s.api.seals_props()?)
    }
    /// Keeps the names, colours and descriptions of the account's
    /// calendars and address books sealed (those there now too), or leaves
    /// new ones readable. A name already sealed stays so.
    pub fn set_pinal_seals_names(&self, a: &Account, on: bool) -> Result<()> {
        self.grant_pinal_pim(a, Default::default())?;
        let s = self.za_session(a)?;
        s.api.set_seals_props(on)?;
        self.note_seals_names(&a.id, on)
    }

    /// Makes a calendar or address book, its name and colour sealed here
    /// where the account keeps them sealed.
    pub(in super::super) fn za_create_collection(
        &self,
        a: &Account,
        s: &ZaSession,
        (kind, components): (&str, &str),
        name: &str,
        color: &str,
    ) -> Result<api::Collection> {
        let seals = s.api.seals_props()?;
        self.note_seals_names(&a.id, seals)?;
        let sealed = if seals {
            // It has no folder key before it's made: the service key.
            Some(seal_props(
                &s.public()?,
                &KeyRef::Service(s.version),
                Some(name),
                Some(color).filter(|c| !c.is_empty()),
            )?)
        } else {
            None
        };
        let mut c = s
            .api
            .create_collection(kind, name, color, components, sealed.as_ref())?;
        c.name = name.to_owned();
        c.color = color.to_owned();
        Ok(c)
    }
    /// Renames (and recolours) one of the account's own collections,
    /// sealed here where its name is or the account keeps names sealed.
    pub(in super::super) fn za_rename_collection(
        &self,
        a: &Account,
        s: &ZaSession,
        id: &str,
        name: &str,
        color: Option<&str>,
    ) -> Result<()> {
        let c = s.own_collection(id)?;
        let seals = s.api.seals_props()?;
        self.note_seals_names(&a.id, seals)?;
        if !seals && c.sealed_props.is_empty() {
            return s.api.update_collection(id, Some(name), color);
        }
        let (key, public) = self.za_target(s, c.seal_to.as_ref())?;
        s.api
            .put_sealed_props(id, &seal_props(&public, &key, Some(name), color)?)
    }
    /// Deletes a collection of the account's own; leaves one shared with it.
    pub(in super::super) fn za_delete_collection(&self, s: &ZaSession, id: &str) -> Result<()> {
        if s.shared.borrow().contains_key(id) {
            s.api.delete_share(id, s.server_account)
        } else {
            s.api.delete_collection(id)
        }
    }

    // Sharing the account's own.

    /// Who collection `href` is shared with. Someone whose key isn't the
    /// one it was shared with any more is named with their new key, so the
    /// panel says so.
    pub(in super::super) fn za_shares(
        &self,
        a: &Account,
        kind: &str,
        href: &str,
    ) -> Result<Vec<Share>> {
        let id = dav_collection(href)?;
        let (s, _, _) = self.za_collections(a, kind)?;
        s.own_collection(id)?;
        let pins = self.za_pins(&a.id);
        let mut out = Vec::new();
        for sharee in s.api.shares(id)? {
            let now = s.api.key_of(&sharee.address)?;
            let changed = match (&now, pins.get(&sharee.account)) {
                (Some(now), Some(pin)) => (now.version, now.public) != (pin.version, pin.public),
                // Shared from another device: its key is the one from now on.
                (Some(now), None) => {
                    if now.account == sharee.account {
                        self.za_pin(&a.id, now)?;
                    }
                    false
                }
                (None, _) => false,
            };
            out.push(Share {
                principal: match &now {
                    Some(p) if changed && p.account == sharee.account => principal(p, false),
                    _ => format!("za:a{}", sharee.account),
                },
                name: String::new(),
                addresses: vec![sharee.address],
                access: if sharee.writes {
                    Access::ReadWrite
                } else {
                    Access::Read
                },
            });
        }
        Ok(out)
    }

    /// The zero-access account with the address typed, to share with.
    pub(in super::super) fn za_people(
        &self,
        a: &Account,
        text: &str,
    ) -> Result<Vec<FoundPrincipal>> {
        let Some(address) = plain_address(text) else {
            return Ok(Vec::new());
        };
        let s = self.za_session(a)?;
        let pins = self.za_pins(&a.id);
        Ok(s.api
            .key_of(&address)?
            .filter(|p| p.account != s.server_account)
            .map(|p| FoundPrincipal {
                href: principal(&p, pins.get(&p.account) == Some(&p)),
                name: String::new(),
                addresses: vec![p.address],
            })
            .into_iter()
            .collect())
    }

    /// Shares collection `href` with `who` (`za_people`'s, or
    /// `za_shares`'s), changes what they may do, or with no access stops.
    pub(in super::super) fn za_share(
        &self,
        a: &Account,
        kind: &str,
        href: &str,
        who: &str,
        access: Option<Access>,
    ) -> Result<()> {
        let id = dav_collection(href)?;
        let (account, key) =
            read_principal(who).with_context(|| t!("manage-calendar-not-someone-to-share-with"))?;
        let writes = match access {
            Some(Access::Read) => Some(false),
            Some(Access::ReadWrite) => Some(true),
            Some(Access::FreeBusy | Access::Share) => {
                bail!(t!("zero-access-shares-to-read-or-write"))
            }
            None => None,
        };
        let (s, _, _) = self.za_collections(a, kind)?;
        let c = s.own_collection(id)?;
        self.za_list_folders(&s)?;
        let Some(writes) = writes else {
            // Noted first: a connection lost after this still has the
            // collection given a new key.
            let newest = s.own_versions(id).last().copied().unwrap_or(0);
            s.api.delete_share(id, account)?;
            self.set_za_due(&a.id, id, Some(newest))?;
            if let Err(e) = self.za_settle_share(a, &s, &c, newest) {
                eprintln!("Picacho: {id}'s new key after sharing stopped waits: {e:#}");
            }
            return Ok(());
        };
        let person = match key {
            Some((version, public)) => Person {
                account,
                address: String::new(),
                version,
                public,
            },
            None => self
                .za_pins(&a.id)
                .remove(&account)
                .with_context(|| t!("manage-calendar-not-someone-to-share-with"))?,
        };
        let (target, public) = self.za_sharing_key(&s, &c)?;
        let versions = s.own_versions(id);
        self.za_reseal_collection(&s, &c, &target, &public, &|k| s.is_own_version(id, k))?;
        let existing = s.api.shares(id)?.into_iter().find(|x| x.account == account);
        self.za_give_keys(&s, id, &versions, &person, existing.as_ref(), writes)?;
        self.za_pin(&a.id, &person)
    }

    /// Seals to `person` the versions of `id`'s folder key they don't have
    /// (newest first, `MOST_KEYS` a request), with what they may do.
    fn za_give_keys(
        &self,
        s: &ZaSession,
        id: &str,
        versions: &[u64],
        person: &Person,
        existing: Option<&Sharee>,
        writes: bool,
    ) -> Result<()> {
        let missing: Vec<u64> = versions
            .iter()
            .rev()
            .filter(|v| {
                !existing.is_some_and(|x| {
                    x.keys
                        .iter()
                        .any(|k| k.version == **v && k.fv == person.version)
                })
            })
            .copied()
            .collect();
        let mut sealed = Vec::with_capacity(missing.len());
        for v in missing {
            let ring = s.ring();
            let private = ring.private_for(&KeyRef::Folder(id.to_owned(), v))?;
            sealed.push((
                v,
                person.version,
                share::seal_key(private, s.server_account, id, v, person)?,
            ));
        }
        if sealed.is_empty() {
            return s.api.put_share(id, person.account, writes, &[]);
        }
        for some in sealed.chunks(share::MOST_KEYS) {
            s.api.put_share(id, person.account, writes, some)?;
        }
        Ok(())
    }

    /// The folder key collection `c` seals to, made now if it has none:
    /// only a folder key can be shared.
    fn za_sharing_key(&self, s: &ZaSession, c: &api::Collection) -> Result<(KeyRef, [u8; 32])> {
        let target = self.za_target(s, c.seal_to.as_ref())?;
        if target.0.folder().is_some() {
            return Ok(target);
        }
        // One made since it was listed, or a new one.
        let current = |s: &ZaSession| {
            s.made
                .borrow()
                .iter()
                .filter(|((f, _), (under, ok))| *f == c.id && *ok && *under == s.version)
                .map(|((_, v), _)| *v)
                .max()
        };
        if current(s).is_none() {
            self.za_make_folder_key(s, &c.id)?;
        }
        let version = current(s).with_context(|| t!("zero-access-unexpected-answer"))?;
        let key = KeyRef::Folder(c.id.clone(), version);
        let public = crypto::public_of(s.ring().private_for(&key)?)?;
        Ok((key, public))
    }

    /// Finishes what sharing changes left to do (`DUE`), and asks again
    /// whether names are sealed: with each sync of the calendars or
    /// address books. What fails is tried again next time.
    pub(in super::super) fn za_settle_shares(&self, a: &Account, s: &ZaSession) {
        if let Err(e) = self.za_check_seals(a, s) {
            eprintln!("Picacho: whether names are sealed isn't known: {e:#}");
        }
        for (id, after) in self.za_due(&a.id) {
            let done = match s.own_collection(&id) {
                Ok(c) => self.za_settle_share(a, s, &c, after),
                // Another kind's, synced apart, or gone.
                Err(_) => match s.collections.borrow().as_ref() {
                    Some(list) if !list.iter().any(|c| c.id == id) => {
                        self.set_za_due(&a.id, &id, None)
                    }
                    _ => Ok(()),
                },
            };
            if let Err(e) = done {
                eprintln!("Picacho: {id}'s new key isn't shared yet: {e:#}");
            }
        }
    }
    /// Gives collection `c` a folder key newer than `after`, shares it
    /// with those it's shared with, and seals everything to it again.
    fn za_settle_share(
        &self,
        a: &Account,
        s: &ZaSession,
        c: &api::Collection,
        after: u64,
    ) -> Result<()> {
        self.za_list_folders(s)?;
        let (mut target, mut public) = self.za_sharing_key(s, c)?;
        if target.version() <= after {
            self.za_make_folder_key(s, &c.id)?;
            let version = s.own_versions(&c.id).last().copied().unwrap_or(0);
            ensure!(version > after, t!("zero-access-unexpected-answer"));
            target = KeyRef::Folder(c.id.clone(), version);
            public = crypto::public_of(s.ring().private_for(&target)?)?;
        }
        let versions = s.own_versions(&c.id);
        let pins = self.za_pins(&a.id);
        for sharee in s.api.shares(&c.id)? {
            let Some(now) = s.api.key_of(&sharee.address)? else {
                continue;
            };
            // Their key isn't the one shared with: the owner decides, in
            // the Share panel.
            let trusted = now.account == sharee.account
                && pins
                    .get(&now.account)
                    .is_none_or(|p| (p.version, p.public) == (now.version, now.public));
            if trusted {
                self.za_give_keys(s, &c.id, &versions, &now, Some(&sharee), sharee.writes)?;
                self.za_pin(&a.id, &now)?;
            }
        }
        self.za_reseal_collection(
            s,
            c,
            &target,
            &public,
            &|k| matches!(k, KeyRef::Folder(f, v) if *f == c.id && *v > after),
        )?;
        self.set_za_due(&a.id, &c.id, None)
    }
    /// Folder keys were just made for `made`: those of collections shared
    /// with others are due to be shared with them too.
    pub(super) fn za_note_new_keys(&self, a: &Account, s: &ZaSession, made: &[String]) {
        for id in made {
            let versions = s.own_versions(id);
            let [.., before, _] = versions.as_slice() else {
                continue;
            };
            let noted = s.api.shares(id).and_then(|list| match list.is_empty() {
                true => Ok(()),
                false => self.set_za_due(&a.id, id, Some(*before)),
            });
            if let Err(e) = noted {
                eprintln!("Picacho: who {id} is shared with isn't known: {e:#}");
            }
        }
    }

    /// Seals again, to `target`, the objects and the name of collection
    /// `c` that are sealed to a key `keep` doesn't take. Whether there
    /// were any.
    pub(super) fn za_reseal_collection(
        &self,
        s: &ZaSession,
        c: &api::Collection,
        target: &KeyRef,
        public: &[u8; 32],
        keep: &dyn Fn(&KeyRef) -> bool,
    ) -> Result<bool> {
        let mut props = BTreeMap::new();
        for (prop, sealed) in &c.sealed_props {
            let data = share::sealed_prop(sealed)?;
            if !keep(&crypto::dav_key(&data)?) {
                let plain = self.za_open_dav(s, &data)?;
                props.insert(prop.clone(), crypto::seal_dav(public, target, &plain)?);
            }
        }
        let mut resealed = !props.is_empty();
        if resealed {
            s.api.put_sealed_props(&c.id, &props)?;
        }
        let extension = if c.kind == "calendar" { ".ics" } else { ".vcf" };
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
                if keep(&crypto::dav_key(&data)?) {
                    continue;
                }
                let plain = self.za_open_dav(s, &data)?;
                let text = String::from_utf8_lossy(&plain);
                s.api.put_object(
                    &c.id,
                    &o.name,
                    &crypto::seal_dav(public, target, &plain)?,
                    &crypto::hash_uid(s.server_account, &dav_uid(&text)),
                    &dav_component(&text, &c.kind),
                    Some(&o.etag),
                )?;
                resealed = true;
            }
            match page.after {
                Some(next) => after = Some(next),
                None => return Ok(resealed),
            }
        }
    }
}

/// A name and colour sealed to `key`, by property.
fn seal_props(
    public: &[u8; 32],
    key: &KeyRef,
    name: Option<&str>,
    color: Option<&str>,
) -> Result<BTreeMap<String, Vec<u8>>> {
    [("name", name), ("color", color)]
        .into_iter()
        .filter_map(|(prop, text)| Some((prop, text?)))
        .map(|(prop, text)| {
            Ok((
                prop.to_owned(),
                crypto::seal_dav(public, key, text.as_bytes())?,
            ))
        })
        .collect()
}

impl ZaSession {
    /// The account's own collection `id`, as last listed.
    fn own_collection(&self, id: &str) -> Result<api::Collection> {
        ensure!(
            !self.shared.borrow().contains_key(id),
            t!("zero-access-someone-elses-collection")
        );
        self.collections
            .borrow()
            .iter()
            .flatten()
            .find(|c| c.id == id)
            .cloned()
            .with_context(|| t!("zero-access-not-a-pinal-collection"))
    }
    /// The versions of the account's own folder key `id` opened here whose
    /// records check out and the server took, oldest first.
    fn own_versions(&self, id: &str) -> Vec<u64> {
        let states = self.folder_states.borrow();
        self.made
            .borrow()
            .iter()
            .filter(|((f, v), (_, verified))| {
                f == id
                    && *verified
                    && states
                        .iter()
                        .find(|st| st.folder == *id && st.version == *v)
                        .is_none_or(|st| st.verified && !st.refused)
            })
            .map(|((_, v), _)| *v)
            .collect()
    }
    fn is_own_version(&self, id: &str, key: &KeyRef) -> bool {
        key.folder() == Some(id) && self.own_versions(id).contains(&key.version())
    }
    /// The newest version of shared folder key `id` held here.
    pub(super) fn shared_newest(&self, id: &str) -> Option<u64> {
        self.shared_keys
            .borrow()
            .iter()
            .filter(|(f, _)| f == id)
            .map(|(_, v)| *v)
            .max()
    }
    /// What an item of shared collection `id` is sealed to: the folder key
    /// its owner says, where it's shared with this account, else the
    /// newest that is.
    pub(super) fn shared_target(
        &self,
        id: &str,
        seal_to: Option<&api::SealTo>,
    ) -> Result<(KeyRef, [u8; 32])> {
        let named = seal_to
            .and_then(|t| t.key().ok())
            .filter(|k| k.folder() == Some(id))
            .map(|k| k.version())
            .filter(|v| self.shared_keys.borrow().contains(&(id.to_owned(), *v)));
        let version = named
            .or_else(|| self.shared_newest(id))
            .with_context(|| t!("zero-access-cant-be-opened"))?;
        let key = KeyRef::Folder(id.to_owned(), version);
        let public = crypto::public_of(self.ring().private_for(&key)?)?;
        Ok((key, public))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_named_with_a_key_until_it_is_pinned() {
        let p = Person {
            account: 9,
            address: "bo@example.org".into(),
            version: 3,
            public: [7; 32],
        };
        let new = principal(&p, false);
        assert_eq!(read_principal(&new), Some((9, Some((3, [7; 32])))));
        assert_eq!(
            offered_fingerprint(&new),
            Some(share::fingerprint(&[7; 32]))
        );
        assert_eq!(principal(&p, true), "za:a9");
        assert_eq!(read_principal("za:a9"), Some((9, None)));
        assert_eq!(offered_fingerprint("za:a9"), None);
        for bad in [
            "a9",
            "za:9",
            "za:a9:3",
            "za:a9:3:AAAA",
            "mailto:bo@example.org",
        ] {
            assert_eq!(read_principal(bad), None, "{bad}");
        }
        assert!(read_principal(&format!("{new}:x")).is_none());
        assert_eq!(shown_name(" Team\u{7}\n "), "Team");
    }
}
