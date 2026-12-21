//! Organizing mail on this computer, whatever the server offers: the list
//! grouped by conversation, pinned messages, muted conversations, saved
//! searches (smart folders, every account's mail or only some folders'),
//! favorite folders pinned atop the sidebar, blocked senders and rules applied here as new
//! mail arrives or after mail is sent (for providers without server
//! filters: Gmail, Outlook, iCloud, Proton, POP3), and how the list and
//! reader are laid out.
//!
//! A rule's actions are of two kinds: changes the server makes (marks,
//! labels, moves: `Change`), and effects carried out here
//! (`manage::rule_effects`): forwarding, redirecting, automatic replies,
//! copies, deleting for good, sounds and commands.
//!
//! Saved as one Store preference, as `composing` is. Pins and
//! conversations split or merged by hand are the store's own
//! (`manage::pins`, `manage::threading`), read with it (`Overlay`).
use crate::manage::{
    backend::{Backend, Change},
    categories::Category,
    junk::JunkSet,
    keywords::Keywords,
    list_columns::{Columns, ListView},
    model::{Account, Folder, Mail, Mailbox},
    pins::LocalPins,
    sounds::Sound,
    store::Store,
    thread_marks::ThreadMarks,
    threading::ThreadOverrides,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub const PREFERENCE: &str = "organizing";

/// How tall the message list's rows are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    /// Sender, subject and a line of preview.
    #[default]
    Comfortable,
    /// Sender and subject only, closer together.
    Compact,
}

/// Where the reader goes beside the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReaderLayout {
    /// To the right of the list.
    #[default]
    Beside,
    /// Below the list (a horizontal split).
    Below,
}

/// The most favorite folders kept.
pub const MAX_FAVORITES: usize = 64;
/// The most folders one saved search looks in.
pub const MAX_SCOPE: usize = 64;
/// The most saved searches kept.
pub const MAX_SAVED_SEARCHES: usize = 256;
/// The longest a saved search's name or query is kept, in characters.
pub const MAX_SEARCH_TEXT: usize = 1024;

/// One mailbox of an account (or of a view: All Accounts, an alias's), as
/// the sidebar opens it: a favorite, or a folder a saved search looks in.
///
/// Account ids are made on each device, so the account's address is kept
/// beside its id: a reference synced (Settings Sync) or restored from
/// another device finds the same account here by it (`adopt_accounts`).
/// Two references are the same by id and mailbox alone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FolderRef {
    pub account: String,
    pub mailbox: Mailbox,
    /// The account's address, lowercase; empty for views and before it
    /// was kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email: String,
}

impl PartialEq for FolderRef {
    fn eq(&self, other: &Self) -> bool {
        self.account == other.account && self.mailbox == other.mailbox
    }
}
impl Eq for FolderRef {}
impl std::hash::Hash for FolderRef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.account.hash(state);
        self.mailbox.hash(state);
    }
}

impl FolderRef {
    pub fn new(account: impl Into<String>, mailbox: impl Into<Mailbox>) -> Self {
        Self {
            account: account.into(),
            mailbox: mailbox.into(),
            email: String::new(),
        }
    }
    /// Whether a saved search may look in it: a real mailbox of an
    /// account (not Drafts, kept apart, nor the folder placeholder).
    pub fn searchable(&self) -> bool {
        !self.account.is_empty()
            && match &self.mailbox {
                Mailbox::Standard(f) => !matches!(f, Folder::Drafts | Folder::Other),
                Mailbox::Remote(name) => !name.is_empty(),
            }
    }
    /// Whether `m` is in this mailbox. A message under several of Gmail's
    /// labels is listed once, by any one of its copies: the copy's labels
    /// tell the others, so it is in this mailbox whichever is listed.
    pub fn holds(&self, m: &Mail) -> bool {
        if m.account != self.account {
            return false;
        }
        match &self.mailbox {
            Mailbox::Standard(Folder::All) => m.folder != Folder::Drafts,
            Mailbox::Standard(Folder::Starred) => m.starred,
            Mailbox::Standard(Folder::Other) => false,
            Mailbox::Standard(folder) => {
                m.folder == *folder
                    || gmail_system_label(*folder)
                        .is_some_and(|l| m.labels().iter().any(|x| x.eq_ignore_ascii_case(l)))
            }
            Mailbox::Remote(name) => {
                (m.folder == Folder::Other && m.remote_folder == *name)
                    || m.labels().iter().any(|l| same_folder_name(l, name))
            }
        }
    }
}

/// The label Gmail puts on mail of one of its standard mailboxes
/// (`X-GM-LABELS`), where it has one.
fn gmail_system_label(folder: Folder) -> Option<&'static str> {
    match folder {
        Folder::Inbox => Some("\\Inbox"),
        Folder::Sent => Some("\\Sent"),
        Folder::Trash => Some("\\Trash"),
        Folder::Junk => Some("\\Spam"),
        _ => None,
    }
}

/// Whether a label and a folder name the same folder: as written, or once
/// IMAP's modified UTF-7 is decoded (RFC 3501 §5.1.3).
fn same_folder_name(label: &str, name: &str) -> bool {
    label == name
        || ((label.contains('&') || name.contains('&'))
            && crate::sync::transport::decode_name(label)
                == crate::sync::transport::decode_name(name))
}

/// A search kept in the sidebar: a smart folder of the mail it finds, in
/// every account's mail on this computer, or only in `folders` (a
/// virtual folder: "Unread in these 3 folders"). With folders, the query
/// may be empty: everything in them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedSearch {
    pub name: String,
    pub query: String,
    /// The folders it looks in; none: every account's mail.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "lenient_refs"
    )]
    pub folders: Vec<FolderRef>,
}

impl SavedSearch {
    /// Whether it looks only in some folders.
    pub fn scoped(&self) -> bool {
        !self.folders.is_empty()
    }
    /// Whether what it finds is its folders' unread mail (or all of it),
    /// which the cache counts without reading the mail: a count shows
    /// beside it in the sidebar.
    pub fn counts_unread(&self) -> bool {
        let q = self.query.trim();
        self.scoped() && (q.is_empty() || q.eq_ignore_ascii_case("is:unread"))
    }
    /// As it can be kept: its name and query trimmed and cut to
    /// `MAX_SEARCH_TEXT`, its folders searchable, each once, at most
    /// `MAX_SCOPE`. `None` when it would find nothing to keep (no query
    /// and no folders).
    pub fn cleaned(mut self) -> Option<Self> {
        self.query = clip(self.query.trim(), MAX_SEARCH_TEXT);
        self.folders = unique_refs(self.folders, MAX_SCOPE, FolderRef::searchable);
        if self.query.is_empty() && self.folders.is_empty() {
            return None;
        }
        let name = clip(self.name.trim(), MAX_SEARCH_TEXT);
        self.name = if name.is_empty() {
            self.query.clone()
        } else {
            name
        };
        Some(self)
    }
}

/// `text`, at most `max` characters of it.
fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => text[..at].to_owned(),
        None => text.to_owned(),
    }
}

/// `refs` those `keep` keeps, each once, in order, at most `max`.
fn unique_refs(refs: Vec<FolderRef>, max: usize, keep: fn(&FolderRef) -> bool) -> Vec<FolderRef> {
    let mut seen = std::collections::HashSet::new();
    refs.into_iter()
        .filter(|r| keep(r) && seen.insert(r.clone()))
        .take(max)
        .collect()
}

/// Folder references as saved, those this version can read: one written
/// by a later version (a kind of mailbox not known here) is left out
/// rather than losing every other setting with it.
pub(crate) fn lenient_refs<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<FolderRef>, D::Error> {
    let values: Option<Vec<serde_json::Value>> = Deserialize::deserialize(d)?;
    Ok(values
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

/// Which part of a message a rule's condition looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleField {
    #[default]
    From,
    /// To or Cc.
    To,
    Subject,
    /// Sender, recipients, subject and preview.
    Anywhere,
    /// The message's text: its preview, and all of it once downloaded.
    Body,
    /// A header named in the condition's `header`. Those the list keeps
    /// (List-Id, Reply-To…) are always there; others once the message
    /// is downloaded.
    Header,
    /// The mailing list it came through (List-Id).
    List,
    /// Its size in kilobytes.
    Size,
    /// Whether it has attachments (no value).
    Attachment,
    /// The inbox category it is sorted into (a `Category::key`).
    Category,
}
impl RuleField {
    pub const ALL: [Self; 10] = [
        Self::From,
        Self::To,
        Self::Subject,
        Self::Anywhere,
        Self::Body,
        Self::Header,
        Self::List,
        Self::Size,
        Self::Attachment,
        Self::Category,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::From => t!("manage-organize-from"),
            Self::To => t!("manage-organize-to-or-cc"),
            Self::Subject => t!("manage-organize-subject"),
            Self::Anywhere => t!("manage-organize-anywhere"),
            Self::Body => t!("manage-organize-text"),
            Self::Header => t!("manage-organize-header"),
            Self::List => t!("manage-organize-mailing-list"),
            Self::Size => t!("manage-organize-size-kb"),
            Self::Attachment => t!("manage-organize-attachments"),
            Self::Category => t!("manage-organize-category"),
        }
    }
    /// The comparisons it offers, the first its default.
    pub fn ops(self) -> &'static [RuleOp] {
        match self {
            Self::Size => &[RuleOp::Over, RuleOp::Under],
            Self::Attachment => &[],
            Self::Category => &[RuleOp::Is],
            _ => &[
                RuleOp::Contains,
                RuleOp::Is,
                RuleOp::StartsWith,
                RuleOp::EndsWith,
                RuleOp::Regex,
            ],
        }
    }
}

/// How a condition compares its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOp {
    #[default]
    Contains,
    /// The whole of it (an address, for From and To).
    Is,
    StartsWith,
    EndsWith,
    /// A regular expression, matched without regard to case.
    Regex,
    /// Sizes: larger than.
    Over,
    /// Sizes: smaller than.
    Under,
}
impl RuleOp {
    pub fn label(self) -> &'static str {
        match self {
            Self::Contains => t!("manage-organize-op-contains"),
            Self::Is => t!("manage-organize-op-is"),
            Self::StartsWith => t!("manage-organize-op-starts-with"),
            Self::EndsWith => t!("manage-organize-op-ends-with"),
            Self::Regex => t!("manage-organize-op-matches-pattern"),
            Self::Over => t!("manage-organize-op-over"),
            Self::Under => t!("manage-organize-op-under"),
        }
    }
}

/// One test of a rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Condition {
    pub field: RuleField,
    pub op: RuleOp,
    pub value: String,
    /// For `RuleField::Header`: the header's name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub header: String,
    /// The condition holds when the test doesn't.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub negate: bool,
}

/// Regular expressions compiled once each (case-insensitive); `None` for
/// one that doesn't compile.
fn regex(pattern: &str) -> Option<std::sync::Arc<regex::Regex>> {
    use std::collections::HashMap;
    use std::sync::{Arc, LazyLock, Mutex};
    static CACHE: LazyLock<Mutex<HashMap<String, Option<Arc<regex::Regex>>>>> =
        LazyLock::new(Mutex::default);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() > 256 {
        cache.clear();
    }
    cache
        .entry(pattern.to_owned())
        .or_insert_with(|| {
            regex::RegexBuilder::new(pattern)
                .case_insensitive(true)
                .size_limit(1 << 20)
                .build()
                .ok()
                .map(Arc::new)
        })
        .clone()
}

/// What rules may ask of a message beyond its row: the inbox category it
/// is sorted into, and headers the row doesn't keep (from the downloaded
/// message). Without them, conditions on them don't hold.
#[derive(Clone, Copy, Default)]
pub struct Facts<'a> {
    pub category: Option<&'a dyn Fn(&Mail) -> Category>,
    pub header: Option<&'a HeaderLookup<'a>>,
}
/// A message's header by name (lowercase), where it can be read.
pub type HeaderLookup<'a> = dyn Fn(&Mail, &str) -> Option<String> + 'a;

