//! How far programs on this computer may reach into Picacho through its
//! command line (and any other client of the socket, `Client`): the
//! person's choices in Settings → Privacy (`AutomationSettings`: a
//! capability tier, the accounts programs see, the folders kept from them,
//! and whether sign-in codes and secrets are hidden in what they read),
//! bounded by the organization's policy (`DisableCliAutomation`,
//! `DisableMcp`, `AllowedAutomationScopes`), and checked for each request
//! by a `Gate`.
//!
//! Tiers are cumulative (`Scope`): each allows what those below it do.
//!
//! - `off`: nothing about mail; only what tells about Picacho itself
//!   (`hello`) and locking it, which only ever hides mail.
//! - `read_metadata`: unread counts, checking for mail, and searches by
//!   who, when, where and marks, whose results carry no preview; the
//!   calendars' names and when you're busy and free.
//! - `read_body`: searches by what mail says, with previews; calendars'
//!   events and the address book.
//! - `triage_and_drafts`: new messages put before a person to finish,
//!   and mail marked, moved, archived, trashed or snoozed in a way that
//!   can be undone.
//! - `pim_write`: changes to calendars, contacts and tasks, for operations
//!   that make them: events added and changed, never with guests; tasks
//!   added and completed, and a conversation's action items added as
//!   tasks (`Request::scope`).
//!
//! Pause Agent Access (`AutomationSettings::paused`) is the one-click
//! stop: while it is on, every request needing more than `off` is refused
//! (`Failure::Paused`), whatever the tier, until it is turned off. The tier
//! and the rest are kept meanwhile.
//!
//! Whatever the tier, what mail says never reaches a program while
//! Picacho is locked, nor from mail Picacho keeps only in memory
//! (`kept_in_memory`: encrypted end to end, or in a zero-access mailbox).
// Phones have no command line: some of this is read only by it.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::*;
use crate::manage::model::{Account, Mail, Provider};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The preference holding `AutomationSettings` as JSON.
const PREFERENCE: &str = "automation";
/// The longest `AutomationSettings` saved or read, in bytes: anything
/// longer was not written by Picacho, and gives programs nothing
/// (`AutomationSettings::load`). It bounds the folders kept from programs.
const MAX_SETTINGS_BYTES: usize = 256 * 1024;
/// The most accounts an allowlist names.
pub const MAX_ALLOWED_ACCOUNTS: usize = 1024;
/// The longest account id an allowlist keeps, in bytes.
const MAX_KEY: usize = 1024;

/// What a program may do, each tier allowing what those below it do.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Nothing about mail.
    #[default]
    Off,
    /// Counts, accounts, and messages' senders, subjects, dates and marks.
    ReadMetadata,
    /// What mail says: previews, and searches by its words.
    ReadBody,
    /// New messages put before a person to finish (never sent), and mail
    /// triaged in a way that can be undone (never deleted for good).
    TriageAndDrafts,
    /// Changes to calendars, contacts and tasks.
    PimWrite,
}

impl Scope {
    /// Every tier, from the least to the most.
    pub const ALL: [Scope; 5] = [
        Scope::Off,
        Scope::ReadMetadata,
        Scope::ReadBody,
        Scope::TriageAndDrafts,
        Scope::PimWrite,
    ];

    /// Its name as written in JSON and in the policy (`read_body`).
    pub fn name(self) -> &'static str {
        match self {
            Scope::Off => "off",
            Scope::ReadMetadata => "read_metadata",
            Scope::ReadBody => "read_body",
            Scope::TriageAndDrafts => "triage_and_drafts",
            Scope::PimWrite => "pim_write",
        }
    }

    /// The tier `name` names, without regard to case, and with dashes or
    /// spaces for underscores (`Read-Body`).
    pub fn parse(name: &str) -> Option<Scope> {
        let name = name.trim();
        if name.len() > 32 {
            return None;
        }
        let name: String = name
            .chars()
            .map(|c| if matches!(c, '-' | ' ') { '_' } else { c })
            .collect::<String>()
            .to_ascii_lowercase();
        Scope::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// Who asks over the socket: the command line, or a Model Context
/// Protocol server speaking for an AI agent. The organization's policy may
/// turn either off (`DisableCliAutomation`, `DisableMcp`). Taken as said
/// only from Picacho's own program: the socket's listener makes a request
/// from any other program `Other` (`from_peer`), so no program can pass
/// for the command line, or for the MCP server, by saying so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Client {
    #[default]
    Cli,
    Mcp,
    /// A program on the socket that isn't Picacho's own (or whose program
    /// couldn't be told), whatever it says: held to both of the policy's
    /// switches, and recorded as such.
    Other,
}

