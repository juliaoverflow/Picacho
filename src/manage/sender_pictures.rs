//! Senders' pictures, for the rows and headers of mail from senders
//! without a verified brand logo (`bimi.rs`, which comes first): your own
//! account's picture for your own addresses; their contact's photo (the
//! card's, or Outlook's and Exchange's kept beside it); their picture in
//! the organization's directory (Microsoft 365, Exchange, Google
//! Workspace, an LDAP directory) for senders of the account's own domain,
//! or among the people a Google account wrote to; their Gravatar or
//! Libravatar; and their domain's website icon. Settings → Privacy turns
//! each on or off. Gravatar and Libravatar are off until turned on, since
//! asking tells them who writes to you. Website icons come through an
//! icon service (`IconRoute`: DuckDuckGo's unless another is chosen), so
//! the sender's website never sees this computer's address or when its
//! mail arrived; fetched straight from the website, it would.
//!
//! Each picture is kept as a PNG in the cache's `senders` folder, its
//! shape drawn in, with what was found for each address and each domain's
//! icon in the store (`store_senders.rs`), so senders are looked up again
//! only weekly; contacts' photos are taken from the address book each
//! time. A source that fails rests a while, also across restarts.
use super::Backend;
use super::dav_accounts::MailProvider;
use crate::manage::model::Account;
use crate::sync::carddav;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;

/// How long what was found (or that nothing was) holds.
const RECHECK: i64 = 7 * 24 * 3600;
/// A source that failed (no connection, a server refusing) isn't asked
/// again for this long, in seconds.
const RESTING: i64 = 15 * 60;
/// How round a website icon's corners are, of its side (as drawn).
pub const ICON_CORNER: f32 = 0.24;
/// Preference: how the kept pictures were made (`FORMAT`); others are
/// forgotten and fetched again.
const FORMAT_PREFERENCE: &str = "sender_pictures_format";
/// 3: 160 pixels a side, kept in the store's own table.
const FORMAT: &str = "3";
/// What earlier formats kept, as preferences.
const OLD_PREFERENCES: [&str; 3] = ["sender_pictures", "sender_icons", "sender_icons_format"];
/// Senders looked up at once.
const MAX_PARALLEL: usize = 6;
/// The side of a kept picture: a 40-point avatar on a 3× phone, and some.
const SIDE: u32 = 160;

/// Rows of the store's table (`store_senders.rs`), by what they're for.
const ADDRESS: &str = "a:";
const DOMAIN: &str = "d:";
const RESTS: &str = "r:";
const HIDDEN: &str = "h:";

/// Where a sender's picture came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Source {
    /// Your own account's picture, for your own addresses: always shown.
    Own,
    Contact,
    Directory,
    Gravatar,
    Libravatar,
    /// The website icon of the sender's domain: not the sender's own, and
    /// not verified.
    Icon,
}

impl Source {
    /// The sources Settings turns on and off.
    pub const ALL: [Source; 5] = [
        Source::Contact,
        Source::Directory,
        Source::Gravatar,
        Source::Libravatar,
        Source::Icon,
    ];
    /// The preference that turns it on or off ("true"/"false").
    pub fn preference(self) -> &'static str {
        match self {
            Source::Own => "",
            Source::Contact => "sender_pictures_contacts",
            Source::Directory => "sender_pictures_directory",
            Source::Gravatar => "sender_pictures_gravatar",
            Source::Libravatar => "sender_pictures_libravatar",
            Source::Icon => "sender_pictures_icons",
        }
    }
    fn on_by_default(self) -> bool {
        !matches!(self, Source::Gravatar | Source::Libravatar)
    }
}

/// Preference: how website icons are fetched ("duckduckgo", "custom",
/// "direct"; DuckDuckGo's service).
pub const ICON_ROUTE: &str = "sender_icons_route";
/// Preference: the icon service chosen instead, `{domain}` in its address.
pub const ICON_SERVICE: &str = "sender_icons_service";

/// How website icons are fetched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IconRoute {
    DuckDuckGo,
    /// An icon service the person runs: its address, `{domain}` in it.
    Service(String),
    /// From each website itself.
    Direct,
}

/// A sender's picture to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub path: PathBuf,
    pub source: Source,
}

/// What was found for an address or a domain.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    /// The PNG's file name in the `senders` folder, if one was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<Source>,
    /// The sources asked, so turning another on asks again. `Contact`
    /// here: the contact's photo kept by Outlook or Exchange was asked for.
    #[serde(default)]
    asked: Vec<Source>,
    /// When (Unix seconds).
    checked: i64,
    /// A contact's or your own picture: which one (`photo_key`), to see it
    /// change.
    #[serde(default, skip_serializing_if = "is_zero")]
    key: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The address in a From line ("Name <address>", or the address),
/// lowercase.
pub fn sender_address(from: &str) -> Option<String> {
    let from = from.trim();
    let address = match (from.rfind('<'), from.rfind('>')) {
        (Some(a), Some(b)) if a < b => &from[a + 1..b],
        _ => from,
    }
    .trim()
    .to_lowercase();
    let (local, domain) = address.rsplit_once('@')?;
    (!local.is_empty() && domain.contains('.') && !address.contains(char::is_whitespace))
        .then_some(address)
}

