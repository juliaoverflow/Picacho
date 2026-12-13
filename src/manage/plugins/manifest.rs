//! `plugin.json`, read strictly: unknown fields refused, every list and
//! text bounded. `manifest_version` names the format and the interface the
//! module speaks; `permissions` and `host_permissions` are asked for when
//! the plugin is allowed, `optional_permissions` and
//! `optional_host_permissions` only when the person turns them on (or a
//! press asks, `Response::ask`).
use anyhow::{Result, anyhow, bail, ensure};
use serde::{Deserialize, Serialize};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use super::{MANIFEST, MANIFEST_VERSION, MAX_ID, MAX_MODULE, MODULE};
use crate::manage::rule_effects::extensions;

const MAX_MANIFEST: u64 = 64 << 10;
const MAX_NAME: usize = 60;
const MAX_DESCRIPTION: usize = 600;
const MAX_VERSION: usize = 32;
const MAX_LABEL: usize = 40;
const MAX_HOSTS: usize = 16;
const MAX_SETTINGS: usize = 12;
const MAX_BUTTONS: usize = 4;
const MAX_RULES: usize = 4;

/// What a plugin may be allowed beyond a message's envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Permission {
    /// The open message's readable text (and a rule's message's).
    #[serde(rename = "message.text")]
    MessageText,
    #[serde(rename = "message.mark")]
    MessageMark,
    #[serde(rename = "message.star")]
    MessageStar,
    #[serde(rename = "message.label")]
    MessageLabel,
    #[serde(rename = "message.note")]
    MessageNote,
    /// What's written in a composer when one of its buttons is pressed.
    #[serde(rename = "draft.read")]
    DraftRead,
    /// Write into the message being composed.
    #[serde(rename = "draft.write")]
    DraftWrite,
}

impl Permission {
    pub const ALL: [Self; 7] = [
        Self::MessageText,
        Self::MessageMark,
        Self::MessageStar,
        Self::MessageLabel,
        Self::MessageNote,
        Self::DraftRead,
        Self::DraftWrite,
    ];
    /// Its name in `plugin.json` and in requests.
    pub fn name(self) -> &'static str {
        match self {
            Self::MessageText => "message.text",
            Self::MessageMark => "message.mark",
            Self::MessageStar => "message.star",
            Self::MessageLabel => "message.label",
            Self::MessageNote => "message.note",
            Self::DraftRead => "draft.read",
            Self::DraftWrite => "draft.write",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
    /// The permission a change to a message needs.
    pub fn for_action(action: &extensions::ReplyAction) -> Self {
        match action.needs() {
            extensions::Write::Mark => Self::MessageMark,
            extensions::Write::Star => Self::MessageStar,
            extensions::Write::Label => Self::MessageLabel,
            extensions::Write::Note => Self::MessageNote,
        }
    }
}

/// Something a plugin asks for, as allowed one by one: a permission, or a
/// host it may reach.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ask {
    Permission(Permission),
    Host(String),
}

impl Ask {
    /// Its key in a grant's choices: a permission's name, `host:` and a host.
    pub fn key(&self) -> String {
        match self {
            Self::Permission(p) => p.name().to_owned(),
            Self::Host(h) => format!("host:{h}"),
        }
    }
}

/// The icons a plugin may name for its buttons: drawn by Picacho, so a
/// plugin can't draw anything of its own outside its panel's text.
pub const ICONS: &[&str] = &[
    "plug",
    "link",
    "external-link",
    "tag",
    "tags",
    "ticket",
    "bug",
    "git-pull-request",
    "github",
    "check",
    "star",
    "calendar-plus",
    "clock",
    "file-text",
    "user",
    "package",
    "receipt",
    "sparkles",
    "info",
    "send",
    "notebook-pen",
    "sticky-note",
    "globe",
    "search",
    "plus",
];

/// A button a plugin adds to the composer's toolbar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComposerButton {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
}

impl ComposerButton {
    pub fn icon(&self) -> &'static str {
        icon_named(self.icon.as_deref())
    }
}

/// Something a rule can have the plugin do with a message ("File as an
/// issue").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSlot {
    pub id: String,
    pub label: String,
}