/// `asked`, from a peer that runs this same program (`picacho`), as it
/// says; from any other, `Client::Other`'s.
pub fn from_peer(asked: Asked, picacho: bool) -> Asked {
    if picacho {
        asked
    } else {
        Asked {
            client: Client::Other,
            ..asked
        }
    }
}

impl Client {
    pub fn is_cli(&self) -> bool {
        *self == Client::Cli
    }
}

/// A folder kept from programs: its mailbox's key (`Mailbox::key`:
/// `inbox`, `remote:Clients/Acme`), in one account or (`account` `None`)
/// in every one. Folders inside it are kept from them too.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Excluded {
    #[serde(default)]
    pub account: Option<String>,
    pub mailbox: String,
}

fn on() -> bool {
    true
}

/// The person's choices for programs (Settings → Privacy → Programs on
/// This Computer).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutomationSettings {
    /// The tier chosen; `None` until one is, when programs get nothing
    /// (`off`): they're let in only once the person chooses.
    #[serde(default)]
    pub scope: Option<Scope>,
    /// The only accounts programs see, by id; every account when `None`.
    #[serde(default)]
    pub accounts: Option<Vec<String>>,
    /// Folders programs never see.
    #[serde(default)]
    pub excluded: Vec<Excluded>,
    /// Sign-in codes are hidden in what programs read (`otp`).
    #[serde(default = "on")]
    pub redact_codes: bool,
    /// Passwords, tokens and keys are hidden in what programs read
    /// (`diagnostics::redact::secrets`).
    #[serde(default = "on")]
    pub redact_secrets: bool,
    /// Pause Agent Access: nothing about mail is answered, whatever the
    /// tier, until turned off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paused: bool,
    /// Folders programs may attach files from and save attachments in
    /// though their path is hidden (`attachment_files::Rules::allowing`):
    /// what's hidden inside them still isn't, nor the system's, apps' or
    /// Picacho's own folders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_folders: Vec<std::path::PathBuf>,
}

impl Default for AutomationSettings {
    fn default() -> Self {
        Self {
            scope: None,
            accounts: None,
            excluded: Vec::new(),
            redact_codes: true,
            redact_secrets: true,
            paused: false,
            allowed_folders: Vec::new(),
        }
    }
}

impl AutomationSettings {
    /// As saved in `store`, or the defaults where nothing is. Saved but
    /// unreadable (or longer than Picacho writes), they give programs
    /// nothing (`off`) rather than falling back to defaults that may show
    /// what was kept from them.
    pub fn load(store: &Store) -> Self {
        let Some(json) = store.preference(PREFERENCE) else {
            return Self::default();
        };
        json.len()
            .le(&MAX_SETTINGS_BYTES)
            .then(|| serde_json::from_str::<Self>(&json).ok())
            .flatten()
            .map(Self::bounded)
            .unwrap_or_else(|| Self {
                scope: Some(Scope::Off),
                ..Self::default()
            })
    }

    /// Saves them. Refused beyond
    /// `MAX_SETTINGS_BYTES`, as they couldn't be read back.
    pub fn save(&self, store: &Store) -> anyhow::Result<()> {
        let json = serde_json::to_string(&self.clone().bounded())?;
        anyhow::ensure!(
            json.len() <= MAX_SETTINGS_BYTES,
            t!("manage-automation-too-many-settings")
        );
        store.set_preference(PREFERENCE, &json)
    }

