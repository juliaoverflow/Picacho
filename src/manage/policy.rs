//! An organization's policy for Picacho on a computer: settings its
//! administrators set for every profile and person there, read only (never
//! written by Picacho, nor kept in a profile's database, so neither Settings
//! nor a profile's files can change them).
//!
//! Where it is read, the first that sets a key winning:
//!
//! - Linux and the BSDs: `/etc/picacho/policy.json` (FreeBSD also
//!   `/usr/local/etc/picacho/policy.json`); inside Flatpak, the host's
//!   `/run/host/etc/picacho/policy.json`, which the administrator shares
//!   with `flatpak override --system --filesystem=host-etc:ro`. Each file
//!   must be owned by root and writable by no one else, or it is left out.
//! - macOS: the managed preferences an MDM profile installs for
//!   `tech.pinal.picacho`, the person's (`/Library/Managed
//!   Preferences/<user>/tech.pinal.picacho.plist`) over the computer's
//!   (`/Library/Managed Preferences/tech.pinal.picacho.plist`), each owned
//!   by root, read through `plutil` as JSON.
//! - Windows: the registry's `HKLM\SOFTWARE\Policies\PinalTech\Picacho`
//!   over `HKCU\SOFTWARE\Policies\PinalTech\Picacho`, as Group Policy
//!   writes them from the ADMX template (`packaging/windows/policy`):
//!   DWORDs for switches and numbers, strings, subkeys for groups, and lists
//!   as subkeys whose values are named 1, 2, 3….
//!
//! Every source is the same document (`parse`), keys read without regard
//! to case:
//!
//! ```json
//! {
//!   "RequireDatabaseEncryption": true,
//!   "AppLock": { "Required": true, "MaxTimeoutMinutes": 5 },
//!   "DisableExternalAI": true,
//!   "ModelServers": "loopback",
//!   "DisableCloudStorage": false,
//!   "AllowedCloudStorage": ["nextcloud", "webdav", "s3"],
//!   "DisableCliAutomation": false,
//!   "DisableMcp": true,
//!   "DisableDavServer": true,
//!   "DisableSystemBridges": true,
//!   "AllowedAutomationScopes": ["read_metadata", "read_body"],
//!   "Proxy": { "Mode": "pac", "PacUrl": "https://wpad.corp.example/proxy.pac",
//!              "Bypass": "*.corp.example, 10.0.0.0/8", "Locked": true },
//!   "Certificates": { "Authorities": ["/etc/pki/corp-root.pem"],
//!                     "SMIMEAuthorities": ["-----BEGIN CERTIFICATE-----…"] },
//!   "SingleSignOn": { "Domains": ["corp.example"],
//!                     "Issuer": "https://login.corp.example/realms/mail",
//!                     "ClientId": "picacho", "Scope": "" },
//!   "SecurityLabels": ["marking=\"SECRET\"; fgcolor=white; bgcolor=red"]
//! }
//! ```
//!
//! A key whose value doesn't read is left out and named among the policy's
//! `problems` (Settings → Privacy shows them, and the log), the rest still
//! applying; keys Picacho doesn't know are named the same way. The policy
//! is read once as the process starts (`current`), and put in effect for
//! connections (`install`: the proxy, the authorities) wherever a store is
//! opened.
//!
//! - Android: the app's managed configuration (app restrictions), which a
//!   device management console sets from `res/xml/app_restrictions.xml`;
//!   handed over as JSON when the process first attaches
//!   (`set_android_managed`, from `ManagedConfig.java`), read as the same
//!   document. A change applies when Picacho next starts.
//!
//! - iOS: the app's managed configuration (`com.apple.configuration.managed`
//!   in its defaults), which a device management server sends with the app;
//!   handed over as JSON as the app launches (`set_ios_managed`, from
//!   Push.swift), read as the same document. A change applies when Picacho
//!   next starts.
use crate::manage::automation::{Client, Scope};
use crate::manage::composing::CloudKind;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Once, OnceLock};

/// The largest policy document read (and its certificate files'
/// largest, `trust::MAX_FILE`).
#[cfg_attr(
    any(not(unix), target_os = "android", target_os = "ios"),
    allow(dead_code)
)]
pub const MAX_POLICY_BYTES: u64 = 1024 * 1024;
/// The longest text a setting takes (an address, a name, a scope).
const MAX_TEXT: usize = 2048;
/// The longest certificate given in the policy itself (PEM, a chain).
const MAX_CERT_TEXT: usize = 256 * 1024;
/// The most entries in a list (domains, authorities, storages).
const MAX_LIST: usize = 256;
/// The most problems kept: past these, the rest are left unsaid.
const MAX_PROBLEMS: usize = 32;
/// The most certificate data read for the policy's authorities, all
/// entries together (each file is also bounded by `trust::MAX_FILE`).
const MAX_CERT_BYTES: usize = 16 * 1024 * 1024;
/// The longest App Lock timeout an organization may allow: a day.
const MAX_LOCK_MINUTES: u64 = 24 * 60;
/// The registry: subkeys followed this deep, and the most values and
/// subkeys read from each key.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const MAX_REGISTRY_DEPTH: usize = 4;
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) const MAX_REGISTRY_ENTRIES: usize = 512;

/// The organization's single sign-on, for addresses at its domains.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sso {
    /// Lowercase, in their ASCII form.
    pub domains: Vec<String>,
    /// The identity provider's issuer (`https://…`), without a final slash.
    pub issuer: String,
    /// The administrator's registration for Picacho; empty: the provider
    /// registers Picacho itself where it allows that.
    pub client_id: String,
    pub scope: String,
}

/// What was wrong with the policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A source that couldn't be read or isn't a policy document.
    Unreadable { source: String, error: String },
    /// A file others than the administrators can change.
    #[cfg_attr(not(unix), allow(dead_code))]
    Insecure { path: String },
    /// A key whose value isn't valid.
    Invalid { key: String },
    /// A key limiting programs whose value isn't valid: rather than being
    /// left out, it limits them the most (`DisableCliAutomation`,
    /// `DisableMcp` on, `AllowedAutomationScopes` allowing `off` alone).
    Restricting { key: String },
    /// `ModelServers` whose value isn't valid: nothing is sent to model
    /// servers rather than as far as Settings says.
    ModelServersOff { key: String },
    /// A key Picacho doesn't know.
    Unknown { key: String },
    /// A certificate that couldn't be read or isn't an authority.
    Certificate { entry: String, error: String },
}

