//! The CalDAV/CardDAV server for apps on this device (`sync/dav_server`):
//! every source's calendars, task lists, notebooks and address books, as
//! Picacho holds them, served on loopback to Thunderbird, Evolution,
//! Akonadi, macOS Calendar and Contacts, DAVx⁵ and jtx Board.
//!
//! Everything is off by default, one thing at a time (`Settings`): the
//! server; each collection (`served`, none until chosen; a collection made
//! later waits to be chosen); each app, given a password of its own
//! (`add_dav_app`, shown once; only its SHA-256 is kept, in the keychain)
//! that may be read-only or limited to some collections. Turning the
//! server off revokes every app. A policy can forbid it
//! (`DisableDavServer`); it can refuse while Picacho is locked.
//!
//! Reads come from what Picacho keeps, decrypted in memory for Pinal and
//! Proton as the views have it; nothing more is kept on disk. Writes go the
//! way the window's do (`import_events`, `import_tasks`, `put_note_entry`,
//! `save_contact_in`, the deletes), so a change reaches its account (sealed
//! again where the account seals) before the app is answered; where it
//! can't, the app is told and tries again, as DAV clients do.
//!
//! An item's name is the one its app gave it (`dav_server_names`), else a
//! hash of its UID; its ETag a hash of its text. Sync tokens count the
//! steps of a log kept in the store of which names changed when
//! (`SyncLog`), so they hold across restarts; one older than what's kept
//! has the app read the collection whole again. An app may make a calendar
//! or address book (`dav_make`): it goes where new ones of its kind go,
//! served at the path the app chose (`Settings::aliases`).
//!
//! The server runs in whichever process holds the store (the window, the
//! background process, Android's service): `start` watches the settings
//! and policy and serves while they say so.
use super::*;
use crate::sync::caldav;
use crate::sync::dav_server::{
    self as dav, Access, Bound, Busy, Changes, Collection, Condition, DeadProp, Forbidden, Full,
    Grant, Invalid, Kind, Listed, Precondition, Principal, Repository,
};
use crate::sync::ical;
use std::collections::BTreeMap;

#[path = "dav_overlay.rs"]
mod overlay;

/// Whether this build offers it: not on iOS, where it would serve only
/// while Picacho is in front.
pub const AVAILABLE: bool = cfg!(not(target_os = "ios"));
/// The server's settings, JSON.
pub const PREFERENCE: &str = "dav_server";
/// The keychain entry's name holding the apps' password hashes, and a
/// revision bumped when they change.
const KEY_NAME: &str = "dav_server_key_name";
const KEY_REVISION: &str = "dav_server_key_revision";
/// The names apps gave items: collection → UID → name.
const NAMES: &str = "dav_server_names";
/// The most apps given passwords.
pub const MAX_APPS: usize = 32;
/// The longest app name.
pub const MAX_APP_NAME: usize = 64;
/// Names remembered per collection.
const MAX_NAMES: usize = 20_000;
/// Where a port is first chosen from.
const PORTS: std::ops::Range<u16> = 30_000..40_000;
/// How often the settings are looked at again when nothing wakes it.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_secs(15);

/// The server's settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub enabled: bool,
    /// The port on loopback (chosen when first turned on).
    #[serde(default)]
    pub port: u16,
    /// Answer nothing while Picacho is locked.
    #[serde(default)]
    pub refuse_locked: bool,
    /// The collections served (`Offered::id`).
    #[serde(default)]
    pub served: Vec<String>,
    #[serde(default)]
    pub apps: Vec<App>,
    /// Where apps made collections (`make`): collection id → path segment.
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
    /// Apps may share the collections they may change with each other
    /// (WebDAV ACL, resource sharing).
    #[serde(default)]
    pub app_sharing: bool,
}

/// An app given a password.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct App {
    pub id: String,
    pub name: String,
    /// The user name it signs in with.
    pub user: String,
    #[serde(default)]
    pub read_only: bool,
    /// The collections it sees; empty: every one served.
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub created: i64,
    /// Collections another app took from it by sharing, though it sees
    /// every one served (`collections` empty).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withheld: Vec<String>,
    /// Collections another app shared with it to read only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read_only_in: Vec<String>,
}

impl App {
    /// Whether it sees collection `id` (`Offered::id`), where served.
    pub fn sees(&self, id: &str) -> bool {
        (self.collections.is_empty() || self.collections.iter().any(|c| c == id))
            && !self.withheld.iter().any(|c| c == id)
    }
    /// Whether it may only read collection `id`.
    pub fn reads_only(&self, id: &str) -> bool {
        self.read_only || self.read_only_in.iter().any(|c| c == id)
    }
}

impl Settings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    fn save(&self, store: &Store) -> Result<()> {
        store.set_preference(PREFERENCE, &serde_json::to_string(self)?)
    }
}

/// What a collection holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// Events (and tasks, where the calendar takes them).
    Calendar,
    Tasks,
    Notes,
    Contacts,
}

/// A collection that can be served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub id: String,
    pub holds: Holds,
    pub name: String,
    /// The account or server it's on (this computer's for local ones).
    pub place: String,
    pub color: String,
    pub writable: bool,
    /// Whether its account seals it end to end (Pinal, Proton): apps given
    /// it read it opened.
    pub sealed: bool,
    components: Vec<String>,
    source: String,
    href: String,
    /// What its account says it's for, its time zone (an IANA name) and
    /// whether it's left out of free/busy, served as its properties.
    description: String,
    timezone: String,
    transparent: bool,
}

impl Offered {
    /// Whether it's kept on this computer rather than by an account.
    pub fn on_this_computer(&self) -> bool {
        self.place == *t!("manage-contacts-on-this-computer")
            || self.place == *t!("manage-journal-on-this-computer")
    }
    fn collection(&self, read_only: bool) -> Collection {
        Collection {
            id: self.id.clone(),
            kind: if self.holds == Holds::Contacts {
                Kind::AddressBook
            } else {
                Kind::Calendar
            },
            name: if self.place.is_empty() || self.place == self.name {
                self.name.clone()
            } else {
                format!("{} ({})", self.name, self.place)
            },
            color: self.color.clone(),
            components: self.components.clone(),
            writable: self.writable && !read_only,
            order: None,
            description: self.description.clone(),
            timezone: self.timezone.clone(),
            transparent: self.transparent,
        }
    }
    fn kind(&self) -> Kind {
        if self.holds == Holds::Contacts {
            Kind::AddressBook
        } else {
            Kind::Calendar
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn sha256(text: &str) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(text.as_bytes()).into()
}

/// A collection's id: a hash of what it is, stable while it's there.
fn collection_id(what: &str, source: &str, href: &str) -> String {
    hex(&sha256(&format!("{what}\n{source}\n{href}"))[..12])
}
/// An item's name where its app gave none: a hash of its UID.
pub(super) fn default_name(uid: &str, kind: Kind) -> String {
    format!("{}{}", hex(&sha256(uid)[..16]), kind.extension())
}
fn etag_of(text: &str) -> String {
    format!("\"{}\"", hex(&sha256(text)[..16]))
}

/// Calendar text with its DTSTAMPs and LAST-MODIFIEDs (written as the
/// moment it's written: a task's text always is) at the LAST-MODIFIED of
/// `kept`, the item as Picacho keeps it, else a fixed time, so the same item
/// is the same text, and keeps its ETag, however often it's read.
fn stable_stamps(text: &str, kept: &str) -> String {
    let modified = kept
        .lines()
        .find_map(|l| l.strip_prefix("LAST-MODIFIED:"))
        .map(|v| v.trim().to_owned())
        .unwrap_or_else(|| "20000101T000000Z".to_owned());
    text.split("\r\n")
        .map(|l| {
            if l.starts_with("DTSTAMP:") {
                format!("DTSTAMP:{modified}")
            } else if l.starts_with("LAST-MODIFIED:") {
                format!("LAST-MODIFIED:{modified}")
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\r\n")
}

/// A macOS configuration profile setting up Calendar and Contacts for app
/// `app` (its password `password`), connecting to the server on `port`:
/// opened, System Settings offers to install it (General → Device
/// Management; Privacy & Security → Profiles before macOS 15). It holds the password, so it's written where only this
/// user reads and removed once the password is dismissed
/// (`write_apple_profile`, `forget_apple_profiles`).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn apple_profile(app: &App, password: &str, port: u16) -> String {
    let x = |t: &str| {
        t.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let id = format!("tech.pinal.picacho.dav.{}", x(&app.user));
    let principal = format!("http://127.0.0.1:{port}/dav/principal/");
    let account = |kind: &str, label: &str, payload: &str| {
        format!(
            "    <dict>\n\
             \x20     <key>{kind}AccountDescription</key><string>{label}</string>\n\
             \x20     <key>{kind}HostName</key><string>127.0.0.1</string>\n\
             \x20     <key>{kind}Port</key><integer>{port}</integer>\n\
             \x20     <key>{kind}PrincipalURL</key><string>{principal}</string>\n\
             \x20     <key>{kind}UseSSL</key><false/>\n\
             \x20     <key>{kind}Username</key><string>{user}</string>\n\
             \x20     <key>{kind}Password</key><string>{password}</string>\n\
             \x20     <key>PayloadType</key><string>{payload}</string>\n\
             \x20     <key>PayloadIdentifier</key><string>{id}.{kind}</string>\n\
             \x20     <key>PayloadUUID</key><string>{uuid}</string>\n\
             \x20     <key>PayloadVersion</key><integer>1</integer>\n\
             \x20     <key>PayloadDisplayName</key><string>{label}</string>\n\
             \x20   </dict>\n",
            label = x(label),
            user = x(&app.user),
            password = x(password),
            uuid = uuid::Uuid::new_v4().to_string().to_uppercase(),
        )
    };
    let calendars = t!("dav-server-apple-calendars");
    let contacts = t!("dav-server-apple-contacts");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \x20 <key>PayloadContent</key>\n\
         \x20 <array>\n\
         {cal}{card}\
         \x20 </array>\n\
         \x20 <key>PayloadDisplayName</key><string>{name}</string>\n\
         \x20 <key>PayloadDescription</key><string>{description}</string>\n\
         \x20 <key>PayloadIdentifier</key><string>{id}</string>\n\
         \x20 <key>PayloadType</key><string>Configuration</string>\n\
         \x20 <key>PayloadUUID</key><string>{uuid}</string>\n\
         \x20 <key>PayloadVersion</key><integer>1</integer>\n\
         \x20 <key>PayloadRemovalDisallowed</key><false/>\n\
         </dict>\n\
         </plist>\n",
        cal = account("CalDAV", calendars, "com.apple.caldav.account"),
        card = account("CardDAV", contacts, "com.apple.carddav.account"),
        name = x(&t!(
            "dav-server-apple-profile-name",
            name = app.name.as_str()
        )),
        description = x(t!("dav-server-apple-profile-description")),
        uuid = uuid::Uuid::new_v4().to_string().to_uppercase(),
    )
}

/// The collections of `offered` that collection `from` (an `Offered::id`)
/// can be copied or moved to: the writable ones of its kind but itself.
pub fn move_targets<'a>(offered: &'a [Offered], from: &str) -> Vec<&'a Offered> {
    let Some(f) = offered.iter().find(|o| o.id == from) else {
        return Vec::new();
    };
    offered
        .iter()
        .filter(|o| o.id != from && o.holds == f.holds && o.writable)
        .collect()
}

/// What `move_collection` did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub copied: usize,
    pub failed: usize,
    pub first_error: Option<String>,
    /// The collection moved from was deleted.
    pub removed: bool,
}

fn with_new_uid(text: &str) -> String {
    let uid = format!("{}@picacho", uuid::Uuid::new_v4());
    ical::unfold(text)
        .into_iter()
        .map(|l| {
            let name = l.split([';', ':']).next().unwrap_or_default();
            if name.eq_ignore_ascii_case("UID") {
                ical::fold(&format!("UID:{uid}"))
            } else {
                ical::fold(&l)
            }
        })
        .collect()
}

/// What an item is, to change or remove it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    Event,
    /// A task, and whether it's done (in the Completed history).
    Task(bool),
    Note,
    Card,
}

