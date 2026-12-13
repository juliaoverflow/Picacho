//! Plugins: WebAssembly modules that add to the window, on every system
//! Picacho runs on (phones too), with no program of their own to install.
//!
//! A plugin is a folder in the data directory's `plugins/` named by its
//! id, holding `plugin.json` (`manifest`) and `plugin.wasm`; or a `.zip`
//! of the two, installed from Settings → Plugins (`install_package`). It
//! fills slots Picacho draws itself (`ui`): a tab of the reader's side
//! panel (a CRM's card, an issue tracker's status and a form to file one,
//! an order's status), short badges on messages' rows, and buttons in the
//! composer's toolbar; and rules can hand it a message (`RuleSlot`).
//!
//! Each runs only once allowed on this device, as it is: allowing keeps a
//! digest of its id, slots, permissions and module (`Plugin::digest`), so
//! an updated plugin, or one asking for more, asks again. Each permission
//! and host is then on or off on its own (`Grant::choices`): those its
//! manifest requires start on, optional ones off until the person turns
//! them on or grants what a press asks for (`Response::ask`). The person
//! may keep it to some accounts (`Grant::accounts`). Grants, settings and
//! what a plugin keeps are this device's: never shared by Settings Sync
//! nor put in backups.
//!
//! What confines it (`host`): it's interpreted, in a store of its own per
//! event, with no system interface; it's handed only what's granted
//! (`Access`: the envelope always, the message's text, the draft); what it
//! answers is checked against it before anything is done, and its message
//! changes only follow a press in its panel (`Event::Action`) or a rule
//! the person made (`Event::Rule`). Its web requests go only to the hosts
//! granted, over HTTPS, never to this computer's network
//! (`sync::plugin_http`). Its memory, work, requests, storage and answers
//! are bounded.
pub mod host;
pub mod manifest;
pub mod ui;

use anyhow::{Context as _, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::manage::{
    backend::Backend,
    model::{Account, Mail},
    rule_effects::extensions::{self, AccountInfo, MessageInfo, ReplyAction},
    store::Store,
};
pub use manifest::{Ask, ComposerButton, Permission, Plugin};

/// The data directory's folder holding plugins, one folder each.
pub const DIR: &str = "plugins";
pub const MANIFEST: &str = "plugin.json";
pub const MODULE: &str = "plugin.wasm";
/// The manifest format and plugin interface this Picacho speaks, and the
/// only `manifest_version` it takes.
pub const MANIFEST_VERSION: u32 = 1;
pub const MAX_ID: usize = 48;
/// The largest module run.
pub const MAX_MODULE: u64 = 16 << 20;
/// The largest package installed.
const MAX_PACKAGE: u64 = 24 << 20;
const MAX_PLUGINS: usize = 32;
/// What's allowed on this device (`Grant`s by id).
pub const GRANTS_PREFERENCE: &str = "plugins_allowed";
/// A plugin's settings (`settings_key`) and what it keeps (`storage_key`).
pub const SETTINGS_PREFIX: &str = "plugin_settings:";
pub const STORAGE_PREFIX: &str = "plugin_storage:";
/// The most messages one badges event asks about.
pub const BADGE_BATCH: usize = 40;
/// The most text a plugin is handed of a message or draft.
const MAX_TEXT: usize = 256 << 10;
/// Work allowed for an event the person waits on, and for badges.
const FUEL: u64 = 2_000_000_000;
const BADGE_FUEL: u64 = 400_000_000;
/// How long an event may take, web requests included.
const DEADLINE: Duration = Duration::from_secs(45);
const MAX_COMPOSE_TEXT: usize = 64 << 10;
const MAX_NOTICE: usize = 200;

/// Whether the organization's policy turned plugins off (`DisablePlugins`).
pub fn turned_off() -> bool {
    crate::manage::policy::current().disable_plugins
}

pub fn dir_in(data: &Path) -> PathBuf {
    data.join(DIR)
}

pub fn dir_for(store: &Store) -> PathBuf {
    dir_in(&store.path)
}

fn real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// The plugins installed in `root`, by name, and the folders that
/// couldn't be read with why. Hidden folders and links are passed over.
pub fn installed(root: &Path) -> (Vec<Plugin>, Vec<(String, String)>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return (found, problems);
    };
    let mut ids: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .take(MAX_PLUGINS * 4)
        .collect();
    ids.sort();
    for id in ids {
        if found.len() + problems.len() >= MAX_PLUGINS {
            break;
        }
        match find(root, &id) {
            Ok(p) => found.push(p),
            Err(e) => problems.push((id, format!("{e:#}"))),
        }
    }
    found.sort_by(|a: &Plugin, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    (found, problems)
}

/// The plugin `id` installed in `root`, checked.
pub fn find(root: &Path, id: &str) -> Result<Plugin> {
    ensure!(manifest::check_id(id), "{id}: not a plugin's id");
    let dir = root.join(id);
    ensure!(
        real_dir(root) && real_dir(&dir),
        t!("plugins-not-installed", id = id)
    );
    manifest::read_dir(&dir)
}

/// The plugin `id` and its module, read once: what's checked is what runs.
fn load(root: &Path, id: &str) -> Result<(Plugin, Vec<u8>)> {
    use sha2::Digest as _;
    let plugin = find(root, id)?;
    let wasm = manifest::read_file(&plugin.module_path(), MAX_MODULE)?;
    let digest = manifest::hex(&sha2::Sha256::digest(&wasm));
    ensure!(
        digest == plugin.module_digest,
        t!("plugins-changed-while-read", name = plugin.name.clone())
    );
    Ok((plugin, wasm))
}

/// A plugin allowed on this device, or once allowed: its accounts and
/// choices are kept while it isn't (`revoke`), for when it is again.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    /// `Plugin::digest` as allowed; empty while it isn't.
    pub digest: String,
    /// The accounts whose mail it's given; every account's when `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accounts: Option<BTreeSet<String>>,
    /// Permissions and hosts the person turned on or off (`Ask::key`);
    /// the rest are as the manifest says: required on, optional off.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, bool>,
}