    /// Within the limits, each cut only towards showing programs less: the
    /// allowlist loses repeats, names no account could have, and what's
    /// beyond its most; folders kept from programs lose repeats and empty
    /// names alone (the whole is bounded by `MAX_SETTINGS_BYTES`).
    fn bounded(mut self) -> Self {
        if let Some(ids) = &mut self.accounts {
            let mut seen = HashSet::new();
            ids.retain(|id| !id.is_empty() && id.len() <= MAX_KEY && seen.insert(id.clone()));
            ids.truncate(MAX_ALLOWED_ACCOUNTS);
        }
        let mut seen = HashSet::new();
        self.excluded
            .retain(|e| !e.mailbox.is_empty() && seen.insert(e.clone()));
        // Allowed folders only as Settings keeps them: absolute, one line,
        // each once, at most so many.
        let mut seen = HashSet::new();
        self.allowed_folders.retain(|dir| {
            let text = dir.to_string_lossy();
            dir.is_absolute()
                && one_line(&text, MAX_PATH)
                && !text.contains('\t')
                && seen.insert(dir.clone())
        });
        self.allowed_folders
            .truncate(crate::manage::attachment_files::MAX_ALLOWED_FOLDERS);
        self
    }

    /// Lets programs use folder `dir` (hidden in its path) or not.
    pub fn set_allowed_folder(&mut self, dir: &std::path::Path, allowed: bool) {
        self.allowed_folders.retain(|d| d != dir);
        if allowed {
            self.allowed_folders.push(dir.to_owned());
        }
    }

    /// The tier in effect before the policy: the one chosen, else
    /// nothing (`off`).
    pub fn chosen(&self) -> Scope {
        self.scope.unwrap_or(Scope::Off)
    }

    /// Whether programs see account `id` (the allowlist).
    pub fn allows_account(&self, id: &str) -> bool {
        self.accounts
            .as_ref()
            .is_none_or(|ids| ids.iter().any(|a| a == id))
    }

    /// Lets programs see account `id` or not, out of `all` (every
    /// account's id): the first account left out starts the allowlist with
    /// the rest, so an account added later isn't shown to programs unasked.
    pub fn set_account(&mut self, id: &str, allowed: bool, all: &[String]) {
        let ids = self.accounts.get_or_insert_with(|| all.to_vec());
        ids.retain(|a| a != id);
        if allowed {
            ids.push(id.to_owned());
        }
    }

    /// Whether folder `mailbox` (`Mailbox::key`) of account `account` is
    /// kept from programs: named itself, or inside one named.
    pub fn excludes_mailbox(&self, account: &str, mailbox: &str) -> bool {
        self.excluded.iter().any(|e| {
            e.account.as_deref().is_none_or(|a| a == account) && within(mailbox, &e.mailbox)
        })
    }

    /// Whether folder `mailbox` of `account` is named itself (for Settings'
    /// switches).
    pub fn names_mailbox(&self, account: &str, mailbox: &str) -> bool {
        self.excluded
            .iter()
            .any(|e| e.account.as_deref() == Some(account) && e.mailbox == mailbox)
    }

    /// Keeps folder `mailbox` of `account` from programs, or shows it again.
    pub fn set_mailbox(&mut self, account: &str, mailbox: &str, excluded: bool) {
        self.excluded
            .retain(|e| !(e.account.as_deref() == Some(account) && e.mailbox == mailbox));
        if excluded {
            self.excluded.push(Excluded {
                account: Some(account.to_owned()),
                mailbox: mailbox.to_owned(),
            });
        }
    }
}

/// Whether `mailbox` is `parent` or a folder inside it (after `/` or `.`,
/// the separators servers use: a folder whose name merely has a dot is kept
/// from programs too, the safer mistake). The standard folders' keys
/// (`inbox`) have nothing inside them, and match only themselves.
fn within(mailbox: &str, parent: &str) -> bool {
    mailbox == parent
        || mailbox
            .strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with(['/', '.']))
}