/// An item as served.
#[derive(Clone, Debug)]
struct Item {
    uid: String,
    name: String,
    etag: String,
    text: String,
    what: What,
    /// Where it's bound here from another collection (RFC 5842): the
    /// collection it's kept in (`Offered::id`).
    from: Option<String>,
}

/// The app passwords' hashes: app id → SHA-256 (hex).
type Hashes = BTreeMap<String, String>;

static HASHES: Mutex<Option<(std::path::PathBuf, String, Hashes)>> = Mutex::new(None);

fn hashes(store: &Store) -> Result<Hashes> {
    let rev = store.preference(KEY_REVISION).unwrap_or_default();
    if let Some((path, r, h)) = HASHES.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        && *path == store.path
        && *r == rev
    {
        return Ok(h.clone());
    }
    let loaded: Hashes = match store.preference(KEY_NAME) {
        Some(name) if !name.is_empty() => store
            .key_store()
            .load(&name)?
            .and_then(|t| serde_json::from_str(t.as_str()).ok())
            .unwrap_or_default(),
        _ => Hashes::new(),
    };
    *HASHES.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((store.path.clone(), rev, loaded.clone()));
    Ok(loaded)
}

fn save_hashes(store: &Store, h: &Hashes) -> Result<()> {
    let name = match store.preference(KEY_NAME) {
        Some(n) if !n.is_empty() => n,
        _ => {
            let n = format!("picacho-dav-server-{}", uuid::Uuid::new_v4().simple());
            store.set_preference(KEY_NAME, &n)?;
            n
        }
    };
    if h.is_empty() {
        store.key_store().delete(&name)?;
    } else {
        store.key_store().save(&name, &serde_json::to_string(h)?)?;
    }
    store.set_preference(KEY_REVISION, &uuid::Uuid::new_v4().simple().to_string())
}

/// Two hashes compared in constant time.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// A new app password: 24 letters and digits, about 140 bits.
fn new_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let bytes: [u8; 24] = rand::random();
    bytes
        .iter()
        .map(|b| ALPHABET[*b as usize % ALPHABET.len()] as char)
        .collect()
}

impl Backend {
    /// Every collection that can be served, of every source: calendars
    /// (with their tasks), task lists, notebooks and address books.
    pub fn dav_offered(&self) -> Vec<Offered> {
        let mut out = Vec::new();
        // Picacho keeps new events in this computer's zone: a calendar
        // that names none is in it.
        let here = super::calendar::local_zone().unwrap_or_default();
        let zone_of = |c: &caldav::Calendar| {
            if c.timezone_id.is_empty() {
                here.clone()
            } else {
                c.timezone_id.clone()
            }
        };
        for source in self.calendar_source_ids() {
            let place = self.calendar_source_label(&source);
            self.in_calendar_source(&source, || {
                let Some(server) = self.calendar_server() else {
                    return;
                };
                let sealed = !server.pinal_account.is_empty()
                    || !server.proton_account.is_empty()
                    || !server.tuta_account.is_empty();
                for c in self.calendars() {
                    let mut components: Vec<String> = if c.components.is_empty() {
                        vec!["VEVENT".into(), "VTODO".into()]
                    } else {
                        c.components
                            .iter()
                            .filter(|k| *k == "VEVENT" || *k == "VTODO")
                            .cloned()
                            .collect()
                    };
                    // Notebooks are served as notebooks, below.
                    if components.is_empty() {
                        continue;
                    }
                    components.dedup();
                    let holds = if components.iter().any(|k| k == "VEVENT") {
                        Holds::Calendar
                    } else {
                        Holds::Tasks
                    };
                    out.push(Offered {
                        id: collection_id("calendar", &source, &c.href),
                        holds,
                        name: c.name.clone(),
                        place: place.clone(),
                        color: c.color.chars().take(7).collect(),
                        writable: c.writable && !server.feed,
                        sealed,
                        components,
                        source: source.clone(),
                        href: c.href.clone(),
                        description: c.description.clone(),
                        timezone: zone_of(&c),
                        transparent: c.transparent,
                    });
                }
                for l in self.task_lists() {
                    if out.iter().any(|o| o.source == source && o.href == l.href) {
                        continue;
                    }
                    out.push(Offered {
                        id: collection_id("calendar", &source, &l.href),
                        holds: Holds::Tasks,
                        name: l.name.clone(),
                        place: place.clone(),
                        color: l.color.chars().take(7).collect(),
                        writable: l.writable,
                        sealed,
                        components: vec!["VTODO".into()],
                        source: source.clone(),
                        href: l.href.clone(),
                        description: l.description.clone(),
                        timezone: zone_of(&l),
                        transparent: l.transparent,
                    });
                }
            });
        }
        for nb in self.notebooks() {
            let sealed = !nb.local()
                && self.in_calendar_source(&nb.source, || {
                    self.calendar_server().is_some_and(|s| {
                        !s.pinal_account.is_empty() || !s.proton_account.is_empty()
                    })
                });
            out.push(Offered {
                id: collection_id("notes", &nb.source, &nb.id),
                holds: Holds::Notes,
                place: self.notebook_place(&nb),
                name: nb.name.clone(),
                color: nb.color.chars().take(7).collect(),
                writable: nb.writable,
                sealed,
                components: vec!["VJOURNAL".into()],
                source: nb.source.clone(),
                href: nb.id.clone(),
                description: nb
                    .calendar
                    .as_ref()
                    .map(|c| c.description.clone())
                    .unwrap_or_default(),
                timezone: nb.calendar.as_ref().map_or_else(|| here.clone(), zone_of),
                transparent: false,
            });
        }
        for b in self.address_book_list() {
            let (sealed, description) = self.in_contacts_source(&b.source, || {
                self.contacts_server().map_or((false, String::new()), |s| {
                    (
                        !s.pinal_account.is_empty()
                            || !s.proton_account.is_empty()
                            || !s.tuta_account.is_empty(),
                        s.books
                            .get(&b.href)
                            .map(|l| l.description.clone())
                            .unwrap_or_default(),
                    )
                })
            });
            out.push(Offered {
                id: collection_id("contacts", &b.source, &b.href),
                holds: Holds::Contacts,
                place: if b.account.is_empty() {
                    t!("manage-contacts-on-this-computer").to_owned()
                } else {
                    b.account.clone()
                },
                name: b.name.clone(),
                color: String::new(),
                writable: b.writable,
                sealed,
                components: Vec::new(),
                source: b.source.clone(),
                href: b.href.clone(),
                description,
                timezone: String::new(),
                transparent: false,
            });
        }
        out
    }