impl Grant {
    pub fn covers(&self, account: &str) -> bool {
        self.accounts.as_ref().is_none_or(|a| a.contains(account))
    }
    /// Whether `ask`, which `p` asks for, is granted.
    pub fn allows(&self, p: &Plugin, ask: &Ask) -> bool {
        match p.declares(ask) {
            Some(optional) => self.choices.get(&ask.key()).copied().unwrap_or(!optional),
            None => false,
        }
    }
    /// What `p` may do and reach with this grant.
    pub fn access(&self, p: &Plugin) -> Access {
        let mut access = Access::default();
        for (ask, _) in p.asks() {
            if !self.allows(p, &ask) {
                continue;
            }
            match ask {
                Ask::Permission(permission) => {
                    access.permissions.insert(permission);
                }
                Ask::Host(host) => access.hosts.push(host),
            }
        }
        access
    }
}

/// What a plugin may do and reach now: the permissions and hosts granted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
    pub permissions: BTreeSet<Permission>,
    pub hosts: Vec<String>,
}

impl Access {
    pub fn has(&self, p: Permission) -> bool {
        self.permissions.contains(&p)
    }
    /// Whether an answer may do `action` to a message.
    pub fn may(&self, action: &ReplyAction) -> bool {
        self.has(Permission::for_action(action))
    }
    /// Its keys (`Ask::key`), as a request names them.
    fn keys(&self) -> Vec<String> {
        self.permissions
            .iter()
            .map(|p| p.name().to_owned())
            .chain(self.hosts.iter().map(|h| format!("host:{h}")))
            .collect()
    }
}