/// The icon of `ICONS` named `name`, else the plugin's own.
pub fn icon_named(name: Option<&str>) -> &'static str {
    name.and_then(|n| ICONS.iter().find(|i| **i == n))
        .copied()
        .unwrap_or("plug")
}

/// The reader's side panel a plugin fills.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelSlot {
    /// Its tab's name; the plugin's name when not given.
    #[serde(default)]
    pub title: Option<String>,
}

/// A setting the plugin asks the person for (an address, a token).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub key: String,
    pub label: String,
    /// Kept in the system's keychain, never shown again once saved.
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub placeholder: Option<String>,
}

/// The places a plugin fills.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SlotsFile {
    #[serde(default)]
    panel: Option<PanelSlot>,
    #[serde(default)]
    badges: bool,
    #[serde(default)]
    composer: Vec<ComposerButton>,
    #[serde(default)]
    rules: Vec<RuleSlot>,
}

/// `plugin.json` as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    manifest_version: u32,
    id: String,
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    min_picacho_version: Option<String>,
    #[serde(default)]
    description: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    slots: SlotsFile,
    #[serde(default)]
    permissions: Vec<Permission>,
    #[serde(default)]
    optional_permissions: Vec<Permission>,
    #[serde(default)]
    host_permissions: Vec<String>,
    #[serde(default)]
    optional_host_permissions: Vec<String>,
    #[serde(default)]
    settings: Vec<Setting>,
}

/// A plugin installed, its manifest checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub dir: PathBuf,
    pub panel: Option<PanelSlot>,
    pub badges: bool,
    pub composer: Vec<ComposerButton>,
    pub rules: Vec<RuleSlot>,
    /// Asked for when it's allowed.
    pub permissions: Vec<Permission>,
    pub hosts: Vec<String>,
    /// Off until the person turns them on.
    pub optional_permissions: Vec<Permission>,
    pub optional_hosts: Vec<String>,
    pub settings: Vec<Setting>,
    /// SHA-256 of its module, hex: allowing it allows this code.
    pub module_digest: String,
}