impl Problem {
    pub fn message(&self) -> String {
        match self {
            Problem::Unreadable { source, error } => t!(
                "applock-policy-unreadable",
                source = source.as_str(),
                error = error.as_str()
            ),
            Problem::Insecure { path } => t!("applock-policy-insecure", path = path.as_str()),
            Problem::Invalid { key } => t!("applock-policy-invalid", key = key.as_str()),
            Problem::Restricting { key } => {
                t!("applock-policy-invalid-restricting", key = key.as_str())
            }
            Problem::ModelServersOff { key } => {
                t!("ask-policy-invalid-model-servers", key = key.as_str())
            }
            Problem::Unknown { key } => t!("applock-policy-unknown", key = key.as_str()),
            Problem::Certificate { entry, error } => t!(
                "applock-policy-certificate",
                entry = entry.as_str(),
                error = error.as_str()
            ),
        }
    }
}

/// The policy in effect: nothing set by default.
#[derive(Clone, Debug, Default)]
pub struct Policy {
    /// Where it was read from (files, registry keys), for Settings.
    pub sources: Vec<String>,
    /// The database must be encrypted (SQLCipher): it is encrypted when
    /// the window opens, and can't be decrypted.
    pub require_database_encryption: bool,
    /// The app lock must be on: the window asks for a passcode before
    /// anything else, and the lock can't be turned off.
    pub app_lock_required: bool,
    /// The longest Picacho may be away before locking again, in seconds.
    pub app_lock_max_after: Option<u64>,
    /// Mail is never sent to services off the device for translation or
    /// other AI (DeepL, LibreTranslate): they aren't offered.
    pub disable_external_ai: bool,
    /// How far mail may go to a language model server of the person's own
    /// (Ask Your Inbox): nowhere, this computer, or this computer and
    /// private networks; `None`: as far as Settings says.
    pub model_servers: Option<crate::sync::model_server::Reach>,
    /// Large attachments are never shared from cloud storage.
    pub disable_cloud_storage: bool,
    /// The only cloud storages offered, where named.
    pub allowed_cloud_storage: Option<Vec<CloudKind>>,
    /// The command line (`picacho search`…) does nothing about mail: it
    /// may still lock Picacho and say what it is.
    pub disable_cli_automation: bool,
    /// Model Context Protocol servers (AI agents) are answered nothing
    /// about mail.
    pub disable_mcp: bool,
    /// The CalDAV/CardDAV server for apps on this device can't be turned
    /// on (`dav_server`).
    pub disable_dav_server: bool,
    /// The phone's own apps can't be given Picacho's calendars, contacts,
    /// tasks and notes (`android_bridge`, `ios_bridge`).
    pub disable_system_bridges: bool,
    /// The only tiers programs may be given (`automation::Scope`), where
    /// named: `off` always is.
    pub allowed_automation_scopes: Option<Vec<Scope>>,
    pub proxy: Option<crate::sync::proxy::Managed>,
    /// Authorities trusted beside the profile's.
    pub authorities: Vec<crate::sync::trust::Authority>,
    pub sso: Option<Sso>,
    /// The security labels the composer offers (RFC 7444), in this order.
    pub security_labels: Vec<crate::manage::security_label::SecurityLabel>,
    pub problems: Vec<Problem>,
}

impl Policy {
    /// Whether it sets anything.
    pub fn sets_anything(&self) -> bool {
        self.require_database_encryption
            || self.app_lock_required
            || self.app_lock_max_after.is_some()
            || self.disable_external_ai
            || self.model_servers.is_some()
            || self.disable_cloud_storage
            || self.allowed_cloud_storage.is_some()
            || self.disable_cli_automation
            || self.disable_mcp
            || self.disable_dav_server
            || self.disable_system_bridges
            || self.allowed_automation_scopes.is_some()
            || self.proxy.is_some()
            || !self.authorities.is_empty()
            || self.sso.is_some()
            || !self.security_labels.is_empty()
    }

    /// Whether large attachments may be shared from storage of `kind`.
    pub fn cloud_allowed(&self, kind: CloudKind) -> bool {
        kind == CloudKind::None
            || (!self.disable_cloud_storage
                && self
                    .allowed_cloud_storage
                    .as_ref()
                    .is_none_or(|allowed| allowed.contains(&kind)))
    }

    /// Whether programs may be given tier `scope`: `off` always, others
    /// unless the policy names the only ones allowed without it.
    pub fn automation_scope_allowed(&self, scope: Scope) -> bool {
        scope == Scope::Off
            || self
                .allowed_automation_scopes
                .as_ref()
                .is_none_or(|allowed| allowed.contains(&scope))
    }

