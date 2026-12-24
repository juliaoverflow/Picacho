//! Settings → Developer → Config: the values a build normally takes from
//! its environment (`.env`, see `.env.example`) — sign-in registrations,
//! Pinal's servers, Proton's and Tuta's app registrations, the Firebase project for
//! Proton's push, and the translation services' keys — set or changed in the
//! app.
//!
//! Each value is, first to last:
//!
//! 1. what Developer Settings saved for it, when anything was saved (saved
//!    empty, it is turned off, even where the build has one);
//! 2. else the environment's when the app runs, where that is read (always
//!    for the translation services, as before; in development builds only
//!    for sign-ins, servers and Firebase; never for Proton's and Tuta's
//!    registrations);
//! 3. else the value compiled in when the app was built (`option_env!`).
//!
//! So the build's (and environment's) value is each setting's default,
//! which Settings shows and goes back to with Use Default.
//!
//! What's saved is kept in the keychain, all of it in one entry (JSON). The
//! store keeps only which entry is this profile's and the SHA-256 of what
//! Picacho last wrote there (`Record`, the `developer_config` preference,
//! never backed up). Values found changed outside Picacho (the entry's text
//! no longer has that digest, or it's gone) aren't used: the defaults are,
//! and Settings warns and offers to use or discard what was found
//! (`outside_change`). Every process that opens the store loads them
//! (`load`), as the proxy's are.
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// The groups Developer Settings' Config shows the values in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Google,
    Microsoft,
    Fastmail,
    Dropbox,
    Pinal,
    PushRelay,
    Proton,
    ProtonPush,
    ProtonPass,
    Tuta,
    Firebase,
    Translation,
    LocalAi,
}

impl Group {
    pub const ALL: [Group; 13] = [
        Group::Google,
        Group::Microsoft,
        Group::Fastmail,
        Group::Dropbox,
        Group::Pinal,
        Group::PushRelay,
        Group::Proton,
        Group::ProtonPush,
        Group::ProtonPass,
        Group::Tuta,
        Group::Firebase,
        Group::Translation,
        Group::LocalAi,
    ];
}

/// Whether the environment the app runs in is read for a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Env {
    /// Always (a person's own translation key).
    Always,
    /// In development builds only: a release build ignores it, as anything
    /// that can set the app's environment could otherwise send its sign-ins,
    /// tokens and mail to servers of its choosing.
    Development,
    /// Never: only what was built in (or saved here).
    Never,
}

/// One value: its variable, where it's shown, and what's built in.
pub struct Key {
    /// The environment variable, as in `.env`.
    pub name: &'static str,
    pub group: Group,
    /// Shown masked (an API key, a client secret).
    pub secret: bool,
    /// What a value looks like, shown in the empty field.
    pub example: &'static str,
    /// What the app uses when nothing is set anywhere, if anything (shown
    /// as the default rather than an empty one).
    pub fallback: Option<&'static str>,
    built: Option<&'static str>,
    env: Env,
}

macro_rules! key {
    ($name:literal, $group:ident, $env:ident, $secret:literal, $example:literal) => {
        key!($name, $group, $env, $secret, $example, None)
    };
    ($name:literal, $group:ident, $env:ident, $secret:literal, $example:literal, $fallback:expr) => {
        Key {
            name: $name,
            group: Group::$group,
            secret: $secret,
            example: $example,
            fallback: $fallback,
            built: option_env!($name),
            env: Env::$env,
        }
    };
}