    /// The server's settings.
    pub fn dav_settings(&self) -> Settings {
        Settings::load(&self.store)
    }
    /// Writes app `app`'s macOS configuration profile (`apple_profile`)
    /// where only this user reads, for System Settings to open.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn write_apple_profile(&self, app: &App, password: &str) -> Result<std::path::PathBuf> {
        let port = self.dav_settings().port;
        ensure!(port >= 1024, t!("manage-dav-server-off"));
        let dir = crate::manage::paths::cache_dir_for(&self.store.path).join("apple-profiles");
        crate::sys::fs::create_dir_all(&dir)?;
        crate::manage::attachment_files::protect(&dir);
        let user: String = app
            .user
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect();
        let path = dir.join(format!("Picacho {user}.mobileconfig"));
        let mut options = crate::sys::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        std::io::Write::write_all(
            &mut options.open(&path)?,
            apple_profile(app, password, port).as_bytes(),
        )?;
        Ok(path)
    }
    /// Removes the profiles written (the passwords in them).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn forget_apple_profiles(&self) {
        let dir = crate::manage::paths::cache_dir_for(&self.store.path).join("apple-profiles");
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
    /// Whether the database's key is kept only on security keys
    /// (`vault_keys`): then neither this server nor the phone's own apps
    /// are offered, as they'd work only while a security key had unlocked
    /// it, and nothing decrypted is kept aside to work around that.
    pub fn store_on_security_keys(&self) -> bool {
        crate::manage::vault_keys::is_on(&self.store.path)
    }
    fn change_dav(&self, change: impl FnOnce(&mut Settings) -> Result<()>) -> Result<Settings> {
        let mut s = Settings::load(&self.store);
        change(&mut s)?;
        s.save(&self.store)?;
        wake();
        Ok(s)
    }
    /// Turns the server on (on a port chosen the first time) or off. Off,
    /// every app's password is revoked.
    pub fn set_dav_enabled(&self, on: bool) -> Result<()> {
        ensure!(
            !on || !crate::manage::policy::current().disable_dav_server,
            t!("manage-dav-server-policy")
        );
        ensure!(
            !on || !self.store_on_security_keys(),
            t!("manage-dav-server-security-keys")
        );
        self.change_dav(|s| {
            s.enabled = on;
            if on && s.port == 0 {
                s.port = PORTS.start + rand::random::<u16>() % (PORTS.end - PORTS.start);
            }
            if !on && !s.apps.is_empty() {
                s.apps.clear();
                save_hashes(&self.store, &Hashes::new())?;
            }
            Ok(())
        })?;
        Ok(())
    }
    /// Serves on `port` of loopback from now on (1024 and above).
    pub fn set_dav_port(&self, port: u16) -> Result<()> {
        ensure!(port >= 1024, t!("manage-dav-server-port"));
        self.change_dav(|s| {
            s.port = port;
            Ok(())
        })?;
        Ok(())
    }
    pub fn set_dav_refuse_locked(&self, on: bool) -> Result<()> {
        self.change_dav(|s| {
            s.refuse_locked = on;
            Ok(())
        })?;
        Ok(())
    }
    /// Serves collection `id` (`Offered::id`), or stops serving it.
    pub fn set_dav_served(&self, id: &str, on: bool) -> Result<()> {
        ensure!(
            !on || self.dav_offered().iter().any(|o| o.id == id),
            t!("manage-dav-server-no-such-collection")
        );
        self.change_dav(|s| {
            s.served.retain(|x| x != id);
            if on {
                s.served.push(id.to_owned());
            }
            Ok(())
        })?;
        Ok(())
    }
    /// Gives app `name` a password: the app as kept, and its password,
    /// shown this once. `collections`: the ones it sees (empty: every one
    /// served).
    pub fn add_dav_app(
        &self,
        name: &str,
        read_only: bool,
        collections: Vec<String>,
    ) -> Result<(App, String)> {
        let name = name.trim();
        ensure!(
            !name.is_empty() && name.len() <= MAX_APP_NAME && !name.chars().any(char::is_control),
            t!("manage-dav-server-app-name")
        );
        let password = new_password();
        let mut made = App::default();
        self.change_dav(|s| {
            ensure!(s.enabled, t!("manage-dav-server-off"));
            ensure!(
                s.apps.len() < MAX_APPS,
                t!("manage-dav-server-too-many-apps")
            );
            let stem: String = name
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .map(|c| c.to_ascii_lowercase())
                .take(24)
                .collect();
            let stem = if stem.is_empty() {
                "app".to_owned()
            } else {
                stem
            };
            let mut user = stem.clone();
            let mut n = 2;
            while s.apps.iter().any(|a| a.user == user) {
                user = format!("{stem}{n}");
                n += 1;
            }
            made = App {
                id: uuid::Uuid::new_v4().simple().to_string(),
                name: name.to_owned(),
                user,
                read_only,
                collections,
                created: chrono::Utc::now().timestamp(),
                ..Default::default()
            };
            let mut h = hashes(&self.store)?;
            h.insert(made.id.clone(), hex(&sha256(&password)));
            save_hashes(&self.store, &h)?;
            s.apps.push(made.clone());
            Ok(())
        })?;
        Ok((made, password))
    }
    /// Limits app `id` to collections `collections` (empty: every one
    /// served).
    pub fn set_dav_app_collections(&self, id: &str, collections: Vec<String>) -> Result<()> {
        self.change_dav(|s| {
            let app = s
                .apps
                .iter_mut()
                .find(|a| a.id == id)
                .with_context(|| t!("manage-dav-server-no-such-app"))?;
            app.collections = collections;
            // Chosen here, they're chosen anew: what other apps shared or
            // took away goes.
            app.withheld.clear();
            app.read_only_in.clear();
            Ok(())
        })?;
        Ok(())
    }
    /// Lets apps share the collections they may change with each other, or
    /// stops them (what they shared stays as it is).
    pub fn set_dav_app_sharing(&self, on: bool) -> Result<()> {
        self.change_dav(|s| {
            s.app_sharing = on;
            Ok(())
        })?;
        Ok(())
    }
    /// Makes a collection an app asked for (MKCALENDAR, MKCOL) where new
    /// ones of its kind go: an address book where new contacts go; a
    /// calendar taking events where new events go; one of tasks alone as
    /// a task list where the first source keeping lists has them, else a
    /// calendar; one of notes alone as a notebook beside the one new notes
    /// go to. Its id (`Offered::id`).
    fn dav_make(&self, kind: Kind, name: &str, components: &[String]) -> Result<String> {
        let before: HashSet<String> = self.dav_offered().into_iter().map(|o| o.id).collect();
        let has = |c: &str| components.iter().any(|k| k == c);
        let holds = match kind {
            Kind::AddressBook => {
                self.create_address_book(name)?;
                Holds::Contacts
            }
            Kind::Calendar if has("VEVENT") => {
                self.create_calendar(name, "")?;
                Holds::Calendar
            }
            Kind::Calendar if has("VTODO") => match self.task_list_sources().first() {
                Some(source) => {
                    self.create_task_list(source, name)?;
                    Holds::Tasks
                }
                None => {
                    self.create_calendar(name, "")?;
                    Holds::Calendar
                }
            },
            Kind::Calendar => {
                let source = self
                    .notebook(&self.default_notebook())
                    .map(|nb| nb.source)
                    .unwrap_or_else(|| super::journal::LOCAL_SOURCE.to_owned());
                self.create_notebook(&source, name)?;
                Holds::Notes
            }
        };
        self.dav_offered()
            .into_iter()
            .find(|o| {
                !before.contains(&o.id)
                    && (o.holds == holds || kind == Kind::Calendar && o.kind() == kind)
            })
            .map(|o| o.id)
            .with_context(|| t!("manage-dav-server-not-made"))
    }
    /// Serves collection `id`, just made by app `app` at path segment
    /// `segment`, there, and lets that app see it.
    fn dav_adopt(&self, id: &str, segment: &str, app: &str) -> Result<()> {
        self.change_dav(|s| {
            if !s.served.iter().any(|x| x == id) {
                s.served.push(id.to_owned());
            }
            s.aliases.insert(id.to_owned(), segment.to_owned());
            if let Some(a) = s.apps.iter_mut().find(|a| a.id == app)
                && !a.collections.is_empty()
                && !a.collections.iter().any(|x| x == id)
            {
                a.collections.push(id.to_owned());
            }
            Ok(())
        })?;
        Ok(())
    }
    /// Revokes app `id`'s password.
    pub fn remove_dav_app(&self, id: &str) -> Result<()> {
        self.change_dav(|s| {
            s.apps.retain(|a| a.id != id);
            let mut h = hashes(&self.store)?;
            h.remove(id);
            save_hashes(&self.store, &h)
        })?;
        Ok(())
    }

    /// The names apps gave items of collection `id`, by UID.
    fn dav_names(&self, id: &str) -> BTreeMap<String, String> {
        self.store
            .preference(NAMES)
            .and_then(|j| {
                serde_json::from_str::<BTreeMap<String, BTreeMap<String, String>>>(&j).ok()
            })
            .and_then(|mut all| all.remove(id))
            .unwrap_or_default()
    }
    /// Remembers that item `uid` of collection `id` is called `name`.
    fn name_dav_item(&self, id: &str, uid: &str, name: &str, kind: Kind) -> Result<()> {
        let mut all: BTreeMap<String, BTreeMap<String, String>> = self
            .store
            .preference(NAMES)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let names = all.entry(id.to_owned()).or_default();
        if name == default_name(uid, kind) {
            names.remove(uid);
        } else if names.len() < MAX_NAMES {
            names.insert(uid.to_owned(), name.to_owned());
        }
        self.store
            .set_preference(NAMES, &serde_json::to_string(&all)?)
    }

    /// What collection `o` holds, as served.
    fn dav_items(&self, o: &Offered) -> Vec<Item> {
        let kind = o.kind();
        let names = self.dav_names(&o.id);
        let item = |uid: String, text: String, what: What| Item {
            name: names
                .get(&uid)
                .cloned()
                .unwrap_or_else(|| default_name(&uid, kind)),
            etag: etag_of(&text),
            uid,
            text,
            what,
            from: None,
        };
        let mut out = Vec::new();
        match o.holds {
            Holds::Calendar | Holds::Tasks => self.in_calendar_source(&o.source, || {
                if o.holds == Holds::Calendar {
                    for e in self.cached_events().iter().filter(|e| e.calendar == o.href) {
                        let text = if e.overrides.is_empty() {
                            ical::to_store(&e.event)
                        } else {
                            ical::to_store_all(&e.event, &e.overrides)
                        };
                        let text = stable_stamps(&text, &e.event.source);
                        out.push(item(e.event.uid.clone(), text, What::Event));
                    }
                }
                let mut seen = HashSet::new();
                let open = self.calendar_tasks();
                let done = self.completed_tasks();
                for (t, finished) in open
                    .iter()
                    .map(|t| (t, false))
                    .chain(done.iter().map(|t| (t, true)))
                {
                    if t.calendar != o.href || !seen.insert(t.event.uid.clone()) {
                        continue;
                    }
                    let text = stable_stamps(
                        &ical::tasks_to_store(&t.event, &t.overrides),
                        &t.event.source,
                    );
                    out.push(item(t.event.uid.clone(), text, What::Task(finished)));
                }
            }),
            Holds::Notes => {
                for n in self.user_notes(Some(&o.href)) {
                    let text = caldav::journal_text(&n.journal, n.changed());
                    out.push(item(n.journal.uid.clone(), text, What::Note));
                }
            }
            Holds::Contacts => {
                let books = self.address_book_list();
                for (source, card) in self.contacts_by_source(|s| s == o.source) {
                    let book = Self::book_of(&books, &source, &card)
                        .or_else(|| books.iter().find(|b| b.source == source));
                    if book.is_some_and(|b| b.href == o.href) && !card.uid.is_empty() {
                        let text = crate::sync::carddav::write_vcard(&card);
                        out.push(item(card.uid.clone(), text, What::Card));
                    }
                }
            }
        }
        // Two items can't share a name: the first keeps it.
        let mut names_seen = HashSet::new();
        out.retain(|i| names_seen.insert(i.name.clone()));
        self.overlaid(o, &mut out);
        out
    }

    // Saves the overlays as they stand now: names the account's copy holds
    // leave them, and items gone take theirs.
    fn overlaid(&self, o: &Offered, items: &mut [Item]) {
        let before = overlay::load(&self.store, &o.id);
        if before.is_empty() {
            return;
        }
        let mut now = BTreeMap::new();
        for item in items.iter_mut() {
            let Some(kept) = before.get(&item.uid) else {
                continue;
            };
            let (text, left) = overlay::merged(&item.text, &item.etag, kept);
            if text != item.text {
                item.etag = etag_of(&text);
                item.text = text;
            }
            if !left.props.is_empty() {
                now.insert(item.uid.clone(), left);
            }
        }
        if now != before
            && let Err(e) = overlay::save(&self.store, &o.id, &now)
        {
            eprintln!("Picacho: apps' properties kept aside weren't saved: {e:#}");
        }
    }

    /// Writes item text `text` (an app's) into collection `o`.
    fn dav_write(&self, o: &Offered, text: &str) -> Result<String> {
        let failed = |done: &crate::manage::backend::calendar_files::Imported| -> Result<()> {
            if done.failed > 0 {
                return Err(Invalid(done.first_error.clone().unwrap_or_default()).into());
            }
            Ok(())
        };
        match o.holds {
            Holds::Calendar | Holds::Tasks => {
                let events = ical::parse(text).events;
                let tasks = ical::parse_tasks(text);
                if let Some(e) = events.first().filter(|_| o.holds == Holds::Calendar) {
                    let uid = e.uid.clone();
                    failed(&self.import_events(events, Some(&o.href), None)?)?;
                    Ok(uid)
                } else if let Some(t) = tasks
                    .first()
                    .filter(|_| o.components.iter().any(|k| k == "VTODO"))
                {
                    let uid = t.uid.clone();
                    failed(&self.import_tasks_reviving(tasks, Some(&o.href))?)?;
                    Ok(uid)
                } else {
                    Err(Invalid(t!("manage-dav-server-wrong-kind").to_owned()).into())
                }
            }
            Holds::Notes => {
                let j = caldav::parse_journal(text)
                    .ok_or_else(|| Invalid(t!("manage-dav-server-wrong-kind").to_owned()))?;
                let uid = j.uid.clone();
                self.put_note_entry(&o.href, j)?;
                Ok(uid)
            }
            Holds::Contacts => {
                let mut card = crate::sync::carddav::parse_vcards(text)
                    .into_iter()
                    .next()
                    .filter(|c| !c.uid.is_empty())
                    .ok_or_else(|| Invalid(t!("manage-dav-server-wrong-kind").to_owned()))?;
                if let Some(kept) = self
                    .contacts_by_source(|s| s == o.source)
                    .into_iter()
                    .map(|(_, c)| c)
                    .find(|c| c.uid == card.uid)
                {
                    card.href = kept.href;
                    card.etag = kept.etag;
                    card.photo_blob = kept.photo_blob;
                }
                let uid = card.uid.clone();
                self.save_contact_in(card, &o.source, &o.href)?;
                Ok(uid)
            }
        }
    }

    /// Copies collection `from`'s items (an `Offered::id`) into collection
    /// `to`, as an app writing them would (what its account can't keep is
    /// kept aside here, `overlay`); with `remove`, then removes them from
    /// `from` and deletes it where it can be. Within one account the copies
    /// get UIDs of their own (else the account would take each for the one
    /// it has); between accounts they keep theirs, so replies to
    /// invitations still find them. Nothing is removed unless every item
    /// was copied.
    pub fn move_collection(&self, from: &str, to: &str, remove: bool) -> Result<Moved> {
        let offered = self.dav_offered();
        let find = |id: &str| {
            offered
                .iter()
                .find(|o| o.id == id)
                .cloned()
                .with_context(|| t!("manage-dav-server-no-such-collection"))
        };
        let (from, to) = (find(from)?, find(to)?);
        ensure!(
            from.id != to.id && from.holds == to.holds,
            t!("manage-pim-move-wrong-kind")
        );
        ensure!(to.writable, t!("manage-pim-move-read-only"));
        debug_assert!(
            move_targets(&offered, &from.id)
                .iter()
                .any(|o| o.id == to.id)
        );
        ensure!(!remove || from.writable, t!("manage-pim-move-read-only"));
        let fresh_uids = from.source == to.source;
        let mut moved = Moved::default();
        let mut copied = Vec::new();
        for item in self.dav_items(&from) {
            let text = if fresh_uids {
                with_new_uid(&item.text)
            } else {
                item.text.clone()
            };
            match self
                .dav_write(&to, &text)
                .and_then(|uid| self.keep_aside(&to, &uid, &text))
            {
                Ok(()) => {
                    moved.copied += 1;
                    copied.push(item);
                }
                Err(e) => {
                    moved.failed += 1;
                    moved.first_error.get_or_insert_with(|| format!("{e:#}"));
                }
            }
        }
        if !remove || moved.failed > 0 {
            return Ok(moved);
        }
        for item in &copied {
            self.dav_remove_within(&from, item)?;
        }
        overlay::save(&self.store, &from.id, &BTreeMap::new())?;
        let deleted = match from.holds {
            Holds::Calendar => {
                self.in_calendar_source(&from.source, || self.delete_calendar(&from.href))
            }
            Holds::Tasks => {
                self.in_calendar_source(&from.source, || self.delete_task_list(&from.href))
            }
            Holds::Notes => self.delete_notebook(&from.href),
            Holds::Contacts => self
                .in_contacts_source(&from.source, || self.delete_address_book(&from.href))
                .map(drop),
        };
        // A collection that can't be deleted (an account's first, this
        // computer's address book) stays, empty.
        moved.removed = deleted.is_ok();
        Ok(moved)
    }

    // Compared against the item as it reads now, its earlier overlay left
    // out.
    fn keep_aside(&self, o: &Offered, uid: &str, text: &str) -> Result<()> {
        overlay::put(&self.store, &o.id, uid, None)?;
        let props = overlay::kept_aside(text);
        if !props.is_empty()
            && let Some(now) = self.dav_items(o).into_iter().find(|i| i.uid == uid)
        {
            let kept = overlay::Overlay {
                uid: uid.to_owned(),
                written: now.etag,
                props,
            };
            overlay::put(&self.store, &o.id, uid, Some(kept))?;
        }
        Ok(())
    }

    // Within `o`'s source: the same UID in another source (a copy just made
    // there) is another item.
    fn dav_remove_within(&self, o: &Offered, item: &Item) -> Result<()> {
        match o.holds {
            Holds::Notes => self.dav_remove(o, item),
            Holds::Contacts => self.in_contacts_source(&o.source, || self.dav_remove(o, item)),
            Holds::Calendar | Holds::Tasks => {
                self.in_calendar_source(&o.source, || self.dav_remove(o, item))
            }
        }
    }

    /// Sends an app's scheduling message (`dav::schedule`) by iMIP from
    /// the account of its address, as Picacho's own invitations go
    /// (`invite`): each recipient's SCHEDULE-STATUS code.
    fn dav_deliver(&self, m: &dav::Outgoing) -> Vec<(String, String)> {
        use dav::schedule::{FAILED, INVALID, SENT, deliverable};
        let from = m.from.trim();
        let all = |status: &str| -> Vec<(String, String)> {
            m.to.iter()
                .map(|t| (t.clone(), status.to_owned()))
                .collect()
        };
        let account = self
            .store
            .accounts()
            .unwrap_or_default()
            .into_iter()
            .find(|a| {
                a.email.trim().eq_ignore_ascii_case(from)
                    || a.identities
                        .iter()
                        .any(|i| i.email.trim().eq_ignore_ascii_case(from))
            })
            .or_else(|| self.organizing_account(from));
        let Some(a) = account.filter(|_| deliverable(from)) else {
            return all(FAILED);
        };
        let (to, invalid): (Vec<String>, Vec<String>) =
            m.to.iter().cloned().partition(|t| deliverable(t));
        let parsed = ical::parse(&m.text);
        let tasks;
        let event = match parsed.events.first() {
            Some(e) => e,
            None => {
                tasks = ical::parse_tasks(&m.text);
                match tasks.first() {
                    Some(t) => t,
                    None => return all(FAILED),
                }
            }
        };
        let when = ical::describe_when(event);
        let (subject, text) = crate::i18n::in_outgoing(|| match m.method.as_str() {
            "CANCEL" => (
                t!("outgoing-cancelled", event = event.summary),
                format!(
                    "{}\r\n\r\n{when}\r\n",
                    t!("outgoing-was-cancelled", event = event.summary)
                ),
            ),
            "REPLY" => {
                let status = event
                    .attendees
                    .iter()
                    .find(|g| g.email.trim().eq_ignore_ascii_case(from))
                    .and_then(|g| g.status)
                    .unwrap_or(ical::PartStat::NeedsAction);
                let line = format!("{}: {}", status.verb(), event.summary);
                (line.clone(), format!("{line}\r\n"))
            }
            _ => (
                t!("outgoing-invitation", event = event.summary),
                format!(
                    "{}\r\n\r\n{when}\r\n",
                    t!(
                        "outgoing-invites-you",
                        name = a.label(),
                        event = event.summary
                    )
                ),
            ),
        });
        let calendar = if a.provider == Provider::Proton {
            crate::sync::proton::with_proton_prodid(&m.text)
        } else {
            m.text.clone()
        };
        let raw = super::calendar::imip(
            from, &a.name, &to, &subject, &text, &m.method, &calendar, "",
        );
        let mut out: Vec<(String, String)> = invalid
            .into_iter()
            .map(|t| (t, INVALID.to_owned()))
            .collect();
        // Where a recipient rule requires encrypting to some, each must be
        // encrypted to before it goes to anyone (as `invite`).
        if self.check_rules_sendable(&a, from, &to).is_err() {
            out.extend(to.into_iter().map(|t| (t, FAILED.to_owned())));
            return out;
        }
        for guest in to {
            let status = match self.send_raw(&a, from, &guest, &raw) {
                Ok(()) => SENT,
                Err(e) => {
                    eprintln!("Picacho: an app's invitation wasn't sent: {e:#}");
                    FAILED
                }
            };
            out.push((guest, status.to_owned()));
        }
        out
    }

    fn dav_remove(&self, o: &Offered, item: &Item) -> Result<()> {
        match item.what {
            What::Event => self.delete_event(&item.uid),
            What::Task(false) => self.delete_task(&item.uid),
            What::Task(true) => self.delete_done_task(&item.uid),
            What::Note => self.delete_user_note(&o.href, &item.uid),
            What::Card => self.delete_contact(&item.uid),
        }
    }
}