pub fn grants(store: &Store) -> BTreeMap<String, Grant> {
    store
        .preference(GRANTS_PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_grants(store: &Store, grants: &BTreeMap<String, Grant>) -> Result<()> {
    store.set_preference(GRANTS_PREFERENCE, &serde_json::to_string(grants)?)
}

/// `p`'s grant, while it's allowed as it is now.
pub fn grant_for(store: &Store, p: &Plugin) -> Option<Grant> {
    grants(store)
        .remove(&p.id)
        .filter(|g| g.digest == p.digest())
}

/// Allows `p` as it is now, keeping the accounts it was kept to and the
/// choices made of what it still asks for.
pub fn allow(store: &Store, p: &Plugin) -> Result<()> {
    let mut all = grants(store);
    let mut grant = all.remove(&p.id).unwrap_or_default();
    let declared: BTreeSet<String> = p.asks().iter().map(|(a, _)| a.key()).collect();
    grant.choices.retain(|key, _| declared.contains(key));
    grant.digest = p.digest();
    all.insert(p.id.clone(), grant);
    save_grants(store, &all)
}

/// Stops allowing the plugin `id`, keeping its accounts and choices.
pub fn revoke(store: &Store, id: &str) -> Result<()> {
    let mut all = grants(store);
    if let Some(g) = all.get_mut(id) {
        g.digest.clear();
        save_grants(store, &all)?;
    }
    Ok(())
}

/// Turns `ask` on or off for `p`, while `p` is allowed as it is now and
/// asks for it.
pub fn set_choice(store: &Store, p: &Plugin, ask: &Ask, on: bool) -> Result<()> {
    let mut all = grants(store);
    let Some(g) = all.get_mut(&p.id).filter(|g| g.digest == p.digest()) else {
        anyhow::bail!(t!("plugins-not-allowed", name = p.name.clone()));
    };
    let Some(optional) = p.declares(ask) else {
        return Ok(());
    };
    // As the manifest says: no choice kept.
    if on == !optional {
        g.choices.remove(&ask.key());
    } else {
        g.choices.insert(ask.key(), on);
    }
    save_grants(store, &all)
}

/// Whether the plugin `id` is installed, allowed and not turned off by
/// policy: what a rule needs before it's claimed (`rule_effects`).
pub fn ready(store: &Store, id: &str) -> Result<Plugin> {
    ensure!(!turned_off(), t!("plugins-turned-off"));
    let p = find(&dir_for(store), id)?;
    ensure!(
        grant_for(store, &p).is_some(),
        t!("plugins-not-allowed", name = p.name.clone())
    );
    Ok(p)
}

/// Keeps the plugin `id` to `accounts` (every account's mail for `None`).
pub fn set_accounts(store: &Store, id: &str, accounts: Option<BTreeSet<String>>) -> Result<()> {
    let mut all = grants(store);
    if let Some(g) = all.get_mut(id) {
        g.accounts = accounts;
        save_grants(store, &all)?;
    }
    Ok(())
}

/// A plugin's settings as kept: the values of those that aren't secret,
/// and which secrets are in the keychain.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingValues {
    #[serde(default)]
    pub values: BTreeMap<String, String>,
    #[serde(default)]
    pub secrets: BTreeSet<String>,
}

fn settings_key(id: &str) -> String {
    format!("{SETTINGS_PREFIX}{id}")
}

fn storage_key(id: &str) -> String {
    format!("{STORAGE_PREFIX}{id}")
}

fn secret_id(id: &str, key: &str) -> String {
    format!("plugin:{id}:{key}")
}

pub fn settings(store: &Store, id: &str) -> SettingValues {
    store
        .preference(&settings_key(id))
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Saves `p`'s setting `key`: a secret in the keychain, the rest with the
/// settings; `None` or empty clears it.
pub fn save_setting(store: &Store, p: &Plugin, key: &str, value: Option<&str>) -> Result<()> {
    let setting = p
        .settings
        .iter()
        .find(|s| s.key == key)
        .ok_or_else(|| anyhow!("{key}"))?;
    let value = value.map(str::trim).filter(|v| !v.is_empty());
    ensure!(
        value.is_none_or(|v| v.len() <= 4096),
        t!("plugins-setting-too-long")
    );
    let mut kept = settings(store, &p.id);
    if setting.secret {
        let name = secret_id(&p.id, key);
        match value {
            Some(v) => {
                crate::manage::store::write_secret_text(&name, v)?;
                kept.secrets.insert(key.to_owned());
            }
            None => {
                crate::manage::store::delete_secret(&name)?;
                kept.secrets.remove(key);
            }
        }
    } else {
        match value {
            Some(v) => kept.values.insert(key.to_owned(), v.to_owned()),
            None => kept.values.remove(key),
        };
    }
    store.set_preference(&settings_key(&p.id), &serde_json::to_string(&kept)?)
}

fn storage(store: &Store, id: &str) -> BTreeMap<String, String> {
    store
        .preference(&storage_key(id))
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Removes the plugin `id`: its folder, grant, settings (secrets too) and
/// what it kept.
pub fn remove(store: &Store, id: &str) -> Result<()> {
    ensure!(manifest::check_id(id), "{id}");
    let kept = settings(store, id);
    for key in &kept.secrets {
        let _ = crate::manage::store::delete_secret(&secret_id(id, key));
    }
    let _ = store.remove_preference(&settings_key(id));
    let _ = store.remove_preference(&storage_key(id));
    let mut all = grants(store);
    if all.remove(id).is_some() {
        save_grants(store, &all)?;
    }
    let dir = dir_for(store).join(id);
    if real_dir(&dir) {
        std::fs::remove_dir_all(&dir)?;
    }
    host::forget_compiled();
    Ok(())
}

/// Installs the plugin packaged at `path` (a `.zip` with `plugin.json`
/// and `plugin.wasm`, at its top or in one folder), replacing one with its
/// id; nothing else in the package is kept. It isn't allowed yet.
pub fn install_package(store: &Store, path: &Path) -> Result<Plugin> {
    ensure!(!turned_off(), t!("plugins-turned-off"));
    let meta = std::fs::metadata(path)?;
    ensure!(meta.len() <= MAX_PACKAGE, t!("plugins-package-too-large"));
    let file = std::fs::File::open(path)?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(file)).context(t!("plugins-not-a-package"))?;
    let mut manifest_text = None;
    let mut module = None;
    for i in 0..archive.len().min(256) {
        let mut entry = archive.by_index(i)?;
        if !entry.is_file() {
            continue;
        }
        let Ok(name) = entry.name().map(|n| n.into_owned()) else {
            continue;
        };
        let parts: Vec<&str> = name.split('/').filter(|p| !p.is_empty()).collect();
        let (wanted, max) = match parts.as_slice() {
            [MANIFEST] | [_, MANIFEST] => (&mut manifest_text, 64 << 10),
            [MODULE] | [_, MODULE] => (&mut module, MAX_MODULE),
            _ => continue,
        };
        ensure!(wanted.is_none(), t!("plugins-not-a-package"));
        let mut bytes = Vec::new();
        (&mut entry).take(max + 1).read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= max, t!("plugins-package-too-large"));
        *wanted = Some(bytes);
    }
    let (Some(manifest_text), Some(module)) = (manifest_text, module) else {
        anyhow::bail!(t!("plugins-not-a-package"));
    };
    use sha2::Digest as _;
    let root = dir_for(store);
    let digest = manifest::hex(&sha2::Sha256::digest(&module));
    let parsed = manifest::parse(&manifest_text, &root, digest.clone())
        .map_err(|e| anyhow!(t!("plugins-bad-manifest", why = format!("{e:#}"))))?;
    // Valid WebAssembly, shaped as a plugin: checked before it's kept.
    host::compile(&digest, &module)
        .map_err(|e| anyhow!(t!("plugins-bad-module", why = e.to_string())))?;
    if !real_dir(&root) {
        crate::manage::paths::create_private(&root)?;
    }
    let staging = root.join(format!(".installing-{}", parsed.id));
    if real_dir(&staging) {
        std::fs::remove_dir_all(&staging)?;
    }
    crate::manage::paths::create_private(&staging)?;
    std::fs::write(staging.join(MANIFEST), &manifest_text)?;
    std::fs::write(staging.join(MODULE), &module)?;
    let target = root.join(&parsed.id);
    if real_dir(&target) {
        std::fs::remove_dir_all(&target)?;
    } else if std::fs::symlink_metadata(&target).is_ok() {
        std::fs::remove_file(&target)?;
    }
    std::fs::rename(&staging, &target)?;
    find(&root, &parsed.id)
}

/// A draft as a plugin is told it, with `draft.read`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct DraftInfo {
    pub from: String,
    pub to: String,
    pub cc: String,
    pub subject: String,
    /// Its text, without formatting.
    pub text: String,
}