/// What the widgets' snapshot carries of the gate (`widgets::Snapshot`),
/// so the command line counts unread mail from it as the store would,
/// without opening the store: no folder names, which may say more than
/// account ids do.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotGate {
    /// The tier chosen (`off` until one is), before the policy.
    pub scope: Scope,
    /// The accounts whose inbox programs see.
    pub accounts: Vec<String>,
    /// Pause Agent Access is on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paused: bool,
    /// What `picacho status` says beside it while Picacho isn't running
    /// (`status_from_snapshot`). None in snapshots from before it, which
    /// leave status to the store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<SnapshotStatus>,
}

/// The rest of what `picacho status` says, in the widgets' snapshot: none
/// of it about mail but how many accounts programs see.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotStatus {
    /// The app lock is on (and so, with no window, Picacho is locked).
    pub app_lock: bool,
    pub database_encrypted: bool,
    /// How many accounts programs see (their inboxes kept from them or not).
    pub accounts: usize,
}

impl SnapshotGate {
    /// `store`'s, for `accounts`.
    pub fn of(store: &Store, accounts: &[Account]) -> Self {
        let settings = AutomationSettings::load(store);
        let inbox = crate::manage::model::Folder::Inbox.key();
        Self {
            scope: settings.chosen(),
            accounts: accounts
                .iter()
                .filter(|a| {
                    settings.allows_account(&a.id) && !settings.excludes_mailbox(&a.id, inbox)
                })
                .map(|a| a.id.clone())
                .collect(),
            paused: settings.paused,
            status: Some(SnapshotStatus {
                app_lock: crate::manage::applock::LockSettings::load(store).enabled(),
                database_encrypted: store.encrypted(),
                accounts: accounts
                    .iter()
                    .filter(|a| settings.allows_account(&a.id))
                    .count(),
            }),
        }
    }
}

/// Whether a request is admitted, and what it may see: the person's
/// choices within the organization's policy, for one client.
#[derive(Clone, Debug)]
pub struct Gate {
    settings: AutomationSettings,
    /// The tier chosen (`off` until one is).
    chosen: Scope,
    /// The tier in effect: `chosen` within the policy.
    effective: Scope,
    /// The policy turns this client off: the key that does.
    client_off: Option<&'static str>,
    /// Accounts known to be seen, where that was decided already (the
    /// widgets' snapshot); otherwise `settings` decides.
    accounts: Option<HashSet<String>>,
}

impl Gate {
    /// For `client`, from `store`'s settings and this process's policy.
    pub fn load(store: &Store, client: Client) -> Self {
        let settings = AutomationSettings::load(store);
        let chosen = settings.chosen();
        Self::new(settings, chosen, &crate::manage::policy::current(), client)
    }

    /// For `client`, from what the widgets' snapshot says (`SnapshotGate`)
    /// and this process's policy.
    pub fn from_snapshot(snapshot: &SnapshotGate, client: Client) -> Self {
        let mut gate = Self::new(
            AutomationSettings {
                scope: Some(snapshot.scope),
                paused: snapshot.paused,
                ..Default::default()
            },
            snapshot.scope,
            &crate::manage::policy::current(),
            client,
        );
        gate.accounts = Some(snapshot.accounts.iter().cloned().collect());
        gate
    }

    /// `settings` (whose tier is `chosen`) within `policy`.
    pub fn new(
        settings: AutomationSettings,
        chosen: Scope,
        policy: &crate::manage::policy::Policy,
        client: Client,
    ) -> Self {
        let client_off = policy.client_off(client);
        Self {
            effective: policy.automation_scope(chosen),
            settings,
            chosen,
            client_off,
            accounts: None,
        }
    }

    /// The tier in effect.
    pub fn scope(&self) -> Scope {
        self.effective
    }

    /// Whether Pause Agent Access is on.
    pub fn paused(&self) -> bool {
        self.settings.paused
    }