/// A collection's changes as apps sync them (RFC 6578), kept in the store
/// (`dav_server_sync:<id>`) so tokens hold across restarts and between the
/// window and the background process: the names and ETags last seen, and
/// which names changed at each step since (`seq`), the oldest forgotten
/// past `MAX_LOG` (`floor`: older tokens read the collection again).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct SyncLog {
    /// Made with the log, so a token of a log forgotten and made again
    /// isn't taken for one of this.
    epoch: String,
    seq: u64,
    floor: u64,
    items: BTreeMap<String, String>,
    log: Vec<(u64, String)>,
}

impl SyncLog {
    fn token(&self) -> String {
        format!("{TOKEN_PREFIX}{}:{}", self.epoch, self.seq)
    }
}

const SYNC_LOG: &str = "dav_server_sync:";
const TOKEN_PREFIX: &str = "urn:picacho:sync:";
/// Changes remembered per collection.
const MAX_LOG: usize = 20_000;

/// Brings collection `id`'s log up to `now` (its names and ETags): a step
/// where anything changed.
fn record(store: &Store, id: &str, now: &BTreeMap<String, String>) -> Result<SyncLog> {
    store.update_preference(&format!("{SYNC_LOG}{id}"), |kept| {
        let mut log: SyncLog = kept
            .as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        if log.epoch.is_empty() {
            log.epoch = hex(&rand::random::<[u8; 6]>());
            log.items = now.clone();
            return (serde_json::to_string(&log).ok(), log);
        }
        if log.items == *now {
            return (kept, log);
        }
        log.seq += 1;
        let seq = log.seq;
        let mut changed: Vec<String> = now
            .iter()
            .filter(|(n, e)| log.items.get(*n) != Some(e))
            .map(|(n, _)| n.clone())
            .collect();
        changed.extend(log.items.keys().filter(|n| !now.contains_key(*n)).cloned());
        log.log.extend(changed.into_iter().map(|n| (seq, n)));
        if log.log.len() > MAX_LOG {
            let cut = log.log.len() - MAX_LOG;
            log.floor = log.log[cut - 1].0;
            log.log.drain(..cut);
        }
        log.items = now.clone();
        (serde_json::to_string(&log).ok(), log)
    })
}

/// Bindings apps made (RFC 5842), kept in the store: each a name in a
/// collection for an item kept in another, by its UID; and the items whose
/// own name was taken away while bound elsewhere (`hidden`), left out of
/// their collection but there for their bindings, removed with the last.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Bindings {
    #[serde(default)]
    bound: Vec<Binding>,
    #[serde(default)]
    hidden: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Binding {
    /// The collection it's in (`Offered::id`), and its name there.
    to: String,
    name: String,
    /// The collection the item is kept in, and its UID.
    from: String,
    uid: String,
}