    /// The policy's key that turns `client` off (`DisableCliAutomation`,
    /// `DisableMcp`), if one does.
    pub fn client_off(&self, client: Client) -> Option<&'static str> {
        match client {
            Client::Cli if self.disable_cli_automation => Some("DisableCliAutomation"),
            Client::Mcp if self.disable_mcp => Some("DisableMcp"),
            // Not told apart: off where either is.
            Client::Other if self.disable_cli_automation => Some("DisableCliAutomation"),
            Client::Other if self.disable_mcp => Some("DisableMcp"),
            _ => None,
        }
    }

    /// The most `client` can ever be given, whatever Settings chooses:
    /// `off` where the policy turns it off, else the highest tier it
    /// allows. What a client (the MCP server) offers keeps to it.
    pub fn automation_cap(&self, client: Client) -> Scope {
        if self.client_off(client).is_some() {
            Scope::Off
        } else {
            self.automation_scope(Scope::PimWrite)
        }
    }

    /// The tier programs have when `chosen` is: the highest the policy
    /// allows that is no more than it (tiers are cumulative), `off` at
    /// least.
    pub fn automation_scope(&self, chosen: Scope) -> Scope {
        Scope::ALL
            .into_iter()
            .filter(|s| *s <= chosen && self.automation_scope_allowed(*s))
            .max()
            .unwrap_or(Scope::Off)
    }

    /// How far mail may go to a model server: `ModelServers` where set,
    /// else private networks; this computer alone under
    /// `DisableExternalAI` (a server elsewhere, even the organization's,
    /// is off the device).
    pub fn model_server_reach(&self) -> crate::sync::model_server::Reach {
        use crate::sync::model_server::Reach;
        let reach = self.model_servers.unwrap_or(Reach::Network);
        if self.disable_external_ai {
            reach.min(Reach::Loopback)
        } else {
            reach
        }
    }

    /// Whether some cloud storage is kept from being offered.
    pub fn limits_cloud_storage(&self) -> bool {
        self.disable_cloud_storage || self.allowed_cloud_storage.is_some()
    }

    /// The App Lock's time away before locking, `after` seconds as chosen,
    /// within what the organization allows.
    pub fn lock_after(&self, after: u64) -> u64 {
        self.app_lock_max_after.map_or(after, |max| after.min(max))
    }

    /// The single sign-on for `email`, when its domain is one of the
    /// organization's.
    pub fn sso_for(&self, email: &str) -> Option<&Sso> {
        let domain = crate::sync::discover::domain(email)?.to_ascii_lowercase();
        self.sso
            .as_ref()
            .filter(|sso| sso.domains.contains(&domain))
    }

    /// What it sets, a line each, for Settings.
    pub fn summary(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.require_database_encryption {
            lines.push(t!("applock-policy-sets-encryption").to_owned());
        }
        if self.app_lock_required {
            lines.push(t!("applock-policy-sets-lock").to_owned());
        }
        if let Some(max) = self.app_lock_max_after {
            lines.push(t!("applock-policy-sets-lock-after", minutes = max / 60));
        }
        if self.disable_external_ai {
            lines.push(t!("applock-policy-sets-no-external-ai").to_owned());
        }
        match self.model_servers {
            Some(crate::sync::model_server::Reach::Off) => {
                lines.push(t!("ask-policy-sets-no-model-servers").to_owned())
            }
            Some(crate::sync::model_server::Reach::Loopback) => {
                lines.push(t!("ask-policy-sets-model-servers-here").to_owned())
            }
            _ => {}
        }
        if self.disable_cloud_storage {
            lines.push(t!("applock-policy-sets-no-cloud").to_owned());
        } else if let Some(allowed) = &self.allowed_cloud_storage {
            let names: Vec<&str> = allowed.iter().map(|k| cloud_name(*k)).collect();
            lines.push(if names.is_empty() {
                t!("applock-policy-sets-no-cloud").to_owned()
            } else {
                t!(
                    "applock-policy-sets-cloud-only",
                    storages = names.join(", ")
                )
            });
        }
        if self.disable_cli_automation {
            lines.push(t!("applock-policy-sets-no-cli-automation").to_owned());
        }
        if self.disable_mcp {
            lines.push(t!("applock-policy-sets-no-mcp").to_owned());
        }
        if self.disable_dav_server {
            lines.push(t!("applock-policy-sets-no-dav-server").to_owned());
        }
        if self.disable_system_bridges {
            lines.push(t!("applock-policy-sets-no-system-bridges").to_owned());
        }
        if let Some(allowed) = &self.allowed_automation_scopes {
            let names: Vec<&str> = Scope::ALL
                .into_iter()
                .filter(|s| *s != Scope::Off && allowed.contains(s))
                .map(Scope::name)
                .collect();
            lines.push(if names.is_empty() {
                t!("applock-policy-sets-no-automation").to_owned()
            } else {
                t!(
                    "applock-policy-sets-automation-scopes",
                    scopes = names.join(", ")
                )
            });
        }
        if let Some(proxy) = &self.proxy {
            lines.push(if proxy.locked {
                t!("applock-policy-sets-proxy-locked").to_owned()
            } else {
                t!("applock-policy-sets-proxy-default").to_owned()
            });
        }
        if !self.authorities.is_empty() {
            lines.push(t!(
                "applock-policy-sets-authorities",
                count = self.authorities.len()
            ));
        }
        if let Some(sso) = &self.sso {
            lines.push(t!(
                "applock-policy-sets-sso",
                domains = sso.domains.join(", "),
                issuer = sso.issuer.as_str()
            ));
        }
        if !self.security_labels.is_empty() {
            let titles: Vec<String> = self.security_labels.iter().map(|l| l.title()).collect();
            lines.push(t!(
                "applock-policy-sets-security-labels",
                labels = titles.join(", ")
            ));
        }
        lines
    }

    fn problem(&mut self, problem: Problem) {
        if self.problems.len() < MAX_PROBLEMS {
            self.problems.push(problem);
        }
    }
}

/// A cloud storage's name, as the policy's summary gives it.
fn cloud_name(kind: CloudKind) -> &'static str {
    match kind {
        CloudKind::None => "",
        CloudKind::Nextcloud => "Nextcloud",
        CloudKind::WebDav => "WebDAV",
        CloudKind::S3 => "S3",
        k => k.service_name().unwrap_or_default(),
    }
}

/// How far `ModelServers` lets mail go: `off`, `loopback` (or `local`,
/// `this_computer`), `network` (or `private`, `lan`), without regard to
/// case, spaces, dashes or underscores.
fn model_reach(name: &str) -> Option<crate::sync::model_server::Reach> {
    use crate::sync::model_server::Reach;
    let name: String = name
        .chars()
        .filter(|c| !matches!(c, '_' | '-' | ' '))
        .collect::<String>()
        .to_ascii_lowercase();
    Some(match name.as_str() {
        "off" | "none" | "disabled" => Reach::Off,
        "loopback" | "local" | "localhost" | "thiscomputer" => Reach::Loopback,
        "network" | "private" | "privatenetwork" | "lan" => Reach::Network,
        _ => return None,
    })
}

/// A cloud storage named in the policy: Picacho's names for them, without
/// regard to case, spaces, dashes or underscores.
fn cloud_kind(name: &str) -> Option<CloudKind> {
    let name: String = name
        .chars()
        .filter(|c| !matches!(c, '_' | '-' | ' '))
        .collect::<String>()
        .to_ascii_lowercase();
    Some(match name.as_str() {
        "nextcloud" | "owncloud" => CloudKind::Nextcloud,
        "webdav" => CloudKind::WebDav,
        "googledrive" => CloudKind::GoogleDrive,
        "onedrive" => CloudKind::OneDrive,
        "dropbox" => CloudKind::Dropbox,
        "s3" => CloudKind::S3,
        "icloud" | "iclouddrive" => CloudKind::ICloudDrive,
        "protondrive" => CloudKind::ProtonDrive,
        "tutadrive" => CloudKind::TutaDrive,
        _ => return None,
    })
}

// ---- Reading a document ----

/// An object's keys without regard to case, taken one by one; what's left
/// at the end is what Picacho doesn't know.
struct Keys {
    path: String,
    entries: Vec<(String, Value)>,
}