fn domain_of(address: &str) -> Option<&str> {
    address.rsplit_once('@').map(|(_, d)| d)
}

/// The domain a website icon is asked of: the registrable one
/// (`news.shop.example` → `shop.example`), never a mailbox provider's
/// (every Gmail sender would get Gmail's icon).
fn icon_domain(address: &str) -> Option<String> {
    let domain = psl::domain_str(domain_of(address)?)?.to_owned();
    (!crate::manage::receipts::FREE_MAIL.contains(&domain.as_str())).then_some(domain)
}

/// Whether `address` is of the organization account `a` belongs to: the
/// same registrable domain, not a mailbox provider's.
fn colleague(a: &Account, address: &str) -> bool {
    let theirs = domain_of(address).and_then(psl::domain_str);
    let ours = domain_of(&a.email.to_lowercase())
        .and_then(psl::domain_str)
        .map(str::to_owned);
    match (theirs, ours) {
        (Some(t), Some(o)) => t == o && !crate::manage::receipts::FREE_MAIL.contains(&t),
        _ => false,
    }
}

/// Whether `a`'s address is an organization's, not a mailbox provider's.
fn organization_account(a: &Account) -> bool {
    domain_of(&a.email.to_lowercase())
        .and_then(psl::domain_str)
        .is_some_and(|d| !crate::manage::receipts::FREE_MAIL.contains(&d))
}

/// Which picture something is (a photo, a file's name), told apart
/// cheaply.
fn photo_key(photo: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    photo.hash(&mut h);
    h.finish().max(1)
}

/// A contact's photo as the address book has it.
#[derive(Clone)]
struct ContactPhoto {
    /// Its `PHOTO`: embedded, or an address; empty where Outlook or
    /// Exchange keeps it beside the card.
    photo: String,
    /// The contacts source and the card's address there (`graph:…`,
    /// `ews:…`), for a photo kept beside it.
    source: String,
    href: String,
}

/// Reading and writing a row, one at a time.
static SAVING: Mutex<()> = Mutex::new(());

/// What a network source answered.
enum Asked {
    Found(Vec<u8>),
    None,
    Failed,
}

impl From<Result<Option<Vec<u8>>>> for Asked {
    fn from(r: Result<Option<Vec<u8>>>) -> Self {
        match r {
            Ok(Some(bytes)) => Asked::Found(bytes),
            Ok(None) => Asked::None,
            Err(_) => Asked::Failed,
        }
    }
}

impl Backend {
    pub fn sender_picture_on(&self, source: Source) -> bool {
        if source == Source::Own {
            return true;
        }
        match self.store.preference(source.preference()).as_deref() {
            Some("true") => true,
            Some("false") => false,
            _ => source.on_by_default(),
        }
    }
    /// Turns a source on or off; off, what it found is forgotten.
    pub fn set_sender_picture_on(&self, source: Source, on: bool) -> Result<()> {
        ensure!(source != Source::Own, "always on");
        self.store
            .set_preference(source.preference(), if on { "true" } else { "false" })?;
        if !on {
            self.forget_sender_pictures(source)?;
        }
        Ok(())
    }

    pub fn icon_route(&self) -> IconRoute {
        match self.store.preference(ICON_ROUTE).as_deref() {
            Some("direct") => IconRoute::Direct,
            Some("custom") => {
                IconRoute::Service(self.store.preference(ICON_SERVICE).unwrap_or_default())
            }
            _ => IconRoute::DuckDuckGo,
        }
    }
    /// The icon service last given, kept while another route is chosen.
    pub fn icon_service(&self) -> String {
        self.store.preference(ICON_SERVICE).unwrap_or_default()
    }
    /// Chooses how website icons are fetched; the icons kept are fetched
    /// again that way.
    pub fn set_icon_route(&self, route: &IconRoute) -> Result<()> {
        let before = self.icon_route();
        let key = match route {
            IconRoute::DuckDuckGo => "duckduckgo",
            IconRoute::Direct => "direct",
            IconRoute::Service(template) => {
                ensure!(
                    crate::sync::site_icon::service_valid(template),
                    t!("sender-pictures-service-invalid")
                );
                self.store.set_preference(ICON_SERVICE, template.trim())?;
                "custom"
            }
        };
        self.store.set_preference(ICON_ROUTE, key)?;
        if before == *route {
            return Ok(());
        }
        self.forget_sender_pictures(Source::Icon)
    }