const BINDINGS: &str = "dav_server_bindings";
/// The most bindings kept, of every collection.
const MAX_BINDINGS: usize = 5_000;

fn load_bindings(store: &Store) -> Bindings {
    store
        .preference(BINDINGS)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

/// Changes the bindings in one transaction (another process may change
/// them too).
fn change_bindings(store: &Store, change: impl FnOnce(&mut Bindings) -> Result<()>) -> Result<()> {
    store.update_preference(BINDINGS, |kept| {
        let mut b: Bindings = kept
            .as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        if let Err(e) = change(&mut b) {
            return (kept, Err(e));
        }
        if b == Bindings::default() {
            return (None, Ok(()));
        }
        match serde_json::to_string(&b) {
            Ok(j) => (Some(j), Ok(())),
            Err(e) => (kept, Err(e.into())),
        }
    })?
}

/// The dead properties of a collection's items and itself (`""`), by UID.
type Dead = BTreeMap<String, Vec<DeadProp>>;
const PROPS: &str = "dav_server_props@";
/// The most octets of dead properties a collection keeps.
const MAX_PROP_BYTES: usize = 1024 * 1024;

fn load_dead(store: &Store, id: &str) -> Dead {
    store
        .preference(&format!("{PROPS}{id}"))
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

/// The files apps keep on items (RFC 8607), by id: which collection's item
/// has it, its name, type and size. Each file's octets are a preference
/// of their own (`ATTACHMENT` and the id), read only when it's asked for.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Kept {
    collection: String,
    file: String,
    media_type: String,
    size: u64,
}
const ATTACHMENTS: &str = "dav_server_attachments";
const ATTACHMENT: &str = "dav_server_attachment:";
/// The most files kept, and octets, of every app.
const MAX_ATTACHMENTS: usize = 1_000;
const MAX_ATTACHMENT_BYTES: u64 = 256 * 1024 * 1024;

fn load_files(store: &Store) -> BTreeMap<String, Kept> {
    store
        .preference(ATTACHMENTS)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}

fn change_files<T>(
    store: &Store,
    change: impl FnOnce(&mut BTreeMap<String, Kept>) -> Result<T>,
) -> Result<T> {
    store.update_preference(ATTACHMENTS, |kept| {
        let mut files: BTreeMap<String, Kept> = kept
            .as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        let answer = match change(&mut files) {
            Ok(a) => a,
            Err(e) => return (kept, Err(e)),
        };
        if files.is_empty() {
            return (None, Ok(answer));
        }
        match serde_json::to_string(&files) {
            Ok(j) => (Some(j), Ok(answer)),
            Err(e) => (kept, Err(e.into())),
        }
    })?
}

/// An item's UID, as the collection's kind writes it.
fn uid_in(holds: Holds, text: &str) -> String {
    match holds {
        Holds::Contacts => crate::sync::carddav::parse_vcards(text)
            .into_iter()
            .next()
            .map(|c| c.uid)
            .unwrap_or_default(),
        _ => super::zero_access::dav_uid(text),
    }
}

/// Whether collection `o` takes an item of what `what` is.
fn takes(o: &Offered, what: &What) -> bool {
    match what {
        What::Event => o.holds == Holds::Calendar,
        What::Task(_) => o.components.iter().any(|k| k == "VTODO"),
        What::Note => o.holds == Holds::Notes,
        What::Card => o.holds == Holds::Contacts,
    }
}

/// A resource id (RFC 5842 §3.1) for item `uid` kept in collection `id`.
fn resource_id(id: &str, uid: &str) -> String {
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&sha256(&format!("{id}\n{uid}"))[..16]);
    format!(
        "urn:uuid:{}",
        uuid::Builder::from_sha1_bytes(bytes).into_uuid()
    )
}

/// The octets free to this user on the file system holding `dir`.
fn free_space(dir: &std::path::Path) -> Option<u64> {
    #[cfg(any(
        target_os = "linux",
        target_os = "freebsd",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    ))]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stats = std::mem::MaybeUninit::<libc::statvfs>::zeroed();
        // SAFETY: `path` is a NUL-terminated string and `stats` room for
        // the one structure statvfs fills.
        let done = unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) };
        if done != 0 {
            return None;
        }
        // SAFETY: statvfs succeeded, so it filled `stats`.
        let stats = unsafe { stats.assume_init() };
        #[allow(clippy::unnecessary_cast)]
        return (stats.f_bavail as u64).checked_mul(stats.f_frsize as u64);
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
        let mut free = 0u64;
        // SAFETY: `wide` is NUL-terminated, `free` a u64 the call writes;
        // the totals it may also write aren't asked for (null).
        let done = unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        return (done != 0).then_some(free);
    }
    #[allow(unreachable_code)]
    {
        let _ = dir;
        None
    }
}

/// What one app sees, for one request.
struct AppRepo {
    backend: Arc<Backend>,
    app: App,
    served: HashSet<String>,
    /// The path segments apps made collections at (`make`), by id.
    aliases: BTreeMap<String, String>,
    /// Every app given a password, and whether they may share.
    apps: Vec<App>,
    sharing: bool,
    locks: Arc<dav::locks::Locks>,
    offered: std::cell::OnceCell<Vec<Offered>>,
    /// Every collection served, this app's or not: bindings' items.
    everything: std::cell::OnceCell<Vec<Offered>>,
    items: std::cell::RefCell<HashMap<String, Vec<Item>>>,
    /// Each collection's items as Picacho keeps them, by `Offered::id`.
    raw: std::cell::RefCell<HashMap<String, Vec<Item>>>,
    bindings: std::cell::RefCell<Option<Bindings>>,
    dead: std::cell::RefCell<HashMap<String, Dead>>,
}

impl AppRepo {
    fn new(
        backend: Arc<Backend>,
        app: App,
        settings: Settings,
        locks: Arc<dav::locks::Locks>,
    ) -> Self {
        Self {
            backend,
            app,
            served: settings.served.into_iter().collect(),
            aliases: settings.aliases,
            apps: settings.apps,
            sharing: settings.app_sharing,
            locks,
            offered: Default::default(),
            everything: Default::default(),
            items: Default::default(),
            raw: Default::default(),
            bindings: Default::default(),
            dead: Default::default(),
        }
    }
    fn offered(&self) -> &[Offered] {
        self.offered.get_or_init(|| {
            self.everything()
                .iter()
                .filter(|o| self.app.sees(&o.id))
                .cloned()
                .collect()
        })
    }
    fn everything(&self) -> &[Offered] {
        self.everything.get_or_init(|| {
            self.backend
                .dav_offered()
                .into_iter()
                .filter(|o| self.served.contains(&o.id))
                .collect()
        })
    }
    /// Where collection `o` is: the segment an app made it at, else its id.
    fn shown_id<'a>(&'a self, o: &'a Offered) -> &'a str {
        self.aliases.get(&o.id).map(String::as_str).unwrap_or(&o.id)
    }
    fn find(&self, shown: &str) -> Result<&Offered> {
        self.offered()
            .iter()
            .find(|o| self.shown_id(o) == shown)
            .ok_or_else(|| Forbidden(t!("manage-dav-server-no-such-collection").to_owned()).into())
    }
    fn origin(&self, id: &str) -> Result<Offered> {
        self.everything()
            .iter()
            .find(|o| o.id == id)
            .cloned()
            .ok_or_else(|| Forbidden(t!("manage-dav-server-no-such-collection").to_owned()).into())
    }
    fn may_write(&self, o: &Offered) -> bool {
        o.writable && !self.app.reads_only(&o.id)
    }
    fn read_only() -> anyhow::Error {
        Forbidden(t!("manage-dav-server-read-only").to_owned()).into()
    }
    fn raw_items(&self, o: &Offered) -> Vec<Item> {
        if let Some(i) = self.raw.borrow().get(&o.id) {
            return i.clone();
        }
        let items = self.backend.dav_items(o);
        self.raw.borrow_mut().insert(o.id.clone(), items.clone());
        items
    }
    fn bindings(&self) -> Bindings {
        self.bindings
            .borrow_mut()
            .get_or_insert_with(|| load_bindings(&self.backend.store))
            .clone()
    }
    /// What was read is read again after a change.
    fn forget(&self) {
        self.items.borrow_mut().clear();
        self.raw.borrow_mut().clear();
        *self.bindings.borrow_mut() = None;
        self.dead.borrow_mut().clear();
    }
    fn listed(&self, shown: &str) -> Result<Vec<Item>> {
        if let Some(i) = self.items.borrow().get(shown) {
            return Ok(i.clone());
        }
        let o = self.find(shown)?.clone();
        let b = self.bindings();
        let mut items: Vec<Item> = self
            .raw_items(&o)
            .into_iter()
            .filter(|i| !b.hidden.iter().any(|(c, u)| *c == o.id && *u == i.uid))
            .collect();
        for bound in b.bound.iter().filter(|x| x.to == o.id) {
            if items
                .iter()
                .any(|i| i.name == bound.name || i.uid == bound.uid)
            {
                continue;
            }
            let Ok(origin) = self.origin(&bound.from) else {
                continue;
            };
            if let Some(i) = self
                .raw_items(&origin)
                .into_iter()
                .find(|i| i.uid == bound.uid)
            {
                items.push(Item {
                    name: bound.name.clone(),
                    from: Some(origin.id.clone()),
                    ..i
                });
            }
        }
        self.items
            .borrow_mut()
            .insert(shown.to_owned(), items.clone());
        Ok(items)
    }
    /// Each item's name and ETag, from what's listed, without copying
    /// their texts: a token or a listing is asked for on every sync, and
    /// on every part of one cut short by its limit.
    fn names(&self, shown: &str) -> Result<Vec<(String, String)>> {
        if !self.items.borrow().contains_key(shown) {
            self.listed(shown)?;
        }
        Ok(self
            .items
            .borrow()
            .get(shown)
            .map(|items| {
                items
                    .iter()
                    .map(|i| (i.name.clone(), i.etag.clone()))
                    .collect()
            })
            .unwrap_or_default())
    }
    fn log(&self, shown: &str) -> Result<SyncLog> {
        let now: BTreeMap<String, String> = self.names(shown)?.into_iter().collect();
        let id = self.find(shown)?.id.clone();
        record(&self.backend.store, &id, &now)
    }
    /// Item `name` of collection `shown`, and the collection it's kept in.
    fn located(&self, shown: &str, name: &str) -> Result<Option<(Offered, Item)>> {
        let o = self.find(shown)?.clone();
        let Some(item) = self.listed(shown)?.into_iter().find(|i| i.name == name) else {
            return Ok(None);
        };
        let kept_in = match &item.from {
            Some(id) => self.origin(id)?,
            None => o,
        };
        Ok(Some((kept_in, item)))
    }
    fn etag_now(&self, shown: &str, name: &str, uid: &str, text: &str) -> Result<String> {
        let items = self.listed(shown)?;
        Ok(items
            .iter()
            .find(|i| i.name == name)
            .or_else(|| items.iter().find(|i| i.uid == uid))
            .map(|i| i.etag.clone())
            .unwrap_or_else(|| etag_of(text)))
    }
    fn dead_of(&self, id: &str) -> Dead {
        self.dead
            .borrow_mut()
            .entry(id.to_owned())
            .or_insert_with(|| load_dead(&self.backend.store, id))
            .clone()
    }
    fn save_dead(&self, id: &str, key: &str, props: Vec<DeadProp>) -> Result<()> {
        let store = &self.backend.store;
        store.update_preference(
            &format!("{PROPS}{id}"),
            |kept| -> (Option<String>, Result<()>) {
                let mut all: Dead = kept
                    .as_deref()
                    .and_then(|j| serde_json::from_str(j).ok())
                    .unwrap_or_default();
                if props.is_empty() {
                    all.remove(key);
                } else {
                    all.insert(key.to_owned(), props);
                }
                let bytes: usize = all
                    .values()
                    .flatten()
                    .map(|d| d.value.len() + d.name.len() + d.ns.len())
                    .sum();
                if bytes > MAX_PROP_BYTES {
                    return (
                        kept,
                        Err(Full(t!("manage-dav-server-full").to_owned()).into()),
                    );
                }
                if all.is_empty() {
                    return (None, Ok(()));
                }
                match serde_json::to_string(&all) {
                    Ok(j) => (Some(j), Ok(())),
                    Err(e) => (kept, Err(e.into())),
                }
            },
        )??;
        self.dead.borrow_mut().remove(id);
        Ok(())
    }
    /// Files no item of `o` names any longer, among `ids`, forgotten.
    fn drop_files(&self, o: &Offered, ids: &[String]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let files = load_files(&self.backend.store);
        let named: Vec<String> = self
            .raw_items(o)
            .iter()
            .flat_map(|i| dav::managed_ids(&i.text))
            .collect();
        for id in ids {
            if files.get(id).is_some_and(|k| k.collection == o.id) && !named.contains(id) {
                self.forget_file(id)?;
            }
        }
        Ok(())
    }
    fn forget_file(&self, id: &str) -> Result<()> {
        change_files(&self.backend.store, |files| {
            files.remove(id);
            Ok(())
        })?;
        self.backend
            .store
            .remove_preference(&format!("{ATTACHMENT}{id}"))
    }
    /// Item `item` of `o` removed for good, with what was kept for it.
    fn destroy(&self, o: &Offered, item: &Item) -> Result<()> {
        self.backend.dav_remove(o, item)?;
        overlay::put(&self.backend.store, &o.id, &item.uid, None)?;
        if self.dead_of(&o.id).contains_key(&item.uid) {
            self.save_dead(&o.id, &item.uid, Vec::new())?;
        }
        self.raw.borrow_mut().remove(&o.id);
        self.drop_files(o, &dav::managed_ids(&item.text))
    }
}