/// What a plugin is asked.
pub enum Event {
    /// Draw the side panel for a message; `text`, where the reader has it
    /// (else it's read when the plugin may have it).
    Panel {
        account: Account,
        mail: Mail,
        text: Option<String>,
    },
    /// A button of its panel was pressed, with the panel's inputs.
    Action {
        account: Account,
        mail: Mail,
        text: Option<String>,
        action: String,
        values: BTreeMap<String, String>,
    },
    /// Badges for these messages' rows.
    Badges { mail: Vec<(Account, Mail)> },
    /// A composer button was pressed; the draft is sent from `account`.
    Compose {
        account: Account,
        button: String,
        draft: DraftInfo,
    },
    /// A rule hands it a message, to do its rule `action` with. `sent`:
    /// just sent, `text` its text where the caller has it.
    Rule {
        account: Account,
        mail: Mail,
        action: String,
        sent: bool,
        text: Option<String>,
    },
}

impl Event {
    fn name(&self) -> &'static str {
        match self {
            Self::Panel { .. } => "panel",
            Self::Action { .. } => "action",
            Self::Badges { .. } => "badges",
            Self::Compose { .. } => "compose",
            Self::Rule { .. } => "rule",
        }
    }
}

#[derive(Serialize)]
struct Listed {
    account: AccountInfo,
    message: MessageInfo,
}