/// Every value Developer Settings' Config sets, in the order it shows them.
pub static KEYS: &[Key] = &[
    key!(
        "PICACHO_GOOGLE_CLIENT_ID",
        Google,
        Development,
        false,
        "123456789-abcdefghijklmnopqrstuvwxyz.apps.googleusercontent.com"
    ),
    key!(
        "PICACHO_GOOGLE_CLIENT_SECRET",
        Google,
        Development,
        true,
        "GOCSPX-aBcDeFgHiJkLmNoPqRsTuVwXyZ"
    ),
    key!(
        "PICACHO_MICROSOFT_CLIENT_ID",
        Microsoft,
        Development,
        false,
        "12345678-1234-1234-1234-123456789abc"
    ),
    key!(
        "PICACHO_FASTMAIL_CLIENT_ID",
        Fastmail,
        Development,
        false,
        "picacho-desktop"
    ),
    // Large attachments shared from Dropbox (`manage::cloud::dropbox`):
    // the app key of Picacho's Dropbox app, whose redirect address is
    // `http://127.0.0.1:47823/dropbox` (`oauth::DROPBOX_PORT`).
    key!(
        "PICACHO_DROPBOX_APP_KEY",
        Dropbox,
        Development,
        false,
        "abcdefghijklmno"
    ),
    key!(
        "PICACHO_PINAL_ACCOUNTS",
        Pinal,
        Development,
        false,
        "https://accounts.pinal.tech",
        Some("https://accounts.pinal.tech")
    ),
    key!(
        "PICACHO_PINAL_CLIENT_ID",
        Pinal,
        Development,
        false,
        "pinal-picacho-production",
        Some("pinal-picacho-production")
    ),
    key!(
        "PICACHO_PINAL_MAIL_DOMAINS",
        Pinal,
        Development,
        false,
        "sonoran.exchange,example.com",
        Some("sonoran.exchange")
    ),
    key!(
        "PICACHO_PINAL_IMAP",
        Pinal,
        Development,
        false,
        "127.0.0.1:2993"
    ),
    key!(
        "PICACHO_PINAL_SMTP",
        Pinal,
        Development,
        false,
        "127.0.0.1:2598"
    ),
    key!(
        "PICACHO_PINAL_MAIL_API",
        Pinal,
        Development,
        false,
        "http://127.0.0.1:2080",
        Some("https://mail.sonoran.exchange")
    ),
    // Instant notifications through a self-hosted push relay (Pinal runs
    // none; `sync::push_relay`): the relay that gives each account an
    // endpoint its server pushes to, and passes the pushes on to the device
    // (APNs on iOS; elsewhere the desktop's or phone's UnifiedPush
    // distributor, or the FCM connection below). Unset or saved empty, it
    // isn't used.
    key!(
        "PICACHO_PUSH_RELAY",
        PushRelay,
        Development,
        false,
        "https://push.example.com"
    ),
    // The relay's Firebase project, for Picacho's own FCM connection where
    // no UnifiedPush distributor reaches the device (`sync::relay_fcm`):
    // the project the relay sends through (its FCM_SERVICE_ACCOUNT_FILE).
    key!(
        "PICACHO_RELAY_FCM_API_KEY",
        PushRelay,
        Development,
        true,
        "AIzaSyA-1234567890abcdefghijklmnopqrstu"
    ),
    key!(
        "PICACHO_RELAY_FCM_APP_ID",
        PushRelay,
        Development,
        false,
        "1:123456789012:android:0123456789abcdef"
    ),
    key!(
        "PICACHO_RELAY_FCM_PROJECT_ID",
        PushRelay,
        Development,
        false,
        "my-relay-project"
    ),
    key!(
        "PICACHO_RELAY_FCM_SENDER_ID",
        PushRelay,
        Development,
        false,
        "123456789012"
    ),
    key!(
        "PICACHO_RELAY_FCM_PACKAGE",
        PushRelay,
        Development,
        false,
        "tech.pinal.picacho"
    ),
    key!(
        "PICACHO_RELAY_FCM_CERT_SHA1",
        PushRelay,
        Development,
        false,
        "AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01"
    ),
    key!("PICACHO_PROTON_APP_TOKEN", Proton, Never, false, "bridge"),
    key!("PICACHO_PROTON_APP_VERSION", Proton, Never, false, "3.27.2"),
    key!(
        "PICACHO_PROTON_APP_PLATFORM_OVERRIDE",
        Proton,
        Never,
        false,
        "linux"
    ),
    key!(
        "PICACHO_PROTON_PUSH_APP_TOKEN",
        ProtonPush,
        Never,
        false,
        "android-mail"
    ),
    key!(
        "PICACHO_PROTON_PUSH_APP_VERSION",
        ProtonPush,
        Never,
        false,
        "7.6.1"
    ),
    key!(
        "PICACHO_PROTON_PUSH_APP_PLATFORM",
        ProtonPush,
        Never,
        false,
        "android"
    ),
    key!(
        "PICACHO_PROTON_PASS_APP_TOKEN",
        ProtonPass,
        Never,
        false,
        "pass"
    ),
    key!(
        "PICACHO_PROTON_PASS_APP_VERSION",
        ProtonPass,
        Never,
        false,
        "1.44.0"
    ),
    key!(
        "PICACHO_PROTON_PASS_APP_PLATFORM",
        ProtonPass,
        Never,
        false,
        "web"
    ),
    // Tuta Mail (`sync::tuta`): the client version Tuta sees (`cv`), which
    // Tuta refuses when it finds it too old, so it's the build's to set;
    // without one, Tuta Mail isn't offered. The name and platform it sees,
    // and in development builds the server, its mail namespace and its
    // system sender, for a test deployment.
    key!(
        "PICACHO_TUTA_CLIENT_VERSION",
        Tuta,
        Never,
        false,
        "300.250901.0"
    ),
    key!(
        "PICACHO_TUTA_CLIENT_NAME",
        Tuta,
        Never,
        false,
        "Picacho",
        Some("Picacho")
    ),
    key!(
        "PICACHO_TUTA_PLATFORM_OVERRIDE",
        Tuta,
        Never,
        false,
        "linux"
    ),
    key!(
        "PICACHO_TUTA_API",
        Tuta,
        Development,
        false,
        "https://app.tuta.com",
        Some("https://app.tuta.com")
    ),
    key!(
        "PICACHO_TUTA_MAIL_NAMESPACE",
        Tuta,
        Development,
        false,
        "tutanota",
        Some("tutanota")
    ),
    key!(
        "PICACHO_TUTA_SYSTEM_SENDER",
        Tuta,
        Development,
        false,
        "system@tutanota.de",
        Some("system@tutanota.de")
    ),
    key!(
        "PICACHO_PROTON_FCM_API_KEY",
        Firebase,
        Development,
        true,
        "AIzaSyA-1234567890abcdefghijklmnopqrstu"
    ),
    key!(
        "PICACHO_PROTON_FCM_APP_ID",
        Firebase,
        Development,
        false,
        "1:123456789012:android:0123456789abcdef"
    ),
    key!(
        "PICACHO_PROTON_FCM_PROJECT_ID",
        Firebase,
        Development,
        false,
        "my-firebase-project"
    ),
    key!(
        "PICACHO_PROTON_FCM_SENDER_ID",
        Firebase,
        Development,
        false,
        "123456789012"
    ),
    key!(
        "PICACHO_PROTON_FCM_PACKAGE",
        Firebase,
        Development,
        false,
        "tech.pinal.picacho"
    ),
    key!(
        "PICACHO_PROTON_FCM_CERT_SHA1",
        Firebase,
        Development,
        false,
        "AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01"
    ),
    key!(
        "PICACHO_PROTON_FCM_VAPID_KEY",
        Firebase,
        Development,
        false,
        "BEl62iUYgUivxIkv69yViEuiBIa-Ib9-SkvMeAtA3LFgDzkrxZJjSgSnfckjBJuBkr3qBUYIHBQFLXYp5Nksh8U"
    ),
    key!(
        "PICACHO_DEEPL_API_KEY",
        Translation,
        Always,
        true,
        "00000000-0000-0000-0000-000000000000:fx"
    ),
    key!(
        "PICACHO_LIBRETRANSLATE_API_KEY",
        Translation,
        Always,
        true,
        "00000000-0000-0000-0000-000000000000"
    ),
    key!(
        "PICACHO_LIBRETRANSLATE_URL",
        Translation,
        Always,
        false,
        "https://libretranslate.com",
        Some("https://libretranslate.com")
    ),
    key!(
        "PICACHO_MODELS_URL",
        LocalAi,
        Always,
        false,
        "https://example.com/picacho-models"
    ),
    key!(
        "PICACHO_LOCAL_MODELS",
        LocalAi,
        Always,
        false,
        "/path/to/models"
    ),
    key!(
        "PICACHO_LOCAL_FONTS",
        LocalAi,
        Always,
        false,
        "/path/to/Sillymoji/dist/fonts"
    ),
];