impl Repository for AppRepo {
    fn collections(&self) -> Result<Vec<Collection>> {
        Ok(self
            .offered()
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let mut c = o.collection(self.app.reads_only(&o.id));
                c.id = self.shown_id(o).to_owned();
                c.order = u32::try_from(i).ok();
                c
            })
            .collect())
    }
    fn items(&self, collection: &str) -> Result<Vec<Listed>> {
        Ok(self
            .names(collection)?
            .into_iter()
            .map(|(name, etag)| Listed { name, etag })
            .collect())
    }
    fn read(&self, collection: &str, name: &str) -> Result<Option<(String, String)>> {
        // From what's listed already, cloning the one item alone: queries
        // read every item of a collection in turn.
        if !self.items.borrow().contains_key(collection) {
            self.listed(collection)?;
        }
        Ok(self.items.borrow().get(collection).and_then(|items| {
            items
                .iter()
                .find(|i| i.name == name)
                .map(|i| (i.etag.clone(), i.text.clone()))
        }))
    }
    fn contents(&self, collection: &str) -> Result<Vec<(Listed, String)>> {
        Ok(self
            .listed(collection)?
            .into_iter()
            .map(|i| {
                (
                    Listed {
                        name: i.name,
                        etag: i.etag,
                    },
                    i.text,
                )
            })
            .collect())
    }
    fn quota(&self, collection: &str) -> Result<Option<dav::Quota>> {
        let o = self.find(collection)?.clone();
        let items: u64 = if self.items.borrow().contains_key(collection) {
            self.items.borrow()[collection]
                .iter()
                .map(|i| i.text.len() as u64)
                .sum()
        } else {
            self.listed(collection)?
                .iter()
                .map(|i| i.text.len() as u64)
                .sum()
        };
        let files: u64 = load_files(&self.backend.store)
            .values()
            .filter(|k| k.collection == o.id)
            .map(|k| k.size)
            .sum();
        // What the device has left where Picacho keeps its data; nothing
        // for a collection this app may only read.
        let available = if self.may_write(&o) {
            free_space(&self.backend.store.path)
        } else {
            Some(0)
        };
        Ok(Some(dav::Quota {
            used: items + files,
            available,
        }))
    }
    fn write(&self, collection: &str, name: &str, text: &str, when: &Condition) -> Result<String> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        let items = self.listed(collection)?;
        let current = items.iter().find(|i| i.name == name).cloned();
        match (when, &current) {
            (Condition::Match(e), Some(c)) if *e != c.etag => return Err(Precondition.into()),
            (Condition::Match(_), None) | (Condition::New, Some(_)) => {
                return Err(Precondition.into());
            }
            _ => {}
        }
        // The UID it carries mustn't be another name's item.
        let uid = uid_in(o.holds, text);
        if items.iter().any(|i| i.uid == uid && i.name != name) {
            return Err(Forbidden(t!("manage-dav-server-uid-elsewhere").to_owned()).into());
        }
        // A name bound here writes the item where it's kept, as itself.
        let kept_in = match current.as_ref().and_then(|c| c.from.as_deref()) {
            Some(from) => {
                let origin = self.origin(from)?;
                ensure!(
                    current.as_ref().is_some_and(|c| c.uid == uid),
                    Forbidden(t!("manage-dav-server-uid-elsewhere").to_owned())
                );
                ensure!(origin.writable && !self.app.read_only, Self::read_only());
                origin
            }
            None => o.clone(),
        };
        let bound = kept_in.id != o.id;
        let written = self.backend.dav_write(&kept_in, text)?;
        if !bound {
            self.backend
                .name_dav_item(&o.id, &written, name, o.kind())?;
            if self
                .bindings()
                .hidden
                .iter()
                .any(|(c, u)| *c == o.id && *u == written)
            {
                change_bindings(&self.backend.store, |b| {
                    b.hidden.retain(|(c, u)| !(*c == o.id && *u == written));
                    Ok(())
                })?;
            }
        }
        self.backend.keep_aside(&kept_in, &written, text)?;
        self.forget();
        if let Some(c) = &current {
            let now = dav::managed_ids(text);
            let gone: Vec<String> = dav::managed_ids(&c.text)
                .into_iter()
                .filter(|id| !now.contains(id))
                .collect();
            self.drop_files(&kept_in, &gone)?;
        }
        self.etag_now(collection, name, &written, text)
    }
    fn remove(&self, collection: &str, name: &str, if_match: Option<&str>) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        let items = self.listed(collection)?;
        let Some(item) = items.iter().find(|i| i.name == name).cloned() else {
            return Ok(());
        };
        if if_match.is_some_and(|e| e != item.etag) {
            return Err(Precondition.into());
        }
        let store = &self.backend.store;
        if let Some(from) = item.from.clone() {
            // A binding taken away; the item goes with its last one where
            // its own name went first (RFC 5842 §2.6).
            let mut last = false;
            change_bindings(store, |b| {
                b.bound.retain(|x| !(x.to == o.id && x.name == name));
                let hidden = b.hidden.iter().any(|(c, u)| *c == from && *u == item.uid);
                last = hidden && !b.bound.iter().any(|x| x.from == from && x.uid == item.uid);
                if last {
                    b.hidden.retain(|(c, u)| !(*c == from && *u == item.uid));
                }
                Ok(())
            })?;
            if last {
                let origin = self.origin(&from)?;
                self.destroy(&origin, &item)?;
            }
        } else if self
            .bindings()
            .bound
            .iter()
            .any(|x| x.from == o.id && x.uid == item.uid)
        {
            change_bindings(store, |b| {
                if !b.hidden.iter().any(|(c, u)| *c == o.id && *u == item.uid) {
                    b.hidden.push((o.id.clone(), item.uid.clone()));
                }
                Ok(())
            })?;
        } else {
            self.destroy(&o, &item)?;
        }
        self.forget();
        Ok(())
    }
    fn sync_token(&self, collection: &str) -> Result<String> {
        Ok(self.log(collection)?.token())
    }
    fn changes(&self, collection: &str, token: &str) -> Result<Option<Changes>> {
        let Some((epoch, seq)) = token
            .strip_prefix(TOKEN_PREFIX)
            .and_then(|t| t.rsplit_once(':'))
            .and_then(|(e, s)| Some((e.to_owned(), s.parse::<u64>().ok()?)))
        else {
            return Ok(None);
        };
        let log = self.log(collection)?;
        if epoch != log.epoch || seq < log.floor || seq > log.seq {
            return Ok(None);
        }
        let mut names: Vec<String> = log
            .log
            .iter()
            .filter(|(s, _)| *s > seq)
            .map(|(_, n)| n.clone())
            .collect();
        names.sort();
        names.dedup();
        let (changed, removed) = names.into_iter().partition(|n| log.items.contains_key(n));
        Ok(Some(Changes {
            token: log.token(),
            changed,
            removed,
        }))
    }
    fn make(&self, kind: Kind, id: &str, name: &str, components: &[String]) -> Result<()> {
        ensure!(!self.app.read_only, Self::read_only());
        let made = self.backend.dav_make(kind, name, components).map_err(|e| {
            match e.downcast::<Forbidden>() {
                Ok(f) => anyhow::Error::new(f),
                Err(e) => anyhow::Error::new(Forbidden(format!("{e:#}"))),
            }
        })?;
        self.backend.dav_adopt(&made, id, &self.app.id)
    }
    fn locks(&self) -> &dav::locks::Locks {
        &self.locks
    }
    fn me(&self) -> &str {
        &self.app.user
    }
    fn retitle(&self, collection: &str, name: Option<&str>, color: Option<&str>) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        ensure!(
            color.is_none() || o.holds != Holds::Contacts,
            Forbidden(t!("manage-dav-server-no-color").to_owned())
        );
        let refused = |e: anyhow::Error| match e.downcast::<Forbidden>() {
            Ok(f) => anyhow::Error::new(f),
            Err(e) => anyhow::Error::new(Forbidden(format!("{e:#}"))),
        };
        let b = &self.backend;
        // A task list that's a CalDAV calendar takes both, as one does.
        let a_calendar = o.holds == Holds::Calendar
            || o.holds == Holds::Tasks
                && b.in_calendar_source(&o.source, || {
                    b.calendars().iter().any(|c| c.href == o.href)
                });
        let mut color_kept = color.is_none();
        let renamed = (|| -> Result<()> {
            if a_calendar {
                color_kept = true;
                return b.in_calendar_source(&o.source, || {
                    b.rename_calendar(&o.href, name.unwrap_or(&o.name), color.unwrap_or(""))
                });
            }
            match (o.holds, name) {
                (Holds::Tasks, Some(n)) => {
                    b.in_calendar_source(&o.source, || b.rename_task_list(&o.href, n))?
                }
                (Holds::Notes, Some(n)) => b.rename_notebook(&o.href, n)?,
                (Holds::Contacts, Some(n)) => {
                    b.in_contacts_source(&o.source, || b.rename_address_book(&o.href, n))?
                }
                _ => {}
            }
            if let Some(c) = color
                && o.holds == Holds::Notes
            {
                color_kept = b.recolor_notebook(&o.href, c)?;
            }
            Ok(())
        })();
        renamed.map_err(refused)?;
        // Its account keeps no colour (Google's, Microsoft's and
        // Exchange's task lists, Proton Drive's notebooks): kept here, and
        // served to apps in place of the account's.
        if let Some(c) = color.filter(|_| !color_kept) {
            let mut kept: Vec<DeadProp> = self
                .dead_of(&o.id)
                .remove("")
                .unwrap_or_default()
                .into_iter()
                .filter(|d| !(d.ns == dav::ICAL && d.name == "calendar-color"))
                .collect();
            kept.push(DeadProp {
                ns: dav::ICAL.to_owned(),
                name: "calendar-color".to_owned(),
                value: dav::escape(c),
            });
            self.save_dead(&o.id, "", kept)?;
        }
        Ok(())
    }
    fn dead_props(&self, collection: &str, name: Option<&str>) -> Result<Vec<DeadProp>> {
        // Most collections keep none: their items aren't each looked for.
        let o = self.find(collection)?.clone();
        if name.is_some()
            && self.dead_of(&o.id).is_empty()
            && !self.bindings().bound.iter().any(|b| b.to == o.id)
        {
            return Ok(Vec::new());
        }
        let (id, key) = match name {
            None => (self.find(collection)?.id.clone(), String::new()),
            Some(n) => match self.located(collection, n)? {
                Some((kept_in, item)) => (kept_in.id, item.uid),
                None => return Ok(Vec::new()),
            },
        };
        Ok(self.dead_of(&id).remove(&key).unwrap_or_default())
    }
    fn set_dead_props(
        &self,
        collection: &str,
        name: Option<&str>,
        props: Vec<DeadProp>,
    ) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        let (id, key) = match name {
            None => (o.id.clone(), String::new()),
            Some(n) => match self.located(collection, n)? {
                Some((kept_in, item)) => (kept_in.id, item.uid),
                None => return Err(Invalid(t!("manage-dav-server-no-such-item").to_owned()).into()),
            },
        };
        self.save_dead(&id, &key, props)
    }
    fn write_copy(
        &self,
        from: &str,
        collection: &str,
        name: &str,
        text: &str,
        when: &Condition,
    ) -> Result<String> {
        let source = self.find(from)?.source.clone();
        let o = self.find(collection)?.clone();
        // An account keeps one item a UID: a copy within one gets its own.
        if o.source == source {
            return self.write(collection, name, &with_new_uid(text), when);
        }
        self.write(collection, name, text, when)
    }
    fn relocate(
        &self,
        from: &str,
        from_name: &str,
        collection: &str,
        name: &str,
        _when: &Condition,
    ) -> Result<String> {
        let src = self.find(from)?.clone();
        let dst = self.find(collection)?.clone();
        ensure!(
            self.may_write(&src) && self.may_write(&dst),
            Self::read_only()
        );
        let Some(item) = self.listed(from)?.into_iter().find(|i| i.name == from_name) else {
            return Err(Invalid(t!("manage-dav-server-no-such-item").to_owned()).into());
        };
        let store = &self.backend.store;
        let uid_elsewhere = || -> anyhow::Error {
            Forbidden(t!("manage-dav-server-uid-elsewhere").to_owned()).into()
        };
        if let Some(origin) = item.from.clone() {
            // A binding moved (REBIND, MOVE of a bound name).
            if dst.id == origin {
                let hidden = self
                    .bindings()
                    .hidden
                    .iter()
                    .any(|(c, u)| *c == origin && *u == item.uid);
                ensure!(hidden, uid_elsewhere());
                change_bindings(store, |b| {
                    b.bound.retain(|x| !(x.to == src.id && x.name == from_name));
                    b.hidden.retain(|(c, u)| !(*c == origin && *u == item.uid));
                    Ok(())
                })?;
                self.backend
                    .name_dav_item(&dst.id, &item.uid, name, dst.kind())?;
            } else {
                ensure!(
                    !self.listed(collection)?.iter().any(|i| i.uid == item.uid),
                    uid_elsewhere()
                );
                change_bindings(store, |b| {
                    for x in b.bound.iter_mut() {
                        if x.to == src.id && x.name == from_name {
                            x.to = dst.id.clone();
                            x.name = name.to_owned();
                        }
                    }
                    Ok(())
                })?;
            }
            self.forget();
            return self.etag_now(collection, name, &item.uid, &item.text);
        }
        if src.id == dst.id {
            self.backend
                .name_dav_item(&src.id, &item.uid, name, src.kind())?;
            self.forget();
            return self.etag_now(collection, name, &item.uid, &item.text);
        }
        ensure!(
            takes(&dst, &item.what),
            Invalid(t!("manage-dav-server-wrong-kind").to_owned())
        );
        ensure!(
            !self.listed(collection)?.iter().any(|i| i.uid == item.uid),
            uid_elsewhere()
        );
        let b = &self.backend;
        let on_server = src.source == dst.source
            && match item.what {
                What::Event | What::Task(false) => b.in_calendar_source(&src.source, || {
                    b.move_within_source(&item.uid, &src.href, &dst.href, item.what != What::Event)
                })?,
                What::Card => {
                    b.in_contacts_source(&src.source, || b.move_card_to_book(&item.uid, &dst.href))?
                }
                What::Note => b.move_note_on_server(&src.href, &dst.href, &item.uid)?,
                What::Task(true) => false,
            };
        let moved = if on_server {
            item.uid.clone()
        } else if src.source == dst.source {
            // Its account keeps one item a UID and can't move it whole:
            // out of one collection, then into the other, back where it
            // was if that fails.
            self.backend.dav_remove(&src, &item)?;
            match self.backend.dav_write(&dst, &item.text) {
                Ok(uid) => uid,
                Err(e) => {
                    if let Err(back) = self.backend.dav_write(&src, &item.text) {
                        eprintln!(
                            "Picacho: an item moved by an app couldn't be put back: {back:#}"
                        );
                    }
                    self.forget();
                    return Err(e);
                }
            }
        } else {
            let uid = self.backend.dav_write(&dst, &item.text)?;
            self.backend.dav_remove_within(&src, &item)?;
            uid
        };
        self.backend
            .name_dav_item(&dst.id, &moved, name, dst.kind())?;
        self.backend.keep_aside(&dst, &moved, &item.text)?;
        overlay::put(store, &src.id, &item.uid, None)?;
        if self.dead_of(&src.id).contains_key(&item.uid) {
            self.save_dead(&src.id, &item.uid, Vec::new())?;
        }
        change_bindings(store, |b| {
            for x in b.bound.iter_mut() {
                if x.from == src.id && x.uid == item.uid {
                    x.from = dst.id.clone();
                    x.uid = moved.clone();
                }
            }
            b.hidden.retain(|(c, u)| !(*c == src.id && *u == item.uid));
            Ok(())
        })?;
        let ids = dav::managed_ids(&item.text);
        if !ids.is_empty() {
            change_files(store, |files| {
                for id in &ids {
                    if let Some(k) = files.get_mut(id).filter(|k| k.collection == src.id) {
                        k.collection = dst.id.clone();
                    }
                }
                Ok(())
            })?;
        }
        self.forget();
        self.etag_now(collection, name, &moved, &item.text)
    }
    fn bind(&self, collection: &str, name: &str, from: &str, from_name: &str) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        let Some((kept_in, item)) = self.located(from, from_name)? else {
            return Err(Invalid(t!("manage-dav-server-no-such-item").to_owned()).into());
        };
        ensure!(
            kept_in.id != o.id && takes(&o, &item.what),
            Forbidden(t!("manage-dav-server-cant-bind").to_owned())
        );
        ensure!(
            !self.listed(collection)?.iter().any(|i| i.uid == item.uid),
            Forbidden(t!("manage-dav-server-uid-elsewhere").to_owned())
        );
        change_bindings(&self.backend.store, |b| {
            if b.bound.len() >= MAX_BINDINGS {
                return Err(Full(t!("manage-dav-server-full").to_owned()).into());
            }
            b.bound.retain(|x| !(x.to == o.id && x.name == name));
            b.bound.push(Binding {
                to: o.id.clone(),
                name: name.to_owned(),
                from: kept_in.id.clone(),
                uid: item.uid.clone(),
            });
            Ok(())
        })?;
        self.forget();
        Ok(())
    }
    fn bound(&self, collection: &str, name: &str) -> Result<Option<Bound>> {
        let Some((kept_in, item)) = self.located(collection, name)? else {
            return Ok(None);
        };
        let b = self.bindings();
        let mut parents = Vec::new();
        let hidden = b
            .hidden
            .iter()
            .any(|(c, u)| *c == kept_in.id && *u == item.uid);
        if !hidden
            && let Some(o) = self.offered().iter().find(|o| o.id == kept_in.id)
            && let Some(own) = self.raw_items(o).into_iter().find(|i| i.uid == item.uid)
        {
            parents.push((self.shown_id(o).to_owned(), own.name));
        }
        for x in b
            .bound
            .iter()
            .filter(|x| x.from == kept_in.id && x.uid == item.uid)
        {
            if let Some(o) = self.offered().iter().find(|o| o.id == x.to) {
                parents.push((self.shown_id(o).to_owned(), x.name.clone()));
            }
        }
        Ok(Some(Bound {
            resource_id: resource_id(&kept_in.id, &item.uid),
            parents,
        }))
    }
    fn principals(&self) -> Result<Vec<Principal>> {
        if !self.sharing {
            return Ok(Vec::new());
        }
        Ok(self
            .apps
            .iter()
            .filter(|a| a.id != self.app.id)
            .map(|a| Principal {
                user: a.user.clone(),
                name: a.name.clone(),
            })
            .collect())
    }
    fn may_share(&self) -> bool {
        self.sharing && !self.app.read_only
    }
    fn grants(&self, collection: &str) -> Result<Vec<Grant>> {
        if !self.sharing {
            return Ok(Vec::new());
        }
        let o = self.find(collection)?;
        Ok(self
            .apps
            .iter()
            .filter(|a| a.id != self.app.id)
            .map(|a| Grant {
                user: a.user.clone(),
                access: a.sees(&o.id).then(|| {
                    if o.writable && !a.reads_only(&o.id) {
                        Access::ReadWrite
                    } else {
                        Access::Read
                    }
                }),
            })
            .collect())
    }
    fn grant(&self, collection: &str, grants: &[Grant]) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(
            self.may_share() && self.may_write(&o),
            Forbidden(t!("manage-dav-server-sharing-off").to_owned())
        );
        let me = self.app.id.clone();
        self.backend.change_dav(|s| {
            for g in grants {
                let a = s
                    .apps
                    .iter_mut()
                    .find(|a| a.user == g.user && a.id != me)
                    .ok_or_else(|| Forbidden(t!("manage-dav-server-no-such-app").to_owned()))?;
                a.withheld.retain(|c| *c != o.id);
                a.read_only_in.retain(|c| *c != o.id);
                match g.access {
                    Some(access) => {
                        ensure!(
                            access == Access::Read || !a.read_only,
                            Forbidden(t!("manage-dav-server-read-only").to_owned())
                        );
                        if !a.collections.is_empty() && !a.collections.contains(&o.id) {
                            a.collections.push(o.id.clone());
                        }
                        if access == Access::Read {
                            a.read_only_in.push(o.id.clone());
                        }
                    }
                    None => {
                        a.collections.retain(|c| *c != o.id);
                        a.withheld.push(o.id.clone());
                    }
                }
            }
            Ok(())
        })?;
        Ok(())
    }
    fn addresses(&self) -> Vec<String> {
        let mut out = self.backend.my_addresses();
        out.sort_by_key(|a| a.to_lowercase());
        out.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        out
    }
    fn schedules(&self) -> bool {
        !self.app.read_only
    }
    fn availability(&self) -> Option<String> {
        let kept = self.backend.working_hours_kept();
        (!kept.is_empty()).then(|| ical::write_availability(&kept))
    }
    fn deliver(&self, collection: &str, message: &dav::Outgoing) -> Result<Vec<(String, String)>> {
        let o = self.find(collection)?.clone();
        ensure!(
            self.may_write(&o) && matches!(o.holds, Holds::Calendar | Holds::Tasks),
            Self::read_only()
        );
        Ok(self.backend.dav_deliver(message))
    }
    fn free_busy(
        &self,
        organizer: &str,
        attendees: &[String],
        from: i64,
        to: i64,
    ) -> Result<Vec<Busy>> {
        ensure!(
            self.offered().iter().any(|o| o.holds == Holds::Calendar),
            Forbidden(t!("manage-dav-server-no-calendars").to_owned())
        );
        let mine = self.addresses();
        let (own, others): (Vec<String>, Vec<String>) = attendees
            .iter()
            .cloned()
            .partition(|a| mine.iter().any(|m| m.eq_ignore_ascii_case(a)));
        let mut out = Vec::new();
        if !own.is_empty() {
            // Only the calendars this app sees say when you're busy.
            let shown: HashSet<String> = self
                .offered()
                .iter()
                .filter(|o| o.holds == Holds::Calendar)
                .map(|o| o.href.clone())
                .collect();
            let busy = self
                .backend
                .busy_between_in(from, to, |href| shown.contains(href));
            out.extend(own.into_iter().map(|a| Busy {
                attendee: a,
                busy: Some(busy.clone()),
                away: Vec::new(),
            }));
        }
        if !others.is_empty() {
            let asked = self.backend.free_busy(organizer, &others, from, to);
            let known = asked.unwrap_or_default();
            for a in others {
                let found = known.iter().find(|f| {
                    let f = f.attendee.trim();
                    f.strip_prefix("mailto:")
                        .unwrap_or(f)
                        .eq_ignore_ascii_case(&a)
                });
                out.push(Busy {
                    attendee: a,
                    busy: found.map(|f| f.busy.clone()),
                    away: found.map(|f| f.away.clone()).unwrap_or_default(),
                });
            }
        }
        Ok(out)
    }
    fn put_attachment(
        &self,
        collection: &str,
        name: &str,
        file: &str,
        media_type: &str,
        data: &[u8],
    ) -> Result<String> {
        let o = self.find(collection)?.clone();
        ensure!(self.may_write(&o), Self::read_only());
        let kept_in = match self.located(collection, name)? {
            Some((k, _)) => k.id,
            None => o.id,
        };
        let id = dav::new_attachment_id();
        let size = data.len() as u64;
        change_files(&self.backend.store, |files| {
            let used: u64 = files.values().map(|k| k.size).sum();
            if files.len() >= MAX_ATTACHMENTS || used + size > MAX_ATTACHMENT_BYTES {
                return Err(Full(t!("manage-dav-server-full").to_owned()).into());
            }
            files.insert(
                id.clone(),
                Kept {
                    collection: kept_in,
                    file: file.to_owned(),
                    media_type: media_type.to_owned(),
                    size,
                },
            );
            Ok(())
        })?;
        let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, data);
        if let Err(e) = self
            .backend
            .store
            .set_preference(&format!("{ATTACHMENT}{id}"), &encoded)
        {
            let _ = self.forget_file(&id);
            return Err(e);
        }
        Ok(id)
    }
    fn attachment(&self, id: &str) -> Result<Option<dav::Attachment>> {
        let Some(kept) = load_files(&self.backend.store).remove(id) else {
            return Ok(None);
        };
        let sees = |c: &str| self.offered().iter().any(|o| o.id == c);
        let seen = sees(&kept.collection)
            || self
                .bindings()
                .bound
                .iter()
                .any(|b| b.from == kept.collection && sees(&b.to));
        if !seen {
            return Ok(None);
        }
        let Some(encoded) = self.backend.store.preference(&format!("{ATTACHMENT}{id}")) else {
            return Ok(None);
        };
        let data = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded)?;
        let collection = self
            .offered()
            .iter()
            .find(|o| o.id == kept.collection)
            .map(|o| self.shown_id(o).to_owned())
            .unwrap_or(kept.collection);
        Ok(Some(dav::Attachment {
            collection,
            file: kept.file,
            media_type: kept.media_type,
            data,
        }))
    }
    fn drop_attachment(&self, id: &str) -> Result<()> {
        if load_files(&self.backend.store).contains_key(id) {
            self.forget_file(id)?;
        }
        Ok(())
    }
}