#[derive(Serialize)]
struct Request {
    manifest_version: u32,
    event: &'static str,
    language: &'static str,
    now: i64,
    /// What's granted now (`Ask::key`s), so the plugin needn't guess.
    granted: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    account: Option<AccountInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<MessageInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    messages: Option<Vec<Listed>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    values: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    button: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    draft: Option<DraftInfo>,
    /// For `rule`: `incoming` or `sent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<&'static str>,
}

/// A change to the draft being written, from a composer button.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ComposeEdit {
    /// Writes `text` where the caret is.
    Insert {
        text: String,
    },
    SetSubject {
        subject: String,
    },
    AddTo {
        address: String,
    },
    AddCc {
        address: String,
    },
}

impl ComposeEdit {
    fn checked(self) -> Option<Self> {
        let line = |s: &str, max: usize| {
            let s = s.trim();
            (s.len() <= max && !s.chars().any(char::is_control)).then(|| s.to_owned())
        };
        let address = |s: &str| line(s, 320).filter(|a| a.contains('@') && !a.contains(','));
        Some(match self {
            Self::Insert { text } => {
                if text.is_empty() || text.len() > MAX_COMPOSE_TEXT {
                    return None;
                }
                Self::Insert {
                    text: text
                        .chars()
                        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
                        .collect(),
                }
            }
            Self::SetSubject { subject } => Self::SetSubject {
                subject: line(&subject, 998)?,
            },
            Self::AddTo { address: a } => Self::AddTo {
                address: address(&a)?,
            },
            Self::AddCc { address: a } => Self::AddCc {
                address: address(&a)?,
            },
        })
    }
}

/// What a plugin answered, checked against what it may do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Response {
    pub panel: Option<ui::Panel>,
    /// Badges by message id.
    pub badges: BTreeMap<String, Vec<ui::Badge>>,
    /// Changes to the message, after a press in its panel or by a rule.
    pub actions: Vec<ReplyAction>,
    pub compose: Vec<ComposeEdit>,
    /// What was left out as not allowed or not understood.
    pub refused: usize,
    /// One line to show as a notice.
    pub notice: Option<String>,
    /// A web page to open, after a press.
    pub open: Option<String>,
    /// Optional permissions and hosts it asks the person for, after a
    /// press: those it declares and doesn't have.
    pub ask: Vec<Ask>,
    /// It was handed the message's text (not set by the plugin).
    pub had_text: bool,
}

#[derive(Deserialize)]
struct ResponseFile {
    #[serde(default)]
    panel: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    badges: Option<BTreeMap<String, serde_json::Value>>,
    #[serde(default)]
    actions: Vec<serde_json::Value>,
    #[serde(default)]
    compose: Vec<serde_json::Value>,
    #[serde(default)]
    notice: Option<String>,
    #[serde(default)]
    open: Option<String>,
    #[serde(default)]
    ask: Option<AskFile>,
}

#[derive(Deserialize)]
struct AskFile {
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    hosts: Vec<String>,
}