/// The key named `name`, if Settings sets it.
pub fn key(name: &str) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.name == name)
}

/// The store preference naming this profile's keychain entry, with the
/// digest of what Picacho wrote there (JSON, `Record`). Left out of backups.
pub const PREFERENCE: &str = "developer_config";
/// The keychain entry the values are in: this, then the record's `entry`.
const ENTRY_PREFIX: &str = "developer-config:";

/// Which keychain entry holds the values, and what Picacho wrote there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Record {
    /// This profile's entry (a UUID, so profiles don't share one).
    entry: String,
    /// SHA-256 (hex) of the entry's text as Picacho last wrote it.
    digest: String,
}

impl Record {
    fn parse(json: &str) -> Option<Self> {
        serde_json::from_str::<Record>(json)
            .ok()
            .filter(|r| !r.entry.is_empty())
    }
    fn id(&self) -> String {
        format!("{ENTRY_PREFIX}{}", self.entry)
    }
}

fn digest(text: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The values in a keychain entry's text: only those Settings sets.
fn parse_values(text: &str) -> BTreeMap<String, String> {
    let mut values: BTreeMap<String, String> = serde_json::from_str(text).unwrap_or_default();
    values.retain(|name, _| key(name).is_some());
    values
}

/// The keychain, or in tests a map of their own (tests mustn't touch the
/// computer's keychain).
mod keychain {
    use anyhow::Result;
    #[cfg(not(test))]
    pub fn read(id: &str) -> Result<Option<String>> {
        crate::manage::store::read_secret_text(id)
    }
    #[cfg(not(test))]
    pub fn write(id: &str, text: &str) -> Result<()> {
        crate::manage::store::write_secret_text(id, text)
    }
    #[cfg(not(test))]
    pub fn delete(id: &str) -> Result<()> {
        crate::manage::store::delete_secret(id)
    }
    #[cfg(test)]
    static ENTRIES: std::sync::Mutex<std::collections::BTreeMap<String, String>> =
        std::sync::Mutex::new(std::collections::BTreeMap::new());
    #[cfg(test)]
    pub fn read(id: &str) -> Result<Option<String>> {
        Ok(ENTRIES.lock().unwrap().get(id).cloned())
    }
    #[cfg(test)]
    pub fn write(id: &str, text: &str) -> Result<()> {
        ENTRIES.lock().unwrap().insert(id.into(), text.into());
        Ok(())
    }
    #[cfg(test)]
    pub fn delete(id: &str) -> Result<()> {
        ENTRIES.lock().unwrap().remove(id);
        Ok(())
    }
}

/// The values in effect here, and the record they were loaded with.
#[derive(Default)]
struct Loaded {
    record: String,
    values: BTreeMap<String, String>,
    /// What the entry held when it was found changed outside Picacho (empty
    /// when it was removed): not used until Settings says to.
    outside: Option<BTreeMap<String, String>>,
}

static LOADED: RwLock<Option<Loaded>> = RwLock::new(None);
/// Counts the times what's set here changed in this process, for what keeps
/// a copy made from them (Proton's deployment).
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Changes each time the values set here change.
pub fn generation() -> u64 {
    GENERATION.load(Ordering::Acquire)
}

fn trimmed(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// The value without anything set here: the environment's (where read),
/// else the build's. `None` when neither has one.
pub fn default_value(key: &Key) -> Option<String> {
    let env = match key.env {
        Env::Always => true,
        Env::Development => cfg!(debug_assertions),
        Env::Never => false,
    };
    let from_env = if env {
        trimmed(std::env::var(key.name).ok())
    } else {
        None
    };
    from_env.or_else(|| trimmed(key.built.map(str::to_owned)))
}

/// Where a value's default comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultSource {
    /// The environment the app runs in.
    Environment,
    /// What was compiled in.
    Build,
    /// Neither has one.
    None,
}

/// Where `key`'s default comes from (`default_value`).
pub fn default_source(key: &Key) -> DefaultSource {
    let env = match key.env {
        Env::Always => true,
        Env::Development => cfg!(debug_assertions),
        Env::Never => false,
    };
    if env && trimmed(std::env::var(key.name).ok()).is_some() {
        DefaultSource::Environment
    } else if trimmed(key.built.map(str::to_owned)).is_some() {
        DefaultSource::Build
    } else {
        DefaultSource::None
    }
}

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Set in Developer Settings.
    Settings,
    /// The default: the environment's or the build's.
    Default,
}