impl Keys {
    fn new(path: &str, map: Map<String, Value>) -> Self {
        Self {
            path: path.to_owned(),
            entries: map.into_iter().collect(),
        }
    }
    fn take(&mut self, name: &str) -> Option<Value> {
        let i = self
            .entries
            .iter()
            .position(|(k, _)| k.eq_ignore_ascii_case(name))?;
        Some(self.entries.swap_remove(i).1)
    }
    fn name(&self, key: &str) -> String {
        if self.path.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.path)
        }
    }
    fn finish(self, policy: &mut Policy) {
        for (key, _) in self.entries {
            // A configuration profile's own keys, which macOS may keep
            // beside the managed preferences.
            if self.path.is_empty() && key.to_ascii_lowercase().starts_with("payload") {
                continue;
            }
            // Not repeated into the log and Settings without bound.
            let key: String = key.chars().take(64).collect();
            let key = if self.path.is_empty() {
                key
            } else {
                format!("{}.{key}", self.path)
            };
            policy.problem(Problem::Unknown { key });
        }
    }
}

/// A switch: JSON's, a registry DWORD (0 or 1), or a string saying so.
fn as_bool(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => match n.as_u64() {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        },
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn as_u64(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.as_u64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Text of at most `max` bytes without control characters (but line
/// breaks and tabs where `lines`), trimmed.
fn as_text(v: &Value, max: usize, lines: bool) -> Option<String> {
    let s = v.as_str()?.trim();
    let ok = s.len() <= max
        && s.chars()
            .all(|c| !c.is_control() || (lines && matches!(c, '\n' | '\r' | '\t')));
    ok.then(|| s.to_owned())
}

/// A list: JSON's, a registry list (an object of values named 1, 2, 3…, in
/// that order), or one entry alone. At most `MAX_LIST`.
fn as_list(v: Value) -> Option<Vec<Value>> {
    let list = match v {
        Value::Array(items) => items,
        Value::Object(map) => {
            let mut numbered = map
                .into_iter()
                .map(|(k, v)| k.trim().parse::<u32>().ok().map(|n| (n, v)))
                .collect::<Option<Vec<_>>>()?;
            numbered.sort_by_key(|(n, _)| *n);
            numbered.into_iter().map(|(_, v)| v).collect()
        }
        Value::Null => Vec::new(),
        one => vec![one],
    };
    (list.len() <= MAX_LIST).then_some(list)
}

/// A list of names: a list, each entry of which may itself be names
/// separated by commas, semicolons or spaces (a registry string).
fn as_names(v: Value) -> Option<Vec<String>> {
    let mut names = Vec::new();
    for item in as_list(v)? {
        let text = as_text(&item, MAX_TEXT * 8, true)?;
        names.extend(
            text.split([',', ';', ' ', '\n', '\r', '\t'])
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
        );
    }
    (names.len() <= MAX_LIST).then_some(names)
}

fn object(v: Value) -> Option<Map<String, Value>> {
    match v {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

/// Reads a policy document. Certificates named by path are read with
/// `read_file` (`read_trusted` outside tests).
pub fn parse(document: Value, read_file: &dyn Fn(&Path) -> Result<Vec<u8>, Problem>) -> Policy {
    let mut policy = Policy::default();
    let Some(map) = object(document) else {
        policy.problem(Problem::Invalid {
            key: String::from("(document)"),
        });
        return policy;
    };
    let mut keys = Keys::new("", map);
    macro_rules! invalid {
        ($keys:expr, $key:expr) => {
            policy.problem(Problem::Invalid {
                key: $keys.name($key),
            })
        };
    }
    macro_rules! restricting {
        ($keys:expr, $key:expr) => {
            policy.problem(Problem::Restricting {
                key: $keys.name($key),
            })
        };
    }
    if let Some(v) = keys.take("RequireDatabaseEncryption") {
        match as_bool(&v) {
            Some(on) => policy.require_database_encryption = on,
            None => invalid!(keys, "RequireDatabaseEncryption"),
        }
    }
    if let Some(v) = keys.take("AppLock") {
        match object(v) {
            Some(map) => {
                let mut lock = Keys::new(&keys.name("AppLock"), map);
                if let Some(v) = lock.take("Required") {
                    match as_bool(&v) {
                        Some(on) => policy.app_lock_required = on,
                        None => invalid!(lock, "Required"),
                    }
                }
                if let Some(v) = lock.take("MaxTimeoutMinutes") {
                    match as_u64(&v).filter(|m| *m <= MAX_LOCK_MINUTES) {
                        Some(minutes) => policy.app_lock_max_after = Some(minutes * 60),
                        None => invalid!(lock, "MaxTimeoutMinutes"),
                    }
                }
                lock.finish(&mut policy);
            }
            None => invalid!(keys, "AppLock"),
        }
    }
    if let Some(v) = keys.take("DisableExternalAI") {
        match as_bool(&v) {
            Some(on) => policy.disable_external_ai = on,
            None => invalid!(keys, "DisableExternalAI"),
        }
    }
    // A value that can't be read allows nothing, as for the switches
    // below: whoever wrote it meant to limit where mail goes.
    if let Some(v) = keys.take("ModelServers") {
        match as_text(&v, MAX_TEXT, false).and_then(|t| model_reach(&t)) {
            Some(reach) => policy.model_servers = Some(reach),
            None => {
                policy.model_servers = Some(crate::sync::model_server::Reach::Off);
                policy.problem(Problem::ModelServersOff {
                    key: keys.name("ModelServers"),
                });
            }
        }
    }
    if let Some(v) = keys.take("DisableCloudStorage") {
        match as_bool(&v) {
            Some(on) => policy.disable_cloud_storage = on,
            None => invalid!(keys, "DisableCloudStorage"),
        }
    }
    if let Some(v) = keys.take("AllowedCloudStorage") {
        let kinds = as_names(v).and_then(|names| {
            let mut kinds: Vec<CloudKind> =
                names.iter().map(|n| cloud_kind(n)).collect::<Option<_>>()?;
            kinds.dedup();
            Some(kinds)
        });
        match kinds {
            Some(kinds) => policy.allowed_cloud_storage = Some(kinds),
            None => invalid!(keys, "AllowedCloudStorage"),
        }
    }
    // A switch turning programs off that can't be read turns them off
    // (and is named among the problems): an administrator who wrote it
    // meant to limit them, as with `AllowedAutomationScopes` below.
    if let Some(v) = keys.take("DisableCliAutomation") {
        match as_bool(&v) {
            Some(on) => policy.disable_cli_automation = on,
            None => {
                policy.disable_cli_automation = true;
                restricting!(keys, "DisableCliAutomation");
            }
        }
    }
    if let Some(v) = keys.take("DisableMcp") {
        match as_bool(&v) {
            Some(on) => policy.disable_mcp = on,
            None => {
                policy.disable_mcp = true;
                restricting!(keys, "DisableMcp");
            }
        }
    }
    if let Some(v) = keys.take("DisableDavServer") {
        match as_bool(&v) {
            Some(on) => policy.disable_dav_server = on,
            None => {
                policy.disable_dav_server = true;
                restricting!(keys, "DisableDavServer");
            }
        }
    }
    if let Some(v) = keys.take("DisableSystemBridges") {
        match as_bool(&v) {
            Some(on) => policy.disable_system_bridges = on,
            None => {
                policy.disable_system_bridges = true;
                restricting!(keys, "DisableSystemBridges");
            }
        }
    }
    if let Some(v) = keys.take("AllowedAutomationScopes") {
        // Every name must be a tier. A list with a mistake in it allows
        // only `off` (and is named among the problems): an administrator
        // meant to limit programs, so it doesn't fall back to none.
        let scopes = as_names(v).and_then(|names| {
            let mut scopes: Vec<Scope> = names
                .iter()
                .map(|n| Scope::parse(n))
                .collect::<Option<_>>()?;
            scopes.sort();
            scopes.dedup();
            Some(scopes)
        });
        match scopes {
            Some(scopes) => policy.allowed_automation_scopes = Some(scopes),
            None => {
                policy.allowed_automation_scopes = Some(Vec::new());
                restricting!(keys, "AllowedAutomationScopes");
            }
        }
    }
    if let Some(v) = keys.take("Proxy") {
        match object(v) {
            Some(map) => {
                let mut proxy = Keys::new(&keys.name("Proxy"), map);
                match parse_proxy(&mut proxy) {
                    Ok(managed) => policy.proxy = Some(managed),
                    Err(key) => invalid!(proxy, key),
                }
                proxy.finish(&mut policy);
            }
            None => invalid!(keys, "Proxy"),
        }
    }
    if let Some(v) = keys.take("Certificates") {
        match object(v) {
            Some(map) => {
                let mut certs = Keys::new(&keys.name("Certificates"), map);
                let mut entries: Vec<(Vec<u8>, bool, bool)> = Vec::new();
                let mut names: Vec<String> = Vec::new();
                let mut bytes = 0usize;
                for (key, connections, smime) in [
                    ("Authorities", true, false),
                    ("SMIMEAuthorities", false, true),
                ] {
                    let Some(v) = certs.take(key) else { continue };
                    let Some(list) = as_list(v) else {
                        invalid!(certs, key);
                        continue;
                    };
                    for item in list {
                        // No more than trust keeps, nor more data than a
                        // policy's certificates need.
                        if entries.len() >= crate::sync::trust::MAX_AUTHORITIES
                            || bytes > MAX_CERT_BYTES
                        {
                            invalid!(certs, key);
                            break;
                        }
                        let Some(text) = as_text(&item, MAX_CERT_TEXT, true) else {
                            invalid!(certs, key);
                            continue;
                        };
                        let (name, data) = if text.starts_with("-----BEGIN") {
                            let name = text
                                .lines()
                                .next()
                                .unwrap_or_default()
                                .chars()
                                .take(64)
                                .collect::<String>();
                            (name, Ok(text.clone().into_bytes()))
                        } else {
                            let path = PathBuf::from(&text);
                            let data = if path.is_absolute() {
                                read_file(&path)
                            } else {
                                Err(Problem::Certificate {
                                    entry: text.clone(),
                                    error: t!("applock-policy-path-not-absolute").to_owned(),
                                })
                            };
                            (text.chars().take(MAX_TEXT).collect(), data)
                        };
                        match data {
                            Ok(data) => {
                                bytes += data.len();
                                entries.push((data, connections, smime));
                                names.push(name);
                            }
                            Err(problem) => policy.problem(problem),
                        }
                    }
                }
                let (authorities, refused) = crate::sync::trust::managed_from(&entries);
                for (i, error) in refused {
                    policy.problem(Problem::Certificate {
                        entry: names[i].clone(),
                        error,
                    });
                }
                policy.authorities = authorities;
                certs.finish(&mut policy);
            }
            None => invalid!(keys, "Certificates"),
        }
    }
    if let Some(v) = keys.take("SingleSignOn") {
        match object(v) {
            Some(map) => {
                let mut sso = Keys::new(&keys.name("SingleSignOn"), map);
                match parse_sso(&mut sso) {
                    Ok(found) => policy.sso = Some(found),
                    Err(key) => invalid!(sso, key),
                }
                sso.finish(&mut policy);
            }
            None => invalid!(keys, "SingleSignOn"),
        }
    }
    if let Some(v) = keys.take("SecurityLabels") {
        let (labels, all_read) = parse_security_labels(v);
        policy.security_labels = labels;
        if !all_read {
            invalid!(keys, "SecurityLabels");
        }
    }
    keys.finish(&mut policy);
    policy
}

/// The policy's proxy, or the key that's wrong with it.
fn parse_proxy(keys: &mut Keys) -> Result<crate::sync::proxy::Managed, &'static str> {
    use crate::sync::proxy::{Kind, Mode, Problem as P, Settings};
    let mut settings = Settings::default();
    let mut locked = false;
    // Empty text and port 0 are unset: Group Policy writes its form's
    // empty fields so.
    let text = |keys: &mut Keys, key: &'static str| -> Result<Option<String>, &'static str> {
        Ok(keys
            .take(key)
            .map(|v| as_text(&v, MAX_TEXT, false).ok_or(key))
            .transpose()?
            .filter(|t| !t.is_empty()))
    };
    let port = |keys: &mut Keys, key: &'static str| -> Result<Option<u16>, &'static str> {
        Ok(keys
            .take(key)
            .map(|v| as_u64(&v).and_then(|p| u16::try_from(p).ok()).ok_or(key))
            .transpose()?
            .filter(|p| *p != 0))
    };
    let switch = |keys: &mut Keys, key: &'static str| -> Result<Option<bool>, &'static str> {
        keys.take(key).map(|v| as_bool(&v).ok_or(key)).transpose()
    };
    if let Some(mode) = text(keys, "Mode")? {
        settings.mode = match mode.to_ascii_lowercase().as_str() {
            "system" => Mode::System,
            "direct" | "none" => Mode::Direct,
            "manual" => Mode::Manual,
            "tor" => Mode::Tor,
            "pac" | "autoconfig" => Mode::Pac,
            _ => return Err("Mode"),
        };
    }
    if let Some(kind) = text(keys, "Kind")? {
        settings.kind = match kind.to_ascii_lowercase().as_str() {
            "http" => Kind::Http,
            "socks5" | "socks" => Kind::Socks5,
            _ => return Err("Kind"),
        };
    }
    if let Some(host) = text(keys, "Host")? {
        settings.host = host;
    }
    if let Some(p) = port(keys, "Port")? {
        settings.port = p;
    }
    if let Some(user) = text(keys, "Username")? {
        settings.username = user;
    }
    if let Some(on) = switch(keys, "RemoteDNS")? {
        settings.remote_dns = on;
    }
    if let Some(host) = text(keys, "TorHost")? {
        settings.tor_host = host;
    }
    if let Some(p) = port(keys, "TorPort")? {
        settings.tor_port = p;
    }
    if let Some(url) = text(keys, "PacUrl")? {
        settings.pac_url = url;
    }
    if let Some(v) = keys.take("Bypass") {
        settings.bypass = as_names(v).ok_or("Bypass")?.join(", ");
    }
    if let Some(on) = switch(keys, "Mail")? {
        settings.mail = on;
    }
    if let Some(on) = switch(keys, "Locked")? {
        locked = on;
    }
    let settings = settings.normalized();
    settings.check(None).map_err(|problem| match problem {
        P::Host => "Host",
        P::Port => "Port",
        P::User | P::Password => "Username",
        P::TorHost => "TorHost",
        P::TorPort => "TorPort",
        P::PacUrl => "PacUrl",
        P::Bypass => "Bypass",
    })?;
    Ok(crate::sync::proxy::Managed { settings, locked })
}

/// The policy's single sign-on, or the key that's wrong with it.
fn parse_sso(keys: &mut Keys) -> Result<Sso, &'static str> {
    let issuer = keys
        .take("Issuer")
        .and_then(|v| as_text(&v, MAX_TEXT, false))
        .map(|s| s.trim_end_matches('/').to_owned())
        .filter(|s| {
            url::Url::parse(s).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some())
        })
        .ok_or("Issuer")?;
    let domains = keys
        .take("Domains")
        .and_then(as_names)
        .and_then(|names| {
            names
                .iter()
                .map(|d| {
                    let ascii = idna::domain_to_ascii(d.trim().trim_end_matches('.')).ok()?;
                    crate::sync::mta_sts::is_domain(&ascii).then(|| ascii.to_ascii_lowercase())
                })
                .collect::<Option<Vec<_>>>()
        })
        .filter(|d| !d.is_empty())
        .ok_or("Domains")?;
    let client_id = match keys.take("ClientId") {
        Some(v) => as_text(&v, 256, false).ok_or("ClientId")?,
        None => String::new(),
    };
    let scope = match keys.take("Scope") {
        Some(v) => as_text(&v, 1024, false).ok_or("Scope")?,
        None => String::new(),
    };
    Ok(Sso {
        domains,
        issuer,
        client_id,
        scope,
    })
}

/// The security labels a policy offers, each written as an SIO-Label header
/// is (RFC 7444 §4), so every source can hold one as text: a list, or lines
/// where it has only text. Whether every one could be read.
fn parse_security_labels(v: Value) -> (Vec<crate::manage::security_label::SecurityLabel>, bool) {
    use crate::manage::security_label::{MAX_CONFIGURED, SecurityLabel};
    let Some(list) = as_list(v) else {
        return (Vec::new(), false);
    };
    let mut labels: Vec<SecurityLabel> = Vec::new();
    let mut all_read = true;
    for item in &list {
        let Some(text) = as_text(item, MAX_POLICY_BYTES as usize, true) else {
            all_read = false;
            continue;
        };
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            match SecurityLabel::parse(line.as_bytes()) {
                Some(label) if labels.len() < MAX_CONFIGURED => {
                    if !labels.contains(&label) {
                        labels.push(label);
                    }
                }
                _ => all_read = false,
            }
        }
    }
    (labels, all_read)
}

/// Joins sources, the first setting a key winning (keys compared without
/// regard to case).
pub fn merge(sources: Vec<Value>) -> Value {
    let mut out = Map::new();
    for source in sources {
        let Value::Object(map) = source else { continue };
        for (k, v) in map {
            if !out.keys().any(|have| have.eq_ignore_ascii_case(&k)) {
                out.insert(k, v);
            }
        }
    }
    Value::Object(out)
}

// ---- The registry, as Windows keeps it ----

/// A registry value, as read.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) enum RegValue {
    Number(u64),
    Text(String),
    Texts(Vec<String>),
}