    fn senders_folder(&self) -> PathBuf {
        self.store.cache_path.join("senders")
    }
    fn entry(&self, kind: &str, key: &str) -> Option<Entry> {
        self.store
            .sender_row(&format!("{kind}{key}"))
            .and_then(|s| serde_json::from_str(&s).ok())
    }
    /// Writes an entry; the pictures of those let go to stay within
    /// bounds go too.
    fn save_entry(&self, kind: &str, key: &str, entry: &Entry) {
        let Ok(json) = serde_json::to_string(entry) else {
            return;
        };
        let gone = self
            .store
            .set_sender_row(&format!("{kind}{key}"), &json, entry.checked)
            .unwrap_or_default();
        for data in gone {
            if let Ok(old) = serde_json::from_str::<Entry>(&data)
                && old.source != Some(Source::Icon)
                && let Some(file) = old.file
            {
                let _ = crate::sys::fs::remove_file(self.senders_folder().join(file));
            }
        }
    }
    fn entries(&self, kind: &str) -> Vec<(String, Entry)> {
        self.store
            .sender_rows(kind)
            .into_iter()
            .filter_map(|(k, data)| Some((k, serde_json::from_str(&data).ok()?)))
            .collect()
    }

    /// Whether `what` (a source, a domain's icon, an account's directory)
    /// rests after failing.
    fn resting(&self, what: &str) -> bool {
        self.store
            .sender_row(&format!("{RESTS}{what}"))
            .and_then(|until| until.parse::<i64>().ok())
            .is_some_and(|until| until > now())
    }
    fn rest(&self, what: &str) {
        let until = now() + RESTING;
        let _ = self
            .store
            .set_sender_row(&format!("{RESTS}{what}"), &until.to_string(), now());
    }

    fn forget_sender_pictures(&self, source: Source) -> Result<()> {
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        let folder = self.senders_folder();
        for (address, mut e) in self.entries(ADDRESS) {
            if e.source == Some(source) {
                if source != Source::Icon
                    && let Some(file) = &e.file
                {
                    let _ = crate::sys::fs::remove_file(folder.join(file));
                }
                self.store
                    .remove_sender_row(&format!("{ADDRESS}{address}"))?;
            } else if e.asked.contains(&source) {
                // What another source found stays; this one is asked
                // again when it's turned on.
                e.asked.retain(|s| *s != source);
                self.save_entry(ADDRESS, &address, &e);
            }
        }
        if source == Source::Icon {
            for (_, e) in self.entries(DOMAIN) {
                if let Some(file) = e.file {
                    let _ = crate::sys::fs::remove_file(folder.join(file));
                }
            }
            self.store.clear_sender_rows(DOMAIN)?;
        }
        Ok(())
    }

    /// Forgets every picture found (Settings → Privacy → Clear Sender
    /// Pictures); they're looked up again. Senders whose pictures were
    /// hidden stay so.
    pub fn clear_sender_pictures(&self) -> Result<()> {
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        for kind in [ADDRESS, DOMAIN, RESTS] {
            self.store.clear_sender_rows(kind)?;
        }
        let folder = self.senders_folder();
        if folder.is_dir() {
            crate::sys::fs::remove_dir_all(&folder)?;
        }
        Ok(())
    }

    /// Looks `address` up again: what was found for it (and its domain's
    /// icon) is forgotten.
    pub fn refresh_sender_picture(&self, address: &str) -> Result<()> {
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        let folder = self.senders_folder();
        if let Some(e) = self.entry(ADDRESS, address) {
            if e.source != Some(Source::Icon)
                && let Some(file) = &e.file
            {
                let _ = crate::sys::fs::remove_file(folder.join(file));
            }
            self.store
                .remove_sender_row(&format!("{ADDRESS}{address}"))?;
        }
        if let Some(domain) = icon_domain(address) {
            if let Some(file) = self.entry(DOMAIN, &domain).and_then(|e| e.file) {
                let _ = crate::sys::fs::remove_file(folder.join(file));
            }
            self.store.remove_sender_row(&format!("{DOMAIN}{domain}"))?;
        }
        Ok(())
    }

    /// The senders whose pictures are hidden by hand.
    pub fn hidden_senders(&self) -> HashSet<String> {
        self.store
            .sender_rows(HIDDEN)
            .into_iter()
            .map(|(address, _)| address)
            .collect()
    }
    /// Hides (or shows again) `address`'s picture, whatever is found.
    pub fn set_sender_picture_hidden(&self, address: &str, hidden: bool) -> Result<()> {
        let key = format!("{HIDDEN}{}", address.trim().to_lowercase());
        if hidden {
            // Kept however many senders are looked up: dated far ahead.
            self.store.set_sender_row(&key, "1", i64::MAX)?;
        } else {
            self.store.remove_sender_row(&key)?;
        }
        Ok(())
    }

    /// Forgets what an earlier way of keeping pictures kept.
    fn adopt_format(&self) {
        if self.store.preference(FORMAT_PREFERENCE).as_deref() == Some(FORMAT) {
            return;
        }
        let _ = self.clear_sender_pictures();
        for old in OLD_PREFERENCES {
            if self.store.preference(old).is_some() {
                let _ = self.store.set_preference(old, "");
            }
        }
        let _ = self.store.set_preference(FORMAT_PREFERENCE, FORMAT);
    }