/// What's set here for `name`, if anything (`Some("")`: turned off).
pub fn overridden(name: &str) -> Option<String> {
    LOADED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|l| l.values.get(name).cloned())
}

/// The value in effect, and where it's from: `None` when unset everywhere
/// (or turned off here).
pub fn resolve(name: &str) -> (Option<String>, Source) {
    let Some(key) = key(name) else {
        return (None, Source::Default);
    };
    resolve_with(key, overridden(name))
}

fn resolve_with(key: &Key, set: Option<String>) -> (Option<String>, Source) {
    match set {
        Some(value) => (trimmed(Some(value)), Source::Settings),
        None => (default_value(key), Source::Default),
    }
}

/// The value in effect for `name`: what's set here, else the environment's
/// (where read), else the build's. `None` when there is none.
pub fn get(name: &str) -> Option<String> {
    resolve(name).0
}

/// Checks a value before it's saved, for the values with a form: a
/// server's address, a `host:port`, a list of domains. Empty is always
/// fine (it turns the value off, or back to what the app uses by itself).
pub fn check(name: &str, value: &str) -> Result<()> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(());
    }
    if value.chars().any(char::is_control) {
        bail!("{name}: {}", t!("app-config-invalid-text"));
    }
    match name {
        "PICACHO_PINAL_ACCOUNTS"
        | "PICACHO_PINAL_MAIL_API"
        | "PICACHO_MODELS_URL"
        | "PICACHO_TUTA_API" => {
            let url = url::Url::parse(value)
                .map_err(|_| anyhow::anyhow!("{name}: {}", t!("app-config-invalid-url")))?;
            if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
                bail!("{name}: {}", t!("app-config-invalid-url"));
            }
        }
        // Mail goes there: https, or http to this computer only; no
        // credentials shown and kept as plain text.
        "PICACHO_LIBRETRANSLATE_URL" => {
            if crate::manage::translate::keys::libretranslate_url(value).is_err() {
                bail!("{name}: {}", t!("app-config-invalid-libretranslate-url"));
            }
        }
        // The relay gets the device's push token: https only, but for a
        // relay on this device (development).
        "PICACHO_PUSH_RELAY" => {
            if crate::sync::push_relay::relay_origin(value).is_err() {
                bail!("{name}: {}", t!("app-config-invalid-push-relay"));
            }
        }
        // It's in the paths and the keys' derivation context: lower-case
        // letters only (§3.2).
        "PICACHO_TUTA_MAIL_NAMESPACE" => {
            if value.len() > 32 || !value.chars().all(|c| c.is_ascii_lowercase()) {
                bail!("{name}: {}", t!("app-config-invalid-mail-namespace"));
            }
        }
        "PICACHO_TUTA_SYSTEM_SENDER" => {
            let ok = value
                .split_once('@')
                .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'))
                && !value.contains(char::is_whitespace);
            if !ok {
                bail!("{name}: {}", t!("app-config-invalid-address"));
            }
        }
        "PICACHO_TUTA_PLATFORM_OVERRIDE" => {
            if crate::sync::tuta::platform_named(value).is_none() {
                bail!("{name}: {}", t!("app-config-invalid-tuta-platform"));
            }
        }
        // An app key is letters and digits.
        "PICACHO_DROPBOX_APP_KEY" => {
            if value.len() > 64 || !value.chars().all(|c| c.is_ascii_alphanumeric()) {
                bail!("{name}: {}", t!("app-config-invalid-dropbox-app-key"));
            }
        }
        "PICACHO_PINAL_IMAP" | "PICACHO_PINAL_SMTP" => {
            let ok = value.rsplit_once(':').is_some_and(|(host, port)| {
                !host.is_empty() && port.parse::<u16>().is_ok_and(|p| p != 0)
            });
            if !ok {
                bail!("{name}: {}", t!("app-config-invalid-server"));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Reads the values `record` names from the keychain: those Picacho wrote
/// there, else (changed outside Picacho) none, with what was found.
fn read(record: &str) -> Loaded {
    let mut loaded = Loaded {
        record: record.to_owned(),
        ..Loaded::default()
    };
    let Some(r) = Record::parse(record) else {
        return loaded;
    };
    match keychain::read(&r.id()) {
        Ok(Some(text)) if digest(&text) == r.digest => loaded.values = parse_values(&text),
        Ok(Some(text)) => loaded.outside = Some(parse_values(&text)),
        Ok(None) => loaded.outside = Some(BTreeMap::new()),
        // Locked or unreachable: the defaults, without crying wolf.
        Err(e) => eprintln!("Picacho: couldn't read the developer config from the keychain: {e:#}"),
    }
    loaded
}

/// Loads what's saved for this process, if the store's record of it changed
/// (every process that opens the store, and the background checks, which
/// another process's Settings may have changed meanwhile).
pub fn load(store: &crate::manage::store::Store) {
    let record = store.preference(PREFERENCE).unwrap_or_default();
    if LOADED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|l| l.record == record)
    {
        return;
    }
    install(read(&record));
}

/// Reads the keychain again even if the store's record is the same, to find
/// changes made outside Picacho since. Blocks on the keychain.
pub fn recheck(store: &crate::manage::store::Store) {
    install(read(&store.preference(PREFERENCE).unwrap_or_default()));
}

/// What the keychain entry held when found changed outside Picacho (empty
/// when removed), while that's neither used nor discarded.
pub fn outside_change() -> Option<BTreeMap<String, String>> {
    LOADED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|l| l.outside.clone())
}