/// A registry key: its values and subkeys, as read (bounded by the reader).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct RegKey {
    pub values: Vec<(String, RegValue)>,
    pub keys: Vec<(String, RegKey)>,
}

/// A registry key as a policy document: values as numbers, strings and
/// lists of strings; subkeys as objects, or as lists where a subkey's values
/// are all named by numbers and it has no subkeys (ADMX lists).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn registry_json(key: &RegKey) -> Value {
    let numbered = !key.values.is_empty()
        && key.keys.is_empty()
        && key
            .values
            .iter()
            .all(|(n, _)| n.trim().parse::<u32>().is_ok());
    let value = |v: &RegValue| match v {
        RegValue::Number(n) => Value::from(*n),
        RegValue::Text(s) => Value::from(s.as_str()),
        RegValue::Texts(list) => Value::from(
            list.iter()
                .filter(|s| !s.is_empty())
                .map(|s| Value::from(s.as_str()))
                .collect::<Vec<_>>(),
        ),
    };
    if numbered {
        let mut items: Vec<(u32, Value)> = key
            .values
            .iter()
            .filter_map(|(n, v)| Some((n.trim().parse().ok()?, value(v))))
            .collect();
        items.sort_by_key(|(n, _)| *n);
        return Value::Array(items.into_iter().map(|(_, v)| v).collect());
    }
    let mut map = Map::new();
    // The key's default value (no name) means nothing here.
    for (name, v) in key.values.iter().filter(|(n, _)| !n.is_empty()) {
        map.insert(name.clone(), value(v));
    }
    // A key Group Policy left empty (a policy turned off) sets nothing.
    for (name, sub) in &key.keys {
        let sub = registry_json(sub);
        if sub.as_object().is_none_or(|m| !m.is_empty()) {
            map.insert(name.clone(), sub);
        }
    }
    Value::Object(map)
}