    /// The pictures found for senders, by address, from the sources on.
    pub fn sender_pictures(&self) -> HashMap<String, Picture> {
        self.adopt_format();
        let on: HashSet<Source> = std::iter::once(Source::Own)
            .chain(Source::ALL)
            .filter(|s| self.sender_picture_on(*s))
            .collect();
        let folder = self.senders_folder();
        self.entries(ADDRESS)
            .into_iter()
            .filter_map(|(address, e)| {
                let source = e.source.filter(|s| on.contains(s))?;
                let path = folder.join(e.file?);
                path.is_file()
                    .then_some((address, Picture { path, source }))
            })
            .collect()
    }

    /// Looks for pictures of `wanted` senders (address, and the account
    /// whose mail named them), from the sources on, a few at once: each
    /// address's picture, or `None`, is given to `found` as it's known.
    /// Addresses whose lookup failed (to be tried again later) aren't
    /// given. Network lookups go the account's way (Settings → Network).
    pub fn find_sender_pictures(
        &self,
        wanted: &[(String, String)],
        found: &(dyn Fn(String, Option<Picture>) + Sync),
    ) {
        self.adopt_format();
        let on: HashSet<Source> = std::iter::once(Source::Own)
            .chain(Source::ALL)
            .filter(|s| self.sender_picture_on(*s))
            .collect();
        let photos = if on.contains(&Source::Contact) {
            self.contact_photos()
        } else {
            HashMap::new()
        };
        let own = self.own_pictures();
        let hidden = self.hidden_senders();
        let accounts = self.store.accounts().unwrap_or_default();
        let folder = self.senders_folder();
        let next = std::sync::atomic::AtomicUsize::new(0);
        // Each lookup mostly waits on a server: several at once.
        crate::sys::thread::scope(|s| {
            for _ in 0..MAX_PARALLEL.min(wanted.len()) {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((address, account)) = wanted.get(i) else {
                            break;
                        };
                        let Some(address) = sender_address(address) else {
                            continue;
                        };
                        if hidden.contains(&address) {
                            found(address, None);
                            continue;
                        }
                        let _route = crate::sync::proxy::scope(account);
                        let a = accounts.iter().find(|a| &a.id == account);
                        let lookup = Lookup {
                            address: &address,
                            account: a,
                            photos: &photos,
                            own: &own,
                            on: &on,
                        };
                        if let Some(picture) = self.find_sender_picture(&lookup) {
                            let picture = picture.and_then(|(file, source)| {
                                let path = folder.join(file);
                                path.is_file().then_some(Picture { path, source })
                            });
                            found(address, picture);
                        }
                    }
                });
            }
        });
    }

    /// Pictures of people offered as recipients (the composer's
    /// suggestions), by address (lowercase): your own, those already found
    /// for them as senders (not website icons), else their contact's photo,
    /// embedded or fetched from its address. Nothing else is asked over
    /// the network: typing a name mustn't look people up at Gravatar.
    pub fn recipient_pictures(&self, addresses: &[String]) -> HashMap<String, PathBuf> {
        self.adopt_format();
        let hidden = self.hidden_senders();
        let own = self.own_pictures();
        let contacts_on = self.sender_picture_on(Source::Contact);
        let photos = if contacts_on {
            self.contact_photos()
        } else {
            HashMap::new()
        };
        let folder = self.senders_folder();
        let wanted: Vec<String> = addresses
            .iter()
            .filter_map(|a| sender_address(a))
            .filter(|a| !hidden.contains(a))
            .take(MAX_PARALLEL * 4)
            .collect();
        let found = Mutex::new(HashMap::new());
        let next = std::sync::atomic::AtomicUsize::new(0);
        crate::sys::thread::scope(|s| {
            for _ in 0..MAX_PARALLEL.min(wanted.len()) {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(address) = wanted.get(i) else {
                            break;
                        };
                        if let Some(path) = self.recipient_picture(address, &own, &photos) {
                            found
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .insert(address.clone(), folder.join(path));
                        }
                    }
                });
            }
        });
        found.into_inner().unwrap_or_else(|e| e.into_inner())
    }

    /// `recipient_pictures` for one address: the picture's path, relative
    /// to the senders' folder where kept there.
    fn recipient_picture(
        &self,
        address: &str,
        own: &HashMap<String, PathBuf>,
        photos: &HashMap<String, ContactPhoto>,
    ) -> Option<PathBuf> {
        if let Some(path) = own.get(address) {
            return Some(path.clone());
        }
        let folder = self.senders_folder();
        let kept = self.entry(ADDRESS, address);
        let contact = photos.get(address).filter(|c| !c.photo.is_empty());
        if let Some(e) = &kept
            && let (Some(source), Some(file)) = (e.source, &e.file)
            && source != Source::Icon
            && self.sender_picture_on(source)
            && folder.join(file).is_file()
            // A contact's photo changed since: kept anew below.
            && !(source == Source::Contact
                && contact.is_some_and(|c| photo_key(&c.photo) != e.key))
        {
            return Some(PathBuf::from(file));
        }
        let contact = contact?;
        let bytes = self.contact_photo_bytes(&contact.photo)?;
        let file = self.keep_picture(&bytes, false).ok()?;
        self.note_found(
            address,
            Entry {
                file: Some(file.clone()),
                source: Some(Source::Contact),
                asked: Vec::new(),
                checked: now(),
                key: photo_key(&contact.photo),
            },
        );
        Some(PathBuf::from(file))
    }

    /// One sender's picture (its file and source), `Some(None)` for none,
    /// `None` where a source failed and nothing was found.
    fn find_sender_picture(&self, l: &Lookup<'_>) -> Option<Option<(String, Source)>> {
        let address = l.address;
        let kept = self.entry(ADDRESS, address);
        let keep = |file: String, source: Source, asked: Vec<Source>, key: u64| {
            self.note_found(
                address,
                Entry {
                    file: Some(file.clone()),
                    source: Some(source),
                    asked,
                    checked: now(),
                    key,
                },
            );
            Some(Some((file, source)))
        };
        let kept_file = |source: Source, key: u64| {
            kept.as_ref()
                .filter(|e| e.source == Some(source) && e.key == key)
                .and_then(|e| e.file.clone())
                .filter(|f| self.senders_folder().join(f).is_file())
        };
        // Your own picture, for your own addresses.
        if let Some(path) = l.own.get(address) {
            let key = photo_key(&path.to_string_lossy());
            if let Some(file) = kept_file(Source::Own, key) {
                return Some(Some((file, Source::Own)));
            }
            if let Ok(bytes) = crate::sys::fs::read(path)
                && let Ok(file) = self.keep_picture(&bytes, false)
            {
                return keep(file, Source::Own, Vec::new(), key);
            }
        }
        let fresh = kept.as_ref().is_some_and(|e| {
            now() - e.checked < RECHECK
                && e.file
                    .as_ref()
                    .is_none_or(|f| self.senders_folder().join(f).is_file())
        });
        let mut asked_beside = false;
        if let Some(contact) = l.photos.get(address) {
            if !contact.photo.is_empty() {
                let key = photo_key(&contact.photo);
                if let Some(file) = kept_file(Source::Contact, key) {
                    return Some(Some((file, Source::Contact)));
                }
                if let Some(bytes) = self.contact_photo_bytes(&contact.photo)
                    && let Ok(file) = self.keep_picture(&bytes, false)
                {
                    return keep(file, Source::Contact, Vec::new(), key);
                }
            } else {
                // Outlook and Exchange keep contacts' photos beside them.
                let key = photo_key(&contact.href);
                if fresh && let Some(file) = kept_file(Source::Contact, key) {
                    return Some(Some((file, Source::Contact)));
                }
                let asked = kept
                    .as_ref()
                    .is_some_and(|e| fresh && e.asked.contains(&Source::Contact));
                if !asked {
                    match self.photo_beside(contact).into() {
                        Asked::Found(bytes) => {
                            if let Ok(file) = self.keep_picture(&bytes, false) {
                                return keep(file, Source::Contact, vec![Source::Contact], key);
                            }
                        }
                        Asked::None => {}
                        Asked::Failed => return None,
                    }
                }
                asked_beside = true;
            }
        }
        let network = [
            Source::Directory,
            Source::Gravatar,
            Source::Libravatar,
            Source::Icon,
        ];
        let mut asking: Vec<Source> = network.into_iter().filter(|s| l.on.contains(s)).collect();
        if let Some(e) = &kept
            && !matches!(e.source, Some(Source::Contact | Source::Own))
            && fresh
            && asking.iter().all(|s| e.asked.contains(s))
        {
            let shown = e
                .source
                .filter(|s| l.on.contains(s))
                .zip(e.file.clone())
                .map(|(s, f)| (f, s));
            return Some(shown);
        }
        let asked_now = |asking: &[Source]| {
            let mut asked = asking.to_vec();
            if asked_beside {
                asked.push(Source::Contact);
            }
            asked
        };
        let mut failed = false;
        for source in asking.clone() {
            let answer = match source {
                Source::Directory => match l.account {
                    Some(a) => self.directory_photo(a, address),
                    None => Asked::None,
                },
                Source::Gravatar | Source::Libravatar => {
                    let what = if source == Source::Gravatar {
                        "gravatar"
                    } else {
                        "libravatar"
                    };
                    if self.resting(what) {
                        Asked::Failed
                    } else {
                        let tls = self.tls_connector_pub();
                        let answer = tls.and_then(|tls| match source {
                            Source::Gravatar => crate::sync::avatars::gravatar(address, tls),
                            _ => crate::sync::avatars::libravatar(address, tls),
                        });
                        let answer = Asked::from(answer);
                        if matches!(answer, Asked::Failed) {
                            self.rest(what);
                        }
                        answer
                    }
                }
                Source::Icon => match self.domain_icon(address) {
                    Some(Some(file)) => {
                        return keep(file, Source::Icon, asked_now(&asking), 0);
                    }
                    Some(None) => Asked::None,
                    None => Asked::Failed,
                },
                Source::Contact | Source::Own => Asked::None,
            };
            match answer {
                Asked::Found(bytes) => {
                    if let Ok(file) = self.keep_picture(&bytes, false) {
                        return keep(file, source, asked_now(&asking), 0);
                    }
                }
                Asked::None => {}
                Asked::Failed => {
                    failed = true;
                    asking.retain(|s| *s != source);
                }
            }
        }
        if failed {
            return None;
        }
        self.note_found(
            address,
            Entry {
                asked: asked_now(&asking),
                checked: now(),
                ..Entry::default()
            },
        );
        Some(None)
    }

    /// Notes what was found for `address`, letting the picture it had go.
    fn note_found(&self, address: &str, entry: Entry) {
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = self.entry(ADDRESS, address)
            && old.source != Some(Source::Icon)
            && let Some(file) = old.file
            && Some(&file) != entry.file.as_ref()
        {
            let _ = crate::sys::fs::remove_file(self.senders_folder().join(file));
        }
        self.save_entry(ADDRESS, address, &entry);
    }

    /// Your accounts' pictures, by each of their addresses (theirs and
    /// their identities').
    fn own_pictures(&self) -> HashMap<String, PathBuf> {
        let mut own = HashMap::new();
        for a in self.store.accounts().unwrap_or_default() {
            let Some(path) = self.avatar(&a.id) else {
                continue;
            };
            for email in std::iter::once(&a.email).chain(a.identities.iter().map(|i| &i.email)) {
                if let Some(address) = sender_address(email) {
                    own.entry(address).or_insert_with(|| path.clone());
                }
            }
        }
        own
    }

    /// Every contact's photo, by address (lowercase): the first card's
    /// with one; a card from Outlook or Exchange without one, for the
    /// photo kept beside it. Read again only when the address book changed.
    fn contact_photos(&self) -> HashMap<String, ContactPhoto> {
        type Kept = Option<(PathBuf, u64, std::sync::Arc<HashMap<String, ContactPhoto>>)>;
        static KEPT: Mutex<Kept> = Mutex::new(None);
        let revision = self.store.records_revision();
        if let Some((path, seen, photos)) = &*KEPT.lock().unwrap_or_else(|e| e.into_inner())
            && *path == self.store.path
            && *seen == revision
        {
            return (**photos).clone();
        }
        let mut photos: HashMap<String, ContactPhoto> = HashMap::new();
        for (source, card) in self.contacts_by_source(|_| true) {
            let beside = card.href.starts_with("graph:") || card.href.starts_with("ews:");
            if card.group || (card.photo.is_empty() && !beside) {
                continue;
            }
            for email in &card.emails {
                let address = email.trim().to_lowercase();
                let better = photos
                    .get(&address)
                    .is_none_or(|p| p.photo.is_empty() && !card.photo.is_empty());
                if better {
                    photos.insert(
                        address,
                        ContactPhoto {
                            photo: card.photo.clone(),
                            source: source.clone(),
                            href: card.href.clone(),
                        },
                    );
                }
            }
        }
        *KEPT.lock().unwrap_or_else(|e| e.into_inner()) = Some((
            self.store.path.clone(),
            revision,
            std::sync::Arc::new(photos.clone()),
        ));
        photos
    }

    /// A contact's photo's bytes: embedded, or fetched from its address.
    fn contact_photo_bytes(&self, photo: &str) -> Option<Vec<u8>> {
        if let Some(bytes) = carddav::photo_data(photo) {
            return Some(bytes);
        }
        let url = carddav::photo::fetchable(photo)?;
        let tls = self.tls_connector_pub();
        let fetched =
            futures::executor::block_on(carddav::photo::request(url, move || tls)).ok()??;
        Some(fetched.to_vec())
    }

    /// The photo Outlook or Exchange keeps beside a contact's card.
    fn photo_beside(&self, contact: &ContactPhoto) -> Result<Option<Vec<u8>>> {
        let resting_key = format!("contacts:{}", contact.source);
        if self.resting(&resting_key) {
            anyhow::bail!("resting");
        }
        let found = self.in_contacts_source(&contact.source, || -> Result<Option<Vec<u8>>> {
            let Some(server) = self.contacts_server() else {
                return Ok(None);
            };
            if let Some(id) = contact.href.strip_prefix("graph:")
                && let Some(a) = self.contacts_graph(&server)?
            {
                return self.with_graph_contacts(&a, |s| s.contact_photo(id));
            }
            if let Some(id) = contact.href.strip_prefix("ews:")
                && let Some(a) = self.contacts_ews(&server)?
            {
                return self.with_ews_locked(&a, |s| s.contact_photo(id));
            }
            Ok(None)
        });
        if found.is_err() {
            self.rest(&resting_key);
        }
        found
    }

    /// The picture of `address` in account `a`'s organization's directory
    /// (for colleagues), or among the people a Google account wrote to.
    fn directory_photo(&self, a: &Account, address: &str) -> Asked {
        let resting_key = format!("account:{}", a.id);
        if self.resting(&resting_key) {
            return Asked::Failed;
        }
        let mut found = Ok(None);
        if colleague(a, address) {
            found = match MailProvider::of(a) {
                Some(MailProvider::Graph) if self.graph_photos_allowed(a) => {
                    self.with_graph(a, |s| s.person_photo(address))
                }
                Some(MailProvider::Ews) => self.with_ews(a, |s| s.user_photo(address)),
                Some(MailProvider::Google) if self.google_directory_allowed(a) => self
                    .with_google(a, |s| s.search_directory(address, 5))
                    .map(|cards: Vec<carddav::Card>| {
                        carddav_photo(&cards, address).and_then(|p| self.contact_photo_bytes(&p))
                    }),
                _ => Ok(None),
            };
            if matches!(found, Ok(None)) {
                found = self.ldap_photo(address);
            }
        }
        if matches!(found, Ok(None))
            && MailProvider::of(a) == Some(MailProvider::Google)
            && self.granted(a, crate::sync::oauth::GOOGLE_OTHER_CONTACTS)
        {
            found = self
                .with_google(a, |s| s.search_other_contacts(address, 5))
                .map(|cards: Vec<carddav::Card>| {
                    carddav_photo(&cards, address).and_then(|p| self.contact_photo_bytes(&p))
                });
        }
        let answer = Asked::from(found);
        if matches!(answer, Asked::Failed) {
            self.rest(&resting_key);
        }
        answer
    }

    /// A person's photo in the LDAP directories of the contacts sources.
    fn ldap_photo(&self, address: &str) -> Result<Option<Vec<u8>>> {
        for id in self.contacts_source_ids() {
            let found = self.in_contacts_source(&id, || -> Result<Option<String>> {
                let Some(server) = self.contacts_server() else {
                    return Ok(None);
                };
                let Some(dir) = &server.ldap else {
                    return Ok(None);
                };
                let cards = self.ldap_search(&server, dir, address, 5)?;
                Ok(carddav_photo(&cards, address))
            })?;
            if let Some(photo) = found {
                return Ok(self.contact_photo_bytes(&photo));
            }
        }
        Ok(None)
    }

    fn graph_photos_allowed(&self, a: &Account) -> bool {
        a.oauth
            && self.credentials(a).is_ok_and(|s| {
                s.extra_scopes
                    .split_whitespace()
                    .any(|s| s == crate::sync::oauth::GRAPH_PEOPLE_PHOTOS)
            })
    }
    fn google_directory_allowed(&self, a: &Account) -> bool {
        self.google_directory_searchable(a) && self.granted(a, crate::sync::oauth::GOOGLE_DIRECTORY)
    }

    /// The accounts with pictures Picacho may not see yet, by id and
    /// address: Microsoft 365 accounts (their organization's), Google
    /// accounts (the people they wrote to, and a Workspace's directory)
    /// that haven't been asked.
    pub fn directory_pictures_to_allow(&self) -> Vec<(String, String)> {
        self.store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .filter(|a| match MailProvider::of(a) {
                Some(MailProvider::Graph) => {
                    organization_account(a) && a.oauth && !self.graph_photos_allowed(a)
                }
                Some(MailProvider::Google) => {
                    !self.granted(a, crate::sync::oauth::GOOGLE_OTHER_CONTACTS)
                        || (self.google_directory_searchable(a)
                            && !self.granted(a, crate::sync::oauth::GOOGLE_DIRECTORY))
                }
                _ => false,
            })
            .map(|a| (a.id, a.email))
            .collect()
    }

    /// Asks, in the browser, for account `id`'s pictures (see
    /// `directory_pictures_to_allow`). What was found without them is
    /// looked up again.
    pub fn allow_directory_pictures(
        &self,
        id: &str,
        cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == id)
            .context("no such account")?;
        match MailProvider::of(&a) {
            Some(MailProvider::Graph) => {
                self.grant_graph(&a, crate::sync::oauth::GRAPH_PEOPLE_PHOTOS, cancel)?
            }
            Some(MailProvider::Google) => {
                let mut scopes = vec![crate::sync::oauth::GOOGLE_OTHER_CONTACTS];
                if self.google_directory_searchable(&a) {
                    scopes.push(crate::sync::oauth::GOOGLE_DIRECTORY);
                }
                self.grant_google_all(&a, &scopes, cancel)?
            }
            _ => anyhow::bail!(t!("sender-pictures-not-this-account")),
        }
        self.store
            .remove_sender_row(&format!("{RESTS}account:{id}"))?;
        self.forget_asked(Source::Directory);
        Ok(())
    }

    /// Marks `source` not asked yet of every sender, so it's asked again.
    fn forget_asked(&self, source: Source) {
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        for (address, mut e) in self.entries(ADDRESS) {
            if e.asked.contains(&source) {
                e.asked.retain(|s| *s != source);
                self.save_entry(ADDRESS, &address, &e);
            }
        }
    }

    /// The website icon of `address`'s domain, as kept or fetched now: its
    /// file, `Some(None)` where it has none (or isn't asked: a mailbox
    /// provider's), `None` where it couldn't be asked.
    fn domain_icon(&self, address: &str) -> Option<Option<String>> {
        let Some(domain) = icon_domain(address) else {
            return Some(None);
        };
        // Senders of one domain looked up together fetch its icon once.
        let lock = {
            static FETCHING: Mutex<Option<HashMap<String, std::sync::Arc<Mutex<()>>>>> =
                Mutex::new(None);
            let mut fetching = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
            let map = fetching.get_or_insert_with(HashMap::new);
            map.retain(|_, l| std::sync::Arc::strong_count(l) > 1);
            map.entry(domain.clone()).or_default().clone()
        };
        let _one = lock.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(e) = self.entry(DOMAIN, &domain)
            && now() - e.checked < RECHECK
            && e.file
                .as_ref()
                .is_none_or(|f| self.senders_folder().join(f).is_file())
        {
            return Some(e.file);
        }
        let resting_key = format!("icon:{domain}");
        if self.resting(&resting_key) {
            return None;
        }
        let fetched = self
            .tls_connector_pub()
            .and_then(|tls| match self.icon_route() {
                IconRoute::DuckDuckGo => crate::sync::site_icon::fetch_through(
                    crate::sync::site_icon::DUCKDUCKGO,
                    &domain,
                    tls,
                ),
                IconRoute::Service(template) => {
                    crate::sync::site_icon::fetch_through(&template, &domain, tls)
                }
                IconRoute::Direct => crate::sync::site_icon::fetch(&domain, tls),
            });
        let file = match fetched {
            Ok(Some(icon)) => self.keep_image(icon, true).ok(),
            Ok(None) => None,
            // A site that can't be reached now is asked again later, but
            // not with every sender from it.
            Err(_) => {
                self.rest(&resting_key);
                return None;
            }
        };
        let _saving = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = self.entry(DOMAIN, &domain).and_then(|e| e.file)
            && Some(&old) != file.as_ref()
        {
            let _ = crate::sys::fs::remove_file(self.senders_folder().join(old));
        }
        self.save_entry(
            DOMAIN,
            &domain,
            &Entry {
                file: file.clone(),
                checked: now(),
                ..Entry::default()
            },
        );
        Some(file)
    }

    /// Decodes a picture and keeps it as a PNG; its file name.
    fn keep_picture(&self, bytes: &[u8], icon: bool) -> Result<String> {
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(128 * 1024 * 1024);
        let mut reader =
            image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
        reader.limits(limits);
        self.keep_image(reader.decode()?, icon)
    }

    /// Keeps `image` as a PNG: a photo cut round, an icon filling the
    /// square on white with rounded corners.
    fn keep_image(&self, image: image::DynamicImage, icon: bool) -> Result<String> {
        ensure!(image.width() > 0 && image.height() > 0, "empty picture");
        let image = if icon {
            // Filling the whole square, on white: an icon drawn for a
            // light page may be black on nothing.
            let filled = image.resize_to_fill(SIDE, SIDE, image::imageops::FilterType::CatmullRom);
            let mut white = image::RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([255; 4]));
            image::imageops::overlay(&mut white, &filled.to_rgba8(), 0, 0);
            round(white.into(), SIDE as f32 * ICON_CORNER)
        } else {
            round(
                image.resize_to_fill(SIDE, SIDE, image::imageops::FilterType::Lanczos3),
                SIDE as f32 / 2.,
            )
        };
        let folder = self.senders_folder();
        crate::sys::fs::create_dir_all(&folder)?;
        let file = format!("{}.png", uuid::Uuid::new_v4().simple());
        image.save_with_format(folder.join(&file), image::ImageFormat::Png)?;
        Ok(file)
    }
}