impl Condition {
    /// A condition on `field` that `value` is contained in it.
    pub fn contains(field: RuleField, value: &str) -> Self {
        Self {
            field,
            value: value.into(),
            ..Self::default()
        }
    }
    fn compare(&self, text: &str) -> bool {
        let needle = self.value.trim();
        if self.op == RuleOp::Regex {
            return regex(needle).is_some_and(|r| r.is_match(text));
        }
        let (text, needle) = (text.trim().to_lowercase(), needle.to_lowercase());
        match self.op {
            RuleOp::Contains => text.contains(&needle),
            RuleOp::Is => text == needle,
            RuleOp::StartsWith => text.starts_with(&needle),
            RuleOp::EndsWith => text.ends_with(&needle),
            _ => false,
        }
    }
    /// Compares each address of a list of people, or else the whole text
    /// (`Is` holds for an address; `Contains` for the names too).
    fn people(&self, list: &str) -> bool {
        if self.compare(list) {
            return true;
        }
        matches!(self.op, RuleOp::Is | RuleOp::StartsWith | RuleOp::EndsWith)
            && super::categories::addresses_in(list).any(|a| self.compare(&a))
    }
    /// A header's value: those the row keeps, or else from `facts`.
    fn header_value(m: &Mail, name: &str, facts: &Facts) -> Option<String> {
        let name = name.trim().to_ascii_lowercase();
        let kept = match name.as_str() {
            "from" => Some(m.from.to_string()),
            "sender" => Some(m.sender.to_string()),
            "to" => Some(m.to.to_string()),
            "cc" => Some(m.cc().to_owned()),
            "subject" => Some(m.subject.clone()),
            "reply-to" => Some(m.reply_to.to_string()),
            "list-id" => Some(m.list_id().to_owned()),
            "list-unsubscribe" => Some(m.list_unsubscribe.to_string()),
            "message-id" => Some(m.message_id.clone()),
            "references" => Some(m.references().to_owned()),
            _ => None,
        };
        kept.or_else(|| facts.header.and_then(|h| h(m, &name)))
    }
    pub fn holds(&self, m: &Mail, facts: &Facts) -> bool {
        let test = match self.field {
            RuleField::From => self.people(&m.from) || self.people(&m.sender),
            RuleField::To => self.people(&m.to) || self.people(m.cc()),
            RuleField::Subject => self.compare(&m.subject),
            RuleField::Anywhere => [
                m.from.as_str(),
                &m.sender,
                &m.to,
                m.cc(),
                &m.subject,
                &m.snippet,
            ]
            .iter()
            .any(|t| self.compare(t)),
            RuleField::Body => {
                self.compare(&m.snippet) || m.body.as_deref().is_some_and(|b| self.compare(b))
            }
            RuleField::List => self.compare(m.list_id()),
            RuleField::Header => {
                // A header that isn't there holds no value: only a negated
                // test passes.
                match Self::header_value(m, &self.header, facts) {
                    Some(v) => self.compare(&v),
                    None => false,
                }
            }
            RuleField::Size => {
                let kb: u64 = self
                    .value
                    .trim()
                    .trim_end_matches(|c: char| c.is_alphabetic() || c.is_whitespace())
                    .parse()
                    .unwrap_or(0);
                let size = u64::from(m.size) / 1024;
                match self.op {
                    RuleOp::Under => size < kb,
                    _ => kb > 0 && size > kb,
                }
            }
            RuleField::Attachment => m.has_attachments(),
            RuleField::Category => match (facts.category, Category::parse(&self.value)) {
                (Some(category), Some(wanted)) => category(m) == wanted,
                _ => return false,
            },
        };
        test != self.negate
    }
    /// What's wrong with it, if anything: a missing value, a pattern that
    /// doesn't compile, a size that isn't one.
    pub fn problem(&self) -> Option<&'static str> {
        let value = self.value.trim();
        if self.field == RuleField::Attachment {
            return None;
        }
        if value.is_empty() {
            return Some(t!("manage-organize-each-condition-needs-a-value"));
        }
        match self.field {
            RuleField::Header
                if self.header.trim().is_empty() || self.header.contains([':', ' ']) =>
            {
                Some(t!("manage-organize-name-the-header"))
            }
            RuleField::Size
                if value
                    .trim_end_matches(|c: char| c.is_alphabetic() || c.is_whitespace())
                    .parse::<u64>()
                    .is_err() =>
            {
                Some(t!("manage-organize-enter-a-size-in-kilobytes"))
            }
            RuleField::Category if Category::parse(value).is_none() => {
                Some(t!("manage-organize-choose-a-category"))
            }
            _ if self.op == RuleOp::Regex && regex(value).is_none() => {
                Some(t!("manage-organize-the-pattern-isnt-valid"))
            }
            _ => None,
        }
    }
    /// In words: "Subject contains “invoice”".
    pub fn describe(&self) -> String {
        if self.field == RuleField::Attachment {
            return if self.negate {
                t!("manage-organize-has-no-attachments").into()
            } else {
                t!("manage-organize-has-attachments").into()
            };
        }
        let field = match self.field {
            RuleField::Header => self.header.trim().to_owned(),
            f => f.label().to_owned(),
        };
        let value = match (self.field, Category::parse(&self.value)) {
            (RuleField::Category, Some(c)) => c.label().to_owned(),
            _ => self.value.trim().to_owned(),
        };
        if self.negate {
            t!(
                "manage-organize-condition-not",
                field = field,
                op = self.op.label(),
                value = value
            )
        } else {
            t!(
                "manage-organize-condition",
                field = field,
                op = self.op.label(),
                value = value
            )
        }
    }
    /// Whether it needs the message's inbox category.
    fn wants_category(&self) -> bool {
        self.field == RuleField::Category
    }
    /// Whether it may need headers the row doesn't keep.
    fn wants_headers(&self) -> bool {
        self.field == RuleField::Header
            && Self::header_value(&Mail::default(), &self.header, &Facts::default()).is_none()
    }
}

/// The most addresses a forward or redirect sends to.
pub const MAX_RULE_RECIPIENTS: usize = 10;
/// The longest command a rule runs.
pub const MAX_COMMAND_LEN: usize = 4096;

/// What a rule does with the mail it matches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    #[default]
    MarkRead,
    Star,
    Archive,
    Spam,
    Trash,
    /// Into one of the account's server folders, by name.
    MoveTo(String),
    /// Adds a label (Gmail) or keyword.
    Label(String),
    /// Isn't announced (no notification), and changes nothing else.
    Silence,
    /// Sends it on as a forward ("Fwd:", its text and attachments) from
    /// the account to these addresses (comma-separated).
    Forward(String),
    /// Sends the message itself on, unchanged, to these addresses
    /// (RFC 5322 §3.6.6's Resent- fields), as if delivered to them.
    Redirect(String),
    /// Answers the sender with one of Settings → Composing's templates (by
    /// name), at most once a week per sender, never to lists, automatic
    /// mail or the account itself (RFC 3834).
    AutoReply(String),
    /// Puts a copy in one of the account's server folders, by name; the
    /// message stays where it is.
    CopyTo(String),
    /// Deletes it for good, not to Trash (on Gmail, which deletes only
    /// from Trash, to Trash).
    DeleteForever,
    /// Plays a sound.
    PlaySound(Sound),
    /// Runs a program, without a shell, with what the message says in
    /// its environment and its source on its input. Runs only once
    /// allowed on this computer (`rule_effects::commands`).
    RunCommand(String),
    /// Hands the message to an extension (its id: its folder's name in
    /// the data directory's `extensions/`), as typed JSON on its input,
    /// and does what its answer may do (`rule_effects::extensions`). Runs
    /// only once allowed on this computer.
    RunExtension(String),
}
impl RuleAction {
    pub fn label(&self) -> String {
        match self {
            Self::MarkRead => t!("manage-organize-mark-as-read").into(),
            Self::Star => t!("manage-organize-star").into(),
            Self::Archive => t!("manage-organize-archive").into(),
            Self::Spam => t!("manage-organize-move-to-spam").into(),
            Self::Trash => t!("manage-organize-move-to-trash").into(),
            Self::MoveTo(f) => t!("manage-organize-move-to", folder = f),
            Self::Label(l) => t!("manage-organize-label", label = l),
            Self::Silence => t!("manage-organize-dont-notify").into(),
            Self::Forward(to) => t!("manage-organize-forward-to", to = to.trim()),
            Self::Redirect(to) => t!("manage-organize-redirect-to", to = to.trim()),
            Self::AutoReply(name) => t!("manage-organize-auto-reply", template = name),
            Self::CopyTo(f) => t!("manage-organize-copy-to", folder = f),
            Self::DeleteForever => t!("manage-organize-delete-forever").into(),
            Self::PlaySound(s) => t!("manage-organize-play-sound", sound = s.label()),
            Self::RunCommand(c) => {
                // Long commands are shortened in the description.
                let shown: String = c.trim().chars().take(60).collect();
                let shown = if shown.len() < c.trim().len() {
                    format!("{shown}…")
                } else {
                    shown
                };
                t!("manage-organize-run-command", command = shown)
            }
            Self::RunExtension(id) => t!("manage-organize-run-extension", extension = id.trim()),
        }
    }
    /// The change it makes on the server, if any.
    pub fn change(&self) -> Option<Change> {
        Some(match self {
            Self::MarkRead => Change::Read(true),
            Self::Star => Change::Star(true),
            Self::Archive => Change::Move(Folder::Archive),
            Self::Spam => Change::Move(Folder::Junk),
            Self::Trash => Change::Move(Folder::Trash),
            Self::MoveTo(f) => Change::MoveTo(f.clone()),
            Self::Label(l) => Change::Label(l.clone(), true),
            _ => return None,
        })
    }
    /// Whether it takes the message from where it is (deleting it for good
    /// counts): a rule does that once.
    pub fn moves(&self) -> bool {
        matches!(
            self,
            Self::Archive | Self::Spam | Self::Trash | Self::MoveTo(_) | Self::DeleteForever
        )
    }
    /// Whether it is carried out here (`rule_effects`) rather than being a
    /// change the server makes.
    pub fn is_effect(&self) -> bool {
        matches!(
            self,
            Self::Forward(_)
                | Self::Redirect(_)
                | Self::AutoReply(_)
                | Self::CopyTo(_)
                | Self::DeleteForever
                | Self::PlaySound(_)
                | Self::RunCommand(_)
                | Self::RunExtension(_)
        )
    }
    /// Whether Apply Rules Now does it to mail already here: not answers
    /// to old mail, nor a sound for each message.
    pub fn on_existing(&self) -> bool {
        !matches!(self, Self::AutoReply(_) | Self::PlaySound(_))
    }
    /// Whether it makes sense for mail just sent: not answering yourself,
    /// nor what only concerns arriving mail.
    pub fn after_sending(&self) -> bool {
        !matches!(self, Self::AutoReply(_) | Self::Silence | Self::Spam)
    }
    /// What's wrong with it: a folder or label without a name, addresses
    /// that aren't, a template not chosen, a command that can't be run.
    pub fn problem(&self) -> Option<&'static str> {
        match self {
            Self::MoveTo(n) | Self::Label(n) | Self::CopyTo(n) if n.trim().is_empty() => {
                Some(t!("manage-organize-name-the-folder-or-label"))
            }
            Self::Forward(to) | Self::Redirect(to) => rule_recipients(to).err(),
            Self::AutoReply(name) if name.trim().is_empty() => {
                Some(t!("manage-organize-choose-a-template"))
            }
            Self::RunCommand(_) if !crate::manage::rule_effects::commands::AVAILABLE => {
                Some(t!("manage-organize-commands-arent-run-here"))
            }
            Self::RunCommand(c) => match crate::manage::rule_effects::commands::split(c) {
                Some(words) if !words.is_empty() && c.len() <= MAX_COMMAND_LEN => None,
                _ => Some(t!("manage-organize-the-command-isnt-valid")),
            },
            Self::RunExtension(_) if !crate::manage::rule_effects::extensions::AVAILABLE => {
                Some(t!("manage-organize-commands-arent-run-here"))
            }
            Self::RunExtension(id) if !crate::manage::rule_effects::extensions::check_id(id) => {
                Some(t!("manage-organize-choose-an-extension"))
            }
            _ => None,
        }
    }
    /// The command it runs, if it runs one.
    pub fn command(&self) -> Option<&str> {
        match self {
            Self::RunCommand(c) => Some(c),
            _ => None,
        }
    }
    /// The extension it runs (its id), if it runs one.
    pub fn extension(&self) -> Option<&str> {
        match self {
            Self::RunExtension(id) => Some(id),
            _ => None,
        }
    }
}