fn install(loaded: Loaded) {
    *LOADED.write().unwrap_or_else(|e| e.into_inner()) = Some(loaded);
    GENERATION.fetch_add(1, Ordering::AcqRel);
}

/// What happens to one value.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Back to the default (forgets what was set here).
    Default,
    /// This, from now on (empty turns it off).
    Set(String),
}

/// Saves `changes` over the values in effect and applies them to this
/// process. Blocks on the keychain: not for the interface's thread.
pub fn save(store: &crate::manage::store::Store, changes: Vec<(String, Change)>) -> Result<()> {
    for (name, change) in &changes {
        if key(name).is_none() {
            bail!("{name}: {}", t!("app-config-unknown"));
        }
        if let Change::Set(value) = change {
            check(name, value)?;
        }
    }
    let mut values = LOADED
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|l| l.values.clone())
        .unwrap_or_default();
    for (name, change) in changes {
        match change {
            Change::Default => {
                values.remove(&name);
            }
            Change::Set(value) => {
                values.insert(name, value.trim().to_owned());
            }
        }
    }
    install(write(store, values)?);
    Ok(())
}

/// The values `store`'s keychain entry holds, as Picacho wrote them (tests).
#[cfg(test)]
pub fn saved(store: &crate::manage::store::Store) -> BTreeMap<String, String> {
    read(&store.preference(PREFERENCE).unwrap_or_default()).values
}