#[cfg(windows)]
mod registry {
    use super::{MAX_REGISTRY_DEPTH, MAX_REGISTRY_ENTRIES, RegKey, RegValue};
    use windows_registry::{Key, Type};

    /// Where Group Policy writes Picacho's policy, under each hive.
    pub const PATH: &str = r"SOFTWARE\Policies\PinalTech\Picacho";

    fn read(key: &Key, depth: usize) -> RegKey {
        let mut out = RegKey::default();
        if let Ok(values) = key.values() {
            for (name, value) in values.take(MAX_REGISTRY_ENTRIES) {
                let read = match value.ty() {
                    Type::U32 => u32::try_from(value)
                        .ok()
                        .map(|n| RegValue::Number(n.into())),
                    Type::U64 => u64::try_from(value).ok().map(RegValue::Number),
                    Type::String | Type::ExpandString => {
                        String::try_from(value).ok().map(RegValue::Text)
                    }
                    Type::MultiString => Vec::<String>::try_from(value).ok().map(RegValue::Texts),
                    _ => None,
                };
                if let Some(read) = read {
                    out.values.push((name, read));
                }
            }
        }
        if depth < MAX_REGISTRY_DEPTH
            && let Ok(names) = key.keys()
        {
            let names: Vec<String> = names.take(MAX_REGISTRY_ENTRIES).collect();
            for name in names {
                if let Ok(sub) = key.open(&name) {
                    out.keys.push((name, read(&sub, depth + 1)));
                }
            }
        }
        out
    }