/// `output` as `p`, with `access`, may have answered `event` (its name),
/// with badges only for `asked`.
pub fn parse_response(
    p: &Plugin,
    access: &Access,
    event: &str,
    asked: &BTreeSet<String>,
    output: &[u8],
) -> Result<Response> {
    let bad = || anyhow!(t!("plugins-bad-answer", name = p.name.clone()));
    if output.iter().all(u8::is_ascii_whitespace) {
        return Ok(Response::default());
    }
    let file: ResponseFile = serde_json::from_slice(output).map_err(|_| bad())?;
    let pressed = matches!(event, "action" | "compose");
    let mut response = Response::default();
    if let Some(nodes) = file.panel {
        if p.panel.is_some() && matches!(event, "panel" | "action") {
            let panel = ui::panel(nodes);
            response.refused += panel.dropped;
            response.panel = Some(panel);
        } else {
            response.refused += 1;
        }
    }
    if let Some(badges) = file.badges {
        for (id, list) in badges {
            if p.badges && event == "badges" && asked.contains(&id) {
                response.badges.insert(id, ui::badges(list));
            } else {
                response.refused += 1;
            }
        }
    }
    for value in file.actions.into_iter().take(32) {
        let action = matches!(event, "action" | "rule")
            .then(|| serde_json::from_value::<ReplyAction>(value).ok())
            .flatten()
            .and_then(ReplyAction::checked)
            .filter(|a| access.may(a));
        match action {
            Some(a) if !response.actions.contains(&a) => response.actions.push(a),
            Some(_) => {}
            None => response.refused += 1,
        }
    }
    for value in file.compose.into_iter().take(16) {
        let edit = (event == "compose" && access.has(Permission::DraftWrite))
            .then(|| serde_json::from_value::<ComposeEdit>(value).ok())
            .flatten()
            .and_then(ComposeEdit::checked);
        match edit {
            Some(e) => response.compose.push(e),
            None => response.refused += 1,
        }
    }
    response.notice = file
        .notice
        .map(|n| manifest::one_line(&n, MAX_NOTICE))
        .filter(|n| !n.is_empty());
    if let Some(url) = file.open {
        if pressed && ui::openable(url.trim()) {
            response.open = Some(url.trim().to_owned());
        } else {
            response.refused += 1;
        }
    }
    if let Some(ask) = file.ask {
        let wanted = ask
            .permissions
            .iter()
            .map(|n| Permission::named(n).map(Ask::Permission))
            .chain(ask.hosts.iter().map(|h| Some(Ask::Host(h.clone()))))
            .take(32);
        for want in wanted {
            // Only after a press, and only what it declares optional and
            // doesn't have: what it requires is asked when it's allowed.
            let taken = want.filter(|w| {
                pressed
                    && p.declares(w) == Some(true)
                    && match w {
                        Ask::Permission(permission) => !access.has(*permission),
                        Ask::Host(host) => !access.hosts.contains(host),
                    }
            });
            match taken {
                Some(w) if !response.ask.contains(&w) => response.ask.push(w),
                Some(_) => {}
                None => response.refused += 1,
            }
        }
    }
    Ok(response)
}