/// The addresses a forward or redirect goes to, each checked: plain
/// addresses (no control characters, an @, a domain), at most
/// `MAX_RULE_RECIPIENTS`.
pub fn rule_recipients(list: &str) -> Result<Vec<String>, &'static str> {
    let found = crate::sync::smtp::recipients(list)
        .map_err(|_| t!("manage-organize-type-valid-addresses"))?;
    if found.is_empty() {
        return Err(t!("manage-organize-type-valid-addresses"));
    }
    if found.len() > MAX_RULE_RECIPIENTS {
        return Err(t!("manage-organize-too-many-addresses"));
    }
    let mut out: Vec<String> = Vec::new();
    for (_, address) in found {
        let address = address.trim().to_owned();
        let valid = address.len() <= 254
            && !address.chars().any(|c| c.is_control() || c.is_whitespace())
            && !address.contains(['<', '>', ',', ';', '"', '(', ')'])
            && address
                .rsplit_once('@')
                .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
        if !valid {
            return Err(t!("manage-organize-type-valid-addresses"));
        }
        if !out.iter().any(|o| o.eq_ignore_ascii_case(&address)) {
            out.push(address);
        }
    }
    Ok(out)
}

/// When a rule applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleWhen {
    /// To new mail arriving in the inbox (and Apply Rules Now).
    #[default]
    Arriving,
    /// To mail just sent from Picacho: its copy in Sent.
    Sent,
}
impl RuleWhen {
    fn is_arriving(&self) -> bool {
        *self == Self::Arriving
    }
}

/// A rule applied on this computer to new inbox mail: when all (or, with
/// `any`, one) of its conditions hold, each of its actions, in order.
///
/// Older rules, of one `field`, `contains` and `action`, read as a rule
/// of one condition and one action.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "RuleRepr")]
pub struct Rule {
    /// What the person calls it; described by its conditions when empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub conditions: Vec<Condition>,
    /// One condition holding is enough (OR), rather than all (AND).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub any: bool,
    pub actions: Vec<RuleAction>,
    /// Only for this account (its id); every account when empty.
    pub account: String,
    pub enabled: bool,
    /// No later rule applies to mail this one matched.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stop: bool,
    /// To arriving mail, or to mail just sent.
    #[serde(skip_serializing_if = "RuleWhen::is_arriving")]
    pub when: RuleWhen,
}

/// A rule as saved, by this version or an older one.
#[derive(Deserialize, Default)]
#[serde(default)]
struct RuleRepr {
    name: String,
    conditions: Vec<Condition>,
    any: bool,
    actions: Vec<RuleAction>,
    account: String,
    enabled: bool,
    stop: bool,
    when: RuleWhen,
    // Before several conditions and actions.
    field: Option<RuleField>,
    contains: Option<String>,
    action: Option<RuleAction>,
}
impl From<RuleRepr> for Rule {
    fn from(r: RuleRepr) -> Self {
        let mut conditions = r.conditions;
        if conditions.is_empty()
            && let Some(contains) = r.contains.filter(|c| !c.trim().is_empty())
        {
            conditions.push(Condition::contains(
                r.field.unwrap_or_default(),
                contains.trim(),
            ));
        }
        let mut actions = r.actions;
        if actions.is_empty()
            && let Some(action) = r.action
        {
            actions.push(action);
        }
        Self {
            name: r.name,
            conditions,
            any: r.any,
            actions,
            account: r.account,
            enabled: r.enabled,
            stop: r.stop,
            when: r.when,
        }
    }
}

impl Rule {
    /// A rule of one condition and one action, as rules once were.
    #[cfg(test)]
    pub fn simple(field: RuleField, contains: &str, action: RuleAction) -> Self {
        Self {
            conditions: vec![Condition::contains(field, contains)],
            actions: vec![action],
            enabled: true,
            ..Self::default()
        }
    }
    #[cfg(test)]
    pub fn matches(&self, m: &Mail) -> bool {
        self.matches_with(m, &Facts::default())
    }
    pub fn matches_with(&self, m: &Mail, facts: &Facts) -> bool {
        if !self.enabled || self.conditions.is_empty() || self.actions.is_empty() {
            return false;
        }
        if !self.account.is_empty() && self.account != m.account {
            return false;
        }
        // A condition that can't be tested (no value) never holds.
        let holds = |c: &Condition| c.problem().is_none() && c.holds(m, facts);
        if self.any {
            self.conditions.iter().any(holds)
        } else {
            self.conditions.iter().all(holds)
        }
    }
    /// What keeps it from being saved, if anything.
    pub fn problem(&self) -> Option<&'static str> {
        if self.conditions.is_empty() {
            return Some(t!("manage-organize-add-a-condition"));
        }
        if self.actions.is_empty() {
            return Some(t!("manage-organize-add-an-action"));
        }
        if self.actions.iter().filter(|a| a.moves()).count() > 1 {
            return Some(t!("manage-organize-a-rule-moves-mail-once"));
        }
        if self.when == RuleWhen::Sent
            && (self.actions.iter().any(|a| !a.after_sending())
                || self.conditions.iter().any(Condition::wants_category))
        {
            return Some(t!("manage-organize-not-after-sending"));
        }
        self.conditions
            .iter()
            .find_map(Condition::problem)
            .or_else(|| self.actions.iter().find_map(RuleAction::problem))
    }
    /// Its conditions in words, joined by "and" or "or".
    pub fn describe_conditions(&self) -> String {
        let join = if self.any {
            t!("manage-organize-or")
        } else {
            t!("manage-organize-and")
        };
        self.conditions
            .iter()
            .map(Condition::describe)
            .collect::<Vec<_>>()
            .join(&format!(" {join} "))
    }
    /// Its actions in words, in order.
    pub fn describe_actions(&self) -> String {
        self.actions
            .iter()
            .map(RuleAction::label)
            .collect::<Vec<_>>()
            .join(", ")
    }
    /// The whole rule in words.
    pub fn describe(&self) -> String {
        match self.when {
            RuleWhen::Arriving => t!(
                "manage-organize-rule",
                conditions = self.describe_conditions(),
                actions = self.describe_actions()
            ),
            RuleWhen::Sent => t!(
                "manage-organize-rule-sent",
                conditions = self.describe_conditions(),
                actions = self.describe_actions()
            ),
        }
    }
    pub fn wants_category(&self) -> bool {
        self.enabled && self.conditions.iter().any(Condition::wants_category)
    }
    pub fn wants_headers(&self) -> bool {
        self.enabled && self.conditions.iter().any(Condition::wants_headers)
    }
    /// The commands it runs.
    pub fn commands(&self) -> impl Iterator<Item = &str> {
        self.actions.iter().filter_map(RuleAction::command)
    }
    /// The extensions it runs (their ids).
    pub fn extensions(&self) -> impl Iterator<Item = &str> {
        self.actions.iter().filter_map(RuleAction::extension)
    }
}

/// What rules do to one message: the server's changes, in order (marks
/// before moves), and what is carried out here (`rule_effects`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub changes: Vec<Change>,
    pub effects: Vec<RuleAction>,
}