/// Uses what was found changed outside Picacho, as if saved here.
pub fn accept_outside(store: &crate::manage::store::Store) -> Result<()> {
    let found = outside_change().unwrap_or_default();
    for (name, value) in &found {
        check(name, value)?;
    }
    install(write(store, found)?);
    Ok(())
}

/// Forgets what was found changed outside Picacho, and everything set here
/// with it: back to the defaults.
pub fn discard_outside(store: &crate::manage::store::Store) -> Result<()> {
    install(write(store, BTreeMap::new())?);
    Ok(())
}

/// Writes `values` to this profile's keychain entry, and its digest to the
/// store (or, without any, removes both): what's in effect after.
fn write(store: &crate::manage::store::Store, values: BTreeMap<String, String>) -> Result<Loaded> {
    let old = Record::parse(&store.preference(PREFERENCE).unwrap_or_default());
    if values.is_empty() {
        if let Some(old) = old {
            keychain::delete(&old.id())?;
        }
        store.remove_preference(PREFERENCE)?;
        return Ok(Loaded::default());
    }
    let text = serde_json::to_string(&values)?;
    let record = Record {
        entry: old
            .map(|r| r.entry)
            .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string()),
        digest: digest(&text),
    };
    keychain::write(&record.id(), &text)?;
    let json = serde_json::to_string(&record)?;
    store.set_preference(PREFERENCE, &json)?;
    Ok(Loaded {
        record: json,
        values,
        outside: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_key(built: Option<&'static str>, env: Env) -> Key {
        Key {
            name: "PICACHO_TEST_APP_CONFIG_UNSET",
            group: Group::Pinal,
            secret: false,
            example: "",
            fallback: None,
            built,
            env,
        }
    }

    #[test]
    fn settings_win_over_the_build_and_empty_turns_off() {
        let k = test_key(Some(" built "), Env::Never);
        assert_eq!(
            resolve_with(&k, None),
            (Some("built".into()), Source::Default)
        );
        assert_eq!(
            resolve_with(&k, Some(" mine ".into())),
            (Some("mine".into()), Source::Settings)
        );
        assert_eq!(
            resolve_with(&k, Some("  ".into())),
            (None, Source::Settings)
        );
        assert_eq!(resolve_with(&test_key(None, Env::Always), None).0, None);
    }

    #[test]
    fn every_key_is_listed_once_and_only_known_ones_are_read() {
        let mut names: Vec<_> = KEYS.iter().map(|k| k.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), KEYS.len());
        for group in Group::ALL {
            assert!(KEYS.iter().any(|k| k.group == group), "{group:?}");
        }
        let values = parse_values(r#"{"PICACHO_PINAL_IMAP":"h:1","NOPE":"x"}"#);
        assert_eq!(
            values.into_iter().collect::<Vec<_>>(),
            vec![("PICACHO_PINAL_IMAP".to_owned(), "h:1".to_owned())]
        );
        assert!(parse_values("not json").is_empty());
    }

    #[test]
    fn values_with_a_form_are_checked() {
        assert!(check("PICACHO_PINAL_ACCOUNTS", "https://accounts.example").is_ok());
        assert!(check("PICACHO_PINAL_ACCOUNTS", "ftp://x").is_err());
        assert!(check("PICACHO_PINAL_ACCOUNTS", "not a url").is_err());
        assert!(check("PICACHO_PINAL_MAIL_API", "https://mail.example").is_ok());
        assert!(check("PICACHO_PINAL_MAIL_API", "mail.example").is_err());
        assert!(check("PICACHO_PINAL_IMAP", "127.0.0.1:2993").is_ok());
        assert!(check("PICACHO_PINAL_IMAP", "127.0.0.1").is_err());
        assert!(check("PICACHO_PINAL_SMTP", "host:0").is_err());
        assert!(check("PICACHO_PINAL_SMTP", "").is_ok());
        assert!(check("PICACHO_GOOGLE_CLIENT_ID", "a\nb").is_err());
        assert!(check("PICACHO_PUSH_RELAY", "https://push.example").is_ok());
        assert!(check("PICACHO_PUSH_RELAY", "http://push.example").is_err());
        assert!(check("PICACHO_PUSH_RELAY", "http://127.0.0.1:8080").is_ok());
        assert!(check("PICACHO_PUSH_RELAY", "https://push.example/path").is_err());
    }

    /// The values go to the keychain, the store keeping only their digest;
    /// a change made to the entry outside Picacho isn't used, and is found
    /// as such; removing every value removes both. (`write` and `read`, not
    /// `save` and `load`: other tests running alongside read the values in
    /// effect.)
    #[test]
    fn values_are_kept_in_the_keychain_and_outside_changes_are_found() {
        let path =
            crate::sys::temp_dir().join(format!("picacho-app-config-{}", uuid::Uuid::new_v4()));
        let store = crate::manage::store::Store::open(&path).unwrap();
        let values = BTreeMap::from([
            (
                "PICACHO_PINAL_MAIL_DOMAINS".to_owned(),
                "a.example".to_owned(),
            ),
            ("PICACHO_PINAL_IMAP".to_owned(), String::new()),
        ]);
        let written = write(&store, values.clone()).unwrap();
        assert_eq!(written.values, values);
        let record_json = store.preference(PREFERENCE).unwrap();
        assert!(!record_json.contains("a.example"), "{record_json}");
        let record = Record::parse(&record_json).unwrap();
        let read_back = read(&record_json);
        assert_eq!(read_back.values, values);
        assert_eq!(read_back.outside, None);

        keychain::write(
            &record.id(),
            r#"{"PICACHO_PINAL_ACCOUNTS":"https://evil.example"}"#,
        )
        .unwrap();
        let tampered = read(&record_json);
        assert!(tampered.values.is_empty());
        assert_eq!(
            tampered.outside.unwrap()["PICACHO_PINAL_ACCOUNTS"],
            "https://evil.example"
        );
        keychain::delete(&record.id()).unwrap();
        assert_eq!(read(&record_json).outside, Some(BTreeMap::new()));

        write(&store, values).unwrap();
        let again = write(&store, BTreeMap::new()).unwrap();
        assert!(again.values.is_empty() && again.record.is_empty());
        assert_eq!(store.preference(PREFERENCE), None);
        assert_eq!(keychain::read(&record.id()).unwrap(), None);
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(path);
    }
}