/// A repository of collections `served` as Picacho keeps them, for the
/// phone's own apps (`android_bridge`, `ios_bridge`; `app` names the
/// bridge): read and written as an app of the server's is, all of them seen.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(super) fn bridge_repo(
    backend: Arc<Backend>,
    app: &str,
    served: Vec<String>,
) -> Box<dyn Repository> {
    static BRIDGE_LOCKS: std::sync::LazyLock<Arc<dav::locks::Locks>> =
        std::sync::LazyLock::new(Default::default);
    Box::new(AppRepo::new(
        backend,
        App {
            id: app.to_lowercase(),
            name: app.into(),
            ..Default::default()
        },
        Settings {
            served,
            ..Default::default()
        },
        BRIDGE_LOCKS.clone(),
    ))
}

/// Who may ask, by the settings as they are at each request; and the
/// locks apps hold, as long as it serves.
pub struct Doors {
    backend: Arc<Backend>,
    locks: Arc<dav::locks::Locks>,
}

/// The locks apps hold, kept between runs (and between the window and the
/// background process, whichever serves).
const LOCKS: &str = "dav_server_locks";

impl Doors {
    pub fn new(backend: Arc<Backend>) -> Self {
        let held: Vec<dav::locks::Lock> = backend
            .store
            .preference(LOCKS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let store = backend.store.clone();
        let keeper: dav::locks::Keeper = Box::new(move |held| {
            let kept = if held.is_empty() {
                store.remove_preference(LOCKS)
            } else {
                serde_json::to_string(held)
                    .map_err(anyhow::Error::from)
                    .and_then(|j| store.set_preference(LOCKS, &j))
            };
            if let Err(e) = kept {
                eprintln!("Picacho: apps' locks weren't kept: {e:#}");
            }
        });
        Self {
            backend,
            locks: Arc::new(dav::locks::Locks::kept(held, keeper)),
        }
    }
}

impl dav::http::Gate for Doors {
    fn open(&self, user: &str, password: &str) -> Option<Box<dyn Repository>> {
        let settings = Settings::load(&self.backend.store);
        if !settings.enabled
            || crate::manage::policy::current().disable_dav_server
            || self.backend.store_on_security_keys()
        {
            return None;
        }
        let app = settings.apps.iter().find(|a| a.user == user)?.clone();
        let want = hashes(&self.backend.store).ok()?.get(&app.id)?.clone();
        if !same(&want, &hex(&sha256(password))) {
            return None;
        }
        Some(Box::new(AppRepo::new(
            self.backend.clone(),
            app,
            settings,
            self.locks.clone(),
        )))
    }
    fn refusal(&self) -> Option<String> {
        let settings = Settings::load(&self.backend.store);
        (settings.refuse_locked && crate::manage::applock::locked_now(&self.backend.store))
            .then(|| t!("manage-dav-server-locked").to_owned())
    }
}

/// Whether the server is serving here, and why it isn't where it should.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub port: Option<u16>,
    pub error: Option<String>,
}