    /// The policy's key that turns this client off, if one does.
    pub fn blocked_by_policy(&self) -> Option<&'static str> {
        self.client_off
    }

    /// Whether what needs `needed` may be done; otherwise the reply that
    /// says why not: the policy (`Failure::Policy`, naming its key), Pause
    /// Agent Access (`Failure::Paused`), or the tier chosen (`Failure::Scope`,
    /// naming the tier needed; none is until the person chooses one). What needs no tier is always done.
    pub fn admit(&self, needed: Scope) -> Result<(), Reply> {
        if needed == Scope::Off {
            return Ok(());
        }
        if let Some(key) = self.client_off {
            return Err(Reply::failed(Failure::Policy, key));
        }
        if self.settings.paused {
            return Err(Reply::failed(Failure::Paused, ""));
        }
        if self.effective >= needed {
            return Ok(());
        }
        if self.chosen >= needed {
            return Err(Reply::failed(Failure::Policy, "AllowedAutomationScopes"));
        }
        Err(Reply::failed(Failure::Scope, needed.name()))
    }

    /// Whether programs see account `id`.
    pub fn sees_account(&self, id: &str) -> bool {
        match &self.accounts {
            Some(ids) => ids.contains(id),
            None => self.settings.allows_account(id),
        }
    }

    /// Of `accounts`, those programs see.
    pub fn accounts<'a>(&self, accounts: &'a [Account]) -> Vec<&'a Account> {
        accounts
            .iter()
            .filter(|a| self.sees_account(&a.id))
            .collect()
    }

    /// The account `key` names among those programs see (`find_account`):
    /// one they don't see is as one that isn't there.
    pub fn find<'a>(&self, accounts: &'a [Account], key: &str) -> Option<&'a Account> {
        let seen = self.accounts(accounts);
        let key = key.trim();
        if key.is_empty() {
            return None;
        }
        if let Some(a) = seen.iter().find(|a| a.id == key) {
            return Some(a);
        }
        if let Some(a) = seen.iter().find(|a| a.email.eq_ignore_ascii_case(key)) {
            return Some(a);
        }
        let lower = key.to_lowercase();
        let mut named = seen
            .iter()
            .filter(|a| a.label().trim().to_lowercase() == lower);
        match (named.next(), named.next()) {
            (Some(a), None) => Some(a),
            _ => None,
        }
    }

    /// Whether folder `mailbox` of `account` is kept from programs.
    pub fn excludes_mailbox(&self, account: &str, mailbox: &str) -> bool {
        self.settings.excludes_mailbox(account, mailbox)
    }

    /// Whether `m` is in a folder kept from programs: its own, or (Gmail)
    /// one of its labels.
    /// Read for every message a search looks through: nothing is made
    /// for a message unless a folder is kept from programs, and a label's
    /// name is decoded only where IMAP encoded it.
    pub fn excludes(&self, m: &Mail) -> bool {
        if self.settings.excluded.is_empty() {
            return false;
        }
        let remote = |name: &str| {
            self.settings.excluded.iter().any(|e| {
                e.account.as_deref().is_none_or(|a| a == m.account)
                    && e.mailbox
                        .strip_prefix("remote:")
                        .is_some_and(|parent| within(name, parent))
            })
        };
        let own = if m.folder == crate::manage::model::Folder::Other {
            remote(&m.remote_folder)
        } else {
            self.excludes_mailbox(&m.account, m.folder.key())
        };
        own || m.labels().iter().any(|l| {
            remote(l) || (l.contains('&') && remote(&crate::sync::transport::decode_name(l)))
        })
    }

    /// Whether sign-in codes are hidden in what programs read.
    pub fn redacts_codes(&self) -> bool {
        self.settings.redact_codes
    }

    /// Whether passwords, tokens and keys are hidden in what programs read.
    pub fn redacts_secrets(&self) -> bool {
        self.settings.redact_secrets
    }
}

/// Whether `request` is refused while Picacho is locked: every operation
/// reading what mail, calendars, contacts or tasks hold (`Tier::Content`),
/// and every other needing `read_body` or more (a change to mail, drafts,
/// events or tasks, an attachment saved), but those that put something
/// before a person, which wait for the unlock (`Tier::Interactive`).
/// Counts, checks for mail, and the lists of accounts, folders and
/// calendars aren't: the tray and widgets say as much while locked.
pub fn refused_while_locked(request: &Request) -> bool {
    let tier = request.operation().tier;
    tier == Tier::Content || (request.scope() >= Scope::ReadBody && tier != Tier::Interactive)
}