/// What the store keeps beside the preference, read with it: pins kept on
/// this computer and conversations split or merged by hand. Never saved
/// with the preference, nor compared: two `Organizing`s are the same
/// preference whatever these hold.
#[derive(Clone, Default)]
pub struct Overlay {
    pub pins: Arc<LocalPins>,
    pub threads: Arc<ThreadOverrides>,
    /// Conversations muted or followed through their messages' keywords.
    pub marks: Arc<ThreadMarks>,
}
impl Overlay {
    pub fn load(store: &Store) -> Self {
        let threads = ThreadOverrides::load(store);
        Self {
            pins: Arc::new(LocalPins::load(store)),
            marks: Arc::new(ThreadMarks::load(store, &threads)),
            threads: Arc::new(threads),
        }
    }
}
impl PartialEq for Overlay {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Overlay {}
impl std::fmt::Debug for Overlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Overlay")
            .field("pins", &!self.pins.is_empty())
            .field("threads", &!self.threads.is_empty())
            .finish()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Organizing {
    /// The list shows a conversation as one row, its newest message.
    pub threaded: bool,
    /// Pinned messages, by `mail_key`, as builds before per-folder pins
    /// kept them: read only to become pins kept on this computer
    /// (`Store::adopt_legacy_pins`), then left empty.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub pinned: BTreeSet<String>,
    /// How many messages a folder keeps pinned on top, at most
    /// (`pins::limit`); none: `pins::MOST_PER_FOLDER`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_limit: Option<usize>,
    /// Muted conversations, by `conversation_key`: new mail in them is
    /// marked read and not announced.
    pub muted: BTreeSet<String>,
    /// Watched conversations, by `conversation_key`, the inverse of
    /// muting: new mail in them is highlighted in the list and announced
    /// whatever the notification settings, the Screener or rules would
    /// otherwise keep quiet (as a VIP's is). A conversation is never both
    /// watched and muted.
    pub watched: BTreeSet<String>,
    /// Conversations muted or watched here whose keywords (RFC 9979) went
    /// to their servers, by key: whether the cache has shown them since.
    /// One shown, then gone, was unmuted or unwatched in another mail app
    /// (`follow_marks`).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub mirrored: BTreeMap<String, bool>,
    pub saved_searches: Vec<SavedSearch>,
    /// Favorite folders, in the order the sidebar's Favorites section
    /// lists them, above the accounts.
    #[serde(deserialize_with = "lenient_refs")]
    pub favorites: Vec<FolderRef>,
    /// Blocked senders: addresses, or `@domain` for a whole domain. New
    /// mail from them goes to Trash.
    pub blocked: Vec<String>,
    pub rules: Vec<Rule>,
    pub density: Density,
    pub layout: ReaderLayout,
    /// Cards or a table (`manage::list_columns`). Older versions ignore it
    /// and show cards at `density`.
    pub view: ListView,
    /// The table's columns, in order, and their widths.
    pub columns: Columns,
    /// Pins kept here and conversations split or merged by hand.
    #[serde(skip)]
    pub overlay: Overlay,
}

impl Organizing {
    pub fn load(store: &Store) -> Self {
        let mut org = store
            .preference(PREFERENCE)
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .map(Self::bounded)
            .unwrap_or_default();
        // Pins of builds before pins were kept per folder.
        if !org.pinned.is_empty() {
            let keys: Vec<String> = std::mem::take(&mut org.pinned).into_iter().collect();
            match store.adopt_legacy_pins(&keys, org.pin_limit()) {
                Ok(_) => org.save(store),
                Err(e) => eprintln!("Picacho: couldn't keep earlier pins: {e:#}"),
            }
        }
        org.overlay = Overlay::load(store);
        org
    }
    /// How many messages a folder keeps pinned on top.
    pub fn pin_limit(&self) -> usize {
        crate::manage::pins::limit(
            self.pin_limit
                .unwrap_or(crate::manage::pins::MOST_PER_FOLDER),
        )
    }
    /// Conversations split or merged by hand.
    pub fn threads(&self) -> &ThreadOverrides {
        &self.overlay.threads
    }
    /// `m`'s conversation's identity for muting and watching
    /// (`conversation_key`), with conversations split or merged by hand.
    pub fn conversation_key(&self, m: &Mail) -> String {
        conversation_key(m, &self.overlay.threads)
    }
    /// Within the limits kept (`MAX_FAVORITES`, `MAX_SAVED_SEARCHES`,
    /// `MAX_SCOPE`): a preference edited by hand, or synced from elsewhere,
    /// never makes the sidebar draw thousands of rows.
    fn bounded(mut self) -> Self {
        self.pin_limit = self.pin_limit.map(crate::manage::pins::limit);
        self.favorites = unique_refs(std::mem::take(&mut self.favorites), MAX_FAVORITES, |r| {
            !r.account.is_empty()
        });
        self.saved_searches = std::mem::take(&mut self.saved_searches)
            .into_iter()
            .filter_map(SavedSearch::cleaned)
            .take(MAX_SAVED_SEARCHES)
            .collect();
        self
    }
    pub fn is_favorite(&self, account: &str, mailbox: &Mailbox) -> bool {
        self.favorites
            .iter()
            .any(|f| f.account == account && &f.mailbox == mailbox)
    }
    /// Adds a mailbox to the favorites, or takes it out when it is one.
    /// Returns whether it is one now (false, too, when there are already
    /// `MAX_FAVORITES`).
    pub fn toggle_favorite(&mut self, account: &str, mailbox: &Mailbox) -> bool {
        if self.is_favorite(account, mailbox) {
            self.favorites
                .retain(|f| !(f.account == account && &f.mailbox == mailbox));
            return false;
        }
        if account.is_empty() || self.favorites.len() >= MAX_FAVORITES {
            return false;
        }
        self.favorites
            .push(FolderRef::new(account, mailbox.clone()));
        true
    }
    /// Moves favorite `i` by `by` places (-1 up, 1 down), as far as the
    /// list goes. Returns whether it moved.
    pub fn move_favorite(&mut self, i: usize, by: isize) -> bool {
        let len = self.favorites.len();
        if i >= len {
            return false;
        }
        let to = i.saturating_add_signed(by).min(len - 1);
        if to == i {
            return false;
        }
        let f = self.favorites.remove(i);
        self.favorites.insert(to, f);
        true
    }
    /// Points references to accounts of another device (synced, restored)
    /// at this device's account with the same address, where exactly one
    /// has it, and notes the address of those that are this device's.
    /// Not saved by itself: each device keeps its own ids, and writing them
    /// back on each launch would have devices trade them through Settings
    /// Sync. Returns whether any changed.
    pub fn adopt_accounts(&mut self, accounts: &[Account]) -> bool {
        let mut changed = false;
        let refs = self.favorites.iter_mut().chain(
            self.saved_searches
                .iter_mut()
                .flat_map(|s| s.folders.iter_mut()),
        );
        for r in refs {
            if let Some(a) = accounts.iter().find(|a| a.id == r.account) {
                let email = a.email.trim().to_lowercase();
                if r.email != email {
                    r.email = email;
                    changed = true;
                }
                continue;
            }
            if r.email.is_empty() {
                continue;
            }
            let mut same = accounts
                .iter()
                .filter(|a| a.email.trim().eq_ignore_ascii_case(&r.email));
            if let (Some(a), None) = (same.next(), same.next()) {
                r.account = a.id.clone();
                changed = true;
            }
        }
        if changed {
            // Two references may now name one folder.
            self.favorites = unique_refs(std::mem::take(&mut self.favorites), MAX_FAVORITES, |r| {
                !r.account.is_empty()
            });
            for s in &mut self.saved_searches {
                s.folders = unique_refs(std::mem::take(&mut s.folders), MAX_SCOPE, |_| true);
            }
        }
        changed
    }
    /// Follows folders of `account` renamed on its server ((old, new), as
    /// `FolderChange::moved` has them) in the favorites and the folders
    /// saved searches look in. Returns whether any changed.
    pub fn follow_renames(&mut self, account: &str, moved: &[(String, String)]) -> bool {
        let mut changed = false;
        let refs = self.favorites.iter_mut().chain(
            self.saved_searches
                .iter_mut()
                .flat_map(|s| s.folders.iter_mut()),
        );
        for r in refs {
            if r.account != account {
                continue;
            }
            if let Mailbox::Remote(name) = &r.mailbox
                && let Some((_, new)) = moved.iter().find(|(old, _)| old == name)
            {
                r.mailbox = Mailbox::Remote(new.clone());
                changed = true;
            }
        }
        changed
    }
    /// Forgets the server folders of `account` that are no longer among
    /// `folders` (deleted, there or elsewhere) in the favorites and the
    /// folders saved searches look in. A saved search left without any of
    /// its folders goes too: it would otherwise search every account's
    /// mail, which it never did. Returns whether any changed.
    pub fn forget_missing(
        &mut self,
        account: &str,
        folders: &[crate::manage::model::RemoteFolder],
    ) -> bool {
        let names: std::collections::HashSet<&str> =
            folders.iter().map(|f| f.name.as_str()).collect();
        let gone = |r: &FolderRef| {
            r.account == account
                && matches!(&r.mailbox, Mailbox::Remote(name) if !names.contains(name.as_str()))
        };
        let favorites = self.favorites.len();
        self.favorites.retain(|r| !gone(r));
        let mut changed = favorites != self.favorites.len();
        self.saved_searches.retain_mut(|s| {
            if !s.scoped() {
                return true;
            }
            let before = s.folders.len();
            s.folders.retain(|r| !gone(r));
            changed |= before != s.folders.len();
            !s.folders.is_empty()
        });
        changed
    }
    pub fn save(&self, store: &Store) {
        if let Ok(json) = serde_json::to_string(self) {
            store.set_preference_soon(PREFERENCE, &json);
        }
    }
    /// Whether `m` is pinned to the top of its folder: at its server
    /// (`Mail::pinned`), or on this computer.
    pub fn is_pinned(&self, m: &Mail) -> bool {
        m.pinned() || self.overlay.pins.contains(m)
    }
    /// `is_pinned`, by the parts of a message it decides by: whether the
    /// server pins it (`Mail::pinned`), its row's id and its folder.
    pub fn is_pinned_parts(&self, pinned: bool, id: &str, folder: impl FnOnce() -> String) -> bool {
        pinned || self.overlay.pins.holds(id, folder)
    }
    /// Whether `m`'s conversation is muted: here, or by `$muted` on any of
    /// its messages (RFC 9979 §7.6), unless watched (followed wins).
    pub fn is_muted(&self, m: &Mail) -> bool {
        let marks = self.marks_of(m);
        !marks.followed()
            && !self.marked_here(&self.watched, m)
            && (marks.muted() || self.marked_here(&self.muted, m))
    }
    /// Whether `m`'s conversation is watched: here, or by `$followed` on
    /// any of its messages (RFC 9979 §7.2).
    pub fn is_watched(&self, m: &Mail) -> bool {
        self.marks_of(m).followed() || self.marked_here(&self.watched, m)
    }
    /// Follows what other mail apps did to conversations muted or watched
    /// here whose keywords went to their servers (`mirrored`): once the
    /// cache shows the keyword it's confirmed, and a confirmed one gone (or
    /// followed, where it was muted) was changed elsewhere, so it's
    /// forgotten here and the keywords decide. Returns whether anything
    /// changed.
    pub fn follow_marks(&mut self) -> bool {
        let mut changed = false;
        let keys: Vec<String> = self.mirrored.keys().cloned().collect();
        for key in keys {
            let wanted = if self.watched.contains(&key) {
                Keywords::FOLLOWED
            } else if self.muted.contains(&key) {
                Keywords::MUTED
            } else {
                self.mirrored.remove(&key);
                changed = true;
                continue;
            };
            let marks = self.overlay.marks.of_keys([key.as_str()]);
            let shown =
                marks.contains(wanted) && (wanted == Keywords::FOLLOWED || !marks.followed());
            let confirmed = self.mirrored.get(&key).copied().unwrap_or_default();
            if shown && !confirmed {
                self.mirrored.insert(key, true);
                changed = true;
            } else if !shown && confirmed {
                self.muted.remove(&key);
                self.watched.remove(&key);
                self.mirrored.remove(&key);
                changed = true;
            }
        }
        changed
    }
    /// Whether `set` (muted or watched here) holds `m`'s conversation.
    fn marked_here(&self, set: &BTreeSet<String>, m: &Mail) -> bool {
        !set.is_empty()
            && (set.contains(&self.conversation_key(m))
                || referenced_keys(m).any(|k| set.contains(&k)))
    }
    /// The muting and following keywords on `m` and on the cached messages
    /// of its conversation (`ThreadMarks`).
    pub fn marks_of(&self, m: &Mail) -> Keywords {
        let own = m
            .keywords()
            .intersection(Keywords::MUTED.union(Keywords::FOLLOWED));
        if self.overlay.marks.is_empty() {
            return own;
        }
        let keys = self.conversation_keys(m);
        own.union(self.overlay.marks.of_keys(keys.iter().map(String::as_str)))
    }
    /// `m`'s conversation key and those of the messages it refers to.
    pub fn conversation_keys(&self, m: &Mail) -> Vec<String> {
        std::iter::once(self.conversation_key(m))
            .chain(referenced_keys(m))
            .collect()
    }
    /// Whether new mail like `m` is announced whatever the notification
    /// settings, the Screener and rules say: in a watched conversation, or
    /// marked `$notify` by its server (RFC 9979 §7.8), and not from a
    /// blocked sender (whose mail goes to Trash).
    pub fn forces(&self, m: &Mail) -> bool {
        (m.keywords().contains(Keywords::NOTIFY) || self.is_watched(m)) && !self.is_blocked(&m.from)
    }
    /// Mutes `m`'s conversation, or unmutes it when muted. Muting stops
    /// watching it. Returns whether it is muted now.
    pub fn toggle_mute(&mut self, m: &Mail) -> bool {
        let key = self.conversation_key(m);
        if self.is_muted(m) {
            forget_conversation(&mut self.muted, m, &key);
            false
        } else {
            forget_conversation(&mut self.watched, m, &key);
            self.muted.insert(key);
            true
        }
    }
    /// Watches `m`'s conversation, or stops watching it when watched.
    /// Watching unmutes it. Returns whether it is watched now.
    pub fn toggle_watch(&mut self, m: &Mail) -> bool {
        let key = self.conversation_key(m);
        if self.is_watched(m) {
            forget_conversation(&mut self.watched, m, &key);
            false
        } else {
            forget_conversation(&mut self.muted, m, &key);
            self.watched.insert(key);
            true
        }
    }
    /// Whether mail from `address` is blocked.
    pub fn is_blocked(&self, address: &str) -> bool {
        let address = address.trim().to_lowercase();
        if address.is_empty() {
            return false;
        }
        self.blocked.iter().any(|b| {
            let b = b.trim().to_lowercase();
            if let Some(domain) = b.strip_prefix('@') {
                address
                    .rsplit_once('@')
                    .is_some_and(|(_, d)| d == domain || d.ends_with(&format!(".{domain}")))
            } else {
                !b.is_empty() && b == address
            }
        })
    }
    /// Blocks `address`, or unblocks it when already blocked. Returns
    /// whether it is blocked now.
    pub fn toggle_block(&mut self, address: &str) -> bool {
        let address = address.trim().to_lowercase();
        let before = self.blocked.len();
        self.blocked.retain(|b| b.trim().to_lowercase() != address);
        if self.blocked.len() == before && !address.is_empty() {
            self.blocked.push(address);
            true
        } else {
            false
        }
    }
    /// What happens on this computer to newly arrived `m`: the changes to
    /// make, in order. Blocked senders go to Trash; muted conversations are
    /// marked read; then each matching rule's actions, in order, until a
    /// rule that stops the rest: the marks, and the first move.
    #[cfg(test)]
    pub fn arrival_changes(&self, m: &Mail) -> Vec<Change> {
        self.changes(m, true, &Facts::default(), &JunkSet::default())
    }
    /// What blocked senders and rules do to `m`, mail already here (Apply
    /// Rules Now): as for new mail, but muted conversations are left, as
    /// muting one marked what it held read then.
    #[cfg(test)]
    pub fn existing_changes(&self, m: &Mail) -> Vec<Change> {
        self.changes(m, false, &Facts::default(), &JunkSet::default())
    }
    /// The arriving-mail rules' actions for `m`, in order: each matching
    /// rule's, until one that stops the rest.
    fn actions<'a>(&'a self, m: &Mail, facts: &Facts) -> Vec<&'a RuleAction> {
        self.actions_when(m, facts, RuleWhen::Arriving)
    }
    /// The actions of the rules for `when`, as `actions`.
    fn actions_when<'a>(&'a self, m: &Mail, facts: &Facts, when: RuleWhen) -> Vec<&'a RuleAction> {
        let mut actions = Vec::new();
        for rule in &self.rules {
            if rule.when != when || !rule.matches_with(m, facts) {
                continue;
            }
            actions.extend(rule.actions.iter());
            if rule.stop {
                break;
            }
        }
        actions
    }
    /// `junk`: the new mail the junk filter judged junk, which goes to Spam
    /// (blocked senders' still to Trash) without any rule's actions.
    fn changes(&self, m: &Mail, arriving: bool, facts: &Facts, junk: &JunkSet) -> Vec<Change> {
        self.plan(m, arriving, facts, junk).changes
    }
    /// What blocked senders, the junk filter, muted conversations and the
    /// arriving-mail rules do to `m`: as `changes`, and the rules' effects
    /// (none for blocked senders' mail or junk).
    pub fn plan(&self, m: &Mail, arriving: bool, facts: &Facts, junk: &JunkSet) -> Plan {
        if self.is_blocked(&m.from) {
            return Plan {
                changes: vec![Change::Read(true), Change::Move(Folder::Trash)],
                effects: Vec::new(),
            };
        }
        if junk.contains(&m.id) {
            return Plan {
                changes: junk.changes(),
                effects: Vec::new(),
            };
        }
        let mut changes = Vec::new();
        if arriving && self.is_muted(m) {
            changes.push(Change::Read(true));
        }
        // New mail in a muted or watched conversation carries it on, so
        // other mail apps see the whole conversation so (RFC 9979 §7.6).
        if arriving {
            let thread = if self.is_watched(m) {
                Keywords::FOLLOWED
            } else if self.is_muted(m) {
                Keywords::MUTED
            } else {
                Keywords::NONE
            };
            if !thread.is_empty() && !m.keywords().contains(thread) {
                changes.push(Change::Keywords {
                    add: thread,
                    remove: Keywords::NONE,
                });
            }
        }
        Self::plan_of(self.actions(m, facts), changes)
    }
    /// What the after-sending rules do to `m`, a message just sent.
    pub fn sent_plan(&self, m: &Mail, facts: &Facts) -> Plan {
        Self::plan_of(self.actions_when(m, facts, RuleWhen::Sent), Vec::new())
    }
    /// `actions` as changes (after `changes`) and effects: the first move
    /// only, each change and effect once, moves last (the marks apply to
    /// the message where it was).
    fn plan_of(actions: Vec<&RuleAction>, mut changes: Vec<Change>) -> Plan {
        let mut effects: Vec<RuleAction> = Vec::new();
        let mut moved = false;
        for action in actions {
            if action.moves() {
                if moved {
                    continue;
                }
                moved = true;
            }
            if let Some(change) = action.change() {
                if !changes.contains(&change) {
                    changes.push(change);
                }
            } else if action.is_effect() && !effects.contains(action) {
                effects.push(action.clone());
            }
        }
        changes.sort_by_key(|c| matches!(c, Change::Move(_) | Change::MoveTo(_)));
        Plan { changes, effects }
    }
    /// Whether there are blocked senders, muted conversations or rules to
    /// apply at all.
    pub fn applies_to_arrivals(&self) -> bool {
        !self.blocked.is_empty()
            || !self.muted.is_empty()
            || self
                .rules
                .iter()
                .any(|r| r.enabled && r.when == RuleWhen::Arriving)
    }
    /// Whether any rule applies after sending.
    pub fn applies_after_sending(&self) -> bool {
        self.rules
            .iter()
            .any(|r| r.enabled && r.when == RuleWhen::Sent)
    }
    /// Each of `mail`'s effects (`plan`), for the messages that have any;
    /// for mail already here (not `arriving`), only those done to it
    /// (`RuleAction::on_existing`).
    pub fn grouped_effects(
        &self,
        mail: &[Mail],
        arriving: bool,
        facts: &Facts,
        junk: &JunkSet,
    ) -> Vec<(Mail, Vec<RuleAction>)> {
        if !self
            .rules
            .iter()
            .any(|r| r.enabled && r.actions.iter().any(RuleAction::is_effect))
        {
            return Vec::new();
        }
        mail.iter()
            .filter_map(|m| {
                let mut effects = self.plan(m, arriving, facts, junk).effects;
                if !arriving {
                    effects.retain(RuleAction::on_existing);
                }
                (!effects.is_empty()).then(|| (m.clone(), effects))
            })
            .collect()
    }
    /// `mail`'s changes (`arrival_changes`, or `existing_changes` when not
    /// `arriving`), gathered into one request per change, marks before
    /// moves (after which messages have new identities). Changes already
    /// made (read mail marked read, mail starred already) are left out.
    pub fn grouped_changes(
        &self,
        mail: &[Mail],
        arriving: bool,
        facts: &Facts,
        junk: &JunkSet,
    ) -> Vec<(Change, Vec<Mail>)> {
        let mut groups: Vec<(Change, Vec<Mail>)> = Vec::new();
        for m in mail {
            for change in self.changes(m, arriving, facts, junk) {
                let made = match &change {
                    Change::Read(true) => !m.unread,
                    Change::Star(true) => m.starred,
                    Change::Label(l, true) => m.labels().iter().any(|x| x == l),
                    other => other.moved_already(m),
                };
                if made {
                    continue;
                }
                match groups.iter_mut().find(|(c, _)| *c == change) {
                    Some((_, ms)) => ms.push(m.clone()),
                    None => groups.push((change, vec![m.clone()])),
                }
            }
        }
        groups.sort_by_key(|(c, _)| c.moves());
        groups
    }
    /// Whether new mail like `m` should not be announced.
    pub fn silenced(&self, m: &Mail) -> bool {
        self.silenced_with(m, &Facts::default())
    }
    /// `silenced`, with what rules may ask beyond the row. Mail in a
    /// watched conversation is silenced only when its sender is blocked.
    pub fn silenced_with(&self, m: &Mail, facts: &Facts) -> bool {
        if self.is_blocked(&m.from) {
            return true;
        }
        if self.is_watched(m) {
            return false;
        }
        self.is_muted(m)
            || self
                .actions(m, facts)
                .iter()
                .any(|a| a.moves() || matches!(a, RuleAction::MarkRead | RuleAction::Silence))
    }
    /// Whether any rule in use asks for the inbox category.
    pub fn wants_category(&self) -> bool {
        self.rules.iter().any(Rule::wants_category)
    }
    /// Whether any rule in use asks for headers the list doesn't keep.
    pub fn wants_headers(&self) -> bool {
        self.rules
            .iter()
            .any(|r| r.when == RuleWhen::Arriving && r.wants_headers())
    }
}