impl Plugin {
    /// Its side panel tab's name.
    pub fn panel_title(&self) -> &str {
        self.panel
            .as_ref()
            .and_then(|p| p.title.as_deref())
            .unwrap_or(&self.name)
    }
    /// Whether it's told whose messages these are, their subjects and
    /// dates: anything but composer buttons.
    pub fn sees_envelopes(&self) -> bool {
        self.panel.is_some() || self.badges || !self.rules.is_empty()
    }
    /// Everything it asks for, required first, each with whether it's
    /// optional.
    pub fn asks(&self) -> Vec<(Ask, bool)> {
        let required = self
            .permissions
            .iter()
            .map(|p| (Ask::Permission(*p), false))
            .chain(self.hosts.iter().map(|h| (Ask::Host(h.clone()), false)));
        let optional = self
            .optional_permissions
            .iter()
            .map(|p| (Ask::Permission(*p), true))
            .chain(
                self.optional_hosts
                    .iter()
                    .map(|h| (Ask::Host(h.clone()), true)),
            );
        required.chain(optional).collect()
    }
    /// Whether it asks for `ask` at all, and whether that's optional.
    pub fn declares(&self, ask: &Ask) -> Option<bool> {
        self.asks()
            .into_iter()
            .find(|(a, _)| a == ask)
            .map(|(_, o)| o)
    }
    /// What it's remembered by when allowed: its id, slots, what it asks
    /// for and its code. A plugin updated, or asking for more, is allowed
    /// again.
    pub fn digest(&self) -> String {
        use sha2::Digest as _;
        let described = serde_json::json!({
            "manifest_version": MANIFEST_VERSION,
            "id": self.id,
            "module": self.module_digest,
            "panel": self.panel.is_some(),
            "badges": self.badges,
            "composer": self.composer.iter().map(|b| &b.id).collect::<Vec<_>>(),
            "rules": self.rules.iter().map(|r| &r.id).collect::<Vec<_>>(),
            "permissions": self.permissions,
            "optional_permissions": self.optional_permissions,
            "hosts": self.hosts,
            "optional_hosts": self.optional_hosts,
        });
        hex(&sha2::Sha256::digest(described.to_string().as_bytes()))
    }
    pub fn module_path(&self) -> PathBuf {
        self.dir.join(MODULE)
    }
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether `id` may name a plugin: 1 to `MAX_ID` lowercase ASCII letters,
/// digits, `-` and `_`, starting with a letter or digit.
pub fn check_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// One line of `text`, at most `max` characters, controls as spaces.
pub(super) fn one_line(text: &str, max: usize) -> String {
    text.trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Whether `host` may be named among host permissions: a lowercase DNS
/// name of two labels or more, or `*.` and one, never an address or a port.
fn check_host(host: &str) -> bool {
    let name = host.strip_prefix("*.").unwrap_or(host);
    let labels: Vec<&str> = name.split('.').collect();
    name.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
        // An address isn't a name: its last label is all digits.
        && !labels
            .last()
            .is_some_and(|l| l.bytes().all(|b| b.is_ascii_digit()))
}

fn check_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 32
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// A version's numbers, `1.2.3` as `[1, 2, 3]` (missing ones 0); `None`
/// for one that isn't.
pub fn version_numbers(version: &str) -> Option<[u64; 3]> {
    let core = version.trim().split(['-', '+']).next()?;
    let mut out = [0; 3];
    let mut parts = core.split('.');
    for slot in &mut out {
        match parts.next() {
            Some(p) => *slot = p.parse().ok()?,
            None => break,
        }
    }
    parts.next().is_none().then_some(out)
}

/// Whether this Picacho is `needed` or later.
fn new_enough(needed: &str) -> Result<bool> {
    let needed = version_numbers(needed).ok_or_else(|| anyhow!("min_picacho_version"))?;
    let here = version_numbers(env!("CARGO_PKG_VERSION")).unwrap_or_default();
    Ok(here >= needed)
}

fn hosts(list: Vec<String>, what: &str) -> Result<Vec<String>> {
    ensure!(list.len() <= MAX_HOSTS, "{what}");
    let mut out = Vec::with_capacity(list.len());
    for host in list {
        ensure!(check_host(&host), "{what}: {host}");
        out.push(host);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn sorted(mut list: Vec<Permission>) -> Vec<Permission> {
    list.sort();
    list.dedup();
    list
}

/// The manifest `text`, checked, for a plugin in `dir` whose module's
/// digest is `module_digest`.
pub fn parse(text: &[u8], dir: &Path, module_digest: String) -> Result<Plugin> {
    ensure!(text.len() as u64 <= MAX_MANIFEST, "{MANIFEST} is too large");
    // The version first: a newer format is said as such, not as the
    // fields this Picacho doesn't know.
    #[derive(Deserialize)]
    struct Versioned {
        manifest_version: Option<u32>,
    }
    let versioned: Versioned = serde_json::from_slice(text)?;
    match versioned.manifest_version {
        Some(MANIFEST_VERSION) => {}
        Some(v) => bail!(t!("plugins-newer-manifest", version = v)),
        None => bail!("manifest_version is missing"),
    }
    let file: ManifestFile = serde_json::from_slice(text)?;
    ensure!(
        file.manifest_version == MANIFEST_VERSION,
        "manifest_version"
    );
    if let Some(needed) = &file.min_picacho_version {
        ensure!(
            new_enough(needed)?,
            t!(
                "plugins-needs-newer-picacho",
                version = needed.trim().to_owned()
            )
        );
    }
    ensure!(check_id(&file.id), "id");
    let name = one_line(&file.name, MAX_NAME);
    ensure!(!name.is_empty(), "name");
    let slots = file.slots;
    ensure!(
        slots.panel.is_some()
            || slots.badges
            || !slots.composer.is_empty()
            || !slots.rules.is_empty(),
        "it adds nothing: no panel, badges, composer buttons or rules"
    );
    let panel = slots.panel.map(|p| PanelSlot {
        title: p
            .title
            .map(|t| one_line(&t, MAX_LABEL))
            .filter(|t| !t.is_empty()),
    });
    ensure!(slots.composer.len() <= MAX_BUTTONS, "composer");
    let mut composer = Vec::with_capacity(slots.composer.len());
    for b in slots.composer {
        ensure!(check_key(&b.id), "composer button {}", b.id);
        ensure!(
            !composer.iter().any(|c: &ComposerButton| c.id == b.id),
            "composer button {}",
            b.id
        );
        let label = one_line(&b.label, MAX_LABEL);
        ensure!(!label.is_empty(), "composer button {}", b.id);
        if let Some(icon) = &b.icon {
            ensure!(ICONS.contains(&icon.as_str()), "icon {icon}");
        }
        composer.push(ComposerButton {
            id: b.id,
            label,
            icon: b.icon,
        });
    }
    ensure!(slots.rules.len() <= MAX_RULES, "rules");
    let mut rules: Vec<RuleSlot> = Vec::with_capacity(slots.rules.len());
    for r in slots.rules {
        ensure!(
            check_key(&r.id) && !rules.iter().any(|s| s.id == r.id),
            "rule {}",
            r.id
        );
        let label = one_line(&r.label, MAX_LABEL);
        ensure!(!label.is_empty(), "rule {}", r.id);
        rules.push(RuleSlot { id: r.id, label });
    }
    let permissions = sorted(file.permissions);
    let optional_permissions = sorted(file.optional_permissions);
    if let Some(both) = permissions
        .iter()
        .find(|p| optional_permissions.contains(p))
    {
        bail!("{} is both required and optional", both.name());
    }
    for p in permissions.iter().chain(&optional_permissions) {
        if matches!(p, Permission::DraftRead | Permission::DraftWrite) && composer.is_empty() {
            bail!("{} needs composer buttons", p.name());
        }
    }
    let host_list = hosts(file.host_permissions, "host_permissions")?;
    let optional_hosts = hosts(file.optional_host_permissions, "optional_host_permissions")?;
    if let Some(both) = host_list.iter().find(|h| optional_hosts.contains(h)) {
        bail!("{both} is both required and optional");
    }
    ensure!(
        host_list.len() + optional_hosts.len() <= MAX_HOSTS,
        "host_permissions"
    );
    ensure!(file.settings.len() <= MAX_SETTINGS, "settings");
    let mut settings: Vec<Setting> = Vec::with_capacity(file.settings.len());
    for s in file.settings {
        ensure!(check_key(&s.key), "setting {}", s.key);
        ensure!(
            !settings.iter().any(|t| t.key == s.key),
            "setting {}",
            s.key
        );
        let label = one_line(&s.label, MAX_LABEL);
        ensure!(!label.is_empty(), "setting {}", s.key);
        settings.push(Setting {
            key: s.key,
            label,
            secret: s.secret,
            placeholder: s
                .placeholder
                .map(|p| one_line(&p, MAX_LABEL * 2))
                .filter(|p| !p.is_empty()),
        });
    }
    Ok(Plugin {
        id: file.id,
        name,
        version: one_line(&file.version, MAX_VERSION),
        description: one_line(&file.description, MAX_DESCRIPTION),
        author: one_line(&file.author, MAX_NAME),
        dir: dir.to_path_buf(),
        panel,
        badges: slots.badges,
        composer,
        rules,
        permissions,
        hosts: host_list,
        optional_permissions,
        optional_hosts,
        settings,
        module_digest,
    })
}

/// Reads at most `max` bytes of the file at `path`, which must be a file
/// itself (not a link).
pub(super) fn read_file(path: &Path, max: u64) -> Result<Vec<u8>> {
    let meta = std::fs::symlink_metadata(path)?;
    ensure!(meta.is_file(), "{} isn't a file", path.display());
    ensure!(meta.len() <= max, "{} is too large", path.display());
    let mut out = Vec::new();
    std::fs::File::open(path)?
        .take(max + 1)
        .read_to_end(&mut out)?;
    ensure!(out.len() as u64 <= max, "{} is too large", path.display());
    Ok(out)
}

/// The plugin installed in the folder `dir`: its manifest read and checked
/// against the folder's name, its module there.
pub fn read_dir(dir: &Path) -> Result<Plugin> {
    use sha2::Digest as _;
    let folder = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow!("folder"))?;
    let text = read_file(&dir.join(MANIFEST), MAX_MANIFEST)?;
    let module = read_file(&dir.join(MODULE), MAX_MODULE)?;
    let plugin = parse(&text, dir, hex(&sha2::Sha256::digest(&module)))?;
    ensure!(
        plugin.id == folder,
        "its id, {}, isn't its folder's name",
        plugin.id
    );
    Ok(plugin)
}