    /// The machine's policy, then the person's, where Group Policy wrote
    /// them.
    pub fn sources() -> Vec<(String, RegKey)> {
        [
            (windows_registry::LOCAL_MACHINE, "HKLM"),
            (windows_registry::CURRENT_USER, "HKCU"),
        ]
        .into_iter()
        .filter_map(|(hive, name)| {
            let key = hive.open(PATH).ok()?;
            Some((format!(r"{name}\{PATH}"), read(&key, 0)))
        })
        .collect()
    }
}

// ---- Files ----

/// Whether `meta` is a file only the administrators can change: owned by
/// one of `owners` (root; inside Flatpak, also the overflow user root
/// appears as on the host's read-only files) and writable by no group or
/// other user.
#[cfg(unix)]
fn secure(meta: &crate::sys::fs::Metadata, owners: &[u32]) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.is_file() && owners.contains(&meta.uid()) && meta.mode() & 0o022 == 0
}

/// Who may own a policy file at `path`.
#[cfg(unix)]
fn owners(path: &Path) -> &'static [u32] {
    if path.starts_with("/run/host") {
        &[0, 65534]
    } else {
        &[0]
    }
}

/// A file only the administrators can change (see `secure`), read up to
/// `max` bytes: longer is refused, not cut. Checked on the open file, so it
/// can't be swapped between the check and the reading.
pub(crate) fn read_checked(
    path: &Path,
    max: u64,
    #[cfg_attr(not(unix), allow(unused_variables))] owners: &[u32],
) -> Result<Vec<u8>, Problem> {
    use std::io::Read;
    let shown = path.display().to_string();
    let unreadable = |e: std::io::Error| Problem::Unreadable {
        source: shown.clone(),
        error: e.to_string(),
    };
    let file = crate::sys::fs::File::open(path).map_err(unreadable)?;
    let meta = file.metadata().map_err(unreadable)?;
    #[cfg(unix)]
    if !secure(&meta, owners) {
        return Err(Problem::Insecure { path: shown });
    }
    if !meta.is_file() || meta.len() > max {
        return Err(Problem::Unreadable {
            source: shown,
            error: t!("applock-policy-too-large").to_owned(),
        });
    }
    let mut data = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut data)
        .map_err(unreadable)?;
    if data.len() as u64 > max {
        return Err(Problem::Unreadable {
            source: shown,
            error: t!("applock-policy-too-large").to_owned(),
        });
    }
    Ok(data)
}

/// A file the policy names (a certificate), checked as the policy's own.
fn read_trusted(path: &Path) -> Result<Vec<u8>, Problem> {
    #[cfg(unix)]
    let owners = owners(path);
    #[cfg(not(unix))]
    let owners: &[u32] = &[];
    read_checked(path, crate::sync::trust::MAX_FILE, owners)
}

/// A policy document read from JSON text.
#[cfg_attr(not(unix), allow(dead_code))]
fn json_document(source: &str, data: &[u8]) -> Result<Value, Problem> {
    let value: Value = serde_json::from_slice(data).map_err(|e| Problem::Unreadable {
        source: source.to_owned(),
        error: e.to_string(),
    })?;
    if !value.is_object() {
        return Err(Problem::Unreadable {
            source: source.to_owned(),
            error: t!("applock-policy-not-an-object").to_owned(),
        });
    }
    Ok(value)
}

/// The policy files of Linux and the BSDs, first winning.
#[cfg(all(
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
fn file_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // Inside Flatpak, /etc is the runtime's: the host's is shared here.
    if Path::new("/.flatpak-info").exists() {
        paths.push(PathBuf::from("/run/host/etc/picacho/policy.json"));
    }
    paths.push(PathBuf::from("/etc/picacho/policy.json"));
    if cfg!(target_os = "freebsd") {
        paths.push(PathBuf::from("/usr/local/etc/picacho/policy.json"));
    }
    paths
}

/// The macOS managed preferences' files, the person's first.
#[cfg(target_os = "macos")]
fn file_paths() -> Vec<PathBuf> {
    const DIR: &str = "/Library/Managed Preferences";
    const FILE: &str = "tech.pinal.picacho.plist";
    let mut paths = Vec::new();
    if let Some(user) = user_name() {
        paths.push(Path::new(DIR).join(user).join(FILE));
    }
    paths.push(Path::new(DIR).join(FILE));
    paths
}

/// The signed-in user's name, from the system (not the environment, which
/// the person could set to another's).
#[cfg(target_os = "macos")]
fn user_name() -> Option<String> {
    let mut buffer = vec![0 as libc::c_char; 4096];
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: every pointer is to memory that lives through the call, the
    // buffer's length is given, and `pw_name` is read only when found.
    let name = unsafe {
        let status = libc::getpwuid_r(
            libc::getuid(),
            &mut entry,
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        );
        if status != 0 || found.is_null() || entry.pw_name.is_null() {
            return None;
        }
        std::ffi::CStr::from_ptr(entry.pw_name)
            .to_string_lossy()
            .into_owned()
    };
    // A name, not a path.
    (!name.is_empty() && !name.contains('/') && name != "." && name != "..").then_some(name)
}