/// What rules applied away from the window ask beyond a message's row:
/// its inbox category (sorted as the window would, without the model) and
/// its headers (from its source, where it was downloaded). Each is read
/// only when some rule asks.
pub struct BackendFacts<'a> {
    backend: &'a Backend,
    sorting: Option<(super::categories::Categorizing, super::categories::Known)>,
    headers: bool,
    /// The last message's header section, read once for all the rules
    /// that ask about it.
    head: std::cell::RefCell<Option<(String, Option<Vec<u8>>)>>,
}
impl<'a> BackendFacts<'a> {
    pub fn new(backend: &'a Backend, org: &Organizing, accounts: &[Account]) -> Self {
        let sorting = org.wants_category().then(|| {
            (
                super::categories::Categorizing::load(&backend.store),
                super::categories::Known::load(backend, accounts),
            )
        });
        Self {
            backend,
            sorting,
            headers: org.wants_headers(),
            head: Default::default(),
        }
    }
    fn category(&self, m: &Mail) -> Category {
        match &self.sorting {
            Some((prefs, known)) => prefs.fold(super::categories::decide(
                m,
                super::categories::Content::of_with(m, None),
                prefs,
                known,
            )),
            None => Category::Primary,
        }
    }
    fn header(&self, m: &Mail, name: &str) -> Option<String> {
        if !self.headers {
            return None;
        }
        let mut head = self.head.borrow_mut();
        if head.as_ref().is_none_or(|(id, _)| *id != m.id) {
            // Only the start of the source, where headers are: the whole
            // (up to hundreds of megabytes) was inflated for each rule.
            let read = self
                .backend
                .store
                .raw_head(&m.id, 256 * 1024)
                .ok()
                .flatten();
            *head = Some((m.id.clone(), read));
        }
        header_in(head.as_ref()?.1.as_deref()?, name)
    }
    /// Runs `f` with these as rules' `Facts`.
    pub fn with<T>(&self, f: impl FnOnce(&Facts) -> T) -> T {
        let category = |m: &Mail| self.category(m);
        let header = |m: &Mail, name: &str| self.header(m, name);
        f(&Facts {
            category: Some(&category),
            header: Some(&header),
        })
    }
}

/// Header `name`'s value in a message's source (its first such header,
/// unfolded and decoded), if it has one.
pub fn header_in(raw: &[u8], name: &str) -> Option<String> {
    use mailparse::MailHeaderMap;
    let (headers, _) = mailparse::parse_headers(raw).ok()?;
    headers.get_first_value(name)
}

/// Makes `groups` (`Organizing::grouped_changes`) on account `a`'s server
/// and in the cache. Every group is tried; the first failure is returned.
pub fn apply_changes(
    backend: &Backend,
    a: &Account,
    groups: Vec<(Change, Vec<Mail>)>,
) -> anyhow::Result<()> {
    let mut failed = None;
    for (change, mails) in groups {
        let mails: Vec<Mail> = mails.into_iter().filter(|m| m.account == a.id).collect();
        if mails.is_empty() {
            continue;
        }
        if let Err(e) = backend.change_many(a, &mails, change)
            && failed.is_none()
        {
            failed = Some(e);
        }
    }
    failed.map_or(Ok(()), Err)
}

/// Applies blocked senders, the junk filter's verdicts (`junk`, from
/// `junk::verdicts`), muted conversations and rules to mail that just
/// arrived in `a`'s inbox: by the window as it checks, and by the
/// background monitor while there is no window.
pub fn apply_to_arrivals(
    backend: &Backend,
    a: &Account,
    fresh: &[Mail],
    junk: &JunkSet,
) -> anyhow::Result<()> {
    let org = Organizing::load(&backend.store);
    if fresh.is_empty() || (!org.applies_to_arrivals() && junk.is_empty()) {
        return Ok(());
    }
    let facts = BackendFacts::new(backend, &org, std::slice::from_ref(a));
    let (groups, effects) = facts.with(|facts| {
        (
            org.grouped_changes(fresh, true, facts, junk),
            org.grouped_effects(fresh, true, facts, junk),
        )
    });
    drop(facts);
    crate::manage::rule_effects::carry_out(backend, a, groups, effects, true)
}

/// Applies blocked senders and rules to the mail in every account's inbox
/// now (as cached), not only to mail as it arrives. Returns how many
/// messages were changed; an account whose server refused is reported
/// after the others are done.
pub fn apply_to_inboxes(backend: &Backend, accounts: &[Account]) -> anyhow::Result<usize> {
    let org = Organizing::load(&backend.store);
    let facts = BackendFacts::new(backend, &org, accounts);
    let mut changed = 0;
    let mut failed = None;
    for a in accounts {
        let inbox = backend.store.summaries(&a.id, Folder::Inbox)?;
        let none = JunkSet::default();
        let (groups, effects) = facts.with(|facts| {
            (
                org.grouped_changes(&inbox, false, facts, &none),
                org.grouped_effects(&inbox, false, facts, &none),
            )
        });
        let ids: std::collections::HashSet<&str> = groups
            .iter()
            .flat_map(|(_, ms)| ms.iter().map(|m| m.id.as_str()))
            .chain(effects.iter().map(|(m, _)| m.id.as_str()))
            .collect();
        let count = ids.len();
        drop(ids);
        match crate::manage::rule_effects::carry_out(backend, a, groups, effects, false) {
            Ok(()) => changed += count,
            Err(e) => {
                failed.get_or_insert_with(|| e.context(a.email.clone()));
            }
        }
    }
    match failed {
        Some(e) => Err(e),
        None => Ok(changed),
    }
}

/// A message's identity across folders and labels: its Message-ID, or the
/// cache's id for mail without one.
pub fn mail_key(m: &Mail) -> String {
    if m.message_id.is_empty() {
        m.id.clone()
    } else {
        m.message_id.clone()
    }
}

/// The Message-IDs a message refers to (References and In-Reply-To as
/// cached), each as a conversation key.
fn referenced_keys(m: &Mail) -> impl Iterator<Item = String> + '_ {
    m.references()
        .split_whitespace()
        .map(|r| format!("m:{}", r.trim_matches(|c| c == '<' || c == '>')))
}

/// Removes `m`'s conversation (`key`) from `set` (muted or watched): its
/// own key, and the keys of the messages it refers to, in case it was
/// marked from another message of it.
fn forget_conversation(set: &mut BTreeSet<String>, m: &Mail, key: &str) {
    if set.is_empty() {
        return;
    }
    set.remove(key);
    for k in referenced_keys(m) {
        set.remove(&k);
    }
}