/// Accounts whose mail Picacho keeps readable only in memory: Proton's,
/// Tuta's, and Pinal Mail's zero-access mailboxes, whose summaries never reach the
/// disk either (`summarize::sources::zero_access`).
pub fn zero_access_accounts(accounts: &[Account]) -> HashSet<String> {
    accounts
        .iter()
        .filter(|a| a.provider == Provider::Proton || a.tuta() || a.zero_access())
        .map(|a| a.id.clone())
        .collect()
}

/// Whether what `m` says is kept only in memory, never handed to a program
/// (`summarize::sources::keep_in_memory`'s boundary): in a zero-access
/// mailbox (`zero_access`, from `zero_access_accounts`), encrypted end to
/// end as listed (an armored text or preview, encryption's parts), or,
/// where `source` is asked, as its saved source is. A source that can't
/// be read counts as encrypted.
pub fn kept_in_memory(
    store: &Store,
    m: &Mail,
    zero_access: &HashSet<String>,
    source: bool,
) -> bool {
    if zero_access.contains(&*m.account)
        || crate::manage::summarize::sources::ciphertext(m)
        || m.snippet.contains("-----BEGIN PGP MESSAGE-----")
    {
        return true;
    }
    source
        && match store.raw(&m.id) {
            Ok(Some(raw)) => crate::manage::crypto::is_encrypted(&raw),
            Ok(None) => false,
            Err(_) => true,
        }
}

/// What hides sign-in codes and secrets in text given to programs, as the
/// gate asks: loaded once for a request.
pub struct Guard {
    codes: bool,
    secrets: bool,
    detector: Option<crate::manage::local_ai::otp::Detector>,
}

impl Guard {
    /// For `gate`, with Local AI's sign-in code model where it's on and
    /// installed.
    pub fn new(store: &Store, gate: &Gate) -> Self {
        let codes = gate.redacts_codes();
        let detector = (codes && crate::manage::local_ai::otp_enabled(store))
            .then(|| crate::manage::local_ai::otp_detector(store).ok())
            .flatten();
        Self {
            codes,
            secrets: gate.redacts_secrets(),
            detector,
        }
    }

    /// One hiding nothing.
    #[cfg(test)]
    pub fn none() -> Self {
        Self {
            codes: false,
            secrets: false,
            detector: None,
        }
    }

    /// One hiding what's asked, without the model.
    #[cfg(test)]
    pub fn without_model(codes: bool, secrets: bool) -> Self {
        Self {
            codes,
            secrets,
            detector: None,
        }
    }

    /// A message's `subject` and `preview` with its sign-in codes hidden
    /// (those the model finds in them, read together; without the model,
    /// every string shaped like a code in mail that names a code at all),
    /// then its passwords, tokens and keys.
    pub fn hide(&self, subject: &str, preview: &str) -> (String, String) {
        use crate::manage::local_ai::otp;
        let (mut subject, mut preview) = (subject.to_owned(), preview.to_owned());
        if self.codes {
            let codes = match &self.detector {
                Some(detector) => detector.codes(&subject, &preview),
                None if crate::manage::mail_kinds::might_be_code(&subject, &preview) => {
                    otp::codes_to_hide(None, &subject, &preview)
                }
                None => Vec::new(),
            };
            if !codes.is_empty() {
                subject = otp::mask(&subject, &codes).into_owned();
                preview = otp::mask(&preview, &codes).into_owned();
            }
        }
        if self.secrets {
            use crate::manage::diagnostics::redact::secrets;
            subject = secrets(&subject).into_owned();
            preview = secrets(&preview).into_owned();
        }
        (subject, preview)
    }
}

/// `store`, letting programs read and draft (`triage_and_drafts`), for
/// tests of what that tier does: a store programs get nothing from until
/// the person chooses.
#[cfg(test)]
pub fn letting_programs(store: Store) -> Store {
    AutomationSettings {
        scope: Some(Scope::TriageAndDrafts),
        ..AutomationSettings::default()
    }
    .save(&store)
    .expect("saved");
    store
}

#[cfg(test)]
#[path = "scopes_tests.rs"]
mod tests;