/// A managed preferences file as JSON, through `plutil`.
#[cfg(target_os = "macos")]
fn plist_document(path: &Path) -> Result<Value, Problem> {
    let shown = path.display().to_string();
    // Checked (and bounded) first; `plutil` then reads it again.
    read_checked(path, MAX_POLICY_BYTES, &[0])?;
    let out = std::process::Command::new("/usr/bin/plutil")
        .args(["-convert", "json", "-o", "-"])
        .arg(path)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| Problem::Unreadable {
            source: shown.clone(),
            error: e.to_string(),
        })?;
    if !out.status.success() {
        let error: String = String::from_utf8_lossy(&out.stderr)
            .trim()
            .chars()
            .take(300)
            .collect();
        return Err(Problem::Unreadable {
            source: shown,
            error,
        });
    }
    json_document(&shown, &out.stdout)
}

/// Every source this computer has, first winning, with where each is.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(unused_mut))]
fn read_sources(policy: &mut Policy) -> Vec<Value> {
    let mut documents = Vec::new();
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    for path in file_paths() {
        if !path.exists() {
            continue;
        }
        let shown = path.display().to_string();
        match read_checked(&path, MAX_POLICY_BYTES, owners(&path))
            .and_then(|data| json_document(&shown, &data))
        {
            Ok(document) => {
                policy.sources.push(shown);
                documents.push(document);
            }
            Err(problem) => policy.problem(problem),
        }
    }
    #[cfg(target_os = "macos")]
    for path in file_paths() {
        if !path.exists() {
            continue;
        }
        match plist_document(&path) {
            Ok(document) => {
                policy.sources.push(path.display().to_string());
                documents.push(document);
            }
            Err(problem) => policy.problem(problem),
        }
    }
    #[cfg(windows)]
    for (name, key) in registry::sources() {
        policy.sources.push(name);
        documents.push(registry_json(&key));
    }
    #[cfg(target_os = "android")]
    if let Some(json) = ANDROID_MANAGED.get().filter(|j| !j.trim().is_empty()) {
        let shown = t!("applock-policy-android-managed").to_owned();
        match json_document(&shown, json.as_bytes()) {
            Ok(document) => {
                policy.sources.push(shown);
                documents.push(document);
            }
            Err(problem) => policy.problem(problem),
        }
    }
    #[cfg(target_os = "ios")]
    if let Some(json) = IOS_MANAGED.get().filter(|j| !j.trim().is_empty()) {
        let shown = t!("applock-policy-ios-managed").to_owned();
        match json_document(&shown, json.as_bytes()) {
            Ok(document) => {
                policy.sources.push(shown);
                documents.push(document);
            }
            Err(problem) => policy.problem(problem),
        }
    }
    let _ = &policy;
    documents
}

/// The app's managed configuration on iOS, as JSON (empty: none).
#[cfg(target_os = "ios")]
static IOS_MANAGED: OnceLock<String> = OnceLock::new();

/// Hands over the app's managed configuration (iOS), read as a policy
/// source. Before the policy is first read (`picacho_ios_set_managed`);
/// later ones are left out until the next start.
#[cfg(target_os = "ios")]
pub fn set_ios_managed(json: String) {
    if json.len() <= MAX_POLICY_BYTES as usize {
        let _ = IOS_MANAGED.set(json);
    }
}

/// The app's managed configuration on Android, as JSON (empty: none).
#[cfg(target_os = "android")]
static ANDROID_MANAGED: OnceLock<String> = OnceLock::new();

/// Hands over the app's managed configuration (Android), read as a policy
/// source. Before the policy is first read (`Native.attach`); later ones
/// are left out until the next start.
#[cfg(target_os = "android")]
pub fn set_android_managed(json: String) {
    if json.len() <= MAX_POLICY_BYTES as usize {
        let _ = ANDROID_MANAGED.set(json);
    }
}

/// Reads this computer's policy.
fn load() -> Policy {
    // Tests never read the computer's: each sets its own (`testing`).
    if cfg!(test) {
        return Policy::default();
    }
    let mut found = Policy::default();
    let documents = read_sources(&mut found);
    let mut policy = if documents.is_empty() {
        Policy::default()
    } else {
        parse(merge(documents), &read_trusted)
    };
    policy.sources = found.sources;
    let mut problems = found.problems;
    problems.append(&mut policy.problems);
    problems.truncate(MAX_PROBLEMS);
    policy.problems = problems;
    if !policy.sources.is_empty() {
        eprintln!(
            "Picacho: the organization's policy is read from {}",
            policy.sources.join(", ")
        );
    }
    for problem in &policy.problems {
        eprintln!("Picacho: policy: {}", problem.message());
    }
    policy
}

static POLICY: OnceLock<Arc<Policy>> = OnceLock::new();

/// The policy in effect in this process, read once.
pub fn current() -> Arc<Policy> {
    #[cfg(test)]
    if let Some(policy) = testing::get() {
        return policy;
    }
    POLICY.get_or_init(|| Arc::new(load())).clone()
}

/// Puts the policy in effect for this process's connections: the proxy it
/// sets and the authorities it trusts. Once per process; every process that
/// opens a store does (`Store::open`), before loading the profile's proxy
/// and certificates.
pub fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if cfg!(test) {
            return;
        }
        let policy = current();
        // Checked as it was read: set as is.
        let _ = crate::sync::proxy::set_managed(policy.proxy.clone());
        if !policy.authorities.is_empty() {
            crate::sync::trust::set_managed_authorities(policy.authorities.clone());
        }
    });
}

/// Tests' own policies, for the thread they run on (the window's tests run
/// their background work there too): the process's is never read.
#[cfg(test)]
pub mod testing {
    use super::Policy;
    use std::cell::RefCell;
    use std::sync::Arc;

    thread_local! {
        static POLICY: RefCell<Option<Arc<Policy>>> = const { RefCell::new(None) };
    }

    pub(super) fn get() -> Option<Arc<Policy>> {
        POLICY.with(|p| p.borrow().clone())
    }

    /// In effect on this thread until dropped.
    pub struct Guard(());
    impl Drop for Guard {
        fn drop(&mut self) {
            POLICY.with(|p| *p.borrow_mut() = None);
        }
    }

    pub fn set(policy: Policy) -> Guard {
        POLICY.with(|p| *p.borrow_mut() = Some(Arc::new(policy)));
        Guard(())
    }
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
