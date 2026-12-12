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
    self as dav, Changes, Collection, Condition, Forbidden, Invalid, Kind, Listed, Precondition,
    Repository,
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
            });
        }
        for b in self.address_book_list() {
            let sealed = self.in_contacts_source(&b.source, || {
                self.contacts_server().is_some_and(|s| {
                    !s.pinal_account.is_empty()
                        || !s.proton_account.is_empty()
                        || !s.tuta_account.is_empty()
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
        std::fs::create_dir_all(&dir)?;
        crate::manage::attachment_files::protect(&dir);
        let user: String = app
            .user
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect();
        let path = dir.join(format!("Picacho {user}.mobileconfig"));
        let mut options = std::fs::OpenOptions::new();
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
        let _ = std::fs::remove_dir_all(dir);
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
                    let text = stable_stamps(&ical::task_to_store(&t.event), &t.event.source);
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

/// What one app sees, for one request.
struct AppRepo {
    backend: Arc<Backend>,
    app: App,
    served: HashSet<String>,
    /// The path segments apps made collections at (`make`), by id.
    aliases: BTreeMap<String, String>,
    offered: std::cell::OnceCell<Vec<Offered>>,
    items: std::cell::RefCell<HashMap<String, Vec<Item>>>,
}

impl AppRepo {
    fn offered(&self) -> &[Offered] {
        self.offered.get_or_init(|| {
            self.backend
                .dav_offered()
                .into_iter()
                .filter(|o| {
                    self.served.contains(&o.id)
                        && (self.app.collections.is_empty() || self.app.collections.contains(&o.id))
                })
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
    fn listed(&self, shown: &str) -> Result<Vec<Item>> {
        if let Some(i) = self.items.borrow().get(shown) {
            return Ok(i.clone());
        }
        let o = self.find(shown)?;
        let items = self.backend.dav_items(o);
        self.items
            .borrow_mut()
            .insert(shown.to_owned(), items.clone());
        Ok(items)
    }
    fn log(&self, shown: &str) -> Result<SyncLog> {
        let now: BTreeMap<String, String> = self
            .listed(shown)?
            .into_iter()
            .map(|i| (i.name, i.etag))
            .collect();
        let id = self.find(shown)?.id.clone();
        record(&self.backend.store, &id, &now)
    }
}

impl Repository for AppRepo {
    fn collections(&self) -> Result<Vec<Collection>> {
        Ok(self
            .offered()
            .iter()
            .map(|o| {
                let mut c = o.collection(self.app.read_only);
                c.id = self.shown_id(o).to_owned();
                c
            })
            .collect())
    }
    fn items(&self, collection: &str) -> Result<Vec<Listed>> {
        Ok(self
            .listed(collection)?
            .into_iter()
            .map(|i| Listed {
                name: i.name,
                etag: i.etag,
            })
            .collect())
    }
    fn read(&self, collection: &str, name: &str) -> Result<Option<(String, String)>> {
        Ok(self
            .listed(collection)?
            .into_iter()
            .find(|i| i.name == name)
            .map(|i| (i.etag, i.text)))
    }
    fn write(&self, collection: &str, name: &str, text: &str, when: &Condition) -> Result<String> {
        let o = self.find(collection)?.clone();
        ensure!(
            o.writable && !self.app.read_only,
            Forbidden(t!("manage-dav-server-read-only").to_owned())
        );
        let items = self.listed(collection)?;
        let current = items.iter().find(|i| i.name == name);
        match (when, current) {
            (Condition::Match(e), Some(c)) if *e != c.etag => return Err(Precondition.into()),
            (Condition::Match(_), None) | (Condition::New, Some(_)) => {
                return Err(Precondition.into());
            }
            _ => {}
        }
        // The UID it carries mustn't be another name's item.
        let uid = match o.holds {
            Holds::Contacts => crate::sync::carddav::parse_vcards(text)
                .into_iter()
                .next()
                .map(|c| c.uid)
                .unwrap_or_default(),
            _ => super::zero_access::dav_uid(text),
        };
        if items.iter().any(|i| i.uid == uid && i.name != name) {
            return Err(Forbidden(t!("manage-dav-server-uid-elsewhere").to_owned()).into());
        }
        let uid = self.backend.dav_write(&o, text)?;
        self.backend.name_dav_item(&o.id, &uid, name, o.kind())?;
        self.backend.keep_aside(&o, &uid, text)?;
        self.items.borrow_mut().remove(collection);
        Ok(self
            .listed(collection)?
            .into_iter()
            .find(|i| i.uid == uid)
            .map(|i| i.etag)
            .unwrap_or_else(|| etag_of(text)))
    }
    fn remove(&self, collection: &str, name: &str, if_match: Option<&str>) -> Result<()> {
        let o = self.find(collection)?.clone();
        ensure!(
            o.writable && !self.app.read_only,
            Forbidden(t!("manage-dav-server-read-only").to_owned())
        );
        let items = self.listed(collection)?;
        let Some(item) = items.iter().find(|i| i.name == name) else {
            return Ok(());
        };
        if if_match.is_some_and(|e| e != item.etag) {
            return Err(Precondition.into());
        }
        self.backend.dav_remove(&o, item)?;
        overlay::put(&self.backend.store, &o.id, &item.uid, None)?;
        self.items.borrow_mut().remove(collection);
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
        ensure!(
            !self.app.read_only,
            Forbidden(t!("manage-dav-server-read-only").to_owned())
        );
        let made = self.backend.dav_make(kind, name, components).map_err(|e| {
            match e.downcast::<Forbidden>() {
                Ok(f) => anyhow::Error::new(f),
                Err(e) => anyhow::Error::new(Forbidden(format!("{e:#}"))),
            }
        })?;
        self.backend.dav_adopt(&made, id, &self.app.id)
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
    Box::new(AppRepo {
        backend,
        app: App {
            id: app.to_lowercase(),
            name: app.into(),
            ..Default::default()
        },
        served: served.into_iter().collect(),
        aliases: BTreeMap::new(),
        offered: Default::default(),
        items: Default::default(),
    })
}

/// Who may ask, by the settings as they are at each request.
pub struct Doors {
    backend: Arc<Backend>,
}

impl Doors {
    pub fn new(backend: Arc<Backend>) -> Self {
        Self { backend }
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
        Some(Box::new(AppRepo {
            backend: self.backend.clone(),
            app,
            served: settings.served.into_iter().collect(),
            aliases: settings.aliases,
            offered: Default::default(),
            items: Default::default(),
        }))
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
        let started = std::thread::Builder::new()
            .name("dav-server-watch".into())
            .spawn(move || watch(backend));
        if let Err(e) = started {
            eprintln!("Picacho: the CalDAV/CardDAV server couldn't start: {e}");
        }
    });
}

fn watch(backend: Arc<Backend>) {
    let doors: Arc<dyn dav::http::Gate> = Arc::new(Doors::new(backend.clone()));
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
                match dav::http::serve(port, doors.clone()) {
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