/// A conversation's identity for muting or watching it, worked out from one message
/// alone (new mail is checked against it as it arrives): the conversation
/// it was split or merged into by hand (`threads`), or the server's thread
/// id where it gave one, otherwise the first message the conversation
/// refers to (its start), otherwise the message itself.
pub fn conversation_key(m: &Mail, threads: &ThreadOverrides) -> String {
    let thread = threads.thread_of(m);
    if !thread.is_empty() {
        return format!("t:{}:{}", m.account, thread);
    }
    if let Some(root) = m.references().split_whitespace().next() {
        return format!("m:{}", root.trim_matches(|c| c == '<' || c == '>'));
    }
    if !m.message_id.is_empty() {
        return format!("m:{}", m.message_id.trim_matches(|c| c == '<' || c == '>'));
    }
    format!("id:{}", m.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(id: &str, from: &str, subject: &str, refs: &str) -> Mail {
        let mut m = Mail {
            id: id.into(),
            account: "a".into(),
            from: from.into(),
            subject: subject.into(),
            message_id: format!("<{id}@x>"),
            ..Mail::default()
        };
        m.set_references(refs);
        m
    }

    fn in_folder(id: &str, account: &str, folder: Folder, remote: &str) -> Mail {
        Mail {
            id: id.into(),
            account: account.into(),
            folder,
            remote_folder: remote.into(),
            ..Mail::default()
        }
    }

    /// A folder holds its own mail, that account's only; Starred and All
    /// Mail theirs; and a message listed by another of its Gmail copies is
    /// in the folders its labels name.
    #[test]
    fn folder_refs_hold_their_mail() {
        let projects = FolderRef::new("a", Mailbox::Remote("Projects".into()));
        let inbox = FolderRef::new("a", Folder::Inbox);
        let m = in_folder("1", "a", Folder::Other, "Projects");
        assert!(projects.holds(&m));
        assert!(!inbox.holds(&m));
        assert!(!FolderRef::new("b", Mailbox::Remote("Projects".into())).holds(&m));
        assert!(!FolderRef::new("a", Mailbox::Remote("Project".into())).holds(&m));
        // A standard folder's remote name doesn't make it a server folder.
        let in_inbox = in_folder("2", "a", Folder::Inbox, "INBOX");
        assert!(inbox.holds(&in_inbox));
        assert!(!FolderRef::new("a", Mailbox::Remote("INBOX".into())).holds(&in_inbox));
        // Gmail: listed as its Projects copy, labelled for the inbox too.
        let mut gmail = in_folder("3", "a", Folder::Other, "Work");
        gmail.set_labels(vec!["\\Inbox".into(), "Projects".into()]);
        assert!(inbox.holds(&gmail) && projects.holds(&gmail));
        assert!(!FolderRef::new("a", Folder::Sent).holds(&gmail));
        // Names in IMAP's modified UTF-7 match decoded ones.
        let mut utf7 = in_folder("4", "a", Folder::Inbox, "INBOX");
        utf7.set_labels(vec!["Caf&AOk-".into()]);
        assert!(FolderRef::new("a", Mailbox::Remote("Café".into())).holds(&utf7));
        // Starred and All Mail.
        let mut starred = in_folder("5", "a", Folder::Sent, "Sent");
        starred.starred = true;
        assert!(FolderRef::new("a", Folder::Starred).holds(&starred));
        assert!(!FolderRef::new("a", Folder::Starred).holds(&in_inbox));
        let all = FolderRef::new("a", Folder::All);
        assert!(all.holds(&starred) && all.holds(&m));
        assert!(!all.holds(&in_folder("6", "a", Folder::Drafts, "Drafts")));
        assert!(!FolderRef::new("a", Folder::Other).holds(&m));
    }

    /// Kept as it can be: trimmed, cut short, each folder once, Drafts
    /// and empty names left out, and named by its query when unnamed;
    /// nothing to find is nothing to keep.
    #[test]
    fn saved_searches_are_cleaned_before_keeping() {
        let inbox = FolderRef::new("a", Folder::Inbox);
        let s = SavedSearch {
            name: "  ".into(),
            query: " is:unread ".into(),
            folders: vec![
                inbox.clone(),
                FolderRef::new("a", Folder::Drafts),
                inbox.clone(),
                FolderRef::new("", Folder::Sent),
                FolderRef::new("a", Mailbox::Remote(String::new())),
            ],
        }
        .cleaned()
        .unwrap();
        assert_eq!(s.name, "is:unread");
        assert_eq!(s.query, "is:unread");
        assert_eq!(s.folders, std::slice::from_ref(&inbox));
        assert!(s.scoped() && s.counts_unread());
        assert!(SavedSearch::default().cleaned().is_none());
        let long = SavedSearch {
            name: "é".repeat(MAX_SEARCH_TEXT + 10),
            query: "x".into(),
            folders: (0..MAX_SCOPE + 5)
                .map(|i| FolderRef::new("a", Mailbox::Remote(format!("F{i}"))))
                .collect(),
        }
        .cleaned()
        .unwrap();
        assert_eq!(long.name.chars().count(), MAX_SEARCH_TEXT);
        assert_eq!(long.folders.len(), MAX_SCOPE);
        assert!(
            !long.counts_unread(),
            "a search beyond unread isn't counted"
        );
        // Everything in some folders is counted too; every account's mail isn't.
        let everything = SavedSearch {
            folders: vec![inbox],
            ..SavedSearch::default()
        };
        assert!(everything.counts_unread());
        assert!(
            !SavedSearch {
                query: "is:unread".into(),
                ..SavedSearch::default()
            }
            .counts_unread()
        );
    }

    /// Favorites are added and taken out by the same toggle, move within
    /// the list, and stop at `MAX_FAVORITES`.
    #[test]
    fn favorites_toggle_and_move() {
        let mut org = Organizing::default();
        let inbox = Mailbox::Standard(Folder::Inbox);
        let projects = Mailbox::Remote("Projects".into());
        assert!(org.toggle_favorite("a", &inbox));
        assert!(org.toggle_favorite("a", &projects));
        assert!(org.toggle_favorite("b", &inbox));
        assert!(org.is_favorite("a", &projects));
        assert!(!org.toggle_favorite("", &inbox), "no account, no favorite");
        assert!(org.move_favorite(2, -1));
        assert!(!org.move_favorite(0, -1));
        assert!(!org.move_favorite(2, 1));
        assert!(!org.move_favorite(9, 1));
        assert!(org.move_favorite(0, 10), "moved as far as the list goes");
        assert_eq!(
            org.favorites,
            [
                FolderRef::new("b", inbox.clone()),
                FolderRef::new("a", projects.clone()),
                FolderRef::new("a", inbox.clone()),
            ]
        );
        assert!(!org.toggle_favorite("a", &projects));
        assert!(!org.is_favorite("a", &projects));
        for i in org.favorites.len()..MAX_FAVORITES {
            assert!(org.toggle_favorite("c", &Mailbox::Remote(format!("F{i}"))));
        }
        assert!(!org.toggle_favorite("c", &Mailbox::Remote("more".into())));
        assert_eq!(org.favorites.len(), MAX_FAVORITES);
    }

    /// Renamed server folders are followed, deleted ones forgotten, in the
    /// favorites and virtual folders alike; a virtual folder left without
    /// folders goes.
    #[test]
    fn favorites_and_virtual_folders_follow_their_folders() {
        use crate::manage::model::RemoteFolder;
        let projects = Mailbox::Remote("Projects".into());
        let inside = Mailbox::Remote("Projects/2026".into());
        let mut org = Organizing {
            favorites: vec![
                FolderRef::new("a", projects.clone()),
                FolderRef::new("b", projects.clone()),
            ],
            saved_searches: vec![
                SavedSearch {
                    name: "Both".into(),
                    query: "is:unread".into(),
                    folders: vec![
                        FolderRef::new("a", inside.clone()),
                        FolderRef::new("a", Folder::Inbox),
                    ],
                },
                SavedSearch {
                    name: "Only".into(),
                    query: "from:ana".into(),
                    folders: vec![FolderRef::new("a", projects.clone())],
                },
                SavedSearch {
                    name: "Everywhere".into(),
                    query: "report".into(),
                    folders: vec![],
                },
            ],
            ..Organizing::default()
        };
        let moved = [
            ("Projects".to_owned(), "Work".to_owned()),
            ("Projects/2026".to_owned(), "Work/2026".to_owned()),
        ];
        assert!(org.follow_renames("a", &moved));
        assert!(!org.follow_renames("a", &moved), "nothing left to follow");
        assert_eq!(org.favorites[0].mailbox, Mailbox::Remote("Work".into()));
        assert_eq!(
            org.favorites[1].mailbox, projects,
            "another account's stays"
        );
        assert_eq!(
            org.saved_searches[0].folders[0].mailbox,
            Mailbox::Remote("Work/2026".into())
        );
        // Work and Work/2026 deleted.
        let left = [RemoteFolder {
            name: "Other".into(),
            ..RemoteFolder::default()
        }];
        assert!(org.forget_missing("a", &left));
        assert!(!org.forget_missing("a", &left));
        assert_eq!(org.favorites, [FolderRef::new("b", projects)]);
        let names: Vec<&str> = org.saved_searches.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Both", "Everywhere"]);
        assert_eq!(
            org.saved_searches[0].folders,
            [FolderRef::new("a", Folder::Inbox)]
        );
    }

    /// References made on another device (its own account ids) find this
    /// device's account by address, where exactly one has it; this
    /// device's note theirs; references are one by id and mailbox.
    #[test]
    fn folder_refs_find_accounts_of_other_devices_by_address() {
        let account = |id: &str, email: &str| {
            let mut a = Account::new(crate::manage::model::Provider::Imap);
            a.id = id.into();
            a.email = email.into();
            a
        };
        let here = [
            account("here-work", "Work@Example.com"),
            account("here-a", "same@example.com"),
            account("here-b", "same@example.com"),
        ];
        let foreign = |id: &str, email: &str, mailbox: Mailbox| FolderRef {
            email: email.into(),
            ..FolderRef::new(id, mailbox)
        };
        let projects = Mailbox::Remote("Projects".into());
        let mut org = Organizing {
            favorites: vec![
                foreign("there-work", "work@example.com", projects.clone()),
                // The same folder, already this device's: one is kept.
                FolderRef::new("here-work", projects.clone()),
                foreign("there-same", "same@example.com", Folder::Inbox.into()),
                foreign("there-gone", "gone@example.com", Folder::Inbox.into()),
                FolderRef::new("there-old", Folder::Inbox),
            ],
            saved_searches: vec![SavedSearch {
                name: "Work".into(),
                query: String::new(),
                folders: vec![foreign(
                    "there-work",
                    "work@example.com",
                    Folder::Sent.into(),
                )],
            }],
            ..Organizing::default()
        };
        assert!(org.adopt_accounts(&here));
        assert!(!org.adopt_accounts(&here), "nothing more to adopt");
        let ids: Vec<&str> = org.favorites.iter().map(|f| f.account.as_str()).collect();
        assert_eq!(ids, ["here-work", "there-same", "there-gone", "there-old"]);
        assert_eq!(org.favorites[0].email, "work@example.com");
        assert_eq!(org.saved_searches[0].folders[0].account, "here-work");
        // Equal whatever address they note; kept with it when saved.
        assert_eq!(
            FolderRef::new("here-work", projects.clone()),
            org.favorites[0]
        );
        let json = serde_json::to_string(&org.favorites[0]).unwrap();
        assert!(json.contains(r#""email":"work@example.com""#), "{json}");
        assert!(
            !serde_json::to_string(&org.favorites[3])
                .unwrap()
                .contains("email")
        );
    }

    /// Favorites and virtual folders saved by a later version, with a kind
    /// of mailbox not known here, cost only themselves; too many are cut
    /// to the limits when read.
    #[test]
    fn folder_refs_are_read_leniently_and_bounded() {
        let json = r#"{"threaded":true,
            "favorites":[{"account":"a","mailbox":{"Standard":"Inbox"}},
                         {"account":"a","mailbox":{"Smart":"x"}},
                         {"account":"a","mailbox":{"Remote":"Projects"}}],
            "saved_searches":[{"name":"Old","query":"report"},
                              {"name":"Mixed","query":"","folders":[{"account":"a","mailbox":{"Smart":"x"}},{"account":"a","mailbox":{"Standard":"Sent"}}]},
                              {"name":"Null","query":"q","folders":null}]}"#;
        let org: Organizing = serde_json::from_str(json).unwrap();
        assert!(org.threaded);
        assert_eq!(
            org.favorites,
            [
                FolderRef::new("a", Folder::Inbox),
                FolderRef::new("a", Mailbox::Remote("Projects".into()))
            ]
        );
        assert!(!org.saved_searches[0].scoped());
        assert_eq!(
            org.saved_searches[1].folders,
            [FolderRef::new("a", Folder::Sent)]
        );
        assert!(!org.saved_searches[2].scoped());
        // Unscoped searches are written as before.
        let written = serde_json::to_string(&org.saved_searches[0]).unwrap();
        assert_eq!(written, r#"{"name":"Old","query":"report"}"#);
        let many = Organizing {
            favorites: (0..MAX_FAVORITES + 3)
                .map(|i| FolderRef::new("a", Mailbox::Remote(format!("F{i}"))))
                .chain([FolderRef::new("a", Mailbox::Remote("F0".into()))])
                .collect(),
            saved_searches: (0..MAX_SAVED_SEARCHES + 3)
                .map(|i| SavedSearch {
                    name: String::new(),
                    query: format!("q{i}"),
                    folders: vec![],
                })
                .chain([SavedSearch::default()])
                .collect(),
            ..Organizing::default()
        }
        .bounded();
        assert_eq!(many.favorites.len(), MAX_FAVORITES);
        assert_eq!(many.saved_searches.len(), MAX_SAVED_SEARCHES);
        assert_eq!(many.saved_searches[3].name, "q3");
    }

    /// The table's settings never cost the rest: saved before there was a
    /// table, or by a later version with views and columns this one
    /// doesn't know, the rules and the rest are still read.
    #[test]
    fn the_list_view_is_read_without_losing_the_rest() {
        use crate::manage::list_columns::{ColumnKind, Columns, ListView};
        let before: Organizing =
            serde_json::from_str(r#"{"threaded":true,"density":"compact"}"#).unwrap();
        assert!(before.threaded);
        assert_eq!(before.view, ListView::Cards);
        assert_eq!(before.columns, Columns::default());
        let later: Organizing = serde_json::from_str(
            r#"{"blocked":["a@b.test"],"view":"gallery",
                "columns":[{"kind":"thumbnail","width":90},{"kind":"size","width":100}]}"#,
        )
        .unwrap();
        assert_eq!(later.blocked, ["a@b.test"]);
        assert_eq!(later.view, ListView::Cards);
        assert_eq!(
            later
                .columns
                .list()
                .iter()
                .map(|c| c.kind)
                .collect::<Vec<_>>(),
            [ColumnKind::Size]
        );
        let mut table = Organizing {
            view: ListView::Table,
            ..Organizing::default()
        };
        table.columns.toggle(ColumnKind::Folder);
        let json = serde_json::to_string(&table).unwrap();
        assert_eq!(serde_json::from_str::<Organizing>(&json).unwrap(), table);
    }

    #[test]
    fn junk_goes_to_spam_before_any_rule_but_after_blocking() {
        let o = Organizing {
            rules: vec![Rule::simple(RuleField::From, "shop", RuleAction::Star)],
            blocked: vec!["@blocked.test".into()],
            ..Organizing::default()
        };
        let junk = JunkSet::of(&["1", "2"], true);
        let m = mail("1", "deals@shop.test", "Sale", "");
        assert_eq!(
            o.changes(&m, true, &Facts::default(), &junk),
            vec![Change::Read(true), Change::Move(Folder::Junk)]
        );
        // Blocked senders still go to Trash.
        let blocked = mail("2", "x@blocked.test", "Hi", "");
        assert_eq!(
            o.changes(&blocked, true, &Facts::default(), &junk),
            vec![Change::Read(true), Change::Move(Folder::Trash)]
        );
        // Mail not judged junk takes the rules as before.
        let other = mail("3", "deals@shop.test", "Sale", "");
        assert_eq!(
            o.changes(&other, true, &Facts::default(), &junk),
            vec![Change::Star(true)]
        );
    }

    #[test]
    fn blocked_addresses_and_domains() {
        let mut o = Organizing::default();
        assert!(o.toggle_block("Spam@Example.com"));
        o.blocked.push("@junk.test".into());
        assert!(o.is_blocked("spam@example.com"));
        assert!(o.is_blocked("x@mail.junk.test"));
        assert!(!o.is_blocked("x@notjunk.test"));
        assert!(!o.toggle_block("spam@example.com"));
        assert!(!o.is_blocked("spam@example.com"));
    }

    #[test]
    fn rules_mark_before_they_move() {
        let o = Organizing {
            rules: vec![
                Rule::simple(
                    RuleField::Subject,
                    "invoice",
                    RuleAction::MoveTo("Bills".into()),
                ),
                Rule::simple(RuleField::From, "shop", RuleAction::Star),
            ],
            ..Organizing::default()
        };
        let m = mail("1", "billing@shop.test", "Your invoice", "");
        assert_eq!(
            o.arrival_changes(&m),
            vec![Change::Star(true), Change::MoveTo("Bills".into())]
        );
    }

    #[test]
    fn existing_mail_takes_rules_but_not_mutes() {
        let mut o = Organizing {
            rules: vec![Rule::simple(RuleField::From, "shop", RuleAction::Archive)],
            ..Organizing::default()
        };
        let mut m = mail("1", "news@shop.test", "Sale", "");
        m.unread = true;
        o.muted.insert(o.conversation_key(&m));
        // Arriving, it's read, and carries the mute on (RFC 9979 §7.6).
        assert_eq!(
            o.arrival_changes(&m),
            vec![
                Change::Read(true),
                Change::Keywords {
                    add: Keywords::MUTED,
                    remove: Keywords::NONE
                },
                Change::Move(Folder::Archive)
            ]
        );
        assert_eq!(o.existing_changes(&m), vec![Change::Move(Folder::Archive)]);
        // Grouped, one request per change; what's done already is left.
        let mut read = mail("2", "news@shop.test", "Sale", "");
        read.unread = false;
        let mut archived = mail("3", "news@shop.test", "Sale", "");
        archived.folder = Folder::Archive;
        let groups = o.grouped_changes(
            &[m.clone(), read, archived],
            true,
            &Facts::default(),
            &JunkSet::default(),
        );
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].0, Change::Read(true));
        assert_eq!(groups[0].1.len(), 1, "read mail isn't marked again");
        assert!(matches!(groups[1].0, Change::Keywords { .. }));
        assert_eq!(groups[1].1.len(), 1, "only the muted conversation's");
        assert_eq!(groups[2].0, Change::Move(Folder::Archive));
        assert_eq!(groups[2].1.len(), 2, "archived mail isn't moved again");
        o.rules[0].enabled = false;
        o.muted.clear();
        assert!(!o.applies_to_arrivals());
    }

    #[test]
    fn older_rules_read_as_one_condition_and_one_action() {
        let old = r#"{"field":"subject","contains":"Invoice","action":{"move_to":"Bills"},"account":"","enabled":true}"#;
        let rule: Rule = serde_json::from_str(old).unwrap();
        assert_eq!(
            rule,
            Rule::simple(
                RuleField::Subject,
                "Invoice",
                RuleAction::MoveTo("Bills".into())
            )
        );
        // Saved again in the newer shape, and read back the same.
        let json = serde_json::to_string(&rule).unwrap();
        assert!(json.contains("conditions") && !json.contains("contains\":\"Invoice"));
        assert_eq!(serde_json::from_str::<Rule>(&json).unwrap(), rule);
        let org: Organizing = serde_json::from_str(&format!(r#"{{"rules":[{old}]}}"#)).unwrap();
        assert_eq!(org.rules.len(), 1);
    }

    #[test]
    fn several_conditions_and_actions() {
        let mut big = mail("1", "Billing <billing@shop.test>", "Your invoice #42", "");
        big.size = 900 * 1024;
        big.has_attachments = true;
        big.unread = true;
        let mut rule = Rule {
            conditions: vec![
                Condition {
                    field: RuleField::From,
                    op: RuleOp::EndsWith,
                    value: "@shop.test".into(),
                    ..Condition::default()
                },
                Condition {
                    field: RuleField::Subject,
                    op: RuleOp::Regex,
                    value: r"invoice #\d+".into(),
                    ..Condition::default()
                },
                Condition {
                    field: RuleField::Size,
                    op: RuleOp::Over,
                    value: "500".into(),
                    ..Condition::default()
                },
                Condition {
                    field: RuleField::Attachment,
                    ..Condition::default()
                },
            ],
            actions: vec![
                RuleAction::Label("Bills".into()),
                RuleAction::MarkRead,
                RuleAction::Archive,
            ],
            enabled: true,
            ..Rule::default()
        };
        assert_eq!(rule.problem(), None);
        let o = Organizing {
            rules: vec![rule.clone()],
            ..Organizing::default()
        };
        assert_eq!(
            o.arrival_changes(&big),
            vec![
                Change::Label("Bills".into(), true),
                Change::Read(true),
                Change::Move(Folder::Archive)
            ]
        );
        // All must hold…
        let small = Mail {
            size: 10 * 1024,
            ..big.clone()
        };
        assert!(!rule.matches(&small));
        // …or one, with `any`.
        rule.any = true;
        assert!(rule.matches(&small));
        assert!(!rule.matches(&mail("2", "x@other.test", "hello", "")));
        // Negated: without attachments.
        let none = Condition {
            field: RuleField::Attachment,
            negate: true,
            ..Condition::default()
        };
        assert!(none.holds(&mail("3", "a@b.test", "s", ""), &Facts::default()));
        assert!(!none.holds(&big, &Facts::default()));
        assert!(rule.describe().contains("Bills"));
    }

    #[test]
    fn headers_and_categories_come_from_facts() {
        let m = mail("1", "news@shop.test", "Sale", "");
        let header = Condition {
            field: RuleField::Header,
            header: "X-Mailer".into(),
            op: RuleOp::Contains,
            value: "campaign".into(),
            ..Condition::default()
        };
        assert!(
            !header.holds(&m, &Facts::default()),
            "not downloaded: no header"
        );
        let lookup =
            |_: &Mail, name: &str| (name == "x-mailer").then(|| "Campaign Monitor".to_owned());
        assert!(header.holds(
            &m,
            &Facts {
                header: Some(&lookup),
                ..Facts::default()
            }
        ));
        let category = Condition {
            field: RuleField::Category,
            op: RuleOp::Is,
            value: "promotions".into(),
            ..Condition::default()
        };
        assert!(!category.holds(&m, &Facts::default()));
        let promo = |_: &Mail| Category::Promotions;
        assert!(category.holds(
            &m,
            &Facts {
                category: Some(&promo),
                ..Facts::default()
            }
        ));
        let o = Organizing {
            rules: vec![Rule {
                conditions: vec![category],
                actions: vec![RuleAction::Silence],
                enabled: true,
                ..Rule::default()
            }],
            ..Organizing::default()
        };
        assert!(o.wants_category());
        let facts = Facts {
            category: Some(&promo),
            ..Facts::default()
        };
        assert!(o.silenced_with(&m, &facts));
        assert!(
            o.changes(&m, true, &facts, &JunkSet::default()).is_empty(),
            "silence changes nothing on the server"
        );
        assert_eq!(
            header_in(
                b"From: a@b.test\r\nX-Mailer: Campaign\r\n Monitor\r\n\r\nbody",
                "x-mailer"
            )
            .as_deref(),
            Some("Campaign Monitor")
        );
    }

    #[test]
    fn effects_are_planned_beside_the_servers_changes() {
        let m = mail("1", "news@shop.test", "Invoice", "");
        let o = Organizing {
            rules: vec![
                Rule {
                    actions: vec![
                        RuleAction::CopyTo("Bills".into()),
                        RuleAction::Forward("me@example.org".into()),
                        RuleAction::PlaySound(Sound::Builtin(crate::manage::sounds::Builtin::Bell)),
                        RuleAction::MarkRead,
                    ],
                    ..Rule::simple(RuleField::Subject, "invoice", RuleAction::Star)
                },
                Rule::simple(RuleField::From, "shop", RuleAction::DeleteForever),
                // A later move: the deletion was the one move.
                Rule::simple(RuleField::From, "shop", RuleAction::Archive),
            ],
            ..Organizing::default()
        };
        let plan = o.plan(&m, true, &Facts::default(), &JunkSet::default());
        assert_eq!(plan.changes, vec![Change::Read(true)]);
        assert_eq!(
            plan.effects,
            vec![
                RuleAction::CopyTo("Bills".into()),
                RuleAction::Forward("me@example.org".into()),
                RuleAction::PlaySound(Sound::Builtin(crate::manage::sounds::Builtin::Bell)),
                RuleAction::DeleteForever,
            ]
        );
        // Deleted for good: not announced.
        assert!(o.silenced(&m));
        // Apply Rules Now makes no sound.
        let existing = o.grouped_effects(
            std::slice::from_ref(&m),
            false,
            &Facts::default(),
            &JunkSet::default(),
        );
        assert_eq!(existing.len(), 1);
        assert!(
            !existing[0]
                .1
                .iter()
                .any(|a| matches!(a, RuleAction::PlaySound(_)))
        );
        // Blocked senders and junk have no effects.
        let blocked = Organizing {
            blocked: vec!["@shop.test".into()],
            ..o.clone()
        };
        assert!(
            blocked
                .plan(&m, true, &Facts::default(), &JunkSet::default())
                .effects
                .is_empty()
        );
        let junk = JunkSet::of(&["1"], true);
        assert!(
            o.plan(&m, true, &Facts::default(), &junk)
                .effects
                .is_empty()
        );
        // Two moves in one rule, deletion among them, are refused.
        let two = Rule {
            actions: vec![RuleAction::Archive, RuleAction::DeleteForever],
            ..Rule::simple(RuleField::From, "x", RuleAction::Star)
        };
        assert!(two.problem().is_some());
    }

    #[test]
    fn rules_after_sending_apply_only_to_sent_mail() {
        let m = mail("1", "me@example.com", "Quote", "");
        let sent = Rule {
            when: RuleWhen::Sent,
            ..Rule::simple(
                RuleField::Subject,
                "quote",
                RuleAction::Label("Quotes".into()),
            )
        };
        let o = Organizing {
            rules: vec![
                sent.clone(),
                Rule::simple(RuleField::Subject, "quote", RuleAction::Trash),
            ],
            ..Organizing::default()
        };
        assert_eq!(
            o.sent_plan(&m, &Facts::default()).changes,
            vec![Change::Label("Quotes".into(), true)]
        );
        assert_eq!(o.arrival_changes(&m), vec![Change::Move(Folder::Trash)]);
        assert!(o.applies_after_sending());
        let only_sent = Organizing {
            rules: vec![sent.clone()],
            ..Organizing::default()
        };
        assert!(!only_sent.applies_to_arrivals());
        assert!(only_sent.arrival_changes(&m).is_empty());
        // Replying to yourself, or Spam, makes no sense after sending.
        for action in [
            RuleAction::AutoReply("Away".into()),
            RuleAction::Spam,
            RuleAction::Silence,
        ] {
            let bad = Rule {
                actions: vec![action],
                ..sent.clone()
            };
            assert!(bad.problem().is_some());
        }
        assert_eq!(sent.problem(), None);
        assert!(sent.describe().starts_with("After sending"));
        // Saved and read back, as `when` and the new actions say.
        let all = Rule {
            actions: vec![
                RuleAction::Forward("a@example.org".into()),
                RuleAction::Redirect("b@example.org".into()),
                RuleAction::CopyTo("Copies".into()),
                RuleAction::DeleteForever,
                RuleAction::PlaySound(Sound::Builtin(crate::manage::sounds::Builtin::Ping)),
                RuleAction::RunCommand("notify-send 'Sent'".into()),
            ],
            ..sent.clone()
        };
        let json = serde_json::to_string(&all).unwrap();
        assert!(json.contains(r#""when":"sent""#), "{json}");
        assert!(json.contains(r#""delete_forever""#), "{json}");
        assert_eq!(serde_json::from_str::<Rule>(&json).unwrap(), all);
        let arriving =
            serde_json::to_string(&Rule::simple(RuleField::From, "x", RuleAction::Star)).unwrap();
        assert!(!arriving.contains("when"), "arriving is the default");
    }

    #[test]
    fn new_actions_check_what_they_are_given() {
        let ok = |a: RuleAction| a.problem().is_none();
        assert!(ok(RuleAction::Forward(
            "a@example.org, B <b@example.org>".into()
        )));
        assert!(!ok(RuleAction::Forward(String::new())));
        assert!(!ok(RuleAction::Redirect("not an address".into())));
        assert!(!ok(RuleAction::Redirect("a@localhost".into())));
        let many: Vec<String> = (0..=MAX_RULE_RECIPIENTS)
            .map(|i| format!("p{i}@example.org"))
            .collect();
        assert!(!ok(RuleAction::Forward(many.join(", "))));
        assert_eq!(
            rule_recipients("A <a@example.org>, a@example.org, b@example.org"),
            Ok(vec!["a@example.org".to_owned(), "b@example.org".to_owned()])
        );
        assert!(!ok(RuleAction::CopyTo(" ".into())));
        assert!(!ok(RuleAction::AutoReply(String::new())));
        if crate::manage::rule_effects::commands::AVAILABLE {
            assert!(ok(RuleAction::RunCommand("notify-send 'New mail'".into())));
            assert!(!ok(RuleAction::RunCommand(
                "notify-send 'unfinished".into()
            )));
            assert!(!ok(RuleAction::RunCommand("  ".into())));
            assert!(!ok(RuleAction::RunCommand("x".repeat(MAX_COMMAND_LEN + 1))));
        }
        assert!(
            RuleAction::RunCommand("x".repeat(500))
                .label()
                .chars()
                .count()
                < 100
        );
    }

    #[test]
    fn extensions_are_effects_named_by_their_id() {
        let ext = RuleAction::RunExtension("logseq".into());
        assert!(ext.is_effect());
        assert!(ext.change().is_none());
        assert!(!ext.moves());
        assert!(ext.on_existing() && ext.after_sending());
        assert_eq!(ext.extension(), Some("logseq"));
        if crate::manage::rule_effects::extensions::AVAILABLE {
            assert_eq!(ext.problem(), None);
            for bad in ["", "../logseq", "Logseq", "a b"] {
                assert!(
                    RuleAction::RunExtension(bad.into()).problem().is_some(),
                    "{bad:?}"
                );
            }
        } else {
            assert!(ext.problem().is_some());
        }
        let rule = Rule::simple(RuleField::Subject, "invoice", ext.clone());
        assert_eq!(rule.extensions().collect::<Vec<_>>(), vec!["logseq"]);
        let json = serde_json::to_string(&rule).unwrap();
        assert!(json.contains(r#"{"run_extension":"logseq"}"#), "{json}");
        assert_eq!(serde_json::from_str::<Rule>(&json).unwrap(), rule);
        // Planned as an effect carried out here, not a server change.
        let o = Organizing {
            rules: vec![rule],
            ..Organizing::default()
        };
        let m = mail("1", "billing@shop.test", "Invoice 42", "");
        let plan = o.plan(&m, true, &Facts::default(), &JunkSet::default());
        assert!(plan.changes.is_empty());
        assert_eq!(plan.effects, vec![ext]);
    }

    #[test]
    fn stop_and_one_move() {
        let m = mail("1", "news@shop.test", "Sale", "");
        let mut o = Organizing {
            rules: vec![
                Rule {
                    stop: true,
                    ..Rule::simple(RuleField::From, "shop", RuleAction::MoveTo("Shops".into()))
                },
                Rule::simple(RuleField::Subject, "sale", RuleAction::Star),
            ],
            ..Organizing::default()
        };
        assert_eq!(o.arrival_changes(&m), vec![Change::MoveTo("Shops".into())]);
        o.rules[0].stop = false;
        o.rules
            .push(Rule::simple(RuleField::Anywhere, "sale", RuleAction::Trash));
        assert_eq!(
            o.arrival_changes(&m),
            vec![Change::Star(true), Change::MoveTo("Shops".into())]
        );
        let two = Rule {
            actions: vec![RuleAction::Archive, RuleAction::Trash],
            ..Rule::simple(RuleField::From, "x", RuleAction::Star)
        };
        assert!(two.problem().is_some());
        let bad = Rule::simple(RuleField::Subject, "(", RuleAction::Star);
        let bad = Rule {
            conditions: vec![Condition {
                op: RuleOp::Regex,
                ..bad.conditions[0].clone()
            }],
            ..bad
        };
        assert!(bad.problem().is_some());
        assert!(!bad.matches(&m));
    }

    /// A conversation muted or followed through its messages' keywords
    /// (RFC 9979), by another mail app, is muted or watched here: new mail
    /// in it is read or announced, and followed wins over muted. `$notify`
    /// is announced as watched mail is.
    #[test]
    fn keywords_mute_and_follow_conversations() {
        let mut root = mail("1", "alex@studio.test", "Plans", "");
        root.set_keywords(Keywords::MUTED);
        let mut reply = mail("2", "sam@else.test", "Re: Plans", "<1@x>");
        reply.unread = true;
        let mut o = Organizing::default();
        o.overlay.marks = Arc::new(ThreadMarks::of(
            std::slice::from_ref(&root),
            &ThreadOverrides::default(),
        ));
        assert!(o.is_muted(&root) && o.is_muted(&reply) && o.silenced(&reply));
        assert_eq!(
            o.arrival_changes(&reply),
            [
                Change::Read(true),
                Change::Keywords {
                    add: Keywords::MUTED,
                    remove: Keywords::NONE
                }
            ]
        );
        // Muted here and written to the server: once the server shows it,
        // its keyword going away elsewhere unmutes it here too.
        let mut here = Organizing::default();
        assert!(here.toggle_mute(&reply));
        let key = here.conversation_key(&reply);
        here.mirrored.insert(key.clone(), false);
        assert!(!here.follow_marks(), "not shown yet: kept, unconfirmed");
        here.overlay.marks = o.overlay.marks.clone();
        assert!(here.follow_marks() && here.mirrored[&key]);
        here.overlay.marks = Arc::default();
        assert!(here.follow_marks());
        assert!(!here.is_muted(&reply) && here.muted.is_empty() && here.mirrored.is_empty());
        let mut followed = mail("3", "kim@studio.test", "Re: Plans", "<1@x>");
        followed.set_keywords(Keywords::FOLLOWED);
        o.overlay.marks = Arc::new(ThreadMarks::of(
            &[root.clone(), followed],
            &ThreadOverrides::default(),
        ));
        assert!(!o.is_muted(&reply) && o.is_watched(&reply) && o.forces(&reply));
        let mut notify = mail("4", "ops@else.test", "Outage", "");
        assert!(!o.forces(&notify));
        notify.set_keywords(Keywords::NOTIFY);
        assert!(o.forces(&notify));
    }

    #[test]
    fn watched_conversations_are_announced_and_exclude_muting() {
        let root = mail("1", "alex@studio.test", "Plans", "");
        let mut reply = mail("2", "sam@else.test", "Re: Plans", "<1@x>");
        reply.unread = true;
        let other = mail("3", "alex@studio.test", "Other", "");
        let mut o = Organizing {
            rules: vec![Rule::simple(
                RuleField::Subject,
                "plans",
                RuleAction::Silence,
            )],
            ..Organizing::default()
        };
        assert!(
            o.silenced(&reply),
            "the rule keeps it quiet before watching"
        );
        assert!(o.toggle_watch(&root));
        // Replies, found by what they refer to, are in it; others aren't.
        assert!(o.is_watched(&reply) && o.forces(&reply));
        assert!(!o.is_watched(&other));
        assert!(!o.silenced(&reply), "watching overrides silencing rules");
        // Watching marks new mail `$followed` (RFC 9979 §7.2), and
        // nothing else: the rules still apply.
        assert_eq!(
            o.arrival_changes(&reply),
            [Change::Keywords {
                add: Keywords::FOLLOWED,
                remove: Keywords::NONE
            }]
        );
        // Blocked senders stay blocked, watched or not.
        o.blocked.push("@else.test".into());
        assert!(!o.forces(&reply) && o.silenced(&reply));
        o.blocked.clear();
        // Muting, from a reply, stops watching; watching again unmutes.
        assert!(o.toggle_mute(&reply));
        assert!(o.is_muted(&root) && !o.is_watched(&root) && o.watched.is_empty());
        assert!(o.silenced(&reply));
        assert!(o.toggle_watch(&reply));
        assert!(!o.is_muted(&root) && o.muted.is_empty() && o.is_watched(&root));
        // Stopped from the start of it, though watched from a reply.
        let mut o2 = Organizing::default();
        o2.toggle_watch(&reply);
        assert!(!o2.toggle_watch(&root));
        assert!(o2.watched.is_empty() && !o2.is_watched(&reply));
        // Saved alongside the rest; settings saved before it load empty.
        let json = serde_json::to_string(&o).unwrap();
        let back: Organizing = serde_json::from_str(&json).unwrap();
        assert_eq!(back, o);
        let old: Organizing = serde_json::from_str(r#"{"muted":["m:1@x"]}"#).unwrap();
        assert!(old.watched.is_empty() && old.is_muted(&reply));
    }
}