/// What one sender's lookup goes by.
struct Lookup<'a> {
    address: &'a str,
    account: Option<&'a Account>,
    photos: &'a HashMap<String, ContactPhoto>,
    own: &'a HashMap<String, PathBuf>,
    on: &'a HashSet<Source>,
}

/// A square picture with its corners rounded to `radius` (half its side:
/// a circle), the edge smoothed: GPUI doesn't round pictures' corners on
/// every platform.
fn round(image: image::DynamicImage, radius: f32) -> image::DynamicImage {
    let mut rgba = image.to_rgba8();
    let (w, h) = (rgba.width() as f32, rgba.height() as f32);
    let r = radius.min(w.min(h) / 2.);
    for (x, y, pixel) in rgba.enumerate_pixels_mut() {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        // The distance past the nearest corner's circle, inside the
        // square inset by the radius.
        let dx = (r - px).max(px - (w - r)).max(0.);
        let dy = (r - py).max(py - (h - r)).max(0.);
        let inside = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0., 1.);
        pixel[3] = (f32::from(pixel[3]) * inside).round() as u8;
    }
    image::DynamicImage::ImageRgba8(rgba)
}

/// The photo of the card (of those a directory found) for `address`.
fn carddav_photo(cards: &[carddav::Card], address: &str) -> Option<String> {
    crate::manage::attachments::card_for(cards, address)
        .map(|c| c.photo.clone())
        .filter(|p| !p.is_empty())
}

#[cfg(test)]
#[path = "sender_pictures_tests.rs"]
mod tests;