static STATUS: Mutex<Status> = Mutex::new(Status {
    port: None,
    error: None,
});
static WAKE: (Mutex<bool>, std::sync::Condvar) = (Mutex::new(false), std::sync::Condvar::new());

/// The server's status in this process.
pub fn status() -> Status {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Has the server look at its settings again now.
pub fn wake() {
    let (lock, cv) = &WAKE;
    *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
    cv.notify_all();
}

/// Serves while the settings and policy say so, in this process (once).
pub fn start(backend: Arc<Backend>) {
    if !AVAILABLE {
        return;
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(move || {
        let started = crate::sys::thread::Builder::new()
            .name("dav-server-watch".into())
            .spawn(move || watch(backend));
        if let Err(e) = started {
            eprintln!("Picacho: the CalDAV/CardDAV server couldn't start: {e}");
        }
    });
}

fn watch(backend: Arc<Backend>) {
    let mut running: Option<dav::http::Server> = None;
    loop {
        let s = Settings::load(&backend.store);
        let wanted = (s.enabled
            && s.port >= 1024
            && !crate::manage::policy::current().disable_dav_server
            && !backend.store_on_security_keys())
        .then_some(s.port);
        if running.as_ref().map(|r| r.port()) != wanted {
            running = None;
            let mut status = Status::default();
            if let Some(port) = wanted {
                // Made as it starts: the locks kept are read again, as
                // another process may have served since.
                let doors: Arc<dyn dav::http::Gate> = Arc::new(Doors::new(backend.clone()));
                match dav::http::serve(port, doors) {
                    Ok(server) => {
                        status.port = Some(server.port());
                        running = Some(server);
                    }
                    Err(e) => {
                        status.error =
                            Some(t!("manage-dav-server-port-taken", error = format!("{e:#}")));
                    }
                }
            }
            *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = status;
        }
        let (lock, cv) = &WAKE;
        let mut woken = lock.lock().unwrap_or_else(|e| e.into_inner());
        if !*woken {
            woken = cv
                .wait_timeout(woken, LOOK_EVERY)
                .map(|(g, _)| g)
                .unwrap_or_else(|e| e.into_inner().0);
        }
        *woken = false;
    }
}

#[cfg(test)]
#[path = "dav_server_tests.rs"]
mod dav_server_tests;