fn bounded(mut s: String, max: usize) -> String {
    if s.len() > max {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    s
}

fn account_info(a: &Account) -> AccountInfo {
    AccountInfo {
        id: a.id.clone(),
        email: a.email.clone(),
    }
}

/// Asks the plugin `id` about `event`, as it's allowed on this device.
pub fn run(backend: &Backend, id: &str, event: Event) -> Result<Response> {
    ensure!(!turned_off(), t!("plugins-turned-off"));
    let store = &backend.store;
    let (plugin, wasm) = load(&dir_for(store), id)?;
    let grant = grant_for(store, &plugin)
        .ok_or_else(|| anyhow!(t!("plugins-not-allowed", name = plugin.name.clone())))?;
    let access = grant.access(&plugin);
    let not_covered = || anyhow!(t!("plugins-not-for-account", name = plugin.name.clone()));
    let unasked = || anyhow!(t!("plugins-bad-answer", name = plugin.name.clone()));
    let name = event.name();
    let mut asked = BTreeSet::new();
    let mut request = Request {
        manifest_version: MANIFEST_VERSION,
        event: name,
        language: crate::i18n::language(),
        now: chrono::Utc::now().timestamp(),
        granted: access.keys(),
        account: None,
        message: None,
        text: None,
        messages: None,
        action: None,
        values: None,
        button: None,
        draft: None,
        direction: None,
    };
    ensure!(
        plugin.panel.is_some() || !matches!(event, Event::Panel { .. } | Event::Action { .. }),
        unasked()
    );
    let fuel = match event {
        Event::Panel {
            account,
            mail,
            text,
        } => {
            ensure!(grant.covers(&account.id), not_covered());
            fill_message(backend, &access, &mut request, &account, &mail, text);
            FUEL
        }
        Event::Action {
            account,
            mail,
            text,
            action,
            values,
        } => {
            ensure!(grant.covers(&account.id), not_covered());
            fill_message(backend, &access, &mut request, &account, &mail, text);
            request.action = Some(action);
            request.values = Some(values);
            FUEL
        }
        Event::Rule {
            account,
            mail,
            action,
            sent,
            text,
        } => {
            ensure!(grant.covers(&account.id), not_covered());
            ensure!(plugin.rules.iter().any(|r| r.id == action), unasked());
            fill_message(backend, &access, &mut request, &account, &mail, text);
            request.action = Some(action);
            request.direction = Some(if sent { "sent" } else { "incoming" });
            FUEL
        }
        Event::Badges { mail } => {
            ensure!(plugin.badges, unasked());
            let listed: Vec<Listed> = mail
                .iter()
                .filter(|(a, _)| grant.covers(&a.id))
                .take(BADGE_BATCH)
                .map(|(a, m)| {
                    asked.insert(m.id.clone());
                    Listed {
                        account: account_info(a),
                        message: extensions::envelope(m),
                    }
                })
                .collect();
            if listed.is_empty() {
                return Ok(Response::default());
            }
            request.messages = Some(listed);
            BADGE_FUEL
        }
        Event::Compose {
            account,
            button,
            draft,
        } => {
            ensure!(grant.covers(&account.id), not_covered());
            ensure!(plugin.composer.iter().any(|b| b.id == button), unasked());
            request.button = Some(button);
            if access.has(Permission::DraftRead) {
                request.account = Some(account_info(&account));
                request.draft = Some(DraftInfo {
                    text: bounded(draft.text, MAX_TEXT),
                    ..draft
                });
            }
            FUEL
        }
    };
    let had_text = request.text.is_some();
    let input = serde_json::to_vec(&request)?;
    drop(request);
    let module = host::compile(&plugin.module_digest, &wasm)
        .map_err(|e| anyhow!(t!("plugins-bad-module", why = e.to_string())))?;
    drop(wasm);
    let mut state =
        host::HostState::new(&plugin.id, access.hosts.clone(), Instant::now() + DEADLINE);
    let kept = settings(store, &plugin.id);
    state.storage = storage(store, &plugin.id);
    state.settings = kept.values;
    state.secret_keys = plugin
        .settings
        .iter()
        .filter(|s| s.secret && kept.secrets.contains(&s.key))
        .map(|s| s.key.clone())
        .collect();
    let owner = plugin.id.clone();
    state.secrets = Box::new(move |key| {
        crate::manage::store::read_secret_text(&secret_id(&owner, key))
            .ok()
            .flatten()
    });
    state.send = Box::new(crate::sync::plugin_http::send);
    let (output, state) = host::run(&module, state, &input, fuel).map_err(|e| match e {
        host::Stopped::TooMuchWork => {
            anyhow!(t!("plugins-too-much-work", name = plugin.name.clone()))
        }
        host::Stopped::Invalid(why) => anyhow!(t!("plugins-bad-module", why = why)),
        host::Stopped::Failed(why) => {
            eprintln!("Picacho: plugin {}: {why}", plugin.id);
            anyhow!(t!("plugins-failed", name = plugin.name.clone()))
        }
    })?;
    if state.storage_changed {
        store.set_preference(
            &storage_key(&plugin.id),
            &serde_json::to_string(&state.storage)?,
        )?;
    }
    let mut response = parse_response(&plugin, &access, name, &asked, &output)?;
    response.had_text = had_text;
    Ok(response)
}

fn fill_message(
    backend: &Backend,
    access: &Access,
    request: &mut Request,
    account: &Account,
    mail: &Mail,
    text: Option<String>,
) {
    request.account = Some(account_info(account));
    request.message = Some(extensions::envelope(mail));
    if access.has(Permission::MessageText) {
        request.text = text
            .or_else(|| extensions::text_of(backend, account, mail))
            .map(|t| bounded(t, MAX_TEXT));
    }
}

/// Does what `actions` ask to `m`: the server's changes, then the notes.
/// Every step is tried; the first failure is returned.
pub fn apply(backend: &Backend, a: &Account, m: &Mail, actions: &[ReplyAction]) -> Result<()> {
    let one = std::slice::from_ref(m);
    let mut first: Option<anyhow::Error> = None;
    for change in actions.iter().filter_map(ReplyAction::change) {
        if let Err(e) = backend.change_many(a, one, change) {
            first.get_or_insert(e);
        }
    }
    let notes: Vec<String> = actions
        .iter()
        .filter_map(|a| match a {
            ReplyAction::Note { text } => Some(text.clone()),
            _ => None,
        })
        .collect();
    if let Err(e) = extensions::add_notes(backend, a, m, &notes) {
        first.get_or_insert(e);
    }
    first.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests;
