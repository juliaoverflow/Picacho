//! Account operations serialize protocol work and commit results to the local cache.
use crate::manage::status::{AccessFailure, SignInStep};
use crate::manage::{
    model::*,
    store::{self, Prefetch, Store},
};
use crate::sync::imap_session::{ImapError, ImapResult};
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use zeroize::Zeroize;

use crate::sync::transport::*;
#[path = "connection.rs"]
mod connection;
use connection::{Connection, Limits};
#[path = "watch.rs"]
mod watch;
use watch::{ProtonNotice, Watcher};
#[path = "offline.rs"]
pub(crate) mod offline;
#[path = "outbox.rs"]
pub mod outbox;
#[path = "snooze.rs"]
pub(crate) mod snooze;
pub use snooze::Snoozed;
#[path = "follow_up.rs"]
pub mod follow_up;
#[path = "headless_drafts.rs"]
pub mod headless_drafts;
#[path = "journal.rs"]
pub mod journal;
#[path = "message_notes.rs"]
pub mod message_notes;
#[path = "notes.rs"]
pub(crate) mod notes;
#[path = "settings_sync.rs"]
pub mod settings_sync;
#[path = "shared.rs"]
pub(crate) mod shared;
#[path = "team.rs"]
pub mod team;
pub use follow_up::FollowUp;
#[path = "undo.rs"]
mod undo;
pub use undo::Moved;
#[path = "calendar_edits.rs"]
pub mod calendar_edits;
#[path = "imip_items.rs"]
mod imip_items;
#[path = "remote_search.rs"]
mod remote_search;
#[path = "retention.rs"]
pub mod retention;
#[path = "server_thread.rs"]
pub mod server_thread;
pub use remote_search::ServerResults;
#[path = "android_bridge.rs"]
pub mod android_bridge;
#[path = "archive.rs"]
pub mod archive;
#[path = "backup.rs"]
pub mod backup;
/// Booking pages at Cal.com, Nextcloud and Proton, and links kept by hand.
#[path = "booking_links.rs"]
pub mod booking_links;
#[path = "calendar.rs"]
pub mod calendar;
#[path = "calendar_files.rs"]
pub mod calendar_files;
#[path = "contact_merge.rs"]
pub mod contact_merge;
#[path = "contacts.rs"]
pub mod contacts;
#[path = "crl_files.rs"]
pub mod crl_files;
#[path = "dav_accounts.rs"]
pub mod dav_accounts;
#[path = "dav_server.rs"]
pub mod dav_server;
#[path = "detach.rs"]
pub mod detach;
#[path = "ios_bridge.rs"]
pub mod ios_bridge;
#[path = "ios_rows.rs"]
pub(crate) mod ios_rows;
#[path = "local_folders.rs"]
pub mod local_folders;
/// Meeting polls answered by mail, and the invitation sent once settled.
#[path = "meeting_polls.rs"]
pub mod meeting_polls;
#[path = "oauth_sign_in.rs"]
mod oauth_sign_in;
/// Company pages and keep-in-touch reminders.
#[path = "relationships.rs"]
pub mod relationships;
/// Focus time blocked out for mail and tasks, time zones, and free times.
#[path = "scheduling.rs"]
pub mod scheduling;
#[path = "source_certificates.rs"]
mod source_certificates;
#[path = "storage.rs"]
pub mod storage;
pub use detach::DetachTo;
#[path = "extras.rs"]
mod extras;
#[path = "live_context.rs"]
mod live_context;
#[path = "mailbox_acl.rs"]
pub mod mailbox_acl;
#[path = "rule_ops.rs"]
mod rule_ops;
#[path = "rules_enforcement.rs"]
mod rules_enforcement;
pub(crate) use rule_ops::own_addresses;
#[path = "google_pim.rs"]
mod google_pim;
#[path = "importers/mod.rs"]
pub mod importers;
#[path = "large.rs"]
mod large;
#[path = "mail_files.rs"]
pub mod mail_files;
#[path = "mail_move.rs"]
pub mod mail_move;
#[path = "opened.rs"]
pub mod opened;
#[path = "pim_sharing.rs"]
mod pim_sharing;
#[path = "pim_sources.rs"]
pub mod pim_sources;
#[path = "proton.rs"]
mod proton;
#[path = "proton_apps.rs"]
pub mod proton_apps;
#[path = "proton_contacts.rs"]
pub mod proton_contacts;
#[path = "proton_extras.rs"]
pub mod proton_extras;
#[path = "proton_security.rs"]
pub mod proton_security;
#[path = "reply_files.rs"]
pub mod reply_files;
#[path = "sender_pictures.rs"]
pub mod sender_pictures;
#[path = "tuta.rs"]
mod tuta;
#[path = "tuta_addresses.rs"]
mod tuta_addresses;
#[path = "tuta_drive.rs"]
pub mod tuta_drive;
#[path = "tuta_filters.rs"]
mod tuta_filters;
#[path = "tuta_labels.rs"]
mod tuta_labels;
#[path = "tuta_lists.rs"]
mod tuta_lists;
#[path = "tuta_reports.rs"]
pub mod tuta_reports;
#[path = "tuta_security.rs"]
pub mod tuta_security;
#[path = "tuta_send.rs"]
pub mod tuta_send;
#[path = "tuta_stars.rs"]
mod tuta_stars;
#[path = "tuta_templates.rs"]
pub mod tuta_templates;
pub use proton::ProtonDriveSharer;
pub use tuta_drive::TutaDriveSharer;
#[path = "proton_push.rs"]
mod proton_push;
/// Proton's pushes through a self-hosted push relay that takes them.
#[path = "proton_relay.rs"]
pub mod proton_relay;
#[path = "redirect.rs"]
pub mod redirect;
#[path = "zero_access.rs"]
mod zero_access;
pub use proton_push::ProtonPushed;
#[path = "api_filters.rs"]
mod api_filters;
#[path = "api_parts.rs"]
mod api_parts;
use api_parts::{apart_mail, apart_text, api_whole_most};

/// A POP3 message as parsed (`parse_message`), dated when the provider's
/// server received it (`mime::received_at`) rather than when its sender
/// says it was written, as IMAP's INTERNALDATE dates mail: so it sorts by
/// arrival, and scheduled delivery (`delivery`) can't be skipped by a
/// backdated `Date` header. Messages without a usable `Received` keep
/// their `Date`.
fn parse_pop(raw: &[u8], a: &Account, id: &str, folder: Folder, number: u32) -> Result<Mail> {
    let mut m = parse_message(raw, a, id, folder, "INBOX", number)?;
    if let Some(at) = crate::sync::mime::received_at(raw, chrono::Utc::now().timestamp()) {
        m.date = at;
    }
    Ok(m)
}
#[path = "activesync.rs"]
mod activesync;
/// WebDAV Push for CalDAV and CardDAV sources, through the same distributor.
#[path = "dav_push.rs"]
pub mod dav_push;
#[path = "ews.rs"]
mod ews;
#[path = "gmail.rs"]
mod gmail;
/// Gmail's notifications through the push relay (its Cloud Pub/Sub topic).
#[path = "gmail_push.rs"]
pub mod gmail_push;
#[path = "graph.rs"]
mod graph;
/// Microsoft Graph's change notifications through the push relay.
#[path = "graph_push.rs"]
pub mod graph_push;
#[path = "jmap.rs"]
mod jmap;
/// JMAP push subscriptions through the platform's push distributor.
#[path = "jmap_push.rs"]
pub mod jmap_push;
/// Instant notifications through a self-hosted push relay, and the
/// distributor's callbacks for every account it pushes for.
#[path = "relay_push.rs"]
pub mod relay_push;
/// Tuta's notification stream, followed by the push relay.
#[path = "tuta_push.rs"]
pub mod tuta_push;
pub use crate::sync::fido::{Method as KeyMethod, NeedsPin, Prompt as KeyPrompt};
pub use extras::{KeptSearch, MailboxOrder, ServerNotes};
pub use jmap::HeldSubmission;
pub use live_context::{LiveEvent, LiveQuery};
pub use proton::ProtonNext;
#[cfg(test)]
#[path = "dovecot_tests.rs"]
mod dovecot_tests;
#[cfg(test)]
#[path = "incremental_tests.rs"]
mod incremental_tests;
#[cfg(test)]
#[path = "pinal_tests.rs"]
mod pinal_tests;
#[cfg(test)]
#[path = "protocol_tests.rs"]
mod protocol_tests;
/// How far an account's background downloads read its mail: whole with
/// Download attachments too, else its text alone, apart from the
/// attachments (IMAP's BODYSTRUCTURE, JMAP, Proton, the Gmail API, Graph,
/// EWS, and zero-access Pinal Mail's first chunks). Attachments otherwise
/// download when the message is opened, or one at a time when saved.
pub(crate) fn prefetch_for(a: &Account) -> Prefetch {
    if a.sync.offline_attachments {
        Prefetch::Whole
    } else {
        Prefetch::Text
    }
}
/// A message's text read apart from its attachments ahead of time
/// (`Prefetch::Text`), as the cache keeps it: `partial`, so it downloads
/// whole when opened, with what only the listing says kept. Its signature
/// isn't listed as an attachment: it is checked once the message is opened.
/// None for encrypted mail (OpenPGP ciphertext for text, or encryption's
/// own parts), whose text is inside and which is read whole instead.
pub(super) fn text_only_row(listed: &Mail, mut next: Mail) -> Option<Mail> {
    if next
        .body
        .as_deref()
        .is_some_and(|b| b.contains("-----BEGIN PGP MESSAGE-----"))
        || next
            .attachments()
            .iter()
            .any(|f| encrypted_part(&f.mime, Some(&f.name)))
    {
        return None;
    }
    let files: Vec<Attachment> = next
        .attachments()
        .iter()
        .filter(|f| !signature_part(&f.mime))
        .cloned()
        .collect();
    next.has_attachments = !files.is_empty();
    next.set_attachments(files);
    next.partial = true;
    if next.body.is_none() {
        next.body = Some(String::new()).into();
    }
    next.unread = listed.unread;
    next.starred = listed.starred;
    next.set_pinned(listed.pinned());
    next.size = listed.size;
    next.set_shared_labels(listed.labels());
    next.answered = listed.answered;
    next.forwarded = listed.forwarded;
    next.mdn_sent = listed.mdn_sent;
    if !listed.thread_id().is_empty() {
        next.set_thread_id(listed.thread_id());
    }
    if !listed.email_id().is_empty() {
        next.set_email_id(listed.email_id());
    }
    next.set_encryption_auth(listed.encryption_auth());
    if next.gmail_id == 0 {
        next.gmail_id = listed.gmail_id;
    }
    Some(next)
}
/// What signs a POP3 account in: its access token with single sign-on,
/// else its password (empty with Kerberos).
fn pop_secret<'a>(a: &Account, s: &'a Secret) -> &'a str {
    if a.oauth {
        &s.access_token
    } else {
        &s.password
    }
}
/// A loopback TLS certificate and acceptor, for tests elsewhere.
#[cfg(test)]
pub(crate) fn protocol_tests_tls() -> Result<(Vec<u8>, native_tls::TlsAcceptor)> {
    protocol_tests::tls_fixture()
}
#[cfg(test)]
#[path = "activesync_tests.rs"]
mod activesync_tests;
#[cfg(test)]
#[path = "carddav_directory_tests.rs"]
mod carddav_directory_tests;
#[cfg(test)]
#[path = "compose_rules_tests.rs"]
mod compose_rules_tests;
#[cfg(test)]
#[path = "detach_tests.rs"]
mod detach_tests;
#[cfg(test)]
#[path = "ews_tests.rs"]
mod ews_tests;
#[cfg(test)]
#[path = "extension_tests.rs"]
mod extension_tests;
#[cfg(test)]
#[path = "gmail_tests.rs"]
mod gmail_tests;
#[cfg(test)]
#[path = "graph_tests.rs"]
mod graph_tests;
#[cfg(test)]
#[path = "imap_context_tests.rs"]
mod imap_context_tests;
#[cfg(test)]
#[path = "imap_minor_tests.rs"]
mod imap_minor_tests;
#[cfg(test)]
#[path = "jmap_tests.rs"]
mod jmap_tests;
#[cfg(all(test, unix, not(any(target_os = "android", target_os = "ios"))))]
#[path = "kerberos_tests.rs"]
mod kerberos_tests;
#[cfg(test)]
#[path = "ldap_tests.rs"]
mod ldap_tests;
#[cfg(test)]
#[path = "pim_sharing_tests.rs"]
mod pim_sharing_tests;
#[cfg(test)]
#[path = "pim_tests.rs"]
mod pim_tests;
#[cfg(test)]
#[path = "redirect_tests.rs"]
mod redirect_tests;
#[cfg(test)]
#[path = "reliability_tests.rs"]
mod reliability_tests;
#[cfg(test)]
#[path = "rule_effects_tests.rs"]
mod rule_effects_tests;
#[cfg(test)]
#[path = "smtp_tests.rs"]
mod smtp_tests;
#[cfg(test)]
#[path = "sso_tests.rs"]
mod sso_tests;
#[cfg(test)]
#[path = "zero_access_tests.rs"]
mod zero_access_tests;
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Change {
    Read(bool),
    Star(bool),
    Move(Folder),
    /// Moves mail into one of the account's own server folders, by name.
    MoveTo(String),
    /// Adds (true) or removes a label: a Gmail label or an IMAP keyword.
    Label(String, bool),
    /// Marks what was done with it, for this and other mail apps.
    Mark(Mark),
    /// Pins it to the top of its folder (true) or unpins it, apart from
    /// its star: `$Pinned` over IMAP, `$pinned` over JMAP, Exchange's own
    /// pin over Graph and EWS. Sent by `Backend::set_pinned`, which keeps
    /// pins on this computer for servers that can't.
    Pin(bool),
}
/// What was done with a message, kept as flags on the server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Mark {
    /// Replied to: \\Answered.
    Answered,
    /// Forwarded: $Forwarded (RFC 5550).
    Forwarded,
    /// A read receipt was sent, or declined: $MDNSent (RFC 3503).
    ReceiptHandled,
}
impl Mark {
    /// The flag on the server, and whether it is a keyword (which servers
    /// keep only where PERMANENTFLAGS allows new ones).
    fn flag(self) -> (&'static str, bool) {
        match self {
            Self::Answered => ("\\Answered", false),
            Self::Forwarded => ("$Forwarded", true),
            Self::ReceiptHandled => ("$MDNSent", true),
        }
    }
}
impl Change {
    /// Whether this moves mail to another mailbox.
    pub fn moves(&self) -> bool {
        matches!(self, Self::Move(_) | Self::MoveTo(_))
    }
    /// Whether `m` is already in the mailbox this change moves mail to.
    pub fn moved_already(&self, m: &Mail) -> bool {
        match self {
            Self::Move(folder) => m.folder == *folder,
            Self::MoveTo(name) => m.folder == Folder::Other && m.remote_folder == name,
            _ => false,
        }
    }
    /// Applies the change to a copy of a message. A pin belongs to the
    /// folder it was made in: moved mail isn't pinned where it goes.
    pub fn apply(&self, m: &mut Mail) {
        match self {
            Self::Read(read) => m.unread = !read,
            Self::Star(star) => m.starred = *star,
            Self::Pin(pin) => m.set_pinned(*pin),
            Self::Move(folder) => {
                m.folder = *folder;
                m.set_pinned(false);
            }
            Self::MoveTo(name) => {
                m.folder = Folder::Other;
                m.remote_folder = name.as_str().into();
                m.set_pinned(false);
            }
            Self::Label(label, add) => {
                let mut labels: Vec<String> = m
                    .labels()
                    .iter()
                    .filter(|l| *l != label)
                    .map(|l| l.to_string())
                    .collect();
                if *add {
                    labels.push(label.clone());
                    labels.sort();
                }
                m.set_labels(labels);
            }
            Self::Mark(Mark::Answered) => m.answered = true,
            Self::Mark(Mark::Forwarded) => m.forwarded = true,
            Self::Mark(Mark::ReceiptHandled) => m.mdn_sent = true,
        }
    }
    /// Whether `m` already shows this change (so it needn't be sent again).
    pub fn shown_by(&self, m: &Mail) -> bool {
        match self {
            Self::Read(read) => m.unread != *read,
            Self::Star(star) => m.starred == *star,
            Self::Pin(pin) => m.pinned() == *pin,
            Self::Label(label, add) => m.has_label(label) == *add,
            Self::Mark(Mark::Answered) => m.answered,
            Self::Mark(Mark::Forwarded) => m.forwarded,
            Self::Mark(Mark::ReceiptHandled) => m.mdn_sent,
            Self::Move(_) | Self::MoveTo(_) => self.moved_already(m),
        }
    }
}
/// How much of a mailbox has been listed on this computer.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    pub cataloged: usize,
    pub total: usize,
    /// Messages this request listed.
    pub added: Vec<Mail>,
    /// Every message in the mailbox, for drawing rows not yet listed.
    pub layout: Option<Layout>,
}
/// The UIDs of every message in a server mailbox (within the sync window),
/// oldest first: one row each, in arrival order, before their headers load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub remote: String,
    pub validity: u32,
    days: u32,
    pub uids: Arc<Vec<u32>>,
}
impl Layout {
    pub fn id(&self, account: &str, uid: u32) -> String {
        format!("{account}:{}:{}:{uid}", self.remote, self.validity)
    }
}
/// A folder made or renamed on the server.
#[derive(Clone, Debug)]
pub struct FolderChange {
    /// Renamed folders, the one asked for and those inside it: (old, new).
    pub moved: Vec<(String, String)>,
    /// The account's folders afterwards.
    pub folders: Vec<RemoteFolder>,
}
/// A folder command's result, with a refusal (NO or BAD, say for lacking
/// the right) told as the server's own reason.
fn allowed(result: ImapResult<()>, what: impl FnOnce() -> String) -> Result<()> {
    match result {
        Ok(()) => Ok(()),
        Err(ImapError::No(why) | ImapError::Bad(why)) => {
            bail!(t!(
                "manage-backend-the-server-didnt-allow-this-account",
                what = what(),
                why = why
            ))
        }
        Err(e) => Err(e).with_context(|| t!("manage-backend-couldnt", what = what())),
    }
}
/// Subscribes to a new folder so other mail apps, which often list only
/// subscribed folders, show it too. A server that refuses is no matter.
fn subscribe(c: &mut Connection, name: &str) -> Result<()> {
    let wire = c.mailbox(name)?;
    match c
        .session
        .run_command_and_check_ok(format!("SUBSCRIBE {wire}"))
    {
        Ok(()) | Err(ImapError::No(_) | ImapError::Bad(_)) => Ok(()),
        Err(e) => Err(e.into()),
    }
}
impl Catalog {
    #[cfg(test)]
    pub fn complete(&self) -> bool {
        self.cataloged >= self.total
    }
}

/// Where a sign-in stopped after the browser answered.
enum Stage {
    /// The token request failed before the provider judged the code.
    Redeem(crate::sync::oauth::Grant),
    /// Tokens or a password were issued, but the mail server refused them.
    Verify(Secret),
}
struct Pending {
    account: Account,
    taken: Vec<String>,
    stage: Stage,
}

/// Where other people's OpenPGP keys are kept (see `Backend::keyring`).
const OPENPGP_KEYS: &str = "openpgp:keys";

/// The most distinct recipients Autocrypt's recommendation is worked out
/// for (`Backend::autocrypt_recommendation`): past it, none is given.
pub const AUTOCRYPT_RECOMMEND_LIMIT: usize = 500;

/// `email` as Autocrypt keeps peers by it, trimmed and lowercased, if it is
/// one plain address: something before and after its `@`, at most 254
/// bytes (RFC 5321 §4.5.3.1.3), without spaces, controls or the
/// characters that separate or bracket addresses.
pub fn autocrypt_address(email: &str) -> Option<String> {
    let email = email.trim();
    let (local, domain) = email.rsplit_once('@')?;
    let plain = !local.is_empty()
        && !domain.is_empty()
        && email.len() <= 254
        && !email
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || ",;<>\"".contains(c));
    plain.then(|| email.to_lowercase())
}

/// How many messages' verification results are kept (see `Recent`).
const VERDICTS: usize = 1024;

/// What was found in the messages read most recently, by id: at most
/// `VERDICTS`, the oldest read going first. A message no longer here is
/// checked again when its details are asked for. The background process
/// runs for days, and S/MIME results carry certificate chains.
pub(crate) struct Recent<V> {
    found: HashMap<String, V>,
    order: std::collections::VecDeque<String>,
}

impl<V: Clone> Recent<V> {
    fn new() -> Self {
        Self {
            found: HashMap::new(),
            order: std::collections::VecDeque::new(),
        }
    }
    fn insert(&mut self, id: String, value: V) {
        if self.found.insert(id.clone(), value).is_some() {
            self.order.retain(|m| *m != id);
        }
        self.order.push_back(id);
        while self.order.len() > VERDICTS {
            if let Some(oldest) = self.order.pop_front() {
                self.found.remove(&oldest);
            }
        }
    }
    fn get(&self, id: &str) -> Option<&V> {
        self.found.get(id)
    }
    pub(crate) fn get_mut(&mut self, id: &str) -> Option<&mut V> {
        self.found.get_mut(id)
    }
    fn retain(&mut self, keep: impl Fn(&str) -> bool) {
        self.found.retain(|m, _| keep(m));
        self.order.retain(|m| keep(m));
    }
    fn clear(&mut self) {
        self.found.clear();
        self.order.clear();
    }
}

/// The saved text of the calendar's events, and the events read from it.
type CalendarCache = calendar::EventCache;

/// The reports a message carries (see `Backend::reports`).
#[derive(Clone, Debug, Default)]
pub struct MessageReports {
    pub delivery: Option<crate::sync::dsn::DeliveryReport>,
    pub tls: Option<crate::sync::tls_rpt::TlsReport>,
    pub dmarc: Option<crate::sync::dmarc_report::DmarcReport>,
}

/// The preference prefix keeping, per domain, the DKIM selectors DMARC
/// reports saw it sign with (comma-separated).
const DKIM_SELECTORS: &str = "dkim_selectors:";
/// The newest Sent messages whose headers are read for selectors.
const SELECTOR_MESSAGES: usize = 10;

pub struct Backend {
    pub store: Arc<Store>,
    operations: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    credentials: Mutex<HashMap<String, Result<Secret, String>>>,
    /// Opened Pinal mail keys by account, held in memory only.
    mail_keys: Mutex<HashMap<String, Arc<Vec<pgp::composed::SignedSecretKey>>>>,
    /// Zero-access folder keys opened from their records, by account
    /// (`zero_access::ZaFolders`), held in memory only.
    za_folders: Mutex<HashMap<String, zero_access::ZaFolders>>,
    /// Decrypted Pinal messages by id. Memory only: the cache on disk keeps
    /// them encrypted, so reloads from it get their bodies back from here.
    readable: Mutex<HashMap<String, Mail>>,
    /// Folders renamed by another client whose cache was followed, by
    /// account, as (old, new) names, until the window takes them
    /// (`take_renamed_elsewhere`) to follow them in what it shows.
    renamed_elsewhere: Mutex<HashMap<String, Vec<(String, String)>>>,
    /// The messages of `readable` that keep their decrypted text, the most
    /// recently read last (see `READABLE_BODIES`).
    readable_order: Mutex<std::collections::VecDeque<String>>,
    /// Your OpenPGP keyring (`openpgp.rs`), read from the keychain once.
    keyring: Mutex<Option<Arc<crate::manage::openpgp::Keyring>>>,
    /// What OpenPGP found in messages read with it, by id: decrypted, and
    /// whose signature. Memory only.
    verdicts: Mutex<Recent<crate::manage::openpgp::Verdict>>,
    /// Your S/MIME certificates (`smime.rs`), read from the keychain once.
    certificates: Mutex<Option<Arc<crate::manage::smime::Certificates>>>,
    /// What S/MIME found in messages read with it, by id. Memory only.
    smime_verdicts: Mutex<Recent<crate::manage::smime::Verdict>>,
    /// The calendar's events as last read, with the saved text they were
    /// read from: the calendar and invitations ask for them as they draw,
    /// and every event was parsed again for each.
    calendar_cache: Mutex<CalendarCache>,
    /// Locks held on events being edited, by uid (`calendar_edits.rs`).
    event_locks: Mutex<HashMap<String, calendar_edits::HeldLock>>,
    /// Signed-in IMAP connections by account; see `connection.rs`.
    connections: Mutex<HashMap<String, Connection>>,
    /// Whether each account's IMAP server has ACL, as last noted
    /// (`mailbox_acl`): kept here so connections don't read it back.
    acl_offers: Mutex<HashMap<String, bool>>,
    /// Whether each account's IMAP server converts parts (CONVERT), as
    /// last noted (`extras::note_convert_offer`).
    convert_offers: Mutex<HashMap<String, bool>>,
    /// The list the window shows, kept current by its server; see
    /// `live_context.rs`.
    live: Mutex<Option<live_context::Live>>,
    limits: Mutex<Limits>,
    /// Mailbox layouts by (account, mailbox key), from the latest search.
    layouts: Mutex<HashMap<(String, String), Layout>>,
    /// Each account's layout revision, moved on whenever one of its
    /// layouts changes; see `list_revision`.
    layout_revisions: Mutex<HashMap<String, u64>>,
    layout_changes: AtomicU64,
    /// A sign-in that failed after the browser, kept for one retry.
    pending: Mutex<Option<Pending>>,
    /// How far the current sign-in has come; see `sign_in_step`.
    sign_in_step: Mutex<SignInStep>,
    /// The confirmation code Pinal's consent screen shows for the running
    /// sign-in's key grant (`sync::za::grant::SignInKey::code`), shown here
    /// while the browser is open so the person can match the two.
    sign_in_code: Mutex<Option<String>>,
    /// The code to enter on another device for the running sign-in
    /// (RFC 8628), while it waits for it; see `oauth_sign_in.rs`.
    sign_in_device: Mutex<Option<crate::sync::oauth::device::Prompt>>,
    /// Messages being opened that wait for their account's connection, by
    /// account. Background downloads give way to them.
    waiting: Mutex<HashMap<String, usize>>,
    /// Inboxes watched for new mail with IDLE, by account; see `watch.rs`.
    watchers: Mutex<HashMap<String, Watcher>>,
    /// The mailbox open in the window, watched by account where NOTIFY
    /// doesn't cover it; see `watch_folder`.
    folder_watchers: Mutex<HashMap<String, Watcher>>,
    /// Signed-in Proton sessions (keys unlocked) by account, in memory
    /// only; see `proton.rs`.
    proton: Mutex<HashMap<String, Arc<crate::sync::proton::Session>>>,
    /// Held while an account's Proton session is resumed, so two threads
    /// never resume it at once: each would refresh the same refresh token,
    /// and Proton replaces it at the first refresh.
    proton_opening: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    /// A Proton sign-in between its steps (password, second factor,
    /// mailbox password); see `proton_begin`.
    proton_login: Mutex<Option<proton::ProtonLogin>>,
    /// A Proton Pass session just signed in (`proton_pass_begin`), with its
    /// account's id, until the Forwarding settings take it.
    proton_pass_session: Mutex<Option<(String, crate::sync::proton::Saved)>>,
    /// What a security key or phone is waiting for during a sign-in.
    proton_prompt: Arc<Mutex<KeyPrompt>>,
    /// Called with Proton's account notices; see `on_proton_notice`.
    proton_notice: Mutex<Option<ProtonNotice>>,
    /// Called with Proton's pushes; see `on_proton_push`.
    proton_push: Mutex<Option<proton_push::ProtonPushHear>>,
    /// Why accounts' push notifications aren't registered; see
    /// `proton_push_failures`.
    proton_push_failures: Mutex<HashMap<String, String>>,
    /// Called when those change; see `on_proton_push_change`.
    proton_push_change: Mutex<Option<proton_push::ProtonPushChange>>,
    /// Signed-in Tuta sessions (keys unlocked) by account, in memory only;
    /// see `tuta.rs`.
    tuta: Mutex<HashMap<String, Arc<crate::sync::tuta::Session>>>,
    /// A Tuta sign-in waiting for its second factor; see `tuta_begin`.
    tuta_login: Mutex<Option<tuta::TutaLogin>>,
    /// Signed-in JMAP sessions by account, in memory only, with when their
    /// access token expires (0 for a password); see `jmap.rs`.
    jmap: Mutex<HashMap<String, (Arc<crate::sync::jmap::Session>, i64)>>,
    /// Gmail API and Microsoft Graph sessions by account, with when their
    /// access token expires; see `gmail.rs` and `graph.rs`.
    gmail: Mutex<HashMap<String, (Arc<crate::sync::gmail::Session>, i64)>>,
    graph: Mutex<HashMap<String, (Arc<crate::sync::graph::Session>, i64)>>,
    /// Exchange Web Services sessions by account; see `ews.rs`.
    /// Exchange sessions, each with when its sign-in expires.
    ews: Mutex<HashMap<String, (Arc<crate::sync::ews::Session>, i64)>>,
    /// Exchange ActiveSync sessions by account, each with when its sign-in
    /// expires; see `activesync.rs`.
    eas: Mutex<HashMap<String, (Arc<crate::sync::ews::activesync::Session>, i64)>>,
    /// Scheduled drafts being sent now, by id, by the window or the
    /// background monitor; see `send_scheduled`.
    scheduled_sending: Mutex<HashSet<String>>,
    #[cfg(test)]
    test_certificate: Option<Vec<u8>>,
    #[cfg(test)]
    test_secret: Option<Secret>,
    /// Senders whose mail tests take as passing DMARC (`dmarc_verdict`),
    /// which otherwise looks their domains up in DNS.
    #[cfg(test)]
    test_dmarc_pass: Vec<String>,
    /// Pinal Mail's API for zero-access accounts in tests (a loopback server).
    #[cfg(test)]
    test_za_base: Mutex<Option<String>>,
    /// Proton Drive's folders for tasks and notes in tests (in memory).
    #[cfg(test)]
    test_drive: Mutex<Option<Arc<dyn crate::sync::proton::drive::pim::PimStore + Send + Sync>>>,
}
/// See `Backend::wait_for`.
struct Waiting<'a> {
    backend: &'a Backend,
    id: String,
}
impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut waiting = self.backend.waiting.lock().unwrap();
        if let Some(n) = waiting.get_mut(&self.id) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                waiting.remove(&self.id);
            }
        }
    }
}
impl Backend {
    /// Signs in with `secret` instead of the keychain's (tests).
    #[cfg(test)]
    pub(crate) fn set_test_secret(&mut self, secret: Secret) {
        self.test_secret = Some(secret);
    }
    pub fn new(store: Arc<Store>) -> Self {
        // Whether Settings → Developer → Sync Diagnostics records, before
        // anything connects.
        crate::manage::diagnostics::refresh(&store);
        Self {
            store,
            operations: Mutex::new(HashMap::new()),
            credentials: Mutex::new(HashMap::new()),
            mail_keys: Mutex::new(HashMap::new()),
            za_folders: Mutex::new(HashMap::new()),
            readable: Mutex::new(HashMap::new()),
            renamed_elsewhere: Mutex::new(HashMap::new()),
            readable_order: Mutex::default(),
            keyring: Mutex::new(None),
            verdicts: Mutex::new(Recent::new()),
            certificates: Mutex::new(None),
            smime_verdicts: Mutex::new(Recent::new()),
            calendar_cache: Mutex::new(CalendarCache::default()),
            event_locks: Mutex::new(HashMap::new()),
            connections: Mutex::new(HashMap::new()),
            acl_offers: Mutex::new(HashMap::new()),
            convert_offers: Mutex::new(HashMap::new()),
            live: Mutex::new(None),
            limits: Mutex::new(Limits::default()),
            layouts: Mutex::new(HashMap::new()),
            layout_revisions: Mutex::new(HashMap::new()),
            layout_changes: AtomicU64::new(0),
            pending: Mutex::new(None),
            sign_in_step: Mutex::new(SignInStep::Browser),
            sign_in_code: Mutex::new(None),
            sign_in_device: Mutex::new(None),
            waiting: Mutex::new(HashMap::new()),
            watchers: Mutex::new(HashMap::new()),
            folder_watchers: Mutex::new(HashMap::new()),
            proton: Mutex::new(HashMap::new()),
            proton_opening: Mutex::new(HashMap::new()),
            proton_login: Mutex::new(None),
            tuta: Mutex::new(HashMap::new()),
            tuta_login: Mutex::new(None),
            proton_pass_session: Mutex::new(None),
            proton_prompt: Arc::new(Mutex::new(KeyPrompt::Idle)),
            proton_notice: Mutex::new(None),
            proton_push: Mutex::new(None),
            proton_push_failures: Mutex::new(HashMap::new()),
            proton_push_change: Mutex::new(None),
            jmap: Mutex::new(HashMap::new()),
            gmail: Mutex::new(HashMap::new()),
            graph: Mutex::new(HashMap::new()),
            ews: Mutex::new(HashMap::new()),
            eas: Mutex::new(HashMap::new()),
            scheduled_sending: Mutex::new(HashSet::new()),
            #[cfg(test)]
            test_certificate: None,
            #[cfg(test)]
            test_secret: None,
            #[cfg(test)]
            test_dmarc_pass: Vec::new(),
            #[cfg(test)]
            test_za_base: Mutex::new(None),
            #[cfg(test)]
            test_drive: Mutex::new(None),
        }
    }
    /// Notes that someone is waiting for `id`'s connection until the
    /// returned guard is dropped.
    fn wait_for(&self, id: &str) -> Waiting<'_> {
        *self
            .waiting
            .lock()
            .unwrap()
            .entry(id.to_owned())
            .or_default() += 1;
        Waiting {
            backend: self,
            id: id.to_owned(),
        }
    }
    /// Whether someone is waiting to open a message of `id`'s.
    fn someone_waiting(&self, id: &str) -> bool {
        self.waiting.lock().unwrap().get(id).is_some_and(|n| *n > 0)
    }
    pub(super) fn account_lock(&self, id: &str) -> Arc<Mutex<()>> {
        self.operations
            .lock()
            .unwrap()
            .entry(id.to_owned())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }
    fn tls_connector(&self) -> Result<native_tls::TlsConnector> {
        #[cfg(test)]
        if let Some(cert) = &self.test_certificate {
            return Ok(native_tls::TlsConnector::builder()
                .add_root_certificate(native_tls::Certificate::from_pem(cert)?)
                .build()?);
        }
        // The system's roots and the authorities Settings → Network →
        // Certificates trusts, TLS 1.2 at least; kept until those change.
        crate::sync::trust::connector()
    }
    /// `tls_connector`'s trust, for web clients: offering HTTP/2.
    fn tls_web_connector(&self) -> Result<native_tls::TlsConnector> {
        #[cfg(test)]
        if let Some(cert) = &self.test_certificate {
            return Ok(native_tls::TlsConnector::builder()
                .add_root_certificate(native_tls::Certificate::from_pem(cert)?)
                .request_alpns(crate::sync::trust::web_alpn())
                .build()?);
        }
        crate::sync::trust::web_connector()
    }
    /// The usual TLS settings, presenting no certificate: `tls_connector`,
    /// and its web clients offering HTTP/2.
    pub(super) fn usual_tls(&self) -> Result<crate::sync::trust::Tls> {
        Ok(crate::sync::trust::Tls::new(self.tls_connector()?).with_web(self.tls_web_connector()?))
    }
    /// The TLS settings for account `a`'s own servers (JMAP, Exchange, and
    /// the calendars and contacts signing in as it): the usual ones,
    /// presenting its client certificate where it has one.
    pub(super) fn account_tls(&self, a: &Account) -> Result<crate::sync::trust::Tls> {
        let client = crate::sync::client_tls::of(&a.id, !a.client_certificate.is_empty())?;
        Ok(self
            .usual_tls()?
            .with_client(client)
            // And its network: its own settings in Settings → Network, if any.
            .with_route(crate::sync::proxy::Route::account(&a.id)))
    }
    /// The TLS settings for a calendar or contacts source's server: signing
    /// in as mail account `mail_account` (by id, where not empty), that
    /// account's (`account_tls`); else, with `own` (a certificate of its
    /// own chosen), the one kept for it under `owner`.
    pub(super) fn source_tls(
        &self,
        mail_account: &str,
        own: bool,
        owner: &str,
    ) -> Result<crate::sync::trust::Tls> {
        if !mail_account.is_empty() {
            // An account since removed presents nothing; signing in as it
            // fails on its own.
            return match self
                .store
                .accounts()?
                .into_iter()
                .find(|a| a.id == mail_account)
            {
                Some(a) => self.account_tls(&a),
                None => Ok(self.usual_tls()?),
            };
        }
        let client = crate::sync::client_tls::of(owner, own)?;
        Ok(self.usual_tls()?.with_client(client))
    }
    /// What Settings → Network → Certificates trusts, as saved.
    pub fn trust(&self) -> crate::sync::trust::Settings {
        crate::sync::trust::saved(&self.store)
    }
    /// Saves and applies what Settings → Network → Certificates trusts.
    /// S/MIME signatures already checked are checked again, and kept
    /// connections and web sessions are let go: made under the trust
    /// before, they could outlive an exception or authority just removed,
    /// or keep failing for one just added.
    pub fn set_trust(&self, settings: &crate::sync::trust::Settings) -> Result<()> {
        crate::sync::trust::save(&self.store, settings)?;
        self.smime_verdicts.lock().unwrap().clear();
        let mut ids: HashSet<String> = self.connections.lock().unwrap().keys().cloned().collect();
        ids.extend(self.jmap.lock().unwrap().keys().cloned());
        ids.extend(self.ews.lock().unwrap().keys().cloned());
        ids.extend(self.eas.lock().unwrap().keys().cloned());
        for id in ids {
            self.disconnect(&id);
        }
        Ok(())
    }
    /// Saves the profile's network settings (Settings → Network) and applies
    /// them; the kept connections of the accounts that follow them are let
    /// go, as for `set_account_network`. Blocks on the keychain.
    pub fn set_network(
        &self,
        settings: crate::sync::proxy::Settings,
        password: crate::sync::proxy::PasswordChange,
    ) -> Result<()> {
        crate::sync::proxy::save(&self.store, settings, password)?;
        let own = crate::sync::proxy::saved_accounts(&self.store);
        let mut proton = false;
        for a in self.store.accounts()? {
            if own.contains_key(&a.id) {
                continue;
            }
            self.reconnect_later(&a.id);
            proton |= self.proton.lock().unwrap().remove(&a.id).is_some();
        }
        if proton {
            self.update_proton_push();
        }
        Ok(())
    }
    /// Saves account `id`'s own network settings (`None`: it follows the
    /// profile's again) and applies them. Its kept connections, watches and
    /// web sessions are let go: made the way before, they'd keep going that
    /// way (an account just moved to Tor would carry on around it). Blocks
    /// on the keychain.
    pub fn set_account_network(
        &self,
        id: &str,
        settings: Option<crate::sync::proxy::Settings>,
        password: crate::sync::proxy::PasswordChange,
    ) -> Result<()> {
        ensure!(
            self.store.accounts()?.iter().any(|a| a.id == id),
            t!("manage-backend-the-account-was-removed")
        );
        crate::sync::proxy::save_account(&self.store, id, settings, password)?;
        self.reconnect_later(id);
        let proton = self.proton.lock().unwrap().remove(id).is_some();
        if proton {
            self.update_proton_push();
        }
        Ok(())
    }
    /// The TLS settings network lookups outside an account use.
    pub fn tls_connector_pub(&self) -> Result<native_tls::TlsConnector> {
        self.tls_connector()
    }
    fn imap_login(&self, a: &Account, s: &Secret) -> Result<ImapSession> {
        imap_login(a, s, &self.tls_connector()?)
    }
    fn pop_login(
        &self,
        a: &Account,
        password: &str,
    ) -> Result<PopSession<native_tls::TlsStream<crate::sync::wire::Wire>>> {
        let session = pop_login(a, password, &self.tls_connector()?)?;
        self.note_pop_login(a, session.limits().login_delay);
        Ok(session)
    }
    /// Signs in and checks the incoming server, then saves the account. For
    /// browser and Pinal sign-in, the returned account names the address
    /// that was chosen; `taken` lists addresses already added. When a step
    /// after the browser fails in a way that can be tried again, the sign-in
    /// is kept for `retry_sign_in` (see `can_retry_sign_in`).
    pub fn connect(
        &self,
        account: &Account,
        password: String,
        taken: &[String],
        cancel: Arc<AtomicBool>,
    ) -> Result<Account> {
        self.forget_sign_in();
        self.step(&cancel, SignInStep::Browser);
        let account = account.clone();
        // Proton signs in in steps, which `proton_begin` starts.
        ensure!(
            account.provider != Provider::Proton,
            t!("manage-backend-sign-in-to-proton-with-its")
        );
        ensure!(
            account.provider != Provider::Tuta,
            t!("manage-backend-sign-in-to-tuta-with-its")
        );
        if account.service == crate::manage::model::Service::Pinal {
            let before = account.clone();
            let (next, secret) = self.pinal_sign_in(&account, &[], &cancel)?;
            let saved = self.verify(next, secret, taken, &cancel, true)?;
            // Now reached another way (zero-access or not): its messages
            // have other ids.
            if before.zero_access() != saved.zero_access()
                || before.zero_access.as_ref().is_some_and(|z| z.app_password)
            {
                self.forget_reached_mail(&saved)?;
            }
            Ok(saved)
        } else if account.oauth {
            let grant = self.oauth_grant(&account, &cancel, false)?;
            self.redeem(account, grant, taken, &cancel)
        } else {
            // Kerberos uses the system's ticket; there is no password.
            ensure!(
                account.kerberos || !password.is_empty(),
                t!("manage-backend-enter-your-password-or-app-password")
            );
            let secret = Secret {
                password,
                ..Default::default()
            };
            self.verify(account, secret, taken, &cancel, false)
        }
    }
    /// How far the running sign-in has come.
    pub fn sign_in_step(&self) -> SignInStep {
        *self.sign_in_step.lock().unwrap()
    }
    /// The confirmation code of the running Pinal sign-in's key grant,
    /// while the browser is open.
    pub fn sign_in_code(&self) -> Option<String> {
        self.sign_in_code.lock().unwrap().clone()
    }
    /// Records progress unless this sign-in was abandoned, so a stale one
    /// finishing in the background cannot relabel a newer one.
    fn step(&self, cancel: &AtomicBool, step: SignInStep) {
        if !cancel.load(Ordering::Relaxed) {
            *self.sign_in_step.lock().unwrap() = step;
        }
    }
    /// Whether the last `connect` failed after the browser and can be tried
    /// again without signing in again.
    pub fn can_retry_sign_in(&self) -> bool {
        self.pending.lock().unwrap().is_some()
    }
    /// Drops a sign-in kept for retrying, along with its tokens.
    pub fn forget_sign_in(&self) {
        self.pending.lock().unwrap().take();
    }
    /// Repeats the step of the last sign-in that failed after the browser.
    pub fn retry_sign_in(&self, cancel: Arc<AtomicBool>) -> Result<Account> {
        let Pending {
            account,
            taken,
            stage,
        } = self
            .pending
            .lock()
            .unwrap()
            .take()
            .with_context(|| t!("manage-backend-this-sign-in-can-no-longer"))?;
        match stage {
            Stage::Redeem(grant) => self.redeem(account, grant, &taken, &cancel),
            Stage::Verify(secret) => self.verify(account, secret, &taken, &cancel, true),
        }
    }
    /// Turns the browser's code into tokens, keeping it for a retry when the
    /// provider never answered (a rejected code is spent).
    fn redeem(
        &self,
        mut account: Account,
        grant: crate::sync::oauth::Grant,
        taken: &[String],
        cancel: &AtomicBool,
    ) -> Result<Account> {
        self.step(cancel, SignInStep::Finishing);
        let (secret, mut who) = match crate::sync::oauth::redeem(&account, &grant) {
            Ok(signed_in) => signed_in,
            Err(e) => {
                if e.downcast_ref::<AccessFailure>().is_none() {
                    *self.pending.lock().unwrap() = Some(Pending {
                        account,
                        taken: taken.to_vec(),
                        stage: Stage::Redeem(grant),
                    });
                }
                return Err(e);
            }
        };
        if account.sso.is_some() {
            // The client the organization's sign-in knows Picacho by (given,
            // or registered for this sign-in), for renewing tokens.
            account.client_id = grant.client_id.clone();
        }
        if account.provider == Provider::Jmap {
            // The client the server knows Picacho by, for renewing tokens.
            account.client_id = grant.client_id.clone();
            // The address entered stays the account's (a JMAP sign-in can be
            // a user name, or an address the mailbox has as an alias). With
            // none entered, it is the one the token or the session names.
            if account.email.is_empty() {
                if !who.email.contains('@') {
                    who.email = self.jmap_username(&account, &secret).unwrap_or_default();
                }
                ensure!(
                    who.email.contains('@'),
                    t!("manage-backend-the-server-didnt-say-which-address")
                );
            } else {
                who.email = account.email.clone();
            }
        }
        ensure!(
            account.email.is_empty() || account.email.eq_ignore_ascii_case(&who.email),
            t!("manage-backend-choose-the-same-email-address-to")
        );
        if account.email.is_empty() {
            account.email = who.email;
        }
        if account.name.is_empty() || account.name == account.email {
            account.name = if who.name.is_empty() {
                account.email.clone()
            } else {
                who.name
            };
        }
        self.verify(account, secret, taken, cancel, true)
    }
    /// Signs in to the incoming server and saves the account. With `keep`,
    /// a failed check keeps the credentials so the user can fix the mailbox
    /// (for example, turn on IMAP) and retry without the browser.
    fn verify(
        &self,
        account: Account,
        mut secret: Secret,
        taken: &[String],
        cancel: &AtomicBool,
        keep: bool,
    ) -> Result<Account> {
        account.validate()?;
        ensure!(
            !taken.iter().any(|e| e.eq_ignore_ascii_case(&account.email)),
            t!("manage-backend-is-already-added", email = account.email)
        );
        self.step(cancel, SignInStep::Mailbox);
        let lock = self.account_lock(&account.id);
        let _operation = lock.lock().unwrap();
        secret.client_secret = account.client_secret.clone();
        // Exchange: Autodiscover may find its EWS address, kept in the account.
        let mut account = account;
        let checked = if account.ews() {
            crate::sync::oauth::refresh(&account, &mut secret)
                .and_then(|_| self.check_ews(&mut account, &secret))
        } else {
            self.check_login(&account, &mut secret)
        };
        if let Err(e) = checked {
            if keep {
                *self.pending.lock().unwrap() = Some(Pending {
                    account,
                    taken: taken.to_vec(),
                    stage: Stage::Verify(secret),
                });
            }
            return Err(e);
        }
        ensure!(
            !cancel.load(Ordering::Relaxed),
            t!("manage-backend-sign-in-cancelled")
        );
        // A replaced sign-in must not keep using the old session: the open
        // connection signs in again where the server can (RFC 8437), else
        // it's closed.
        self.sign_in_again(&account, &secret.password);
        self.save_credentials(&account.id, &secret)?;
        self.store.save_account(&account)?;
        Ok(account)
    }
    fn check_login(&self, account: &Account, secret: &mut Secret) -> Result<()> {
        if account.provider == Provider::Pop3 {
            let mut pop = self.pop_login(account, pop_secret(account, secret))?;
            // The mailbox opens, not just the sign-in (STAT, RFC 1939 §5).
            pop.stat()?;
            let _ = pop.command("QUIT");
            return Ok(());
        }
        // A retry can come long after the browser; renew an expiring token.
        crate::sync::oauth::refresh(account, secret)?;
        if account.zero_access() {
            return self.check_za(secret);
        }
        if account.provider == Provider::Jmap {
            return self.check_jmap(account, secret);
        }
        if account.gmail_api() {
            return self.check_gmail(account, secret);
        }
        if account.graph() {
            return self.check_graph(account, secret);
        }
        if account.ews() {
            let mut found = account.clone();
            return self.check_ews(&mut found, secret);
        }
        let mut session = match self.imap_login(account, secret) {
            Err(e)
                if account.oauth
                    && account.provider == Provider::Outlook
                    && e.downcast_ref::<AccessFailure>().is_some() =>
            {
                // Microsoft issued a token, but its IMAP server refused the
                // mailbox: IMAP is off in Outlook's settings (new accounts),
                // or the sign-in address is not the mailbox address.
                return Err(e.context(t!(
                    "manage-backend-microsoft-signed-you-in-but-outlooks",
                    email = account.email
                )));
            }
            other => other?,
        };
        let _ = session.logout();
        Ok(())
    }
    pub(super) fn credentials(&self, a: &Account) -> Result<Secret> {
        #[cfg(test)]
        if let Some(secret) = &self.test_secret {
            return Ok(secret.clone());
        }
        // A JMAP account shared with another's sign-in uses that one's.
        let owner = if a.credentials_of.is_empty() {
            None
        } else {
            Some(
                self.store
                    .accounts()?
                    .into_iter()
                    .find(|o| o.id == a.credentials_of)
                    .with_context(|| t!("manage-backend-the-account-this-one-was-shared"))?,
            )
        };
        let who = owner.as_ref().unwrap_or(a);
        if who.kerberos {
            // The ticket is the system's; nothing is kept in the keychain
            // (an entry from before Kerberos was chosen is used if present).
            return Ok(self.saved_credentials(&who.id).unwrap_or_default());
        }
        // One renewal at a time per sign-in: an account and those sharing it
        // renew the same token. Per sign-in, not one for all: a slow token
        // server held every account's sign-in, each waiting for its turn.
        static RENEWING: Mutex<Option<HashMap<String, Arc<Mutex<()>>>>> = Mutex::new(None);
        let renewing = RENEWING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get_or_insert_with(HashMap::new)
            .entry(who.id.clone())
            .or_default()
            .clone();
        let _renewing = renewing.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = self.saved_credentials(&who.id)?;
        // Renewed by the network of the account whose sign-in it is.
        let _route = crate::sync::proxy::scope(&who.id);
        if crate::sync::oauth::refresh(who, &mut s)? {
            self.save_credentials(&who.id, &s)?;
        }
        Ok(s)
    }
    // Callers serialize by account. Cache failures too: a denied Keychain read
    // must not reopen system dialogs for every sync, body, or encryption check.
    fn saved_credentials(&self, id: &str) -> Result<Secret> {
        self.load_credentials(id, || store::read_secret(id))
    }
    fn load_credentials(&self, id: &str, read: impl FnOnce() -> Result<Secret>) -> Result<Secret> {
        if let Some(saved) = self.credentials.lock().unwrap().get(id).cloned() {
            return saved.map_err(|e| anyhow::anyhow!(e).context(AccessFailure::Keychain));
        }
        let saved = read().map_err(|e| format!("{e:#}"));
        self.credentials
            .lock()
            .unwrap()
            .insert(id.into(), saved.clone());
        saved.map_err(|e| anyhow::anyhow!(e).context(AccessFailure::Keychain))
    }
    fn save_credentials(&self, id: &str, secret: &Secret) -> Result<()> {
        if let Err(error) = store::write_secret(id, secret) {
            self.credentials
                .lock()
                .unwrap()
                .insert(id.into(), Err(format!("{error:#}")));
            return Err(error.context(AccessFailure::Keychain));
        }
        self.credentials
            .lock()
            .unwrap()
            .insert(id.into(), Ok(secret.clone()));
        Ok(())
    }
    /// The password for a sending address's own outgoing server.
    pub(super) fn identity_secret(&self, i: &crate::manage::model::Identity) -> Result<Secret> {
        #[cfg(test)]
        if let Some(secret) = &self.test_secret {
            return Ok(secret.clone());
        }
        self.saved_credentials(&i.secret_id())
    }
    /// Adds or changes one of an account's sending addresses. With its own
    /// outgoing server, signing in there is checked first (with `password`,
    /// or the saved one when it is `None`), and the password is kept in the
    /// keychain. Returns the account as saved.
    pub fn save_identity(
        &self,
        account: &str,
        identity: crate::manage::model::Identity,
        password: Option<String>,
    ) -> Result<Account> {
        let _route = crate::sync::proxy::scope(account);
        identity.validate()?;
        let lock = self.account_lock(account);
        let _operation = lock.lock().unwrap();
        let mut a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == account)
            .with_context(|| t!("manage-backend-the-account-was-removed"))?;
        ensure!(
            !a.email.eq_ignore_ascii_case(identity.email.trim())
                && !a.identities.iter().any(|i| {
                    i.id != identity.id && i.email.eq_ignore_ascii_case(identity.email.trim())
                }),
            t!(
                "manage-backend-already-sends-as",
                email = a.email,
                address = identity.email.trim()
            )
        );
        if let Some(endpoint) =
            crate::sync::smtp::Endpoint::of_identity(&identity).map(|e| e.routed(&a.id))
        {
            let secret = match password.filter(|p| !p.is_empty()) {
                Some(password) => Secret {
                    password,
                    ..Default::default()
                },
                None => self
                    .identity_secret(&identity)
                    .with_context(|| t!("manage-backend-enter-the-password-for-its-outgoing"))?,
            };
            crate::sync::smtp::check_server(&endpoint, &secret.password, &self.tls_connector()?)
                .with_context(|| t!("manage-backend-couldnt-sign-in-to", host = endpoint.host))?;
            #[cfg(test)]
            let saved = self.test_secret.is_some();
            #[cfg(not(test))]
            let saved = false;
            if !saved {
                self.save_credentials(&identity.secret_id(), &secret)?;
            }
        } else {
            self.forget_identity_secret(&identity);
        }
        let identity = crate::manage::model::Identity {
            email: identity.email.trim().to_owned(),
            name: identity.name.trim().to_owned(),
            reply_to: identity.reply_to.trim().to_owned(),
            ..identity
        };
        match a.identities.iter_mut().find(|i| i.id == identity.id) {
            Some(existing) => *existing = identity,
            None => a.identities.push(identity),
        }
        self.store.save_account(&a)?;
        Ok(a)
    }
    /// Removes one of an account's sending addresses, and its password.
    pub fn remove_identity(&self, account: &str, id: &str) -> Result<Account> {
        let lock = self.account_lock(account);
        let _operation = lock.lock().unwrap();
        let mut a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == account)
            .with_context(|| t!("manage-backend-the-account-was-removed"))?;
        if let Some(i) = a.identity(id).cloned() {
            self.forget_identity_secret(&i);
        }
        a.identities.retain(|i| i.id != id);
        self.store.save_account(&a)?;
        Ok(a)
    }
    fn forget_identity_secret(&self, i: &crate::manage::model::Identity) {
        let id = i.secret_id();
        self.credentials.lock().unwrap().remove(&id);
        #[cfg(test)]
        if self.test_secret.is_some() {
            return;
        }
        let _ = store::secret_entry(&id).and_then(|e| e.delete_credential().map_err(Into::into));
    }
    /// Only an explicit user retry reopens denied/missing Keychain entries.
    pub fn retry_credentials(&self, id: &str) {
        let lock = self.account_lock(id);
        let _operation = lock.lock().unwrap();
        let mut saved = self.credentials.lock().unwrap();
        if saved.get(id).is_some_and(Result::is_err) {
            saved.remove(id);
        }
    }
    pub fn remove_account(&self, id: &str) -> Result<()> {
        let sharing: Vec<String> = self
            .store
            .accounts()?
            .into_iter()
            .filter(|a| a.credentials_of == id)
            .map(|a| a.label().to_owned())
            .collect();
        ensure!(
            sharing.is_empty(),
            t!(
                "manage-backend-remove-first-with-this-accounts-sign",
                accounts = sharing.join(", "),
                count = sharing.len()
            )
        );
        let lock = self.account_lock(id);
        let _operation = lock.lock().unwrap();
        // Its sign-in given up at the issuer, so the token kept by it is
        // no use to anyone (RFC 7009); best effort, in the background, as
        // finding the endpoint may mean fetching the issuer's metadata.
        if let Some(a) = self
            .store
            .accounts()
            .ok()
            .and_then(|all| all.into_iter().find(|a| a.id == id))
            && a.oauth
            && a.credentials_of.is_empty()
            && let Ok(secret) = self.credentials(&a)
        {
            // By the account's network as it is now: its own settings are
            // forgotten below, perhaps before this runs.
            let route = crate::sync::proxy::Route::account(&a.id).pinned();
            std::thread::spawn(move || {
                let _route = route.enter();
                if let Some(endpoint) = crate::sync::oauth::revocation_endpoint(&a) {
                    let _ = crate::sync::oauth::revoke(&endpoint, &a.client_id, &secret);
                }
            });
        }
        self.disconnect(id);
        self.stop_watching(id);
        if let Some(a) = self
            .store
            .accounts()
            .ok()
            .and_then(|all| all.into_iter().find(|a| a.id == id))
            .filter(|a| a.provider == Provider::Proton)
        {
            self.forget_proton(&a);
        }
        if let Some(a) = self
            .store
            .accounts()
            .ok()
            .and_then(|all| all.into_iter().find(|a| a.id == id))
            .filter(|a| a.tuta())
        {
            self.forget_tuta(&a);
        }
        self.gmail.lock().unwrap().remove(id);
        self.graph.lock().unwrap().remove(id);
        self.ews.lock().unwrap().remove(id);
        self.eas.lock().unwrap().remove(id);
        self.acl_offers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        self.convert_offers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(id);
        self.stop_live_of(id);
        self.layouts
            .lock()
            .unwrap()
            .retain(|(account, _), _| account != id);
        self.layouts_changed(id);
        let identities: Vec<crate::manage::model::Identity> = self
            .store
            .accounts()
            .ok()
            .and_then(|all| all.into_iter().find(|a| a.id == id))
            .map(|a| a.identities)
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(self.sent_queue(id));
        let _ = std::fs::remove_dir_all(self.relayed_queue(id));
        // Its drafts' own files (attachments, perhaps large) and picture go
        // with their rows; nothing else refers to them.
        let drafts = self.store.drafts(id).unwrap_or_default();
        let avatar = self.avatar(id);
        self.store.remove_account(id)?;
        for d in &drafts {
            let _ = std::fs::remove_dir_all(self.draft_files(&d.id));
        }
        if let Some(avatar) = avatar {
            let _ = std::fs::remove_file(avatar);
        }
        for i in &identities {
            self.forget_identity_secret(i);
        }
        self.credentials.lock().unwrap().remove(id);
        self.mail_keys.lock().unwrap().remove(id);
        self.za_folders.lock().unwrap().remove(id);
        self.readable.lock().unwrap().retain(|_, m| m.account != id);
        // Message ids begin with their account's.
        let mine = format!("{id}:");
        self.readable_order
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        self.verdicts
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        self.smime_verdicts
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        // A missing/inaccessible keychain must not prevent removing local mail.
        let _ = store::secret_entry(id).and_then(|e| e.delete_credential().map_err(Into::into));
        // Its client certificate's key goes with it.
        let _ = crate::sync::client_tls::forget(id);
        // What its own connections heard of its servers (its rows went
        // with `Store::remove_account`).
        crate::sync::health::forget_account(id);
        // And its own network settings, with their proxy password.
        if let Err(e) = crate::sync::proxy::forget_account(&self.store, id) {
            eprintln!("Picacho: couldn't forget the account's network settings: {e:#}");
        }
        // The account's mail, perhaps most of the cache: its space given back.
        let _ = self.store.give_back_space();
        Ok(())
    }
    /// Replaces credentials while preserving the account, cache, and preferences.
    /// Switches an account to signing in with Kerberos (on) or back to its
    /// password (off). Turning it on signs in with the system's ticket first
    /// and keeps nothing if that fails; the keychain's password is left as
    /// it was, for turning it off again.
    pub fn set_kerberos(&self, account: &Account, on: bool) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&account.id);
        let mut next = account.clone();
        next.kerberos = on;
        next.validate()?;
        self.ews.lock().unwrap().remove(&next.id);
        self.eas.lock().unwrap().remove(&next.id);
        let lock = self.account_lock(&next.id);
        let _operation = lock.lock().unwrap();
        if on {
            let mut secret = Secret::default();
            self.check_login(&next, &mut secret)?;
        } else {
            // A password must be there to go back to.
            ensure!(
                self.saved_credentials(&next.id)
                    .is_ok_and(|s| !s.password.is_empty()),
                t!("manage-backend-this-account-has-no-saved-password")
            );
        }
        // The connections signed in the old way are replaced.
        self.disconnect(&next.id);
        self.stop_watching(&next.id);
        self.store.save_account(&next)?;
        Ok(next)
    }
    /// Presents a TLS client certificate for an account from now on, from
    /// a PKCS#12 file and its password (`sync::client_tls`). An IMAP or
    /// POP3 account presents it to its incoming, outgoing and filter
    /// servers, signing in with it where they offer SASL EXTERNAL; a JMAP
    /// or Exchange account to its server (sessions, push, Autodiscover
    /// within its domain). Calendars and contacts signing in as the account
    /// (CalDAV, CardDAV, or the account's own API) present it too. The
    /// incoming server is signed in to with it first, and nothing is kept
    /// if that fails.
    pub fn set_client_certificate(
        &self,
        account: &Account,
        der: &[u8],
        password: &str,
    ) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&account.id);
        use crate::sync::client_tls;
        ensure!(
            account.takes_client_certificate(),
            t!("manage-backend-client-certificates-are-for-imap-pop3")
        );
        let imported = client_tls::import(der, password)?;
        let mut next = account.clone();
        next.client_certificate = imported.label.clone();
        let lock = self.account_lock(&next.id);
        let _operation = lock.lock().unwrap();
        client_tls::try_out(&next.id, &imported)?;
        // Sessions kept from before don't make the check.
        self.forget_sessions_but_imap(&next.id);
        // Kerberos and SSO accounts keep no password here.
        let mut secret = self.saved_credentials(&next.id).unwrap_or_default();
        let kept = self
            .check_login(&next, &mut secret)
            .and_then(|()| client_tls::keep(&next.id, &imported))
            .and_then(|()| self.store.save_account(&next));
        if let Err(e) = kept {
            // The certificate it had before (if any) is read again.
            client_tls::let_go(&next.id);
            return Err(e);
        }
        // The connections made without it are replaced.
        self.disconnect(&next.id);
        self.stop_watching(&next.id);
        Ok(next)
    }
    /// Stops presenting the account's client certificate, and removes it
    /// from the keychain.
    pub fn remove_client_certificate(&self, account: &Account) -> Result<Account> {
        let mut next = account.clone();
        next.client_certificate.clear();
        let lock = self.account_lock(&next.id);
        let _operation = lock.lock().unwrap();
        self.store.save_account(&next)?;
        crate::sync::client_tls::forget(&next.id)?;
        self.disconnect(&next.id);
        self.stop_watching(&next.id);
        Ok(next)
    }
    /// Allows (on) or stops (off) an Exchange account's Basic sign-in,
    /// which sends the password itself to the server. Turning it on signs
    /// in that way first and keeps nothing if that fails.
    pub fn set_ews_basic(&self, account: &Account, on: bool) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&account.id);
        let mut next = account.clone();
        next.ews_basic = on;
        next.validate()?;
        self.ews.lock().unwrap().remove(&next.id);
        self.eas.lock().unwrap().remove(&next.id);
        let lock = self.account_lock(&next.id);
        let _operation = lock.lock().unwrap();
        if on {
            let mut secret = self.credentials(&next)?;
            self.check_login(&next, &mut secret)?;
        }
        // The connections signed in the old way are replaced.
        self.disconnect(&next.id);
        self.stop_watching(&next.id);
        self.store.save_account(&next)?;
        Ok(next)
    }
    pub fn reconnect(
        &self,
        account: &Account,
        password: String,
        cancel: Arc<AtomicBool>,
    ) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&account.id);
        let next = self.signing_in_again(account)?;
        self.connect(&next, password, &[], cancel)
    }
    /// `account` as it signs in again: the app's registration, or the
    /// secret or key kept in the keychain, which the database never has.
    fn signing_in_again(&self, account: &Account) -> Result<Account> {
        if !account.credentials_of.is_empty() {
            let owner = self
                .store
                .accounts()?
                .into_iter()
                .find(|o| o.id == account.credentials_of)
                .map(|o| o.label().to_owned())
                .unwrap_or_else(|| t!("manage-backend-the-account-it-was-shared-with").into());
            bail!(t!(
                "manage-backend-this-account-signs-in-as-sign",
                owner = owner
            ));
        }
        let mut next = account.clone();
        if next.oauth && next.client_secret.is_empty() {
            next.client_secret = self.kept_signing_key(&next);
        }
        if next.oauth && next.client_secret.is_empty() {
            let registration = if next.provider == Provider::Jmap {
                crate::sync::oauth::jmap_client(&next)
            } else {
                crate::sync::oauth::client(next.provider)
            };
            if !registration.id.is_empty() {
                next.client_id = registration.id;
                next.client_secret = registration.secret;
            } else if next.provider == Provider::Gmail {
                // Client secrets deliberately never live in the account row.
                let lock = self.account_lock(&next.id);
                let _operation = lock.lock().unwrap();
                next.client_secret = self.saved_credentials(&next.id)?.client_secret;
            }
        }
        Ok(next)
    }
    /// Switches a Gmail or Outlook account between IMAP and SMTP and its
    /// provider's API (the Gmail API, Microsoft Graph): signs in again in
    /// the browser for what the other way needs, then forgets the mail
    /// cached the old way (its messages have other ids now), which the next
    /// check lists again. Drafts are kept and upload the new way.
    pub fn switch_api(&self, a: &Account, on: bool, cancel: Arc<AtomicBool>) -> Result<Account> {
        let _route = crate::sync::proxy::scope(&a.id);
        ensure!(
            matches!(a.provider, Provider::Gmail | Provider::Outlook) && a.oauth && a.sso.is_none(),
            t!("manage-model-the-gmail-api-and-microsoft-graph")
        );
        if a.api == on {
            return Ok(a.clone());
        }
        let next = Account {
            api: on,
            ..a.clone()
        };
        let saved = self.reconnect(&next, String::new(), cancel)?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.stop_watching(&a.id);
        self.disconnect(&a.id);
        self.gmail.lock().unwrap().remove(&a.id);
        self.graph.lock().unwrap().remove(&a.id);
        self.layouts
            .lock()
            .unwrap()
            .retain(|(account, _), _| account != &a.id);
        self.store.forget_mail(&a.id)?;
        let mine = format!("{}:", a.id);
        self.readable
            .lock()
            .unwrap()
            .retain(|_, m| m.account != a.id);
        self.readable_order
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        self.layouts_changed(&a.id);
        Ok(saved)
    }
    /// Whether this account's mail is encrypted with a Pinal key bundle.
    pub fn encrypted(&self, a: &Account) -> bool {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        #[cfg(test)]
        if let Some(secret) = &self.test_secret {
            return !secret.mail_bundle.is_empty();
        }
        self.saved_credentials(&a.id)
            .map(|s| !s.mail_bundle.is_empty())
            .unwrap_or(false)
    }
    /// `encrypted`, but a keychain that can't be read counts as encrypted:
    /// for what must stay in memory if it is.
    pub fn maybe_encrypted(&self, a: &Account) -> bool {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        #[cfg(test)]
        if let Some(secret) = &self.test_secret {
            return !secret.mail_bundle.is_empty();
        }
        self.saved_credentials(&a.id)
            .map(|s| !s.mail_bundle.is_empty())
            .unwrap_or(true)
    }
    /// Opens the key bundle with the Pinal password (or the recovery key) and
    /// keeps the mail key in the keychain, so later launches need no password.
    pub fn unlock(&self, a: &Account, secret: &str) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut s = self.credentials(a)?;
        ensure!(
            !s.mail_bundle.is_empty(),
            t!("manage-backend-this-accounts-mail-is-not-encrypted")
        );
        let bundle: crate::manage::crypto::KeyBundle = serde_json::from_str(&s.mail_bundle)?;
        let secret = secret.trim_end_matches(['\r', '\n']);
        let mk = if crate::manage::crypto::looks_like_recovery_key(secret) {
            crate::manage::crypto::unlock_with_recovery_key(&bundle, secret)?
        } else {
            crate::manage::crypto::unlock_with_password(&bundle, secret)?
        };
        let keys = crate::manage::crypto::open_keys(&bundle, &mk)?;
        s.mail_key = crate::manage::crypto::encode_master_key(&mk);
        #[cfg(not(test))]
        self.save_credentials(&a.id, &s)?;
        self.mail_keys
            .lock()
            .unwrap()
            .insert(a.id.clone(), Arc::new(keys));
        Ok(())
    }
    /// Forgets the mail key on this device; the password unlocks it again.
    pub fn lock_mail(&self, a: &Account) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.mail_keys.lock().unwrap().remove(&a.id);
        self.readable
            .lock()
            .unwrap()
            .retain(|_, m| m.account != a.id);
        let mine = format!("{}:", a.id);
        self.readable_order
            .lock()
            .unwrap()
            .retain(|m| !m.starts_with(&mine));
        let mut s = self.saved_credentials(&a.id)?;
        s.mail_key.zeroize();
        s.mail_key.clear();
        self.save_credentials(&a.id, &s)
    }
    /// RFC 9788 §6.1: how `m` came protected, for answering it (see
    /// `protected_reply`), from its source as stored. A message whose
    /// source isn't here yet counts as unprotected unless the reader saw
    /// it decrypted.
    pub fn answering(&self, m: &Mail) -> crate::manage::protected_reply::Original {
        let decrypted = self.readable.lock().unwrap().contains_key(&m.id)
            || self.verdict(&m.id).is_some_and(|v| v.decrypted)
            || self.smime_verdict(&m.id).is_some_and(|v| v.decrypted);
        match self.store.raw(&m.id).ok().flatten() {
            Some(raw) => crate::manage::protected_reply::Original::of(&raw),
            None => crate::manage::protected_reply::Original {
                encrypted: decrypted,
                hidden_subject: false,
            },
        }
    }
    /// The subject `m` really has: as decrypted here, where it was (a
    /// hidden one reads "..." outside, RFC 9788 §5.2.1), else as listed.
    pub fn real_subject(&self, m: &Mail) -> String {
        self.readable
            .lock()
            .unwrap()
            .get(&m.id)
            .map_or_else(|| m.subject.clone(), |r| r.subject.clone())
    }
    /// Puts what lists show of decrypted messages (previews, attachments)
    /// back on messages reloaded from the disk cache, but not their text:
    /// a list holds messages without bodies (see `with_readable` for the
    /// one opened).
    ///
    /// Only the rows changed are written to (`MailRow`s that aren't are
    /// left shared).
    pub fn with_readable_previews<M: AsRef<Mail> + AsMut<Mail>>(
        &self,
        mut messages: Vec<M>,
    ) -> Vec<M> {
        let readable = self.readable.lock().unwrap();
        for m in messages.iter_mut().filter(|m| m.as_ref().body.is_none()) {
            if let Some(r) = readable.get(&m.as_ref().id) {
                let m = m.as_mut();
                m.subject = r.subject.clone();
                m.reply_to = r.reply_to.clone();
                m.snippet = r.snippet.clone();
                m.set_attachments(r.attachments().to_vec());
                m.has_attachments = r.has_attachments;
            }
        }
        messages
    }
    /// Puts decrypted bodies back on messages reloaded from the disk cache.
    pub fn with_readable(&self, mut messages: Vec<Mail>) -> Vec<Mail> {
        let readable = self.readable.lock().unwrap();
        for m in messages.iter_mut().filter(|m| m.body.is_none()) {
            if let Some(r) = readable.get(&m.id) {
                m.body = r.body.clone();
                m.html = r.html.clone();
                m.inline = r.inline.clone();
                m.subject = r.subject.clone();
                m.reply_to = r.reply_to.clone();
                m.snippet = r.snippet.clone();
                m.set_attachments(r.attachments().to_vec());
                m.has_attachments = r.has_attachments;
            }
        }
        messages
    }
    fn keys(&self, a: &Account) -> Result<Option<Arc<Vec<pgp::composed::SignedSecretKey>>>> {
        if let Some(keys) = self.mail_keys.lock().unwrap().get(&a.id) {
            return Ok(Some(keys.clone()));
        }
        let s = self.credentials(a)?;
        let Some(mk) = crate::manage::crypto::decode_master_key(&s.mail_key) else {
            return Ok(None);
        };
        let bundle: crate::manage::crypto::KeyBundle = serde_json::from_str(&s.mail_bundle)?;
        let keys = Arc::new(crate::manage::crypto::open_keys(&bundle, &mk)?);
        self.mail_keys
            .lock()
            .unwrap()
            .insert(a.id.clone(), keys.clone());
        Ok(Some(keys))
    }
    /// Whether this computer can decrypt the message: it is encrypted, and
    /// the account's keys opened it.
    pub fn decrypts(&self, a: &Account, raw: &[u8]) -> bool {
        matches!(
            self.plaintext(a, raw),
            Ok((crate::manage::crypto::Protection::Pinal, _))
        )
    }
    /// Your OpenPGP keyring, read the first time: your own keys from the
    /// keychain, other people's from the database (see
    /// `Keyring::own_part`). A keychain entry that still holds other
    /// people's keys, as an older Picacho kept them, moves them over.
    pub fn keyring(&self) -> Arc<crate::manage::openpgp::Keyring> {
        use crate::manage::openpgp::Keyring;
        let mut kept = self.keyring.lock().unwrap();
        if let Some(ring) = &*kept {
            return ring.clone();
        }
        #[cfg(test)]
        let own = Keyring::default();
        #[cfg(not(test))]
        let own = Keyring::load().unwrap_or_default();
        let stored = self
            .store
            .preference(OPENPGP_KEYS)
            .and_then(|json| serde_json::from_str::<Keyring>(&json).ok());
        let ring = match stored {
            Some(others) => own.clone().with_others(others),
            None => own.clone(),
        };
        if own.has_others() {
            // Moved: into the database first, so a move cut short loses
            // nothing.
            let moved = serde_json::to_string(&ring.others_part())
                .map_err(anyhow::Error::from)
                .and_then(|json| self.store.set_preference(OPENPGP_KEYS, &json));
            #[cfg(not(test))]
            if moved.is_ok() {
                let _ = ring.save();
            }
            let _ = moved;
        }
        let ring = Arc::new(ring);
        *kept = Some(ring.clone());
        ring
    }
    /// Replaces the keyring, here and where it is kept: your own part in
    /// the keychain, rewritten only when it changed, other people's in
    /// the database. Messages read with the old one are read again with
    /// this one when next opened.
    pub fn set_keyring(&self, ring: crate::manage::openpgp::Keyring) -> Result<()> {
        let before = self.keyring();
        if before.others_part() != ring.others_part() {
            self.store
                .set_preference(OPENPGP_KEYS, &serde_json::to_string(&ring.others_part())?)?;
        }
        if before.own_part() != ring.own_part() {
            #[cfg(not(test))]
            ring.save()?;
            crate::manage::openpgp::forget_parsed_secrets();
        }
        *self.keyring.lock().unwrap() = Some(Arc::new(ring));
        self.verdicts.lock().unwrap().clear();
        Ok(())
    }
    /// Looks up keys for those of `emails` that have none here (WKD, then
    /// keys.openpgp.org), keeping those found. Returns the addresses a
    /// key was found for. Lookups that fail are skipped.
    pub fn find_keys(&self, emails: &[String]) -> Vec<String> {
        let ring = self.keyring();
        let missing: Vec<&String> = emails
            .iter()
            .filter(|e| ring.key_for(e).is_none())
            .collect();
        if missing.is_empty() || cfg!(test) {
            return Vec::new();
        }
        let mut next = crate::manage::openpgp::Keyring::clone(&ring);
        let mut found = Vec::new();
        for email in missing {
            let Ok(tls) = self.tls_connector() else { break };
            if let Ok(Some((data, source))) = crate::sync::keys::lookup(email, tls)
                && next.add_found_from(email, &data, source).unwrap_or(false)
            {
                found.push(email.clone());
            }
        }
        if !found.is_empty() {
            let _ = self.set_keyring(next);
        }
        found
    }
    /// Keeps the key an Autocrypt header in a received message gives for
    /// its sender, if no key for them was imported by hand.
    fn learn_autocrypt(&self, raw: &[u8]) {
        // Peer state (Autocrypt 1.1 §2.3), for every message that counts,
        // with or without a header; received now, as it is processed.
        use crate::manage::openpgp::{Peer, key_fingerprint, peer_preference_key};
        let Some(message) =
            crate::sync::keys::autocrypt_message(raw, chrono::Utc::now().timestamp())
        else {
            return;
        };
        let seen_key = peer_preference_key(&message.from);
        let before = self.store.preference(&seen_key).unwrap_or_default();
        let mut peer = Peer::from_preference(&before);
        let youngest = peer.observe(
            message.date,
            message
                .header
                .as_ref()
                .map(|h| (h.mutual, key_fingerprint(&h.key).unwrap_or_default())),
        );
        if peer.to_preference() != before {
            let _ = self.store.set_preference(&seen_key, &peer.to_preference());
        }
        let Some(header) = message.header.filter(|_| youngest) else {
            return;
        };
        let (email, key) = (header.addr, header.key);
        let ring = self.keyring();
        if ring.key_for(&email).is_some_and(|k| {
            use pgp::ser::Serialize as _;
            k.to_bytes().is_ok_and(|b| b == key)
        }) {
            return;
        }
        let mut next = crate::manage::openpgp::Keyring::clone(&ring);
        if next.add_autocrypt(&email, &key).unwrap_or(false) {
            let _ = self.set_keyring(next);
        }
    }
    /// Forgets what Autocrypt learned of `email` (Autocrypt 1.1 §2.3): its
    /// peer state, and its key where only Autocrypt gave it (see
    /// `Keyring::reset_peer`). Their next message starts afresh. Returns
    /// whether there was anything to forget; an address that isn't one
    /// (`autocrypt_address`) is refused.
    pub fn reset_autocrypt_peer(&self, email: &str) -> Result<bool> {
        let email = autocrypt_address(email).with_context(|| {
            t!(
                "manage-backend-autocrypt-reset-not-an-address",
                email = email
            )
        })?;
        let key = crate::manage::openpgp::peer_preference_key(&email);
        let had_state = self.store.preference(&key).is_some();
        if had_state {
            self.store.remove_preference(&key)?;
        }
        let mut next = crate::manage::openpgp::Keyring::clone(&self.keyring());
        let had_key = next.reset_peer(&email);
        if had_key {
            self.set_keyring(next)?;
        }
        Ok(had_state || had_key)
    }
    /// Autocrypt's recommendation for a message from your address `from`
    /// to `recipients` (Autocrypt 1.1 §2.3), with their peer state as kept
    /// and `from`'s prefer-encrypt=mutual (Settings → Encryption). A
    /// suggestion only: it never turns Encrypt on in the composer.
    ///
    /// Recipients are taken once each, case aside; `None` past
    /// `AUTOCRYPT_RECOMMEND_LIMIT` of them (each costs a key lookup and a
    /// preference read), or for an address that isn't one.
    pub fn autocrypt_recommendation(
        &self,
        from: &str,
        recipients: &[String],
        reply_to_encrypted: bool,
    ) -> Option<crate::manage::openpgp::Recommendation> {
        use crate::manage::openpgp::{Peer, peer_preference_key};
        let mut seen = HashSet::new();
        let mut distinct: Vec<String> = Vec::new();
        for r in recipients {
            let r = autocrypt_address(r)?;
            if seen.insert(r.clone()) {
                if distinct.len() == AUTOCRYPT_RECOMMEND_LIMIT {
                    return None;
                }
                distinct.push(r);
            }
        }
        let peers: Vec<(String, Option<Peer>)> = distinct
            .into_iter()
            .map(|r| {
                let peer = self
                    .store
                    .preference(&peer_preference_key(&r))
                    .map(|v| Peer::from_preference(&v));
                (r, peer)
            })
            .collect();
        let ring = self.keyring();
        Some(ring.recommend(&peers, ring.prefers_mutual(from), reply_to_encrypted))
    }
    /// Forgets what OpenPGP and S/MIME found of messages read so far, so
    /// each is opened again when next read: a security key was unlocked.
    pub(crate) fn forget_verdicts(&self) {
        self.verdicts.lock().unwrap().clear();
        self.smime_verdicts.lock().unwrap().clear();
    }
    /// What OpenPGP found when the message was last read, if it had any.
    pub fn verdict(&self, id: &str) -> Option<crate::manage::openpgp::Verdict> {
        self.verdicts.lock().unwrap().get(id).cloned()
    }
    /// Your S/MIME certificates, read from the keychain the first time.
    pub fn certificates(&self) -> Arc<crate::manage::smime::Certificates> {
        let mut kept = self.certificates.lock().unwrap();
        if let Some(c) = &*kept {
            return c.clone();
        }
        #[cfg(test)]
        let certs = crate::manage::smime::Certificates::default();
        #[cfg(not(test))]
        let certs = crate::manage::smime::Certificates::load().unwrap_or_default();
        let certs = Arc::new(certs);
        *kept = Some(certs.clone());
        certs
    }
    pub fn set_certificates(&self, certs: crate::manage::smime::Certificates) -> Result<()> {
        #[cfg(not(test))]
        certs.save()?;
        *self.certificates.lock().unwrap() = Some(Arc::new(certs));
        self.smime_verdicts.lock().unwrap().clear();
        Ok(())
    }
    /// What S/MIME found when the message was last read, if it had any.
    pub fn smime_verdict(&self, id: &str) -> Option<crate::manage::smime::Verdict> {
        self.smime_verdicts.lock().unwrap().get(id).cloned()
    }
    /// Opens an S/MIME message with your certificates, keeping the
    /// signer's certificate for writing back encrypted.
    fn open_smime(
        &self,
        id: Option<&str>,
        raw: &[u8],
    ) -> Option<(crate::manage::crypto::Protection, Vec<u8>)> {
        let certs = self.certificates();
        // RFC 5280 §5: with revocation lists added, each signer is checked
        // against them; lists that can't be loaded leave it unchecked.
        let checked = self.smime_crl_check().and_then(|crls| {
            crate::manage::smime::open_checking_revocation(raw, &certs, &crls).ok()
        });
        let (readable, verdict, signer) = match checked {
            Some(opened) => opened?,
            None => crate::manage::smime::open(raw, &certs)?,
        };
        if let Some(signer) = &signer {
            let mut next = crate::manage::smime::Certificates::clone(&certs);
            // The address the message says it is from: a certificate is
            // kept only for it.
            let from = mailparse::parse_headers(raw)
                .ok()
                .and_then(|(h, _)| {
                    use mailparse::MailHeaderMap as _;
                    h.get_first_value("From")
                })
                .map(|v| crate::sync::mime::receipt_address(&v))
                .unwrap_or_default();
            let learned = crate::manage::smime::learn(&mut next, signer, &verdict.signature, &from)
                .unwrap_or(false);
            // Its issuer, as the message carried it, for revocation checks
            // before writing to them (`smime_revocation`).
            let learned = (next
                .encryption_certificate(&from)
                .is_some_and(|c| c.to_der().ok() == signer.to_der().ok())
                && next.learn_issuer(signer, &verdict.carried))
                || learned;
            // RFC 8551 §2.7.1: and what they can decrypt, for writing back.
            if crate::manage::smime::learn_capabilities(&mut next, &verdict) || learned {
                let _ = self.set_certificates(next);
            }
        }
        let protection = if verdict.decrypted {
            crate::manage::crypto::Protection::Pinal
        } else {
            crate::manage::crypto::Protection::None
        };
        if let Some(id) = id {
            self.smime_verdicts
                .lock()
                .unwrap()
                .insert(id.to_owned(), verdict);
        }
        Some((protection, readable))
    }
    /// Opens a message with your own OpenPGP keys, where it has OpenPGP
    /// protection. Decrypted ones are kept from the disk cache as Pinal's are.
    fn open_openpgp(
        &self,
        id: Option<&str>,
        raw: &[u8],
    ) -> Option<(crate::manage::crypto::Protection, Vec<u8>)> {
        let ring = self.keyring();
        if ring.secret.is_empty() && ring.public.is_empty() && ring.cards.is_empty() {
            return None;
        }
        let (readable, verdict) = crate::manage::openpgp::open(raw, &ring)?;
        let protection = if verdict.decrypted {
            crate::manage::crypto::Protection::Pinal
        } else {
            crate::manage::crypto::Protection::None
        };
        if let Some(id) = id {
            self.verdicts.lock().unwrap().insert(id.to_owned(), verdict);
        }
        Some((protection, readable))
    }
    /// The readable message: decrypted here when Pinal stored it encrypted.
    /// A source given by value comes back as it is where nothing opens it
    /// (most mail), rather than copied: one may be hundreds of MB.
    fn plaintext<'r>(
        &self,
        a: &Account,
        raw: impl Into<std::borrow::Cow<'r, [u8]>>,
    ) -> Result<(crate::manage::crypto::Protection, Vec<u8>)> {
        self.plaintext_of(a, None, raw)
    }
    /// `plaintext` where it can't fail: what's readable, or `raw` as it is
    /// where it can't be opened here (a message encrypted to a key this
    /// device hasn't). Given whole and with nothing to decrypt, it isn't
    /// copied.
    pub(super) fn plaintext_or_raw(&self, a: &Account, raw: Vec<u8>) -> Vec<u8> {
        if crate::manage::crypto::encrypted_part(&raw).is_none() {
            return self.open_unencrypted(None, raw.into()).1;
        }
        self.plaintext(a, &raw)
            .map(|(_, plain)| plain)
            .unwrap_or(raw)
    }
    /// A message with no encrypted part: signed mail opened to what it
    /// signed (its signature checked), else `raw` as it is.
    fn open_unencrypted(
        &self,
        id: Option<&str>,
        raw: std::borrow::Cow<'_, [u8]>,
    ) -> (crate::manage::crypto::Protection, Vec<u8>) {
        use crate::manage::crypto::Protection;
        if let Some(opened) = self.open_openpgp(id, &raw) {
            return opened;
        }
        if let Some(opened) = self.open_smime(id, &raw) {
            return opened;
        }
        // Nothing to decrypt (as `crypto::open_message` says).
        let p = if crate::manage::crypto::sender_encrypted(&raw) {
            Protection::Foreign
        } else {
            Protection::None
        };
        (p, raw.into_owned())
    }
    /// `plaintext`, noting what OpenPGP found for message `id`.
    pub(super) fn plaintext_of<'r>(
        &self,
        a: &Account,
        id: Option<&str>,
        raw: impl Into<std::borrow::Cow<'r, [u8]>>,
    ) -> Result<(crate::manage::crypto::Protection, Vec<u8>)> {
        use crate::manage::crypto::Protection;
        let raw = raw.into();
        if crate::manage::crypto::encrypted_part(&raw).is_none() {
            return Ok(self.open_unencrypted(id, raw));
        }
        // Not a Pinal account's: your own keys may open it.
        if a.service != Service::Pinal {
            if let Some(opened) = self.open_openpgp(id, &raw) {
                return Ok(opened);
            }
            return Ok((Protection::Foreign, raw.into_owned()));
        }
        let Some(keys) = self.keys(a)? else {
            // Accounts added before encryption existed have no key bundle.
            ensure!(
                a.service != Service::Pinal || !self.credentials(a)?.mail_bundle.is_empty(),
                t!("manage-backend-this-message-is-encrypted-remove-this")
            );
            return Err(crate::manage::crypto::Locked.into());
        };
        crate::manage::crypto::open_message(&raw, &keys)
    }
    pub fn sync(
        &self,
        a: &Account,
        mailbox: impl Into<Mailbox>,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let _route = crate::sync::proxy::scope(&a.id);
        let mailbox = mailbox.into();
        // Background downloads and listing give way to a sync between
        // messages, so new mail isn't stuck behind a whole batch.
        let waiting = self.wait_for(&a.id);
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        drop(waiting);
        // Recording turned on or off since (perhaps by another process).
        crate::manage::diagnostics::refresh(&self.store);
        // Timed from here, not while waiting for the account's other work.
        let started = chrono::Utc::now().timestamp();
        let clock = std::time::Instant::now();
        let mut retried = false;
        let result = match self.sync_once(a, &mailbox, limit) {
            Err(error) if crate::sync::retry::transient(&error) => {
                // Only downloads/snapshots are replayed, never MOVE or SMTP.
                retried = true;
                std::thread::sleep(std::time::Duration::from_millis(250));
                self.sync_once(a, &mailbox, limit)
            }
            result => result,
        };
        drop(_operation);
        crate::manage::diagnostics::record(
            &self.store,
            &a.id,
            crate::manage::diagnostics::Run {
                kind: "sync",
                protocol: crate::manage::diagnostics::incoming_protocol(a).label(),
                scope: &mailbox.key(),
                started,
                took: clock.elapsed(),
                retried,
            },
            result.as_ref().map(|listed| Some(listed.len() as u64)),
        );
        // What after-sending rules do to a sent copy, once it is listed.
        if result.is_ok() {
            crate::manage::rule_effects::apply_pending_sent(self, a);
        }
        // Tuta's servers don't schedule: its guests' answers, and changes
        // and cancellations from organizers, are applied here.
        if let Ok(rows) = &result
            && a.tuta()
            && mailbox.folder() == Folder::Inbox
        {
            self.apply_tuta_itip(a, rows);
        }
        result
    }
    fn sync_once(&self, a: &Account, mailbox: &Mailbox, limit: usize) -> Result<Vec<Mail>> {
        let folder = mailbox.folder();
        if a.provider == Provider::Pop3 {
            let secret = self.credentials(a)?;
            let result = self.sync_pop(a, folder, limit, pop_secret(a, &secret));
            return self.pop_limited(a, result);
        }
        if a.provider == Provider::Proton {
            return self.sync_proton(a, mailbox, limit);
        }
        if a.tuta() {
            return self.sync_tuta(a, mailbox, limit);
        }
        if a.zero_access() {
            return self.sync_za(a, mailbox, limit);
        }
        if a.provider == Provider::Jmap {
            return self.sync_jmap(a, mailbox, limit);
        }
        if a.gmail_api() {
            return self.sync_gmail(a, mailbox, limit);
        }
        if a.graph() {
            return self.sync_graph(a, mailbox, limit);
        }
        if a.ews() {
            return self.sync_ews(a, mailbox, limit);
        }
        if folder == Folder::Drafts {
            return Ok(vec![]);
        }
        self.with_imap(a, |c| {
            // Changes made while offline reach the server before anything
            // is read from it.
            self.replay_offline(c, a)?;
            // One LIST per sync keeps the folder list current.
            let names = c.names(true)?.to_vec();
            // How it names folders, for folders made offline.
            self.note_folder_layout(c, a, &names);
            // Folders renamed elsewhere keep their cache, before any is
            // checked or would be fetched again under its new name.
            if let Err(e) = self.follow_listed_renames(c, a, &names) {
                eprintln!("Picacho: couldn't check for folders renamed elsewhere: {e:#}");
            }
            let _ = self.store.save_folders(&a.id, &custom_folders(&names));
            let folders = shown_folders(&names);
            if folder == Folder::All {
                return self.sync_all(c, a, &names, &folders, limit);
            }
            if folder != Folder::Starred {
                let remote = remote_name(&names, a, mailbox)?;
                return self.sync_remote(c, a, mailbox, &remote, limit);
            }
            let folders = if a.provider == Provider::Gmail {
                vec![Folder::Archive]
            } else {
                vec![
                    Folder::Inbox,
                    Folder::Sent,
                    Folder::Archive,
                    Folder::Junk,
                    Folder::Trash,
                ]
            };
            let mut result = Vec::new();
            let mut visited = std::collections::HashSet::new();
            for source in folders {
                let remote = match resolve_in(&names, a.provider, source) {
                    Ok(remote) => remote,
                    Err(_) if source != Folder::Inbox => continue,
                    Err(e) => return Err(e),
                };
                if visited.insert(remote.clone()) {
                    let selected = c.select(&remote)?;
                    result.extend(self.full_sync(
                        c,
                        a,
                        &source.into(),
                        &remote,
                        &selected,
                        true,
                        limit,
                    )?);
                }
            }
            result.sort_by(Mail::newest_first);
            let mut seen = std::collections::HashSet::new();
            result.retain(|m| {
                seen.insert(if m.message_id.is_empty() {
                    m.id.clone()
                } else {
                    m.message_id.clone()
                })
            });
            result.truncate(limit);
            Ok(result)
        })
    }
    /// All Mail: brings each of the account's mailboxes up to date (Gmail's
    /// labels are in its All Mail already, so its own folders are left out),
    /// then lists the newest of everything cached but drafts.
    fn sync_all(
        &self,
        c: &mut Connection,
        a: &Account,
        names: &[Name],
        folders: &[crate::manage::model::RemoteFolder],
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let mut visited = std::collections::HashSet::new();
        for source in [
            Folder::Inbox,
            Folder::Sent,
            Folder::Archive,
            Folder::Junk,
            Folder::Trash,
        ] {
            let remote = match resolve_in(names, a.provider, source) {
                Ok(remote) => remote,
                Err(_) if source != Folder::Inbox => continue,
                Err(e) => return Err(e),
            };
            if visited.insert(remote.clone()) && !self.unchanged(c, a, &remote) {
                self.sync_remote(c, a, &source.into(), &remote, limit)?;
            }
        }
        if a.provider != Provider::Gmail {
            for folder in folders {
                if !visited.insert(folder.name.clone()) || self.unchanged(c, a, &folder.name) {
                    continue;
                }
                let mailbox = Mailbox::Remote(folder.name.clone());
                // One folder that can't be read doesn't keep the rest from showing.
                if let Err(e) = self.sync_remote(c, a, &mailbox, &folder.name, limit)
                    && crate::sync::retry::transient(&e)
                {
                    return Err(e);
                }
            }
        }
        self.store.newest(&a.id, Folder::All, limit)
    }
    /// Whether a mailbox is as its cache last saw it, by the counters the
    /// listing gave (LIST-STATUS): the same UIDVALIDITY, UIDNEXT, message
    /// count and HIGHESTMODSEQ, so nothing arrived, left or changed flags,
    /// and it needn't even be selected. Without HIGHESTMODSEQ a flag change
    /// wouldn't show, so it's synced as usual.
    fn unchanged(&self, c: &Connection, a: &Account, remote: &str) -> bool {
        let Some(now) = c.statuses.get(remote) else {
            return false;
        };
        let Ok(Some(saved)) = self.store.mailbox_state(&a.id, remote) else {
            return false;
        };
        now.modseq.is_some()
            && saved.modseq == now.modseq
            && saved.validity == now.validity
            && saved.uid_next == now.uid_next
            && saved.exists == now.messages
            && saved.days == a.sync.days
    }
    /// RFC 8474 §4.1 with RFC 3501 §6.3.5: folders another client renamed,
    /// recognized in the listing itself by the MAILBOXID each folder's
    /// LIST-STATUS counters carry, before any of them is checked. A folder
    /// cached under a name the server no longer lists, whose MAILBOXID and
    /// UIDVALIDITY a newly listed name has, is that folder renamed: its
    /// cache follows it (`Store::rename_mailbox`), sources included, as
    /// for a rename made here, and its cleanup rules with it. An id two
    /// old or two new names share is left alone, as is a new name already
    /// cached. Folders whose saved state has no MAILBOXID yet (synced
    /// before the server sent one) get the listing's, so their renames
    /// are caught later. Returns the (old, new) names followed.
    ///
    /// Without MAILBOXID in the listing (no OBJECTID, or no LIST-STATUS),
    /// nothing happens here: `renamed_from` catches the rename when the
    /// new name is first selected.
    fn follow_listed_renames(
        &self,
        c: &Connection,
        a: &Account,
        names: &[Name],
    ) -> Result<Vec<(String, String)>> {
        use std::collections::{HashMap, HashSet};
        if !c.statuses.values().any(|s| s.mailbox_id.is_some()) {
            return Ok(Vec::new());
        }
        let listed: HashSet<&str> = names.iter().map(|n| n.name.as_str()).collect();
        let saved = self.store.mailbox_states(&a.id)?;
        // Cached folders the server no longer lists, by MAILBOXID; `None`
        // where several share one, which says nothing about which moved.
        let mut gone: HashMap<&str, Option<&str>> = HashMap::new();
        for (name, state) in &saved {
            if !state.mailbox_id.is_empty() && !listed.contains(name.as_str()) {
                gone.entry(state.mailbox_id.as_str())
                    .and_modify(|old| *old = None)
                    .or_insert(Some(name.as_str()));
            }
        }
        // How many listed folders carry each id: one id on two folders
        // can't be told apart either.
        let mut carried: HashMap<&str, usize> = HashMap::new();
        for status in c.statuses.values() {
            if let Some(id) = status.mailbox_id.as_deref() {
                *carried.entry(id).or_default() += 1;
            }
        }
        let mut moved = Vec::new();
        // In listing order, so the outcome doesn't depend on hashing.
        for name in names {
            let Some(status) = c.statuses.get(&name.name) else {
                continue;
            };
            let Some(id) = status.mailbox_id.as_deref() else {
                continue;
            };
            if let Some(state) = saved.get(&name.name) {
                if state.mailbox_id.is_empty() && state.validity == status.validity {
                    let state = store::MailboxState {
                        mailbox_id: id.to_owned(),
                        ..state.clone()
                    };
                    self.store
                        .save_mailbox_state(&a.id, &name.name, Some(&state))?;
                }
                continue;
            }
            if carried.get(id) != Some(&1) {
                continue;
            }
            let Some(Some(old)) = gone.get(id).copied() else {
                continue;
            };
            let same_generation = status.validity > 0
                && saved
                    .get(old)
                    .is_some_and(|state| state.validity == status.validity);
            if same_generation {
                // Each old name is followed once.
                gone.remove(id);
                moved.push((old.to_owned(), name.name.clone()));
            }
        }
        let mut followed = Vec::with_capacity(moved.len());
        for (old, new) in moved {
            // One that can't be followed is left as it was: checking the
            // new name tries again (`renamed_from`).
            if let Err(e) = self.store.rename_mailbox(&a.id, &old, &new) {
                eprintln!("Picacho: couldn't follow a folder renamed elsewhere: {e:#}");
                continue;
            }
            self.forget_layout(a, &Mailbox::Remote(old.clone()));
            self.forget_layout(a, &Mailbox::Remote(new.clone()));
            followed.push((old, new));
        }
        self.note_renamed_elsewhere(a, &followed)?;
        Ok(followed)
    }
    /// What follows a folder another client renamed, once its cache has:
    /// its cleanup rules, favorites and virtual folders, as for a rename
    /// made here (saved now, so they follow even with no window open), and
    /// the window, told through `take_renamed_elsewhere`.
    fn note_renamed_elsewhere(&self, a: &Account, moved: &[(String, String)]) -> Result<()> {
        /// Renames kept per account for a window that hasn't asked yet;
        /// past this the oldest go (what they changed is saved already).
        const KEPT: usize = 256;
        if moved.is_empty() {
            return Ok(());
        }
        {
            let mut waiting = self.renamed_elsewhere.lock().unwrap();
            let list = waiting.entry(a.id.clone()).or_default();
            list.extend(moved.iter().cloned());
            if list.len() > KEPT {
                let extra = list.len() - KEPT;
                list.drain(..extra);
            }
        }
        let mut org = crate::manage::organize::Organizing::load(&self.store);
        if org.follow_renames(&a.id, moved) {
            org.save(&self.store);
        }
        let mut retention = retention::RetentionSettings::load(&self.store);
        if retention.follow_renames(&a.id, moved) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::follow_renames(&self.store, &a.id, moved)?;
        Ok(())
    }
    /// The account's folders renamed by another client whose cache was
    /// followed since last asked, as (old, new) names, oldest first, for
    /// the window to follow in its favorites, rules and open folder.
    pub fn take_renamed_elsewhere(&self, account: &str) -> Vec<(String, String)> {
        self.renamed_elsewhere
            .lock()
            .unwrap()
            .remove(account)
            .unwrap_or_default()
    }
    /// The name `remote` had before another client renamed it: a cached
    /// mailbox with the same MAILBOXID and UIDVALIDITY (RFC 8474 §4.1, RFC
    /// 3501 §6.3.5) that the server no longer lists. For servers whose
    /// listing doesn't carry MAILBOXID (`follow_listed_renames`).
    fn renamed_from(
        &self,
        c: &mut Connection,
        a: &Account,
        remote: &str,
        selected: &Selected,
    ) -> Option<String> {
        let listed: std::collections::HashSet<String> = c
            .names(false)
            .ok()?
            .iter()
            .map(|n| n.name.clone())
            .collect();
        let (old, _) = self
            .store
            .mailbox_ids(&a.id)
            .ok()?
            .into_iter()
            .find(|(name, id)| {
                *id == selected.mailbox_id && name != remote && !listed.contains(name)
            })?;
        let saved = self.store.mailbox_state(&a.id, &old).ok()??;
        (saved.validity == selected.validity).then_some(old)
    }
    /// Brings one server mailbox's cache up to date. After a first full
    /// synchronization, later ones ask only for what changed: messages past
    /// the last UIDNEXT, flags changed since the last HIGHESTMODSEQ (or the
    /// newest flags, without CONDSTORE), and a full search only when the
    /// message count shows something was removed.
    fn sync_remote(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let state = self.store.mailbox_state(&a.id, remote)?;
        // With QRESYNC the SELECT itself says what was removed (VANISHED)
        // and which flags changed since the saved HIGHESTMODSEQ, so removals
        // no longer need a full SEARCH to reconcile.
        let resync_from = state
            .as_ref()
            .filter(|s| c.enabled.qresync && s.days == a.sync.days && s.uid_next > 0)
            .and_then(|s| s.modseq.map(|m| (s.validity, m, s.exists)));
        let (selected, resync) = match resync_from {
            Some((validity, modseq, exists)) => {
                // The UIDs kept here (known-uids, RFC 7162 §3.2.5.1): only
                // their removals are reported, not every UID ever removed.
                let prefix = format!("{}:{remote}:{validity}:", a.id);
                let mut known: Vec<u32> = self
                    .store
                    .cached_ids(&a.id, &prefix)?
                    .iter()
                    .filter_map(|id| id.strip_prefix(&prefix)?.parse().ok())
                    .collect();
                known.sort_unstable();
                // Where the cache has the whole mailbox as last seen, the
                // UIDs' places were their sequence numbers (seq-match-data).
                let numbered = known.len() == exists as usize;
                match c.select_resync(remote, validity, modseq, &known, numbered) {
                    // A server refusing QRESYNC's parameters: a plain
                    // SELECT, then the changes and removals asked with
                    // UID FETCH (CHANGEDSINCE … VANISHED) below.
                    Err(e)
                        if matches!(
                            e.downcast_ref::<ImapError>(),
                            Some(ImapError::No(_) | ImapError::Bad(_))
                        ) =>
                    {
                        (c.select(remote)?, None)
                    }
                    result => result?,
                }
            }
            None => (c.select(remote)?, None),
        };
        // RFC 8474 §4.1: a mailbox seen here for the first time whose
        // MAILBOXID is one a cached mailbox had, under a name no longer
        // listed, is that mailbox renamed elsewhere. Its cache follows it
        // (RFC 3501 §6.3.5: same UIDVALIDITY and UIDs) and the check starts
        // again from that state, rather than downloading it all again.
        if state.is_none()
            && !selected.mailbox_id.is_empty()
            && let Some(old) = self.renamed_from(c, a, remote, &selected)
        {
            self.store.rename_mailbox(&a.id, &old, remote)?;
            self.forget_layout(a, &Mailbox::Remote(old.clone()));
            self.note_renamed_elsewhere(a, &[(old, remote.to_owned())])?;
            return self.sync_remote(c, a, mailbox, remote, limit);
        }
        let Some((state, uid_next)) = state.zip(selected.uid_next).filter(|(state, next)| {
            state.validity == selected.validity
                && state.days == a.sync.days
                && state.uid_next > 0
                && *next >= state.uid_next
                // Many new messages: list the newest; the catalog lists the rest.
                && selected.exists <= state.exists.saturating_add(limit as u32)
        }) else {
            return self.full_sync(c, a, mailbox, remote, &selected, false, limit);
        };
        let validity = selected.validity;
        let fresh = if uid_next > state.uid_next && selected.exists > 0 {
            // "n:*" always includes the newest message, even below n.
            self.list_messages(
                c,
                a,
                mailbox.folder(),
                remote,
                validity,
                &format!("{}:*", state.uid_next),
                |uid| uid >= state.uid_next,
            )?
        } else {
            Vec::new()
        };
        let Extensions {
            condstore, gmail, ..
        } = c.extensions()?;
        // With QRESYNC on, a CHANGEDSINCE fetch lists removals too
        // (VANISHED), as a resynchronizing SELECT does.
        let fetch_vanished =
            c.enabled.qresync && condstore && state.modseq.is_some() && selected.modseq.is_some();
        // Without removals, the count grows by exactly the new messages.
        // QRESYNC lists removals instead, so the count needn't add up.
        if resync.is_none()
            && !fetch_vanished
            && selected.exists != state.exists.saturating_add(fresh.len() as u32)
        {
            return self.full_sync(c, a, mailbox, remote, &selected, false, limit);
        }
        let prefix = format!("{}:{remote}:{validity}:", a.id);
        let items = flag_items(gmail);
        let (mut vanished, resynced) = match resync {
            Some(r) => (r.vanished, Some(r.changed)),
            None => (Vec::new(), None),
        };
        let rows = match (state.modseq, selected.modseq) {
            // The resynchronizing SELECT already sent the changed flags.
            _ if resynced.is_some() => resynced.unwrap_or_default(),
            (Some(old), Some(new)) if condstore => {
                if new == old {
                    Vec::new()
                } else {
                    let (rows, gone) = c.fetch_changes(items, old)?;
                    vanished = gone;
                    rows
                }
            }
            _ => {
                let newest: Vec<u32> = self
                    .store
                    .newest(&a.id, mailbox, limit)?
                    .into_iter()
                    .filter(|m| m.id.starts_with(&prefix))
                    .map(|m| m.uid)
                    .collect();
                if newest.is_empty() {
                    Vec::new()
                } else {
                    c.fetch_rows(&uid_ranges(&newest), items)?
                }
            }
        };
        let flags: Vec<store::FlagUpdate> = rows
            .iter()
            .filter(|r| r.flags.is_some())
            .map(|r| flag_update(r, gmail))
            .collect();
        let before = (a.sync.days > 0)
            .then(|| chrono::Utc::now().timestamp() - i64::from(a.sync.days) * 86_400);
        let removed: Vec<String> = vanished
            .iter()
            .map(|uid| format!("{prefix}{uid}"))
            .collect();
        self.store
            .apply_changes(mailbox, &a.id, &prefix, &fresh, &flags, &removed, before)?;
        if !removed.is_empty() {
            let gone: std::collections::HashSet<&String> = removed.iter().collect();
            self.readable
                .lock()
                .unwrap()
                .retain(|id, _| !gone.contains(id));
        }
        self.store.save_mailbox_state(
            &a.id,
            remote,
            Some(&store::MailboxState {
                validity,
                uid_next,
                exists: selected.exists,
                modseq: selected.modseq,
                days: a.sync.days,
                mailbox_id: selected.mailbox_id.clone(),
            }),
        )?;
        self.extend_layout(a, mailbox, validity, fresh.iter().map(|m| m.uid), &vanished);
        if !fresh.is_empty() {
            // Server threads for the new mail, where the server has them.
            let _ = self.thread_mailbox(c, a, remote, validity);
        }
        let mut result = self.store.newest(&a.id, mailbox, limit)?;
        result.retain(|m| m.id.starts_with(&prefix));
        Ok(result)
    }
    /// Catalogs up to `batch` more of a mailbox's headers, newest first,
    /// alongside the newest mail that `sync` keeps current. Repeated calls
    /// list the whole mailbox (within its sync window) without any manual
    /// paging. Bodies still download separately.
    pub fn catalog(
        &self,
        a: &Account,
        mailbox: impl Into<Mailbox>,
        batch: usize,
    ) -> Result<Catalog> {
        let mailbox = mailbox.into();
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        match self.catalog_once(a, &mailbox, batch) {
            Err(error) if crate::sync::retry::transient(&error) => {
                std::thread::sleep(std::time::Duration::from_millis(250));
                self.catalog_once(a, &mailbox, batch)
            }
            result => result,
        }
    }
    fn catalog_once(&self, a: &Account, mailbox: &Mailbox, batch: usize) -> Result<Catalog> {
        let folder = mailbox.folder();
        // Drafts are local; Starred and All Mail are assembled from the
        // other mailboxes.
        if folder == Folder::Drafts || folder.is_virtual() {
            return Ok(Catalog::default());
        }
        self.ensure_background(a)?;
        if a.provider == Provider::Pop3 {
            let secret = self.credentials(a)?;
            let result = self.catalog_pop(a, folder, batch, pop_secret(a, &secret));
            return self.pop_limited(a, result);
        }
        if a.provider == Provider::Proton {
            return self.catalog_proton(a, mailbox, batch);
        }
        if a.tuta() {
            return self.catalog_tuta(a, mailbox, batch);
        }
        if a.zero_access() {
            return self.catalog_za(a, mailbox, batch);
        }
        if a.provider == Provider::Jmap {
            return self.catalog_jmap(a, mailbox, batch);
        }
        if a.gmail_api() {
            return self.catalog_gmail(a, mailbox, batch);
        }
        if a.graph() {
            return self.catalog_graph(a, mailbox, batch);
        }
        if a.ews() {
            return self.catalog_ews(a, mailbox, batch);
        }
        self.with_imap(a, |c| {
            let remote = remote_name(c.names(false)?, a, mailbox)?;
            let selected = c.selected(&remote)?;
            let layout = self.layout_for(c, a, mailbox, &remote, &selected)?;
            let prefix = format!("{}:{remote}:{}:", a.id, layout.validity);
            let cached = self.store.cached_ids(&a.id, &prefix)?;
            let missing: Vec<u32> = layout
                .uids
                .iter()
                .copied()
                .filter(|uid| !cached.contains(&format!("{prefix}{uid}")))
                .collect();
            let next = &missing[missing.len().saturating_sub(batch)..];
            let added = self.list_uids(c, a, folder, &remote, layout.validity, next)?;
            // UIDs expunged since SEARCH have no headers; the next search drops
            // them. A batch with no headers at all would never finish.
            ensure!(
                next.is_empty() || !added.is_empty(),
                t!("manage-backend-the-server-omitted-requested-headers-cached")
            );
            self.store.save_messages(&added)?;
            Ok(Catalog {
                cataloged: layout.uids.len() - missing.len() + added.len(),
                total: layout.uids.len(),
                added,
                layout: Some(layout),
            })
        })
    }
    /// Lists specific messages of a mailbox now, for rows the list is
    /// showing before the catalog reaches them.
    pub fn fill(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        layout: &Layout,
        uids: &[u32],
    ) -> Result<Vec<Mail>> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let prefix = format!("{}:{}:{}:", a.id, layout.remote, layout.validity);
        let cached = self.store.cached_ids(&a.id, &prefix)?;
        let wanted: Vec<u32> = uids
            .iter()
            .copied()
            .filter(|uid| !cached.contains(&format!("{prefix}{uid}")))
            .collect();
        if wanted.is_empty() || !a.imap() {
            return Ok(Vec::new());
        }
        self.with_imap(a, |c| {
            let selected = c.selected(&layout.remote)?;
            ensure!(
                selected.validity == layout.validity,
                t!("manage-backend-the-server-reset-this-mailboxs-message")
            );
            let added = self.list_uids(
                c,
                a,
                mailbox.folder(),
                &layout.remote,
                layout.validity,
                &wanted,
            )?;
            self.store.save_messages(&added)?;
            Ok(added)
        })
    }
    /// What the message list shows for a mailbox: its cached messages and,
    /// once its layout is known, a placeholder for every message not listed
    /// yet, all in arrival order (newest first) so rows keep their places
    /// as they load. Before this launch has a layout, the last sync's saved
    /// UIDVALIDITY gives the same arrival order, so the list doesn't reorder
    /// when the first sync after a relaunch finishes.
    ///
    /// Rows of `reuse` (the list this one replaces) still as stored are
    /// shared rather than read again (`Store::summary_rows`).
    #[cfg(test)]
    pub fn listed(
        &self,
        account: &str,
        mailbox: &Mailbox,
        reuse: &RowReuse,
    ) -> Result<(Vec<MailRow>, Option<Layout>)> {
        self.listed_into(account, mailbox, reuse, |row| row)
    }
    /// `listed`, each row (placeholders too) given to `into` as it's read
    /// and what it makes of it kept, in the same order (`Arrival`).
    pub fn listed_into<T: Arrival>(
        &self,
        account: &str,
        mailbox: &Mailbox,
        reuse: &RowReuse,
        mut into: impl FnMut(MailRow) -> T,
    ) -> Result<(Vec<T>, Option<Layout>)> {
        let mut messages =
            self.store
                .summary_rows_into(account, mailbox.clone(), reuse, &mut into)?;
        let layout = self.layout(account, mailbox);
        let saved = if layout.is_none() && !mailbox.folder().is_virtual() {
            match messages.first().map(|m| m.arrival_remote().to_owned()) {
                Some(remote) => self
                    .store
                    .mailbox_state(account, &remote)?
                    .map(|state| format!("{account}:{remote}:{}:", state.validity)),
                None => None,
            }
        } else {
            None
        };
        if let Some(prefix) = &saved {
            sort_arrival(&mut messages, prefix);
        }
        if let Some(layout) = &layout {
            let prefix = layout.id(account, 0);
            let prefix = &prefix[..prefix.len() - 1];
            let listed: std::collections::HashSet<u32> = messages
                .iter()
                .filter(|m| m.arrival_id().starts_with(prefix))
                .map(|m| m.arrival_uid())
                .collect();
            messages.extend(
                layout
                    .uids
                    .iter()
                    .filter(|uid| !listed.contains(uid))
                    .map(|uid| {
                        into(MailRow::new(Mail::placeholder(
                            layout.id(account, *uid),
                            account,
                            mailbox,
                            &layout.remote,
                            *uid,
                        )))
                    }),
            );
            sort_arrival(&mut messages, prefix);
        }
        // The list is kept as long as it's shown; don't keep its growth room.
        messages.shrink_to_fit();
        Ok((messages, layout))
    }
    /// The latest layout of a mailbox, if one is known.
    pub fn layout(&self, account: &str, mailbox: &Mailbox) -> Option<Layout> {
        self.layouts
            .lock()
            .unwrap()
            .get(&(account.to_owned(), mailbox.key()))
            .cloned()
    }
    /// Searches the mailbox once per generation (not once per batch), and
    /// reconciles the cache with what the search found.
    fn layout_for(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        selected: &crate::sync::transport::Selected,
    ) -> Result<Layout> {
        if let Some(layout) = self.layout(&a.id, mailbox).filter(|l| {
            l.remote == remote && l.validity == selected.validity && l.days == a.sync.days
        }) {
            return Ok(layout);
        }
        let uids = search(c, a, false)?;
        let all_ids: Vec<String> = uids
            .iter()
            .map(|uid| format!("{}:{remote}:{}:{uid}", a.id, selected.validity))
            .collect();
        self.store.apply_snapshot(
            &store::MailboxSnapshot {
                account: &a.id,
                mailbox,
                remote,
                validity: selected.validity,
                ids: &all_ids,
                starred_only: false,
            },
            &[],
        )?;
        Ok(self.set_layout(a, mailbox, remote, selected.validity, uids))
    }
    fn set_layout(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        validity: u32,
        uids: Vec<u32>,
    ) -> Layout {
        let mut layouts = self.layouts.lock().unwrap();
        let key = (a.id.clone(), mailbox.key());
        // The same layout again keeps its identity: lists shown from it
        // compare layouts by pointer, and need not be built again.
        if let Some(known) = layouts.get(&key)
            && known.remote == remote
            && known.validity == validity
            && known.days == a.sync.days
            && *known.uids == uids
        {
            return known.clone();
        }
        let layout = Layout {
            remote: remote.into(),
            validity,
            days: a.sync.days,
            uids: Arc::new(uids),
        };
        layouts.insert(key, layout.clone());
        self.layouts_changed(&a.id);
        layout
    }
    pub(super) fn layouts_changed(&self, account: &str) {
        let change = self.layout_changes.fetch_add(1, Ordering::AcqRel) + 1;
        self.layout_revisions
            .lock()
            .unwrap()
            .insert(account.to_owned(), change);
    }
    /// Changes whenever what `account`'s message lists show may have: the
    /// cache's `Store::list_revision`, or one of its mailbox layouts (which
    /// place rows for mail not listed yet). Read before building a list; the
    /// list is current for as long as this stays the same.
    pub fn list_revision(&self, account: &str) -> (u64, u64) {
        let layout = self.layout_revisions.lock().unwrap().get(account).copied();
        (self.store.list_revision(account), layout.unwrap_or(0))
    }
    /// Gives a mailbox a layout without a server, for display tests.
    #[cfg(test)]
    pub fn set_test_layout(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        validity: u32,
        uids: Vec<u32>,
    ) {
        self.set_layout(a, mailbox, remote, validity, uids);
    }
    /// Drops a mailbox's layout, so its next check lays it out again.
    fn forget_layout(&self, a: &Account, mailbox: &Mailbox) {
        let removed = self
            .layouts
            .lock()
            .unwrap()
            .remove(&(a.id.clone(), mailbox.key()));
        if removed.is_some() {
            self.layouts_changed(&a.id);
        }
    }
    /// Adds new and removes moved messages in a known layout.
    fn extend_layout(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        validity: u32,
        added: impl Iterator<Item = u32>,
        removed: &[u32],
    ) {
        let mut layouts = self.layouts.lock().unwrap();
        let Some(layout) = layouts.get_mut(&(a.id.clone(), mailbox.key())) else {
            return;
        };
        if layout.validity != validity {
            return;
        }
        let mut uids: Vec<u32> = layout.uids.iter().copied().chain(added).collect();
        if !removed.is_empty() {
            let removed: std::collections::HashSet<u32> = removed.iter().copied().collect();
            uids.retain(|uid| !removed.contains(uid));
        }
        uids.sort_unstable();
        uids.dedup();
        // Nothing new and nothing gone (most checks): the layout keeps its
        // identity, so the list shown from it isn't rebuilt.
        if uids != *layout.uids {
            layout.uids = Arc::new(uids);
            drop(layouts);
            self.layouts_changed(&a.id);
        }
    }
    /// Older POP3 messages are listed by their headers (TOP n 0) where the
    /// server has TOP, many at a time, and download whole when opened;
    /// otherwise they are downloaded whole, a small batch at a time.
    /// Originals stay on the server.
    fn catalog_pop(
        &self,
        a: &Account,
        folder: Folder,
        batch: usize,
        password: &str,
    ) -> Result<Catalog> {
        if folder != Folder::Inbox {
            return Ok(Catalog::default());
        }
        let mut pop = self.pop_login(a, password)?;
        let ids = pop.identities(256 * 1024)?;
        let prefix = format!("{}:pop:", a.id);
        let cached = self.store.cached_ids(&a.id, &prefix)?;
        let missing: Vec<&(u32, String)> = ids
            .iter()
            .rev()
            .filter(|(_, uid)| !cached.contains(&format!("{prefix}{uid}")))
            .collect();
        let mut fetched = 0;
        // Headers alone where TOP works: a batch costs a few KB each.
        let sizes = if missing.is_empty() {
            Default::default()
        } else {
            pop.list()?
        };
        let mut headers = Vec::new();
        let listing: Vec<&(u32, String)> = missing.iter().take(batch.min(200)).copied().collect();
        let numbers: Vec<u32> = listing.iter().map(|(n, _)| *n).collect();
        // Many at a time where the server pipelines (RFC 2449 §6.6).
        let tops = if numbers.is_empty() {
            Some(Vec::new())
        } else {
            pop.top_many(&numbers, 256 * 1024)?
        };
        let whole = tops.is_none();
        for ((number, uid), top) in listing.iter().zip(tops.unwrap_or_default()) {
            // Refused (gone meanwhile): listed with the next check.
            if top.is_empty() {
                continue;
            }
            let id = format!("{prefix}{uid}");
            let mut m = parse_pop(&top, a, &id, Folder::Inbox, *number)?;
            // The header block isn't its text: no snippet or body yet.
            m.body = crate::manage::model::OptText::NONE;
            m.html = crate::manage::model::OptText::NONE;
            m.snippet.clear();
            m.size = sizes.get(number).copied().unwrap_or(top.len() as u64) as u32;
            headers.push(m);
        }
        if !headers.is_empty() {
            fetched += headers.len();
            self.store.save_messages(&headers)?;
        }
        if whole {
            for (number, uid) in missing.iter().take(batch.min(25)) {
                let id = format!("{prefix}{uid}");
                pop.command(&format!("RETR {number}"))?;
                let raw = pop.multiline(MAX_MESSAGE)?;
                let mut m = parse_pop(&raw, a, &id, Folder::Inbox, *number)?;
                m.size = raw.len() as u32;
                self.store.save_download(&m, &raw)?;
                fetched += 1;
            }
        }
        let _ = pop.command("QUIT");
        Ok(Catalog {
            cataloged: ids.len() - missing.len() + fetched,
            total: ids.len(),
            ..Default::default()
        })
    }
    /// Searches the whole mailbox (within the sync window), lists the newest
    /// `limit` messages that are not cached, refreshes the flags of the cached
    /// ones among them, and reconciles removals: the first synchronization of
    /// a mailbox, and the fallback when changes cannot be read incrementally.
    #[allow(clippy::too_many_arguments)]
    fn full_sync(
        &self,
        c: &mut Connection,
        a: &Account,
        mailbox: &Mailbox,
        remote: &str,
        selected: &crate::sync::transport::Selected,
        starred_only: bool,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        let folder = mailbox.folder();
        let validity = selected.validity;
        let all = search(c, a, starred_only)?;
        let mut all_ids: Vec<_> = all
            .iter()
            .map(|uid| format!("{}:{remote}:{validity}:{uid}", a.id))
            .collect();
        let newest = &all[all.len().saturating_sub(limit)..];
        // Only the newest rows are refreshed; do not load a whole cataloged
        // mailbox to find them.
        let mut cached: HashMap<u32, Mail> = HashMap::new();
        for uid in newest {
            if let Some(m) = self
                .store
                .message(&format!("{}:{remote}:{validity}:{uid}", a.id))?
            {
                cached.insert(*uid, m);
            }
        }
        let (known, unknown): (Vec<u32>, Vec<u32>) =
            newest.iter().partition(|uid| cached.contains_key(uid));
        let mut result = self.list_uids(c, a, folder, remote, validity, &unknown)?;
        let gmail = c.extensions()?.gmail;
        for chunk in known.chunks(c.batch(500, false)) {
            for row in c.fetch_rows(&uid_ranges(chunk), flag_items(gmail))? {
                // Unsolicited updates for other messages are not part of this.
                if !chunk.contains(&row.uid) || row.flags.is_none() {
                    continue;
                }
                let Some(old) = cached.get(&row.uid) else {
                    continue;
                };
                ensure!(
                    !result.iter().any(|m: &Mail| m.uid == row.uid),
                    t!("manage-backend-duplicate-imap-flags-response")
                );
                let mut m = old.clone();
                m.unread = !row.seen();
                m.starred = row.flagged();
                m.set_pinned(row.pinned());
                m.answered = row.answered();
                m.forwarded = row.forwarded();
                // Kept once handled here; see `Store::apply_changes`.
                m.mdn_sent |= row.mdn_sent();
                if let Some(labels) = row.labels(gmail) {
                    m.set_labels(labels);
                }
                result.push(m);
            }
        }
        if result.len() != newest.len() {
            // An expunge can race SEARCH/FETCH. Confirm vanished UIDs before
            // removing them; an incomplete successful FETCH is not a snapshot.
            let current: std::collections::HashSet<u32> =
                search(c, a, starred_only)?.into_iter().collect();
            let fetched: std::collections::HashSet<u32> = result.iter().map(|m| m.uid).collect();
            ensure!(
                newest
                    .iter()
                    .all(|uid| !current.contains(uid) || fetched.contains(uid)),
                t!("manage-backend-the-server-omitted-requested-headers-cached")
            );
            all_ids.retain(|id| {
                id.rsplit(':')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .is_some_and(|uid| current.contains(&uid))
            });
            result.retain(|m| current.contains(&m.uid));
        }
        self.store.apply_snapshot(
            &store::MailboxSnapshot {
                account: &a.id,
                mailbox,
                remote,
                validity,
                ids: &all_ids,
                starred_only,
            },
            &result,
        )?;
        if !starred_only {
            let state = selected.uid_next.map(|uid_next| store::MailboxState {
                validity,
                uid_next,
                exists: selected.exists,
                modseq: selected.modseq,
                days: a.sync.days,
                mailbox_id: selected.mailbox_id.clone(),
            });
            self.store
                .save_mailbox_state(&a.id, remote, state.as_ref())?;
            let uids = all_ids
                .iter()
                .filter_map(|id| id.rsplit(':').next()?.parse().ok())
                .collect();
            self.set_layout(a, mailbox, remote, validity, uids);
            let _ = self.thread_mailbox(c, a, remote, validity);
        }
        let keep: std::collections::HashSet<_> = all_ids.iter().collect();
        let prefix = format!("{}:{remote}:{validity}:", a.id);
        self.readable.lock().unwrap().retain(|id, m| {
            m.account != a.id
                || m.remote_folder != remote
                || (id.starts_with(&prefix) && (starred_only || keep.contains(id)))
        });
        result.sort_by(Mail::newest_first);
        Ok(result)
    }
    /// Lists messages by UID, 100 per request (fewer where the server
    /// limits how many one command names: MESSAGELIMIT, RFC 9738).
    fn list_uids(
        &self,
        c: &mut Connection,
        a: &Account,
        folder: Folder,
        remote: &str,
        validity: u32,
        uids: &[u32],
    ) -> Result<Vec<Mail>> {
        let mut result = Vec::new();
        for chunk in uids.chunks(c.batch(100, false)) {
            result.extend(self.list_messages(
                c,
                a,
                folder,
                remote,
                validity,
                &uid_ranges(chunk),
                |uid| chunk.contains(&uid),
            )?);
        }
        Ok(result)
    }
    /// Headers (only the fields the list shows), flags, size and arrival date
    /// for the messages in `set` that `wanted` accepts. On Gmail this also
    /// reads each message's permanent id, which is shared across labels.
    #[allow(clippy::too_many_arguments)]
    fn list_messages(
        &self,
        c: &mut Connection,
        a: &Account,
        folder: Folder,
        remote: &str,
        validity: u32,
        set: &str,
        wanted: impl Fn(u32) -> bool,
    ) -> Result<Vec<Mail>> {
        if set.is_empty() {
            return Ok(Vec::new());
        }
        let ext = c.extensions()?;
        let gmail = ext.gmail;
        // Where the server has them: its thread and message ids (Gmail's,
        // or OBJECTID's), a preview before the body downloads, and when the
        // message was put here. The preview is LAZY (RFC 8970 §3.1): one the
        // server hasn't made yet comes as NIL rather than holding up the
        // listing, and the snippet comes with the body instead.
        let items = format!(
            "(UID FLAGS RFC822.SIZE INTERNALDATE{}{}{}{} {LIST_HEADERS})",
            if gmail {
                " X-GM-MSGID X-GM-THRID X-GM-LABELS"
            } else {
                ""
            },
            if ext.objectid && !gmail {
                " EMAILID THREADID"
            } else {
                ""
            },
            if ext.preview { " PREVIEW (LAZY)" } else { "" },
            if ext.savedate { " SAVEDATE" } else { "" },
        );
        // Taken up where a server limiting how many messages one command
        // names (MESSAGELIMIT, RFC 9738) stopped.
        let rows = c.fetch_rows(set, &items)?;
        let mut result: Vec<Mail> = Vec::new();
        let mut bytes = 0;
        for row in rows {
            // Unsolicited flag updates are legal during FETCH. They are
            // not downloaded headers and must not create or replace mail.
            let Some(header) = row.header.as_deref().filter(|_| wanted(row.uid)) else {
                continue;
            };
            ensure!(
                !result.iter().any(|m| m.uid == row.uid),
                t!("manage-backend-duplicate-imap-header-response")
            );
            bytes += header.len();
            let id = format!("{}:{remote}:{validity}:{}", a.id, row.uid);
            let mut m = parse_message(header, a, &id, folder, remote, row.uid)?;
            m.unread = !row.seen();
            m.starred = row.flagged();
            m.set_pinned(row.pinned());
            m.size = row.size.unwrap_or(0);
            m.gmail_id = row.gmail_id.unwrap_or(0);
            m.set_email_id(row.email_id.clone().unwrap_or_default());
            m.set_labels(row.labels(gmail).unwrap_or_default());
            m.answered = row.answered();
            m.forwarded = row.forwarded();
            m.mdn_sent = row.mdn_sent();
            m.set_thread_id(row.thread.clone().unwrap_or_default());
            m.set_saved(row.save_date.unwrap_or_default());
            if let Some(preview) = row.preview.as_deref().filter(|p| !p.is_empty()) {
                m.snippet = preview.to_owned();
            }
            if m.date == 0 {
                m.date = row.internal_date.unwrap_or_default();
            }
            result.push(m);
        }
        self.note_traffic(a, bytes);
        Ok(result)
    }
    /// A POP3 server's LOGIN-DELAY or SYS/TEMP (RFC 2449, 3206) pauses the
    /// account's background work as IMAP's `[THROTTLED]` does.
    fn pop_limited<T>(&self, a: &Account, result: Result<T>) -> Result<T> {
        result.map_err(|e| {
            let temporary = crate::sync::transport::rejection(&e).is_some_and(|r| r.temporary());
            if !temporary {
                return e;
            }
            self.note_limit(a, &e);
            match self.throttled_until(&a.id) {
                Some(until) => e.context(crate::manage::status::Throttled {
                    until,
                    budget: false,
                }),
                None => e,
            }
        })
    }
    /// A POP3 message known by its headers, downloaded whole (RETR) by its
    /// UIDL identity and saved with them.
    fn download_pop(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let uidl =
            m.id.strip_prefix(&format!("{}:pop:", a.id))
                .with_context(|| t!("manage-backend-this-message-isnt-from-this-pop3"))?;
        let secret = self.credentials(a)?;
        let mut pop = self.pop_login(a, pop_secret(a, &secret))?;
        let ids = pop.identities(256 * 1024)?;
        // Message numbers last only for a session: find it by UIDL.
        let (number, _) = ids
            .iter()
            .find(|(_, u)| u == uidl)
            .with_context(|| t!("manage-backend-this-message-is-no-longer-on"))?;
        pop.command(&format!("RETR {number}"))?;
        let raw = pop.multiline(MAX_MESSAGE)?;
        let _ = pop.command("QUIT");
        let mut next = parse_pop(&raw, a, &m.id, m.folder, *number)?;
        next.size = raw.len() as u32;
        next.folder = m.folder;
        next.unread = m.unread;
        next.starred = m.starred;
        self.store.save_download(&next, &raw)?;
        Ok(raw)
    }
    fn sync_pop(
        &self,
        a: &Account,
        folder: Folder,
        limit: usize,
        password: &str,
    ) -> Result<Vec<Mail>> {
        if !matches!(folder, Folder::Inbox | Folder::Starred | Folder::All) {
            return self.store.newest(&a.id, folder, limit);
        }
        let mut pop = self.pop_login(a, password)?;
        let ids = pop.identities(256 * 1024)?;
        let mut erased = self.pop_erased(&a.id);
        // Forget deletions of mail no longer on the server.
        let before = erased.len();
        erased.retain(|uid| ids.iter().any(|(_, u)| u == uid));
        if erased.len() != before {
            self.store.set_preference(
                &format!("pop_erased:{}", a.id),
                &serde_json::to_string(&erased)?,
            )?;
        }
        let mut messages = Vec::new();
        // Sizes first (LIST), so a message too large to download is listed
        // by its headers instead of failing the whole sync before QUIT.
        let sizes = pop.list().unwrap_or_default();
        for (number, uid) in ids
            .iter()
            .rev()
            .filter(|(_, uid)| !erased.contains(uid))
            .take(limit)
        {
            let id = format!("{}:pop:{uid}", a.id);
            let cached = self.store.message(&id)?;
            let complete = cached.is_some() && self.store.has_raw(&id)?;
            let oversized = sizes.get(number).is_some_and(|n| *n > MAX_MESSAGE as u64);
            let mail = if let Some(m) = cached.as_ref().filter(|_| complete) {
                m.clone()
            } else if oversized {
                if let Some(m) = cached {
                    m
                } else {
                    let Some(top) = pop.top(*number, 256 * 1024)? else {
                        continue;
                    };
                    let mut m = parse_pop(&top, a, &id, Folder::Inbox, *number)?;
                    m.body = crate::manage::model::OptText::NONE;
                    m.html = crate::manage::model::OptText::NONE;
                    m.snippet.clear();
                    m.size = sizes.get(number).copied().unwrap_or(0).min(u32::MAX as u64) as u32;
                    m
                }
            } else {
                pop.command(&format!("RETR {number}"))?;
                let raw = pop.multiline(MAX_MESSAGE)?;
                let mut m = parse_pop(&raw, a, &id, Folder::Inbox, *number)?;
                m.size = raw.len() as u32;
                if let Some(old) = cached {
                    m.folder = old.folder;
                    m.unread = old.unread;
                    m.starred = old.starred;
                }
                self.store.save_download(&m, &raw)?;
                m
            };
            messages.push(mail);
        }
        // Downloads above are committed before anything is deleted.
        let deleting = self.pop_deletions(a, &ids, &erased)?;
        if deleting.is_empty() {
            let _ = pop.command("QUIT");
        } else {
            self.pop_delete(&mut pop, &deleting)?;
        }
        self.store.save_messages(&messages)?;
        // POP3 has no folders. Keep local moves and messages removed from the
        // remote server; UIDL identities prevent duplicate downloads.
        messages = self.store.newest(&a.id, folder, limit)?;
        messages.sort_by(Mail::newest_first);
        if folder == Folder::Starred {
            messages.retain(|m| m.starred);
        }
        Ok(messages)
    }
    /// Downloads shipping mail known only by its headers, for the Summary to
    /// read: (account, message id) each, as `Store::parcels` lists them.
    /// Returns how many were downloaded; stops after a few failures in a
    /// row (offline, signed out), and when `cancel` is set.
    ///
    /// IMAP mail is fetched many messages per request, mailbox by mailbox,
    /// rather than one round trip (and perhaps a SELECT) per message.
    pub fn download_for_parcels(
        &self,
        messages: &[(String, String)],
        cancel: &AtomicBool,
    ) -> Result<usize> {
        let accounts = self.store.accounts()?;
        let mut downloaded = 0;
        let mut failed = 0;
        let mut last_error = None;
        // Each account's messages, in the order given.
        let mut by_account: Vec<(&Account, Vec<Mail>)> = Vec::new();
        for (account, id) in messages {
            let Some(a) = accounts.iter().find(|a| &a.id == account) else {
                continue;
            };
            if a.provider == Provider::Pop3 {
                continue;
            }
            let Some(m) = self.store.message(id)? else {
                continue;
            };
            match by_account.iter_mut().find(|(b, _)| b.id == a.id) {
                Some((_, list)) => list.push(m),
                None => by_account.push((a, vec![m])),
            }
        }
        let mut one_by_one: Vec<(&Account, Mail)> = Vec::new();
        // Without attachments ahead of time, as far as the background
        // downloads go (`read_ahead`), one at a time.
        let mut ahead: Vec<(&Account, Mail)> = Vec::new();
        for (a, mails) in by_account {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            // IMAP's listing doesn't say which carry attachments; the
            // others' does, and those without download as before.
            let mails = match prefetch_for(a) {
                Prefetch::Whole => mails,
                Prefetch::Text
                    if a.provider == Provider::Proton
                        || a.tuta()
                        || a.provider == Provider::Jmap
                        || a.native_api()
                        || a.ews() =>
                {
                    let (files, plain): (Vec<Mail>, Vec<Mail>) =
                        mails.into_iter().partition(|m| m.has_attachments);
                    ahead.extend(files.into_iter().map(|m| (a, m)));
                    plain
                }
                Prefetch::Text => {
                    ahead.extend(mails.into_iter().map(|m| (a, m)));
                    continue;
                }
            };
            // Larger ones download in parts (IMAP), or only their text.
            let limit = match a.provider {
                // Read one at a time (`read`), as the APIs give them.
                _ if a.native_api() || a.ews() || a.zero_access() => 0,
                Provider::Proton | Provider::Jmap | Provider::Tuta => MAX_MESSAGE,
                _ => large::CHUNK,
            };
            let (small, large): (Vec<Mail>, Vec<Mail>) =
                mails.into_iter().partition(|m| (m.size as usize) <= limit);
            one_by_one.extend(large.into_iter().map(|m| (a, m)));
            let fetched = match a.provider {
                _ if a.native_api() || a.ews() || a.zero_access() => Ok(0),
                Provider::Proton => self.fetch_sources_proton(a, &small, cancel),
                Provider::Tuta => self.fetch_sources_tuta(a, &small, cancel),
                Provider::Jmap => self.fetch_sources_jmap(a, &small, cancel),
                _ => self.fetch_sources_for_parcels(a, &small, cancel),
            };
            match fetched {
                Ok(n) => downloaded += n,
                Err(e) => {
                    failed += 1;
                    last_error = Some(e);
                }
            }
        }
        let reads = one_by_one
            .into_iter()
            .map(|(a, m)| (a, m, false))
            .chain(ahead.into_iter().map(|(a, m)| (a, m, true)));
        for (a, m, ahead) in reads {
            if cancel.load(Ordering::Relaxed) || failed >= 5 {
                break;
            }
            let read = if ahead {
                self.read_ahead(a, &m)
            } else {
                self.read(a, &m).map(|_| true)
            };
            match read {
                Ok(kept) => {
                    downloaded += usize::from(kept);
                    failed = 0;
                }
                Err(e) => {
                    failed += 1;
                    last_error = Some(e);
                    if failed >= 5 {
                        break;
                    }
                }
            }
        }
        match last_error {
            Some(e) if downloaded == 0 && failed > 0 => Err(e),
            _ => Ok(downloaded),
        }
    }
    /// Reads a message known only by its headers ahead of time, as far as
    /// the account's background downloads go (`prefetch_for`): its text
    /// alone where it carries attachments, which download when it is
    /// opened. Whether anything was kept.
    fn read_ahead(&self, a: &Account, m: &Mail) -> Result<bool> {
        let prefetch = prefetch_for(a);
        // Too large to keep, `read` reads its text alone anyway.
        if prefetch == Prefetch::Whole || m.size as usize > large::MAX_DOWNLOAD {
            return self.read(a, m).map(|_| true);
        }
        let text = {
            let waiting = self.wait_for(&a.id);
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            drop(waiting);
            match a.provider {
                // Zero-access Pinal Mail: the chunks its text is in.
                _ if a.zero_access() && m.has_attachments => match self.za_text_ahead(a, m)? {
                    zero_access::ZaAhead::Text(next) => Some(*next),
                    zero_access::ZaAhead::Whole(raw) => {
                        self.store.save_raw(&m.id, &raw)?;
                        None
                    }
                    zero_access::ZaAhead::Later => return Ok(false),
                },
                _ if a.zero_access() => None,
                // Gmail's API, Graph and EWS: the text and the files' list.
                _ if (a.native_api() || a.ews()) && m.has_attachments => {
                    match self.read_api_parts(a, m) {
                        Ok(parts) => apart_text(m, parts),
                        // Gone meanwhile: nothing to keep.
                        Err(e) if crate::sync::rest::not_found(&e) => return Ok(false),
                        Err(e) => return Err(e),
                    }
                }
                _ if a.native_api() || a.ews() => None,
                Provider::Proton if m.has_attachments => Some(self.read_proton_parts(a, m)?),
                Provider::Tuta if m.has_attachments => Some(self.read_tuta_parts(a, m)?),
                Provider::Jmap if m.has_attachments => Some(self.read_jmap_parts(a, m)?),
                Provider::Proton | Provider::Jmap | Provider::Tuta => None,
                _ => self.with_imap(a, |c| {
                    c.select_for(m)?;
                    // A structure that can't be read: the message
                    // downloads whole instead.
                    let leaves = match structure(&mut c.session, m.uid) {
                        Ok(leaves) => leaves,
                        Err(e) if crate::sync::transport::unreadable_reply(&e) => {
                            return Ok(None);
                        }
                        Err(e) => return Err(e),
                    };
                    if !carries_files(&leaves) {
                        return Ok(None);
                    }
                    self.read_parts_of(c, a, m, &leaves, false).map(Some)
                })?,
            }
        };
        if let Some(row) = text.and_then(|next| text_only_row(m, next)) {
            self.store.save_messages(std::slice::from_ref(&row))?;
            return Ok(true);
        }
        self.read(a, m).map(|_| true)
    }
    /// Downloads the sources of an IMAP account's messages known only by
    /// their headers, many per FETCH, for `download_for_parcels`. The
    /// account's connection is let go between requests, so opening a
    /// message doesn't wait for the whole download.
    fn fetch_sources_for_parcels(
        &self,
        a: &Account,
        mails: &[Mail],
        cancel: &AtomicBool,
    ) -> Result<usize> {
        /// Messages asked for per FETCH.
        const PER_FETCH: usize = 25;
        let mut stored = 0;
        let mut pending: Vec<&Mail> = Vec::new();
        for m in mails {
            // A Gmail message appears once per label: download it once. The
            // same for one message in several mailboxes (OBJECTID's EMAILID).
            if m.gmail_id != 0 {
                if pending.iter().any(|p| p.gmail_id == m.gmail_id) {
                    continue;
                }
                if let Some(raw) = self.store.gmail_raw(&a.id, m.gmail_id)? {
                    self.store.save_raw(&m.id, &raw)?;
                    stored += 1;
                    continue;
                }
            }
            if !m.email_id().is_empty() {
                if pending.iter().any(|p| p.email_id() == m.email_id()) {
                    continue;
                }
                if let Some(raw) = self.store.email_raw(&a.id, m.email_id())? {
                    self.store.save_raw(&m.id, &raw)?;
                    stored += 1;
                    continue;
                }
            }
            pending.push(m);
        }
        let mut groups: Vec<Vec<&Mail>> = Vec::new();
        for m in pending {
            match groups
                .iter_mut()
                .find(|g| g[0].remote_folder == m.remote_folder && same_validity(g[0], m))
            {
                Some(group) => group.push(m),
                None => groups.push(vec![m]),
            }
        }
        let mut last_error = None;
        let mut failed = 0;
        for group in &groups {
            for chunk in group.chunks(PER_FETCH) {
                if cancel.load(Ordering::Relaxed) || failed >= 3 {
                    return Ok(stored);
                }
                let waiting = self.wait_for(&a.id);
                let lock = self.account_lock(&a.id);
                let _operation = lock.lock().unwrap();
                drop(waiting);
                let result = self.with_imap(a, |c| {
                    c.select_for(chunk[0])?;
                    let uids: Vec<u32> = chunk.iter().map(|m| m.uid).collect();
                    let mut got = 0;
                    let fetched = crate::sync::transport::fetch_sources(&mut c.session, &uids)?;
                    for f in fetched.iter().flat_map(|f| f.iter()) {
                        let (Some(uid), Some(raw)) = (f.uid, f.body()) else {
                            continue;
                        };
                        let Some(m) = chunk.iter().find(|m| m.uid == uid) else {
                            continue;
                        };
                        if raw.len() > MAX_MESSAGE {
                            continue;
                        }
                        self.keep_source(a, m, raw)?;
                        got += 1;
                    }
                    Ok(got)
                });
                match result {
                    Ok(n) => {
                        stored += n;
                        failed = 0;
                    }
                    Err(e) => {
                        failed += 1;
                        last_error = Some(e);
                    }
                }
            }
        }
        match last_error {
            Some(e) if stored == 0 => Err(e),
            _ => Ok(stored),
        }
    }
    /// Keeps a message's downloaded source, and what only it tells: its
    /// attachments, preview, and the headers a message list may not carry.
    /// Encrypted mail stays ciphertext on disk.
    fn keep_source(&self, a: &Account, m: &Mail, raw: &[u8]) -> Result<()> {
        // Any kind (S/MIME and inline PGP too, whose ciphertext was read
        // for a preview and an attachment list).
        if crate::manage::crypto::is_encrypted(raw) {
            return self.store.save_raw(&m.id, raw);
        }
        let Ok(mut parsed) = crate::sync::mime::parse_message_summary(
            raw,
            a,
            &m.id,
            m.folder,
            &m.remote_folder,
            m.uid,
        ) else {
            return self.store.save_raw(&m.id, raw);
        };
        {
            let mut next = m.clone();
            next.has_attachments = !parsed.attachments().is_empty();
            next.set_attachments(parsed.take_attachments());
            if next.snippet.is_empty() {
                next.snippet = std::mem::take(&mut parsed.snippet);
            }
            if next.message_id.is_empty() {
                next.message_id = std::mem::take(&mut parsed.message_id);
            }
            if next.references().is_empty() {
                next.set_references(parsed.references());
            }
            if parsed.automatic() {
                next.set_automatic(true);
            }
            if next.priority().is_normal() {
                next.set_priority(parsed.priority());
            }
            if next.receipt_to().is_empty() {
                next.set_receipt_to(parsed.receipt_to());
            }
            if next.list_unsubscribe.is_empty() {
                next.list_unsubscribe = std::mem::take(&mut parsed.list_unsubscribe);
                next.one_click = parsed.one_click;
            }
            if next.list_id().is_empty() {
                next.set_list_id(parsed.list_id());
            }
            if next.list_links().is_empty() {
                next.set_list_links(parsed.list_links().to_vec());
            }
            // The source and the row, one transaction.
            self.store.save_raw_with(&m.id, raw, Some(&next))?;
        }
        Ok(())
    }
    /// Downloads Proton messages known only by their headers, for
    /// `download_for_parcels`: several asked for at once, rather than one
    /// round trip after another. The account is let go between requests.
    fn fetch_sources_proton(
        &self,
        a: &Account,
        mails: &[Mail],
        cancel: &AtomicBool,
    ) -> Result<usize> {
        /// Messages asked for at once.
        const AT_ONCE: usize = 8;
        let mut stored = 0;
        let mut last_error = None;
        let mut failed = 0;
        for chunk in mails.chunks(AT_ONCE) {
            if cancel.load(Ordering::Relaxed) || failed >= 3 {
                break;
            }
            let ids: Vec<(&Mail, String)> = chunk
                .iter()
                .filter_map(|m| Some((m, proton::proton_id(a, m)?.to_owned())))
                .collect();
            let waiting = self.wait_for(&a.id);
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            drop(waiting);
            let asked: Vec<String> = ids.iter().map(|(_, id)| id.clone()).collect();
            let result = self.with_proton(a, |s| {
                let mut got = s.literals(&asked);
                // A signed-out session fails them all: its error is the
                // request's, so the session is let go.
                let signed_out = !got.is_empty()
                    && got.iter().all(|r| {
                        r.as_ref()
                            .is_err_and(|e| e.downcast_ref::<AccessFailure>().is_some())
                    });
                if signed_out {
                    return Err(got.swap_remove(0).unwrap_err());
                }
                Ok(got)
            });
            match result {
                Ok(got) => {
                    let mut any = false;
                    for ((m, _), raw) in ids.iter().zip(got) {
                        match raw {
                            Ok(raw) if raw.len() <= large::MAX_DOWNLOAD => {
                                self.note_traffic(a, raw.len());
                                self.keep_source(a, m, &raw)?;
                                stored += 1;
                                any = true;
                            }
                            Ok(_) => {}
                            Err(e) => last_error = Some(e),
                        }
                    }
                    failed = if any { 0 } else { failed + 1 };
                }
                Err(e) => {
                    failed += 1;
                    last_error = Some(e);
                }
            }
        }
        match last_error {
            Some(e) if stored == 0 => Err(e),
            _ => Ok(stored),
        }
    }
    /// Downloads JMAP messages known only by their headers, for
    /// `download_for_parcels`: each batch's sources found in one request,
    /// and downloaded several at a time.
    fn fetch_sources_jmap(
        &self,
        a: &Account,
        mails: &[Mail],
        cancel: &AtomicBool,
    ) -> Result<usize> {
        /// Messages per batch, and downloads at a time.
        const PER_BATCH: usize = 25;
        const AT_ONCE: usize = 6;
        let mut stored = 0;
        let mut last_error = None;
        let mut failed = 0;
        for chunk in mails.chunks(PER_BATCH) {
            if cancel.load(Ordering::Relaxed) || failed >= 3 {
                break;
            }
            let waiting = self.wait_for(&a.id);
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            drop(waiting);
            let result = self.with_jmap(a, |s| {
                let ids: Vec<String> = chunk
                    .iter()
                    .filter_map(|m| jmap::jmap_id(a, m).map(str::to_owned))
                    .collect();
                let blobs = s.blob_ids(&ids)?;
                let wanted: Vec<(&Mail, &String)> = chunk
                    .iter()
                    .filter_map(|m| Some((m, blobs.get(jmap::jmap_id(a, m)?)?)))
                    .collect();
                let mut got: Vec<(&Mail, Result<Vec<u8>>)> = Vec::new();
                for part in wanted.chunks(AT_ONCE) {
                    let downloaded: Vec<Result<Vec<u8>>> = std::thread::scope(|scope| {
                        let handles: Vec<_> = part
                            .iter()
                            .map(|(_, blob)| {
                                scope.spawn(move || {
                                    s.download(blob, "message.eml", "message/rfc822", MAX_MESSAGE)
                                })
                            })
                            .collect();
                        handles
                            .into_iter()
                            .map(|h| {
                                h.join().unwrap_or_else(|_| {
                                    Err(anyhow::anyhow!(t!("manage-backend-a-download-failed")))
                                })
                            })
                            .collect()
                    });
                    got.extend(part.iter().map(|(m, _)| *m).zip(downloaded));
                }
                if !got.is_empty() && got.iter().all(|(_, r)| r.is_err()) {
                    let (_, first) = got.swap_remove(0);
                    return Err(first.unwrap_err());
                }
                Ok(got)
            });
            match result {
                Ok(got) => {
                    for (m, raw) in got {
                        match raw {
                            Ok(raw) => {
                                self.note_traffic(a, raw.len());
                                self.keep_source(a, m, &raw)?;
                                stored += 1;
                            }
                            Err(e) => last_error = Some(e),
                        }
                    }
                    failed = 0;
                }
                Err(e) => {
                    failed += 1;
                    last_error = Some(e);
                }
            }
        }
        match last_error {
            Some(e) if stored == 0 => Err(e),
            _ => Ok(stored),
        }
    }
    /// The message exactly as the server delivered it, downloading it first
    /// when only its headers are cached.
    pub fn original(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let _route = crate::sync::proxy::scope(&a.id);
        if let Some(raw) = self.store.raw(&m.id)? {
            return Ok(raw);
        }
        self.read(a, m)?;
        self.store
            .raw(&m.id)?
            .with_context(|| t!("manage-backend-the-original-message-is-not-available"))
    }
    /// What a delivery report (DSN, RFC 3464) says of each recipient:
    /// `None` until `m`'s source is downloaded, then `Some(None)` where it
    /// isn't a report. For the reader to show each recipient's outcome.
    #[cfg(test)]
    pub fn delivery_report(&self, m: &Mail) -> Option<Option<crate::sync::dsn::DeliveryReport>> {
        let raw = self.store.raw(&m.id).ok()??;
        Some(crate::sync::dsn::parse(&raw))
    }
    /// The reports `m` carries, read from its source in one parse: a
    /// delivery report (RFC 3464), an SMTP TLS report (TLS-RPT, RFC 8460)
    /// and a DMARC aggregate report (RFC 7489). `None` until its source is
    /// downloaded. The DKIM selectors a DMARC report saw signing for one
    /// of your accounts' domains are noted for its domain health check.
    pub fn reports(&self, m: &Mail) -> Option<MessageReports> {
        let raw = self.store.raw(&m.id).ok()??;
        let Ok(mail) = mailparse::parse_mail(&raw) else {
            return Some(MessageReports::default());
        };
        let delivery = crate::sync::dsn::from_mail(&mail);
        // A message is one kind of report at most; the others aren't
        // looked for once one is found.
        let tls = delivery
            .is_none()
            .then(|| crate::sync::tls_rpt::from_mail(&mail))
            .flatten();
        let dmarc = (delivery.is_none() && tls.is_none())
            .then(|| crate::sync::dmarc_report::from_mail(&mail))
            .flatten();
        if let Some(report) = &dmarc {
            self.note_dkim_selectors(report);
        }
        Some(MessageReports {
            delivery,
            tls,
            dmarc,
        })
    }
    /// Keeps the selectors `report` saw signing for its domain, where it
    /// is one of your accounts' (`DKIM_SELECTORS`), the newest first.
    fn note_dkim_selectors(&self, report: &crate::sync::dmarc_report::DmarcReport) {
        let domain = &report.published.domain;
        if domain.is_empty() {
            return;
        }
        let own = self.store.accounts().is_ok_and(|accounts| {
            accounts.iter().any(|a| {
                crate::manage::diagnostics::checks::email_domain(&a.email).as_deref()
                    == Some(domain.as_str())
            })
        });
        if !own {
            return;
        }
        let seen = &report.dkim_selectors;
        if seen.is_empty() {
            return;
        }
        let key = format!("{DKIM_SELECTORS}{domain}");
        let kept = self.store.preference(&key).unwrap_or_default();
        let mut list: Vec<&str> = seen.iter().map(String::as_str).collect();
        for s in kept.split(',').filter(|s| !s.is_empty()) {
            if !list.contains(&s) {
                list.push(s);
            }
        }
        list.truncate(crate::sync::domain_audit::MOST_SELECTORS / 2);
        let value = list.join(",");
        if value != kept {
            let _ = self.store.set_preference(&key, &value);
        }
    }
    /// The DKIM selectors to look `domain`'s keys up under: those DMARC
    /// reports saw it sign with, those of the account's own downloaded
    /// Sent mail (`DKIM-Signature: d=<domain>; s=…`, read from the newest
    /// few messages' headers alone), then common ones.
    pub fn dkim_selectors(&self, a: &Account, domain: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .store
            .preference(&format!("{DKIM_SELECTORS}{domain}"))
            .unwrap_or_default()
            .split(',')
            .filter(|s| crate::sync::dmarc_report::is_selector(s))
            .map(str::to_owned)
            .collect();
        for m in self
            .store
            .newest(&a.id, Folder::Sent, SELECTOR_MESSAGES)
            .unwrap_or_default()
        {
            let Ok(Some(head)) = self.store.raw_head(&m.id, 64 * 1024) else {
                continue;
            };
            for s in crate::sync::domain_audit::signature_selectors(&head, domain) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        for s in crate::sync::domain_audit::COMMON_SELECTORS {
            if !out.iter().any(|o| o == s) {
                out.push((*s).to_owned());
            }
        }
        out.truncate(crate::sync::domain_audit::MOST_SELECTORS);
        out
    }
    pub fn read(&self, a: &Account, m: &Mail) -> Result<Mail> {
        let _route = crate::sync::proxy::scope(&a.id);
        // Already downloaded: there is nothing to ask the server, so don't
        // wait for the account's connection, which a sync or a background
        // download can hold for a while.
        if let Some(raw) = self.store.raw(&m.id)? {
            let latest = self.store.message(&m.id)?.unwrap_or_else(|| m.clone());
            let (next, kept) = self.parse_read(a, &latest, raw)?;
            // Flags, labels or a move may have been committed meanwhile;
            // those stay. The body comes from `next`: zero-access mail keeps
            // none in the cache.
            return Ok(self
                .store
                .refresh_message(&kept)?
                .map_or(next.clone(), |current| {
                    let labels = current.labels().to_vec();
                    let pinned = current.pinned();
                    let mut next = Mail {
                        unread: current.unread,
                        starred: current.starred,
                        folder: current.folder,
                        remote_folder: current.remote_folder,
                        ..next
                    };
                    next.set_shared_labels(&labels);
                    next.set_pinned(pinned);
                    next
                }));
        }
        let waiting = self.wait_for(&a.id);
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        drop(waiting);
        let latest = self.store.message(&m.id)?.unwrap_or_else(|| m.clone());
        // Its text alone was read ahead of time (`Prefetch::Text`): opening
        // it downloads it whole, attachments too, and where that can't be
        // done (offline) the text read before is shown.
        let text_only =
            latest.partial && latest.body.is_some() && latest.size as usize <= large::MAX_DOWNLOAD;
        match self.read_from_server(a, &latest) {
            Err(e) if text_only => {
                eprintln!("Picacho: showing the text read ahead of time: {e:#}");
                Ok(latest)
            }
            read => read,
        }
    }
    /// `read` for a message whose source isn't saved here: downloaded (or,
    /// too large to keep, its text read from its parts) and cached. Callers
    /// hold the account's lock.
    fn read_from_server(&self, a: &Account, m: &Mail) -> Result<Mail> {
        let raw = if let Some(raw) = self.store.raw(&m.id)? {
            raw
        } else if a.provider == Provider::Proton {
            // Too large to download whole: its text alone, and attachments
            // when saved.
            if m.size as usize > large::MAX_DOWNLOAD {
                if m.partial && m.body.is_some() {
                    return Ok(m.clone());
                }
                let next = self.read_proton_parts(a, m)?;
                self.store.save_messages(std::slice::from_ref(&next))?;
                return Ok(next);
            }
            self.download_proton(a, m)?
        } else if a.tuta() {
            // Tuta doesn't list sizes: a mail is read whole, and its text
            // alone only where the whole of it is past the limit.
            if m.partial && m.body.is_some() {
                return Ok(m.clone());
            }
            match self.download_tuta(a, m) {
                Ok((raw, None)) => raw,
                // Its sender checked now: kept with what's read of it.
                Ok((raw, auth)) => {
                    let mut checked = m.clone();
                    checked.set_encryption_auth(auth);
                    let (next, kept) = self.parse_read(a, &checked, raw)?;
                    self.store.save_messages(&[kept])?;
                    return Ok(next);
                }
                Err(e)
                    if e.to_string() == t!("manage-proton-message-exceeds-the-download-limit") =>
                {
                    let next = self.read_tuta_parts(a, m)?;
                    self.store.save_messages(std::slice::from_ref(&next))?;
                    return Ok(next);
                }
                Err(e) => return Err(e),
            }
        } else if a.provider == Provider::Jmap {
            if m.size as usize > large::MAX_DOWNLOAD {
                if m.partial && m.body.is_some() {
                    return Ok(m.clone());
                }
                let next = self.read_jmap_parts(a, m)?;
                self.store.save_messages(std::slice::from_ref(&next))?;
                return Ok(next);
            }
            self.download_jmap(a, m)?
        } else if a.zero_access() {
            self.download_za(a, m)?
        } else if a.native_api() || a.ews() {
            // Too large to download whole through the API: its text alone,
            // and attachments one at a time when saved.
            if m.size as usize > api_whole_most(a) {
                if m.partial && m.body.is_some() {
                    return Ok(m.clone());
                }
                let next = apart_mail(m, self.read_api_parts(a, m)?);
                self.store.save_messages(std::slice::from_ref(&next))?;
                return Ok(next);
            }
            if a.gmail_api() {
                self.download_gmail(a, m)?
            } else if a.graph() {
                self.download_graph(a, m)?
            } else {
                self.download_ews(a, m)?
            }
        } else {
            if a.provider == Provider::Pop3 {
                // Listed by its headers (TOP): download it whole now.
                let raw = self.download_pop(a, m)?;
                let (next, kept) = self.parse_read(a, m, raw)?;
                self.store.save_messages(&[kept])?;
                return Ok(next);
            }
            // Too large to download whole: its text is read from its parts
            // and attachments download when saved.
            if m.size as usize > large::MAX_DOWNLOAD {
                if m.partial && m.body.is_some() {
                    return Ok(m.clone());
                }
                let next = self.with_imap(a, |c| self.read_parts(c, a, m))?;
                self.store.save_messages(std::slice::from_ref(&next))?;
                return Ok(next);
            }
            let shared = match self.store.gmail_raw(&a.id, m.gmail_id)? {
                Some(raw) => Some(raw),
                None => self.store.email_raw(&a.id, m.email_id())?,
            };
            let raw = match shared {
                // The same message, already downloaded under another label
                // (Gmail) or in another mailbox (EMAILID).
                Some(raw) => raw,
                // Large messages download in pieces that resume after an
                // interruption; others in one request.
                None => self.with_imap(a, |c| {
                    c.select_for(m)?;
                    if m.size as usize > large::CHUNK {
                        return self.download_resumable(c, m);
                    }
                    let fetched = c
                        .session
                        .uid_fetch(m.uid.to_string(), "(UID BODY.PEEK[])")?;
                    let raw = fetched
                        .iter()
                        .filter(|f| f.uid == Some(m.uid))
                        .find_map(|f| f.body())
                        .with_context(|| t!("manage-backend-message-no-longer-exists-on-the"))?
                        .to_vec();
                    ensure!(
                        raw.len() <= large::MAX_DOWNLOAD,
                        t!("manage-backend-message-exceeds-the-download-limit")
                    );
                    Ok(raw)
                })?,
            };
            self.store.save_raw(&m.id, &raw)?;
            raw
        };
        let (next, kept) = self.parse_read(a, m, raw)?;
        self.store.save_messages(&[kept])?;
        Ok(next)
    }
    /// A downloaded message read for showing, and what of it the cache
    /// keeps. Zero-access mail keeps only what the server could already
    /// see; its body stays in memory and is decrypted again later.
    /// The text encoding chosen for `m` in the reader, in place of the
    /// one its parts are labelled with.
    pub fn chosen_charset(&self, m: &Mail) -> Option<&'static encoding_rs::Encoding> {
        self.store
            .preference(&crate::manage::reading::charset_key(&m.account, &m.id))
            .and_then(|label| encoding_rs::Encoding::for_label(label.as_bytes()))
    }
    /// `raw` is taken, not copied, where nothing decrypts it: the source
    /// and its readable copy aren't held at once.
    fn parse_read(&self, a: &Account, m: &Mail, raw: Vec<u8>) -> Result<(Mail, Mail)> {
        self.learn_autocrypt(&raw);
        let encrypted = crate::manage::crypto::encrypted_part(&raw).is_some();
        // The envelope's subject and reply address, for what's kept of
        // decrypted mail (below), read before the source is handed over.
        let outer = encrypted
            .then(|| mailparse::parse_headers(&raw).ok())
            .flatten()
            .map(|(outer, _)| {
                use mailparse::MailHeaderMap;
                (
                    outer.get_first_value("Subject").unwrap_or_default(),
                    outer.get_first_value("Reply-To").unwrap_or_default(),
                )
            });
        let (protection, plain) = self.plaintext_of(a, Some(&m.id), raw)?;
        // Keys the sender passed along inside the encryption for the
        // other recipients (Autocrypt-Gossip), only where OpenPGP
        // decrypted it (Autocrypt 1.1 §2.4): signed mail unwraps too, but
        // its headers inside are anyone's, even under a forged or bad
        // signature. Decrypted, `plain` isn't the source.
        let decrypted = encrypted
            && protection == crate::manage::crypto::Protection::Pinal
            && self
                .verdicts
                .lock()
                .unwrap()
                .get(&m.id)
                .is_some_and(|v| v.decrypted);
        if decrypted {
            let recipients: Vec<String> =
                crate::sync::smtp::recipients(&format!("{}, {}", m.to, m.cc()))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(_, a)| a)
                    .collect();
            let gossip = crate::sync::keys::autocrypt_gossip(&plain, &recipients);
            if !gossip.is_empty() {
                let mut next = crate::manage::openpgp::Keyring::clone(&self.keyring());
                let mut changed = false;
                for (email, key) in gossip {
                    // Gossip never replaces a key already kept for someone.
                    if next.key_for(&email).is_none() {
                        changed |= next.add_autocrypt(&email, &key).unwrap_or(false);
                    }
                }
                if changed {
                    // A new keyring forgets every verdict; this message's
                    // was reached with the keys it had, which the gossip
                    // (keys for other people) doesn't change, so it's kept.
                    let verdict = self.verdict(&m.id);
                    let _ = self.set_keyring(next);
                    if let Some(verdict) = verdict {
                        self.verdicts.lock().unwrap().insert(m.id.clone(), verdict);
                    }
                }
            }
        }
        // In the text encoding chosen in the reader, where one was.
        let mut next = match self.chosen_charset(m) {
            Some(charset) => crate::sync::mime::parse_message_in(
                &plain,
                a,
                &m.id,
                m.folder,
                &m.remote_folder,
                m.uid,
                charset,
            )?,
            None => parse_message(&plain, a, &m.id, m.folder, &m.remote_folder, m.uid)?,
        };
        next.unread = m.unread;
        next.starred = m.starred;
        next.size = m.size;
        // What only the server's listing says, not the message's source.
        next.set_shared_labels(m.labels());
        next.set_pinned(m.pinned());
        if next.thread_id().is_empty() {
            next.set_thread_id(m.thread_id());
        }
        next.set_encryption_auth(m.encryption_auth());
        if next.gmail_id == 0 {
            next.gmail_id = m.gmail_id;
        }
        if protection == crate::manage::crypto::Protection::Pinal {
            let mut kept = next.clone();
            kept.body = crate::manage::model::OptText::NONE;
            kept.html = crate::manage::model::OptText::NONE;
            kept.snippet.clear();
            kept.set_attachments(Vec::new());
            // The headers the encryption protected (a hidden subject) as
            // the envelope has them, which the server sees anyway: the
            // decrypted ones were kept on disk, and snoozing sent the
            // subject to the server in the clear. `with_readable` puts the
            // decrypted ones back while the message is in memory.
            if let Some((subject, reply_to)) = outer {
                kept.subject = subject;
                kept.reply_to = reply_to.into();
            }
            self.keep_readable(next.clone());
            Ok((next, kept))
        } else {
            Ok((next.clone(), next))
        }
    }
    /// Keeps a decrypted message in memory (the disk cache has it only
    /// encrypted). Only the latest `READABLE_BODIES` keep their text, HTML
    /// and inline images; the rest keep what lists show, and are decrypted
    /// again from the cached source when opened. Reading through an
    /// encrypted mailbox no longer keeps every message read in memory.
    /// As decryption leaves it, for tests whose fixtures can't be
    /// decrypted here.
    #[cfg(test)]
    pub(crate) fn keep_readable_for_test(&self, mail: Mail) {
        self.keep_readable(mail);
    }
    fn keep_readable(&self, mail: Mail) {
        const READABLE_BODIES: usize = 32;
        let mut readable = self.readable.lock().unwrap();
        let mut order = self.readable_order.lock().unwrap();
        order.retain(|id| id != &mail.id);
        order.push_back(mail.id.clone());
        readable.insert(mail.id.clone(), mail);
        while order.len() > READABLE_BODIES {
            if let Some(old) = order.pop_front().and_then(|id| readable.get_mut(&id)) {
                *old = readable_preview(old);
            }
        }
    }
    pub fn change(&self, a: &Account, m: &Mail, change: Change) -> Result<Mail> {
        self.change_many(a, std::slice::from_ref(m), change.clone())?;
        let found = self.store.message(&m.id)?;
        // A row that moved already says where (an archive filed by date
        // went to its dated folder, not the Archive folder).
        let moved_here = found
            .as_ref()
            .is_some_and(|n| n.folder != m.folder || n.remote_folder != m.remote_folder);
        let mut next = found.unwrap_or_else(|| m.clone());
        if change.moves() && !moved_here {
            change.apply(&mut next);
        }
        Ok(next)
    }
    /// Whether the account's folders live on a server that can create,
    /// rename and delete them: any IMAP server (CREATE, RENAME and DELETE
    /// are part of IMAP4rev1), but not POP3, which has only the inbox.
    pub fn can_manage_folders(a: &Account) -> bool {
        a.provider != Provider::Pop3
    }
    /// Makes a folder called `leaf` on the server, inside `parent` (one of
    /// the account's own folders) or at the top level. Whether this
    /// sign-in may is the server's to say. Offline, the folder shows at
    /// once and is made with the next connection (`offline.rs`).
    pub fn create_remote_folder(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        ensure!(
            Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |c| self.create_folder_imap(c, a, parent, leaf),
            || self.create_folder_api(a, parent, leaf),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => self.create_folder_offline(a, parent, leaf),
            other => other,
        }
    }
    /// Whether the account reaches its mailbox through an API (Proton,
    /// zero-access Pinal Mail, JMAP, Gmail's, Microsoft Graph, Exchange
    /// Web Services) rather than IMAP or POP3.
    pub(super) fn uses_api(a: &Account) -> bool {
        a.provider == Provider::Proton
            || a.tuta()
            || a.zero_access()
            || a.provider == Provider::Jmap
            || a.gmail_api()
            || a.graph()
            || a.ews()
    }
    /// Runs `imap` on a connection (IMAP accounts) or `api` (accounts
    /// reached through an API), with the changes made offline sent first,
    /// in order. Callers hold the account lock.
    fn online<T>(
        &self,
        a: &Account,
        imap: impl FnOnce(&mut Connection) -> Result<T>,
        api: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        if Self::uses_api(a) {
            self.replay_api(a)?;
            return api();
        }
        if a.provider == Provider::Pop3 {
            return api();
        }
        self.with_imap(a, |c| {
            self.replay_offline(c, a)?;
            imap(c)
        })
    }
    /// `create_remote_folder` through the account's API. Callers hold the lock.
    pub(super) fn create_folder_api(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        if a.provider == Provider::Proton {
            return self.create_folder_proton(a, parent, leaf);
        }
        if a.tuta() {
            return self.create_folder_tuta(a, parent, leaf);
        }
        if a.zero_access() {
            return self.create_folder_za(a, parent, leaf);
        }
        if a.provider == Provider::Jmap {
            let change = self.create_folder_jmap(a, parent, leaf)?;
            self.store.save_folders(&a.id, &change.folders)?;
            return Ok(change);
        }
        if a.gmail_api() {
            return self.create_folder_gmail(a, parent, leaf);
        }
        if a.graph() {
            return self.create_folder_graph(a, parent, leaf);
        }
        if a.ews() {
            return self.create_folder_ews(a, parent, leaf);
        }
        bail!(t!("manage-backend-this-accounts-folders-arent-kept-on"))
    }
    /// `create_remote_folder` over IMAP. Callers hold the lock.
    fn create_folder_imap(
        &self,
        c: &mut Connection,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        let names = c.names(true)?.to_vec();
        let namespace = c.namespace()?;
        let name = new_folder_name(&names, a.provider, parent, leaf, namespace.as_deref())?;
        if let Some(parent) = parent {
            c.require_rights(parent, "k", t!("manage-backend-make-folders"))?;
        }
        let label = decode_name(&name);
        let wire = c.mailbox(&name)?;
        allowed(
            c.session.run_command_and_check_ok(format!("CREATE {wire}")),
            || t!("manage-backend-create", label = label),
        )?;
        subscribe(c, &name)?;
        let change = FolderChange {
            folders: custom_folders(c.names(true)?),
            moved: vec![],
        };
        self.store.save_folders(&a.id, &change.folders)?;
        Ok(change)
    }
    /// Renames one of the account's own folders on the server to `leaf`,
    /// keeping its place; the folders inside it move with it. Their
    /// cached mail is forgotten, since its identity names the old folder,
    /// and syncs again from the new one. Offline, the rename shows at once
    /// and reaches the server with the next connection.
    pub fn rename_remote_folder(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let change = self.rename_remote_folder_now(a, name, leaf)?;
        // Cleanup rules follow their folders.
        let mut retention = retention::RetentionSettings::load(&self.store);
        if retention.follow_renames(&a.id, &change.moved) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::follow_renames(&self.store, &a.id, &change.moved)?;
        Ok(change)
    }
    fn rename_remote_folder_now(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        ensure!(
            Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |c| self.rename_folder_imap(c, a, name, leaf),
            || self.rename_folder_api(a, name, leaf),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => self.rename_folder_offline(a, name, leaf),
            other => other,
        }
    }
    /// `rename_remote_folder` through the account's API. Callers hold the lock.
    pub(super) fn rename_folder_api(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        if a.provider == Provider::Proton {
            return self.rename_folder_proton(a, name, leaf);
        }
        if a.tuta() {
            return self.rename_folder_tuta(a, name, leaf);
        }
        if a.zero_access() {
            return self.rename_folder_za(a, name, leaf);
        }
        if a.provider == Provider::Jmap {
            let change = self.rename_folder_jmap(a, name, leaf)?;
            self.forget_moved_layouts(a, &change.moved);
            return Ok(change);
        }
        if a.gmail_api() {
            return self.rename_folder_gmail(a, name, leaf);
        }
        if a.graph() {
            return self.rename_folder_graph(a, name, leaf);
        }
        if a.ews() {
            return self.rename_folder_ews(a, name, leaf);
        }
        bail!(t!("manage-backend-this-accounts-folders-arent-kept-on"))
    }
    /// `rename_remote_folder` over IMAP. Callers hold the lock.
    fn rename_folder_imap(
        &self,
        c: &mut Connection,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        let names = c.names(true)?.to_vec();
        let namespace = c.namespace()?;
        let next = renamed_folder_name(&names, a.provider, name, leaf, namespace.as_deref())?;
        if next == name {
            return Ok(FolderChange {
                folders: custom_folders(&names),
                moved: vec![],
            });
        }
        c.require_rights(name, "x", t!("manage-backend-rename-the-folder"))?;
        let moved: Vec<(String, String)> = folder_and_inside(&names, name)
            .into_iter()
            .map(|old| {
                let new = format!("{next}{}", &old[name.len()..]);
                (old, new)
            })
            .collect();
        for (old, _) in &moved {
            c.leave(old)?;
        }
        let label = decode_name(name);
        let (from, to) = (c.mailbox(name)?, c.mailbox(&next)?);
        allowed(
            c.session
                .run_command_and_check_ok(format!("RENAME {from} {to}")),
            || t!("manage-backend-rename", label = label),
        )?;
        for (old, new) in &moved {
            subscribe(c, new)?;
            let wire = c.wire(old);
            let _ = c.session.unsubscribe(&wire);
        }
        let change = FolderChange {
            folders: custom_folders(c.names(true)?),
            moved,
        };
        self.store.save_folders(&a.id, &change.folders)?;
        // RFC 3501 §6.3.5: the server keeps UIDVALIDITY and UIDs across a
        // rename, so the cache follows the folder (and the folders inside
        // it) rather than being downloaded again. Should that fail, it is
        // forgotten, as it was before, and fetched again on the next check.
        for (old, new) in &change.moved {
            if self.store.rename_mailbox(&a.id, old, new).is_err() {
                self.store.forget_mailbox(&a.id, old)?;
            }
            // Laid out again from the store, under the new name.
            self.forget_layout(a, &Mailbox::Remote(old.clone()));
            self.forget_layout(a, &Mailbox::Remote(new.clone()));
        }
        Ok(change)
    }
    /// Whether the account's server can move one of its folders under
    /// another, or to the top, keeping its mail: JMAP (RFC 8621 §2:
    /// `parentId`) and Tuta (`mailfolderservice`), whose messages keep
    /// their ids wherever their folder goes.
    pub fn can_move_folders(a: &Account) -> bool {
        a.provider == Provider::Jmap || a.tuta()
    }
    /// `move_remote_folder` through the account's API. Callers hold the lock.
    pub(super) fn move_folder_api(
        &self,
        a: &Account,
        name: &str,
        parent: Option<&str>,
    ) -> Result<FolderChange> {
        if a.tuta() {
            return self.move_folder_tuta(a, name, parent);
        }
        self.move_folder_jmap(a, name, parent)
    }
    /// Whether the account's server keeps a subscription on each folder
    /// that is read and changed folder by folder: JMAP (RFC 8621 §2:
    /// `isSubscribed`) and IMAP (SUBSCRIBE, UNSUBSCRIBE and LSUB, RFC 3501
    /// §6.3.6–6.3.9).
    pub fn can_subscribe_folders(a: &Account) -> bool {
        a.provider == Provider::Jmap || a.imap()
    }
    /// Moves one of the account's own folders under `parent` (another of
    /// its own), or (`None`) to the top; the folders inside it go with it,
    /// as do their cached mail and cleanup rules. The server has the last
    /// word (rights, a sibling of the same name). Offline, the move shows
    /// at once and reaches the server with the next connection.
    pub fn move_remote_folder(
        &self,
        a: &Account,
        name: &str,
        parent: Option<&str>,
    ) -> Result<FolderChange> {
        ensure!(
            Self::can_move_folders(a),
            t!("manage-jmap-only-jmap-folders-are-moved-this")
        );
        let change = {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let result = self.online(
                a,
                |_| bail!(t!("manage-jmap-only-jmap-folders-are-moved-this")),
                || self.move_folder_api(a, name, parent),
            );
            match result {
                Err(e) if crate::sync::retry::later(&e) => {
                    self.move_folder_offline(a, name, parent)?
                }
                other => other?,
            }
        };
        self.forget_moved_layouts(a, &change.moved);
        let mut retention = retention::RetentionSettings::load(&self.store);
        if retention.follow_renames(&a.id, &change.moved) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::follow_renames(&self.store, &a.id, &change.moved)?;
        Ok(change)
    }
    /// Subscribes to one of the account's own folders on its server, or
    /// not. Returns the account's folders afterwards. Offline, it shows at
    /// once and reaches the server with the next connection.
    pub fn subscribe_remote_folder(
        &self,
        a: &Account,
        name: &str,
        subscribed: bool,
    ) -> Result<Vec<RemoteFolder>> {
        ensure!(
            Self::can_subscribe_folders(a),
            t!("manage-jmap-only-jmap-folders-are-subscribed-to")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |c| self.subscribe_folder_imap(c, a, name, subscribed),
            || self.subscribe_folder_jmap(a, name, subscribed),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => {
                self.subscribe_folder_offline(a, name, subscribed)
            }
            other => other,
        }
    }
    /// The account's folders subscribed to on its server, by name, as the
    /// server lists them now.
    pub fn subscribed_remote_folders(&self, a: &Account) -> Result<Vec<String>> {
        ensure!(
            Self::can_subscribe_folders(a),
            t!("manage-jmap-only-jmap-folders-are-listed-this")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        if a.imap() {
            return self.with_imap(a, |c| {
                let subscribed = Self::subscribed_imap(c)?;
                Ok(custom_folders(c.names(false)?)
                    .into_iter()
                    .filter(|f| subscribed.contains(&f.name))
                    .map(|f| f.name)
                    .collect())
            });
        }
        self.subscribed_folders_jmap(a)
    }
    /// The folders subscribed to over IMAP (LSUB), as the cache names them.
    fn subscribed_imap(c: &mut Connection) -> Result<HashSet<String>> {
        let utf8 = c.enabled.utf8;
        let ext = c.extensions()?;
        Ok(
            subscribed_names(&mut c.session, ext.rev2, ext.mailbox_referrals)?
                .iter()
                .map(|n| crate::sync::transport::cache_name(n, utf8))
                .collect(),
        )
    }
    /// Subscribes to one of the account's own IMAP folders, or not
    /// (SUBSCRIBE, UNSUBSCRIBE), even where the list here says so already:
    /// another app may have changed it. Returns the account's folders
    /// afterwards, each saying whether it is subscribed to. Callers hold
    /// the lock.
    fn subscribe_folder_imap(
        &self,
        c: &mut Connection,
        a: &Account,
        name: &str,
        subscribed: bool,
    ) -> Result<Vec<RemoteFolder>> {
        ensure!(
            custom_folders(c.names(true)?)
                .iter()
                .any(|f| f.name == name),
            t!(
                "sync-imap-is-no-longer-on-the-server",
                name = decode_name(name)
            )
        );
        let wire = c.mailbox(name)?;
        let label = decode_name(name);
        allowed(
            c.session.run_command_and_check_ok(format!(
                "{} {wire}",
                if subscribed {
                    "SUBSCRIBE"
                } else {
                    "UNSUBSCRIBE"
                }
            )),
            || t!("manage-backend-subscribe", label = label),
        )?;
        let mut folders = custom_folders(c.names(true)?);
        // A listing that doesn't say (no LIST-EXTENDED): asked apart, so
        // every folder's check is right, not only this one's.
        if folders.iter().any(|f| f.subscribed.is_none()) {
            let all = Self::subscribed_imap(c)?;
            for f in &mut folders {
                f.subscribed = Some(all.contains(&f.name));
            }
        }
        self.store.save_folders(&a.id, &folders)?;
        Ok(folders)
    }
    /// Folders renamed or moved: their layouts are laid out again from the
    /// store, under their new names.
    pub(super) fn forget_moved_layouts(&self, a: &Account, moved: &[(String, String)]) {
        for (old, new) in moved {
            self.forget_layout(a, &Mailbox::Remote(old.clone()));
            self.forget_layout(a, &Mailbox::Remote(new.clone()));
        }
    }
    /// Deletes one of the account's own folders on the server, then
    /// forgets its cached mail. Whether this sign-in may is the server's to
    /// say: DELETE is refused (NO) without the right, changing nothing.
    /// Returns the folders left. Offline, the folder goes at once and is
    /// deleted with the next connection, unless mail arrived in it since.
    pub fn delete_remote_folder(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        let folders = self.delete_remote_folder_now(a, name)?;
        // Its cleanup rule goes with it.
        let mut retention = retention::RetentionSettings::load(&self.store);
        if retention.forget_folder(&a.id, name) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::forget_folder(&self.store, &a.id, name)?;
        Ok(folders)
    }
    fn delete_remote_folder_now(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        ensure!(
            Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |c| self.delete_folder_imap(c, a, name, None),
            || self.delete_folder_api(a, name),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => self.delete_folder_offline(a, name),
            other => other,
        }
    }
    /// `delete_remote_folder` through the account's API. Callers hold the lock.
    pub(super) fn delete_folder_api(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        if a.provider == Provider::Proton {
            return self.delete_folder_proton(a, name);
        }
        if a.tuta() {
            return self.delete_folder_tuta(a, name);
        }
        if a.zero_access() {
            return self.delete_folder_za(a, name);
        }
        if a.provider == Provider::Jmap {
            return self.delete_folder_jmap(a, name);
        }
        if a.gmail_api() {
            return self.delete_folder_gmail(a, name);
        }
        if a.graph() {
            return self.delete_folder_graph(a, name);
        }
        if a.ews() {
            return self.delete_folder_ews(a, name);
        }
        bail!(t!("manage-backend-this-accounts-folders-arent-kept-on"))
    }
    /// `delete_remote_folder` over IMAP. With `guard` (a deletion made
    /// offline), the folder is deleted only if no mail arrived in it since
    /// it was asked for: its UIDVALIDITY and UIDNEXT as they were then.
    /// Callers hold the lock.
    fn delete_folder_imap(
        &self,
        c: &mut Connection,
        a: &Account,
        name: &str,
        guard: Option<offline::FolderGuard>,
    ) -> Result<Vec<RemoteFolder>> {
        let names = c.names(true)?.to_vec();
        deletable(&names, a.provider, name)?;
        c.require_rights(name, "x", t!("manage-backend-delete-the-folder"))?;
        if let Some(guard) = guard {
            let now = c.select(name)?;
            ensure!(
                !guard.grew(now.validity, now.uid_next, now.exists),
                t!(
                    "manage-offline-the-folder-got-new-mail",
                    folder = decode_name(name)
                )
            );
        }
        c.leave(name)?;
        let label = decode_name(name);
        let wire = c.wire(name);
        allowed(c.session.delete(&wire), || {
            t!("manage-backend-delete", label = label)
        })?;
        // Its subscription goes too (RFC 3501 §6.3.4 leaves it): a
        // folder of that name made later isn't subscribed unasked.
        let _ = c.session.unsubscribe(&wire);
        let folders = custom_folders(c.names(true)?);
        self.store.save_folders(&a.id, &folders)?;
        self.store.forget_mailbox(&a.id, name)?;
        Ok(folders)
    }
    /// Deletes messages for good: on the server (marked \\Deleted and
    /// expunged, just these) and from this computer. Offered in Trash and
    /// Spam, where Gmail too deletes rather than removes a label. Offline,
    /// they go from here at once and from the server with the next
    /// connection.
    pub fn delete_forever(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        ensure!(
            mails.iter().all(|m| m.account == a.id),
            t!("manage-backend-message-belongs-to-another-account")
        );
        ensure!(
            a.provider != Provider::Gmail
                || mails
                    .iter()
                    .all(|m| matches!(m.folder, Folder::Trash | Folder::Junk)),
            t!("manage-backend-gmail-deletes-mail-for-good-only")
        );
        if mails.is_empty() {
            return Ok(());
        }
        self.remove_opened_attachments(mails);
        if a.provider == Provider::Pop3 {
            // Copies stay on the server unless the account deletes them with
            // local deletions (`SyncSettings::pop_delete_with_local`), at the
            // next check; remember them so they don't download again.
            let mut erased = self.pop_erased(&a.id);
            for m in mails {
                if let Some(uidl) = m.id.strip_prefix(&format!("{}:pop:", a.id)) {
                    erased.insert(uidl.to_owned());
                }
            }
            self.store.set_preference(
                &format!("pop_erased:{}", a.id),
                &serde_json::to_string(&erased)?,
            )?;
            return self.store.commit_changes(mails, true);
        }
        let result = self.online(
            a,
            |c| self.erase_imap(c, a, mails),
            || self.delete_api(a, mails),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => self.delete_forever_offline(a, mails),
            other => other,
        }
    }
    /// `delete_forever` through the account's API. Callers hold the lock.
    pub(super) fn delete_api(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        if a.provider == Provider::Proton {
            return self.delete_proton(a, mails);
        }
        if a.tuta() {
            return self.delete_tuta(a, mails);
        }
        if a.zero_access() {
            return self.delete_za(a, mails);
        }
        if a.provider == Provider::Jmap {
            return self.delete_jmap(a, mails);
        }
        if a.gmail_api() {
            return self.delete_gmail(a, mails);
        }
        if a.graph() {
            return self.delete_graph(a, mails);
        }
        if a.ews() {
            return self.delete_ews(a, mails);
        }
        bail!(t!("manage-backend-this-accounts-folders-arent-kept-on"))
    }
    /// `delete_forever` over IMAP: just these UIDs, each in its own
    /// mailbox (and UIDVALIDITY), committed to the cache chunk by chunk.
    /// UIDs the server no longer has change nothing. Callers hold the lock.
    fn erase_imap(&self, c: &mut Connection, a: &Account, mails: &[Mail]) -> Result<()> {
        let mut groups: Vec<(&Mail, Vec<u32>)> = Vec::new();
        for m in mails {
            match groups.iter_mut().find(|(first, _)| {
                first.remote_folder == m.remote_folder && same_validity(first, m)
            }) {
                Some((_, uids)) => uids.push(m.uid),
                None => groups.push((m, vec![m.uid])),
            }
        }
        for (first, uids) in groups {
            let selected = c.select_for(first)?;
            c.require_rights(
                &first.remote_folder,
                "te",
                t!("manage-backend-delete-messages"),
            )?;
            for chunk in uids.chunks(c.batch(200, false)) {
                c.erase(chunk)?;
                if let Some(mut state) = self.store.mailbox_state(&a.id, &first.remote_folder)?
                    && state.validity == selected.validity
                {
                    state.exists = state.exists.saturating_sub(chunk.len() as u32);
                    self.store
                        .save_mailbox_state(&a.id, &first.remote_folder, Some(&state))?;
                }
                self.extend_layout(
                    a,
                    &first.mailbox(),
                    selected.validity,
                    std::iter::empty(),
                    chunk,
                );
                let gone: Vec<Mail> = mails
                    .iter()
                    .filter(|m| {
                        m.remote_folder == first.remote_folder
                            && same_validity(m, first)
                            && chunk.contains(&m.uid)
                    })
                    .cloned()
                    .collect();
                self.store.commit_changes(&gone, true)?;
            }
        }
        Ok(())
    }
    /// How many of a mailbox's messages work through it a message at a
    /// time holds at once (`Store::each_summary_batch`).
    pub(super) const SUMMARY_BATCH: usize = 500;
    /// Deletes everything in Trash or Spam for good. Returns how many
    /// messages were removed. Offline, the messages kept here go at once
    /// and from the server with the next connection (just those: mail
    /// that arrives there meanwhile stays).
    pub fn empty_mailbox(&self, a: &Account, folder: Folder) -> Result<usize> {
        ensure!(
            matches!(folder, Folder::Trash | Folder::Junk),
            t!("manage-backend-only-trash-and-spam-can-be")
        );
        if a.provider == Provider::Pop3 {
            // Deleted by id: their text needn't be read, nor all of them
            // held at once.
            let mut removed = 0;
            self.store
                .each_summary_batch(&a.id, folder, Self::SUMMARY_BATCH, |mails| {
                    self.delete_forever(a, &mails)?;
                    removed += mails.len();
                    Ok(())
                })?;
            return Ok(removed);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let result = self.online(
            a,
            |c| self.empty_imap(c, a, folder),
            || self.empty_api(a, folder),
        );
        match result {
            Err(e) if crate::sync::retry::later(&e) => {
                let mut removed = 0;
                self.store
                    .each_summary_batch(&a.id, folder, Self::SUMMARY_BATCH, |mails| {
                        self.delete_forever_offline(a, &mails)?;
                        removed += mails.len();
                        Ok(())
                    })?;
                Ok(removed)
            }
            other => other,
        }
    }
    /// `empty_mailbox` through the account's API. Callers hold the lock.
    fn empty_api(&self, a: &Account, folder: Folder) -> Result<usize> {
        if a.provider == Provider::Proton {
            return self.empty_proton(a, folder);
        }
        if a.tuta() {
            return self.empty_tuta(a, folder);
        }
        if a.zero_access() {
            return self.empty_za(a, folder);
        }
        if a.provider == Provider::Jmap {
            return self.empty_jmap(a, folder);
        }
        if a.gmail_api() {
            return self.empty_gmail(a, folder);
        }
        if a.graph() {
            return self.empty_graph(a, folder);
        }
        if a.ews() {
            return self.empty_ews(a, folder);
        }
        bail!(t!("manage-backend-only-trash-and-spam-can-be"))
    }
    /// `empty_mailbox` over IMAP. Callers hold the lock.
    fn empty_imap(&self, c: &mut Connection, a: &Account, folder: Folder) -> Result<usize> {
        let mailbox = Mailbox::Standard(folder);
        let remote = resolve_in(c.names(false)?, a.provider, folder)?;
        c.select(&remote)?;
        c.require_rights(&remote, "te", t!("manage-backend-delete-messages"))?;
        let uids: Vec<u32> = c.uid_search("ALL")?.into_iter().collect();
        for chunk in uids.chunks(c.batch(500, false)) {
            c.erase(chunk)?;
        }
        // The folder is empty; its cached mail and state go too.
        self.store.forget_mailbox(&a.id, &remote)?;
        self.forget_layout(a, &mailbox);
        Ok(uids.len())
    }
    /// Which of the server's messages (`ids`, from UIDL) this check deletes,
    /// by message number, under the account's POP3 deletion settings; none
    /// unless one is on. Only messages whose whole source is saved here are
    /// deleted by age; ones deleted here for good (`erased`) only with
    /// `pop_delete_with_local`. Also keeps the record of when each message
    /// was first seen downloaded, which ages count from.
    fn pop_deletions(
        &self,
        a: &Account,
        ids: &[(u32, String)],
        erased: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<(u32, String)>> {
        let key = format!("pop_downloaded:{}", a.id);
        let after = a.sync.pop_delete_after_days;
        let mut seen: std::collections::BTreeMap<String, i64> = self
            .store
            .preference(&key)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if after.is_none_or(|days| days == 0) && !seen.is_empty() {
            // Not counting ages: nothing to keep.
            seen.clear();
            self.store.set_preference(&key, "{}")?;
        }
        let mut deleting = Vec::new();
        if let Some(days) = after {
            let prefix = format!("{}:pop:", a.id);
            let downloaded = self.store.downloaded_ids(&a.id, &prefix)?;
            let now = chrono::Utc::now().timestamp();
            let before = seen.clone();
            let on_server: std::collections::HashSet<&str> =
                ids.iter().map(|(_, u)| u.as_str()).collect();
            seen.retain(|uid, _| on_server.contains(uid.as_str()));
            for (number, uid) in ids {
                if !downloaded.contains(&format!("{prefix}{uid}")) {
                    continue;
                }
                let since = if days == 0 {
                    now
                } else {
                    // Mail downloaded before this was turned on counts
                    // from now, not from when it arrived.
                    *seen.entry(uid.clone()).or_insert(now)
                };
                if now - since >= i64::from(days) * 86_400 {
                    deleting.push((*number, uid.clone()));
                }
            }
            if days > 0 && seen != before {
                self.store
                    .set_preference(&key, &serde_json::to_string(&seen)?)?;
            }
        }
        if a.sync.pop_delete_with_local {
            let mut chosen: std::collections::HashSet<u32> =
                deleting.iter().map(|(n, _)| *n).collect();
            for (number, uid) in ids {
                if erased.contains(uid) && chosen.insert(*number) {
                    deleting.push((*number, uid.clone()));
                }
            }
        }
        deleting.sort_unstable();
        Ok(deleting)
    }
    /// Deletes `deleting` (message numbers of this session) from the server:
    /// DELE each, then QUIT, which is when the server removes them. A
    /// failure before QUIT's reply deletes nothing for certain, and the
    /// next check decides again; DELE is never replayed in this session.
    fn pop_delete(
        &self,
        pop: &mut PopSession<native_tls::TlsStream<crate::sync::wire::Wire>>,
        deleting: &[(u32, String)],
    ) -> Result<()> {
        for (number, _) in deleting {
            // A refused DELE (already marked, say) leaves the rest to go.
            if let Err(e) = pop.dele(*number) {
                // Anything else is unknown: unmark what was marked (RSET,
                // RFC 1939 §5), so a QUIT can't remove only some of them.
                let _ = pop.rset();
                return Err(e);
            }
        }
        pop.quit()
            .with_context(|| t!("manage-backend-the-pop3-server-didnt-confirm-deleting"))
    }
    /// UIDLs of POP3 mail deleted here for good, which stays on the server
    /// unless `pop_delete_with_local` deletes it at the next check.
    fn pop_erased(&self, account: &str) -> std::collections::BTreeSet<String> {
        self.store
            .preference(&format!("pop_erased:{account}"))
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    /// The account's storage use and limit, where the server has quotas.
    pub fn quota(&self, a: &Account) -> Result<Option<Quota>> {
        if a.provider == Provider::Pop3 {
            return Ok(None);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        if a.provider == Provider::Proton {
            return self.quota_proton(a);
        }
        if a.tuta() {
            return self.with_tuta(a, |s| {
                Ok(s.quota()?.map(|(used, limit)| Quota {
                    used_kib: used / 1024,
                    limit_kib: limit / 1024,
                    ..Quota::default()
                }))
            });
        }
        // Pinal Mail's ciphertext routes don't say.
        if a.zero_access() {
            return Ok(None);
        }
        if a.provider == Provider::Jmap {
            return self.quota_jmap(a);
        }
        // Exchange and Microsoft 365 say how much the mail takes (the
        // folders' sizes), not the limit; Gmail's API says neither. Not
        // worth failing the account's settings over.
        if a.ews() {
            return Ok(self
                .with_ews(a, |s| s.mailbox_size())
                .ok()
                .flatten()
                .map(|bytes| Quota {
                    used_kib: bytes / 1024,
                    ..Quota::default()
                }));
        }
        if a.graph() {
            return Ok(self
                .with_graph(a, |s| s.mailbox_size())
                .ok()
                .flatten()
                .map(|bytes| Quota {
                    used_kib: bytes / 1024,
                    ..Quota::default()
                }));
        }
        if a.native_api() {
            return Ok(None);
        }
        self.with_imap(a, |c| {
            if !c.extensions()?.quota {
                // Space used without a limit, where the server can say. Not
                // worth failing the account's settings over.
                return Ok(c.total_size_kib().ok().flatten().map(|used_kib| Quota {
                    used_kib,
                    ..Quota::default()
                }));
            }
            // The standard folders' own roots too, where they differ from
            // the inbox's (archives kept apart, say).
            let names = c.names(false)?.to_vec();
            let mut others = Vec::new();
            for folder in [Folder::Archive, Folder::Sent] {
                if let Ok(remote) = resolve_in(&names, a.provider, folder)
                    && !remote.eq_ignore_ascii_case("INBOX")
                {
                    others.push(c.mailbox(&remote)?);
                }
            }
            quota_of(&mut c.session, &others)
        })
    }
    /// Where the same mailbox is reachable over JMAP (RFC 9698
    /// JMAPACCESS), for suggesting it in Settings: the session URL.
    pub fn jmap_access(&self, a: &Account) -> Result<Option<String>> {
        if !a.imap() {
            return Ok(None);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_imap(a, |c| {
            if !c.extensions()?.jmapaccess {
                return Ok(None);
            }
            jmap_access(&mut c.session)
        })
    }
    /// Applies one change to several messages, with one IMAP command per
    /// mailbox. Archiving files mail by date where the account does
    /// (`retention::ArchiveLayout`).
    pub fn change_many(&self, a: &Account, mails: &[Mail], change: Change) -> Result<()> {
        if change == Change::Move(Folder::Archive) && self.archive_dated(a, mails)? {
            return Ok(());
        }
        self.change_many_now(a, mails, change)
    }
    /// A program's triage change (`automation::triage`): `change_many`,
    /// and, for mail moved into or out of Spam, the junk filter taught
    /// which it is, as moving it by hand in the window teaches it.
    pub fn triage(&self, a: &Account, mails: &[Mail], change: Change) -> Result<()> {
        let teaches = mails
            .iter()
            .any(|m| crate::manage::junk::lesson_of(m.folder, &change).is_some());
        let lesson = teaches.then(|| change.clone());
        self.change_many(a, mails, change)?;
        if let Some(change) = lesson {
            crate::manage::junk::learn_from_change(&self.store, mails, &change);
        }
        Ok(())
    }
    /// Puts back mail `triage` moved (`undo_moves_which`), the junk filter
    /// forgetting what the moves taught it, as the window's Undo does.
    /// Returns which went back, by their ids before the move.
    pub fn undo_triage(&self, a: &Account, moved: &[Moved]) -> Result<Vec<String>> {
        let undone = self.undo_moves_which(a, moved)?;
        let taught: Vec<Mail> = moved
            .iter()
            .filter(|m| undone.contains(&m.before.id))
            .filter(|m| crate::manage::junk::lesson_of(m.before.folder, &m.change).is_some())
            .map(|m| m.before.clone())
            .collect();
        if let Err(e) = crate::manage::junk::forget(&self.store, &taught) {
            eprintln!("Picacho: the junk filter couldn't forget mail moved back: {e:#}");
        }
        Ok(undone)
    }
    /// `change_many`, archives going to the Archive folder itself. A pin
    /// kept here belongs to the folder a moved message leaves: it goes once
    /// the move is done (or waits offline to be).
    fn change_many_now(&self, a: &Account, mails: &[Mail], change: Change) -> Result<()> {
        let moves = change.moves();
        self.change_many_sent(a, mails, change)?;
        if moves {
            self.store.set_local_pins(mails, false)?;
        }
        Ok(())
    }
    /// The ids of rows pinned at the server in the folder `mails` are in
    /// (all of one folder), including those not cached here: IMAP's `UID
    /// SEARCH KEYWORD $Pinned`, JMAP's `hasKeyword: $pinned`, Graph's and
    /// EWS's filters on Exchange's pin. `None` where the server isn't asked (other kinds
    /// of account) or doesn't answer: the cache alone then counts.
    pub(crate) fn server_pinned_ids(
        &self,
        a: &Account,
        mails: &[&Mail],
        most: usize,
    ) -> Result<Option<HashSet<String>>> {
        let Some(first) = mails.first() else {
            return Ok(None);
        };
        let asked = if a.imap() && first.uid != 0 {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            self.with_imap(a, |c| {
                let selected = c.select_for(first)?;
                let uids = c.uid_search(&format!("KEYWORD {PINNED_KEYWORD}"))?;
                Ok(uids
                    .into_iter()
                    .map(|uid| {
                        format!(
                            "{}:{}:{}:{uid}",
                            a.id, first.remote_folder, selected.validity
                        )
                    })
                    .collect())
            })
        } else if a.provider == Provider::Jmap {
            self.jmap_pinned_ids(a, first, most)
        } else if a.graph() {
            self.graph_pinned_ids(a, first, most)
        } else if a.ews() {
            self.ews_pinned_ids(a, first, most)
        } else {
            return Ok(None);
        };
        // Only a guard: a server that can't be reached, or refuses the
        // question, leaves the cache to count, and the change itself says
        // what's wrong with the account.
        match asked {
            Ok(ids) => Ok(Some(ids)),
            Err(e) => {
                if !crate::sync::retry::later(&e) {
                    eprintln!("Picacho: couldn't count the server's pinned mail: {e:#}");
                }
                Ok(None)
            }
        }
    }
    fn change_many_sent(&self, a: &Account, mails: &[Mail], change: Change) -> Result<()> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let mut current = Vec::new();
        for m in mails {
            ensure!(
                m.account == a.id,
                t!("manage-backend-message-belongs-to-another-account")
            );
            let next = self.store.message(&m.id)?.unwrap_or_else(|| m.clone());
            if !change.moved_already(&next) {
                current.push(next);
            }
        }
        if current.is_empty() {
            return Ok(());
        }
        ensure!(
            !matches!(change, Change::MoveTo(_)) || Self::can_manage_folders(a),
            t!("manage-backend-this-accounts-folders-arent-kept-on")
        );
        if a.provider == Provider::Proton {
            // Changes made while offline go first, in order.
            let result = self
                .replay_offline_proton(a)
                .and_then(|()| self.change_proton(a, &current, &change));
            return match result {
                // Offline: the change shows here now and reaches Proton
                // with the next connection.
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // The message keeps its id at Proton wherever it is: its row
                // changes rather than going.
                Ok(()) => self.commit_change(&current, change, false),
            };
        }
        if a.tuta() {
            let result = self
                .replay_offline_tuta(a)
                .and_then(|()| self.change_tuta(a, &current, &change));
            return match result {
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // The mail keeps its id wherever it is: its row changes.
                Ok(()) => self.commit_change(&current, change, false),
            };
        }
        if a.zero_access() {
            // Changes made while offline go first, in order.
            let result = self
                .replay_offline_za(a)
                .and_then(|()| self.change_za(a, &current, &change));
            return match result {
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // The message keeps its id wherever it is: its row changes
                // rather than going.
                Ok(()) => self.commit_change(&current, change, false),
            };
        }
        if a.provider == Provider::Jmap {
            // Changes made while offline go first, in order.
            let result = self
                .replay_offline_jmap(a)
                .and_then(|()| self.change_jmap(a, &current, &change));
            return match result {
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // The message keeps its id wherever it is: its row changes
                // rather than going.
                Ok(()) => self.commit_change(&current, change, false),
            };
        }
        if a.ews() {
            // Each as it is now (a moved message has a new id).
            let current: Vec<Mail> = current.iter().map(|m| self.ews_current(a, m)).collect();
            let result = self
                .replay_offline_ews(a)
                .and_then(|()| self.change_ews(a, &current, &change));
            return match result {
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // Moved rows took their new ids already.
                Ok(true) => Ok(()),
                Ok(false) => self.commit_change(&current, change, false),
            };
        }
        if a.native_api() {
            let result = if a.gmail_api() {
                self.replay_offline_gmail(a)
                    .and_then(|()| self.change_gmail(a, &current, &change))
            } else {
                self.replay_offline_graph(a)
                    .and_then(|()| self.change_graph(a, &current, &change))
            };
            return match result {
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                Err(e) => Err(e),
                // The message keeps its id wherever it is: its row changes
                // rather than going.
                Ok(()) => self.commit_change(&current, change, false),
            };
        }
        if a.provider != Provider::Pop3 {
            let result = self.with_imap(a, |c| {
                // Changes made while offline go first, in order.
                self.replay_offline(c, a)?;
                self.change_remote(c, a, &current, change.clone(), true)
            });
            return match result {
                // Offline (or the connection dropped): the change shows
                // here now and reaches the server with the next connection.
                Err(e) if crate::sync::retry::later(&e) => self.queue_offline(a, &current, &change),
                other => other,
            };
        }
        self.commit_change(&current, change, false)
    }
    /// `UID STORE … (UNCHANGEDSINCE modseq) item` (RFC 7162 §3.1.3) on
    /// `uids`, messages of `first`'s mailbox (selected): those the server
    /// says changed since (`[MODIFIED …]`) are left as they are there and
    /// their marks read into the cache, but for ones this replay changed
    /// itself (`since.ours`), which get the change as asked. `refusable`:
    /// a refusal is no error.
    fn store_unchanged(
        &self,
        c: &mut Connection,
        a: &Account,
        first: &Mail,
        uids: &[u32],
        (item, modseq, refusable): (&str, u64, bool),
        since: &mut offline::Since<'_>,
    ) -> Result<()> {
        let set = uid_ranges(uids);
        let validity = first.id.rsplit(':').nth(1).unwrap_or_default().to_owned();
        let key = |uid: u32| format!("{}:{validity}:{uid}", first.remote_folder);
        let heard = match c.heard(&format!("UID STORE {set} (UNCHANGEDSINCE {modseq}) {item}")) {
            Ok(heard) => heard,
            Err(ImapError::No(_) | ImapError::Bad(_)) if refusable => {
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        };
        let modified: Vec<u32> = crate::sync::transport::modified_uids(&heard)
            .into_iter()
            .filter(|uid| uids.contains(uid))
            .collect();
        let (again, theirs): (Vec<u32>, Vec<u32>) = modified
            .iter()
            .partition(|uid| since.ours.contains(&key(**uid)));
        if !again.is_empty() {
            let result = c
                .session
                .run_command_and_check_ok(format!("UID STORE {} {item}", uid_ranges(&again)));
            if refusable {
                optional(result)?;
            } else {
                result?;
            }
        }
        since.ours.extend(
            uids.iter()
                .filter(|uid| !theirs.contains(uid))
                .map(|uid| key(*uid)),
        );
        if theirs.is_empty() {
            return Ok(());
        }
        let gmail = c.extensions()?.gmail;
        let flags: Vec<store::FlagUpdate> = c
            .fetch_rows(&uid_ranges(&theirs), flag_items(gmail))?
            .iter()
            .filter(|r| r.flags.is_some() && theirs.contains(&r.uid))
            .map(|r| flag_update(r, gmail))
            .collect();
        let prefix = format!("{}:{}:{validity}:", a.id, first.remote_folder);
        self.store.apply_changes(
            &Mailbox::Remote(first.remote_folder.to_string()),
            &a.id,
            &prefix,
            &[],
            &flags,
            &[],
            None,
        )
    }
    /// Sends a change to the server, one command per mailbox and chunk;
    /// with `commit`, each acknowledged chunk is committed to the cache.
    fn change_remote(
        &self,
        c: &mut Connection,
        a: &Account,
        current: &[Mail],
        change: Change,
        commit: bool,
    ) -> Result<()> {
        self.change_remote_with(c, a, current, change, commit, None)
    }
    /// A queued change sent to the server (`change_remote`, the cache
    /// showing it already), its marks set only on messages unchanged
    /// elsewhere since it was made (`since`; CONDSTORE's UNCHANGEDSINCE,
    /// RFC 7162 §3.1.3): those another app changed meanwhile keep that,
    /// and the cache takes their marks from the server.
    fn change_remote_since(
        &self,
        c: &mut Connection,
        a: &Account,
        current: &[Mail],
        change: Change,
        since: Option<offline::Since<'_>>,
    ) -> Result<()> {
        self.change_remote_with(c, a, current, change, false, since)
    }
    fn change_remote_with(
        &self,
        c: &mut Connection,
        a: &Account,
        current: &[Mail],
        change: Change,
        commit: bool,
        mut since: Option<offline::Since<'_>>,
    ) -> Result<()> {
        let target = match change {
            Change::Move(folder) => Some(c.standard_folder(a.provider, folder)?),
            Change::MoveTo(ref name) => {
                // Listed afresh: the folder may have gone since the last sync.
                let names = c.names(true)?;
                ensure!(
                    custom_folders(names).iter().any(|f| &f.name == name),
                    t!(
                        "manage-backend-the-folder-is-no-longer-on",
                        folder = decode_name(name)
                    )
                );
                Some(name.clone())
            }
            _ => None,
        };
        if let Some(target) = &target {
            c.require_rights(target, "i", t!("manage-backend-put-messages"))?;
        }
        let gmail = c.extensions()?.gmail;
        let label = match &change {
            Change::Label(label, _) if gmail => Some(gmail_label(label)?),
            Change::Label(label, _) => Some(keyword(label)?),
            _ => None,
        };
        let mut groups: Vec<(&Mail, Vec<u32>)> = Vec::new();
        for m in current {
            match groups.iter_mut().find(|(first, _)| {
                first.remote_folder == m.remote_folder && same_validity(first, m)
            }) {
                Some((_, uids)) => uids.push(m.uid),
                None => groups.push((m, vec![m.uid])),
            }
        }
        for (first, uids) in groups {
            let selected = c.select_for(first)?;
            // The HIGHESTMODSEQ the cache had seen of this mailbox when a
            // queued change was made, where the server keeps them.
            let unchanged_since = match &since {
                Some(s) if c.extensions()?.condstore && selected.modseq.is_some() => s
                    .seen
                    .iter()
                    .find(|x| x.mailbox == first.remote_folder && x.validity == selected.validity)
                    .map(|x| x.modseq),
                _ => None,
            };
            // A pin the mailbox can't keep (read-only, no `w` right, or no
            // new keywords: PERMANENTFLAGS without \*) is kept on this
            // computer instead (`manage::pins`).
            let pin_here = matches!(change, Change::Pin(_))
                && !(selected.keywords
                    && !selected.read_only
                    && c.has_rights(&first.remote_folder, "w")?);
            if !matches!(change, Change::Pin(_)) {
                c.require_writable(match &change {
                    Change::Move(_) | Change::MoveTo(_) => t!("manage-backend-move-messages-out"),
                    Change::Label(..) => t!("manage-backend-change-labels"),
                    _ => t!("manage-backend-change-messages"),
                })?;
            }
            if target.is_some() {
                c.require_rights(
                    &first.remote_folder,
                    "te",
                    t!("manage-backend-remove-messages"),
                )?;
            }
            if matches!(change, Change::Label(_, true)) && !gmail {
                // Servers say in SELECT whether new keywords stick.
                ensure!(
                    selected.keywords,
                    t!(
                        "manage-backend-this-server-doesnt-allow-new-labels",
                        folder = decode_name(&first.remote_folder)
                    )
                );
            }
            if label.is_some() {
                c.require_rights(
                    &first.remote_folder,
                    "w",
                    t!("manage-backend-change-labels"),
                )?;
            }
            // RFC 4314 §2.1: \Seen needs `s`, \Flagged and others `w`.
            match &change {
                Change::Read(_) => c.require_rights(
                    &first.remote_folder,
                    "s",
                    t!("manage-backend-mark-messages-read"),
                )?,
                Change::Star(_) => c.require_rights(
                    &first.remote_folder,
                    "w",
                    t!("manage-backend-star-messages"),
                )?,
                _ => {}
            }
            // Moving mail into or out of Spam tells the server's spam
            // filter which it is ($Junk/$NotJunk, RFC 5788's registry), where
            // the mailbox keeps keywords. Out of Spam to Trash says nothing.
            let training = match &change {
                Change::Move(Folder::Junk) if first.folder != Folder::Junk => {
                    Some(("$Junk", "$NotJunk"))
                }
                Change::Move(to) if first.folder == Folder::Junk && *to != Folder::Trash => {
                    Some(("$NotJunk", "$Junk"))
                }
                Change::MoveTo(_) if first.folder == Folder::Junk => Some(("$NotJunk", "$Junk")),
                _ => None,
            }
            // Gmail learns from the move into or out of Spam itself.
            .filter(|_| selected.keywords && !gmail);
            // RFC 9738: no more in one command than the server takes (a
            // copy, where moves are copies, by SAVELIMIT).
            let saving =
                !c.extensions()?.moves && matches!(change, Change::Move(_) | Change::MoveTo(_));
            let batch = c.batch(200, saving);
            for chunk in uids.chunks(batch) {
                let set = uid_set(chunk);
                let mut moved_to: Option<(u32, Vec<(u32, u32)>)> = None;
                // A pin stays with its folder: the copy moved elsewhere
                // isn't pinned there (MOVE and COPY keep keywords).
                if change.moves() && selected.keywords {
                    let pinned: Vec<u32> = current
                        .iter()
                        .filter(|m| {
                            m.pinned()
                                && m.remote_folder == first.remote_folder
                                && same_validity(m, first)
                                && chunk.contains(&m.uid)
                        })
                        .map(|m| m.uid)
                        .collect();
                    if !pinned.is_empty() {
                        optional(
                            c.session
                                .uid_store(
                                    uid_set(&pinned),
                                    format!("-FLAGS.SILENT ({PINNED_KEYWORD})"),
                                )
                                .map(|_| ()),
                        )?;
                    }
                }
                if let Some((add, remove)) = training {
                    // A server that refuses the keywords still moves the mail.
                    optional(
                        c.session
                            .uid_store(&set, format!("+FLAGS.SILENT ({add})"))
                            .map(|_| ()),
                    )?;
                    optional(
                        c.session
                            .uid_store(&set, format!("-FLAGS.SILENT ({remove})"))
                            .map(|_| ()),
                    )?;
                }
                // The STORE for a change of marks; conditional where a queued
                // change says what the cache had seen (`unchanged_since`).
                let mut store = |c: &mut Connection, item: String, refusable: bool| -> Result<()> {
                    match (unchanged_since, since.as_mut()) {
                        (Some(modseq), Some(since)) => self.store_unchanged(
                            c,
                            a,
                            first,
                            chunk,
                            (&item, modseq, refusable),
                            since,
                        ),
                        _ if refusable => {
                            optional(
                                c.session
                                    .run_command_and_check_ok(format!("UID STORE {set} {item}")),
                            )?;
                            Ok(())
                        }
                        _ => Ok(c
                            .session
                            .run_command_and_check_ok(format!("UID STORE {set} {item}"))?),
                    }
                };
                match change {
                    Change::Mark(mark) => {
                        let (flag, keyword) = mark.flag();
                        // Keywords stick only where the mailbox allows new
                        // ones; elsewhere the mark stays on this computer.
                        if !keyword || selected.keywords {
                            store(c, format!("+FLAGS.SILENT ({flag})"), true)?;
                        }
                    }
                    Change::Read(read) => {
                        let sign = if read { '+' } else { '-' };
                        store(c, format!("{sign}FLAGS.SILENT (\\Seen)"), false)?;
                    }
                    Change::Star(star) => {
                        let sign = if star { '+' } else { '-' };
                        store(c, format!("{sign}FLAGS.SILENT (\\Flagged)"), false)?;
                    }
                    // Kept on this computer once committed, below.
                    Change::Pin(_) if pin_here => {}
                    Change::Pin(pin) => {
                        let sign = if pin { '+' } else { '-' };
                        store(c, format!("{sign}FLAGS.SILENT ({PINNED_KEYWORD})"), false)?;
                    }
                    Change::Label(_, add) => {
                        let label = label.as_deref().unwrap_or_default();
                        let sign = if add { '+' } else { '-' };
                        if gmail {
                            store(c, format!("{sign}X-GM-LABELS ({label})"), false)?;
                        } else {
                            store(c, format!("{sign}FLAGS.SILENT ({label})"), false)?;
                        }
                    }
                    Change::Move(_) | Change::MoveTo(_) => {
                        let target = c.mailbox(target.as_deref().unwrap_or_default())?;
                        let heard = if c.extensions()?.moves {
                            // Atomic, and leaves other deleted messages alone.
                            c.heard(&format!("UID MOVE {set} {target}"))?
                        } else {
                            // RFC 6851's fallback: copy, then remove just these
                            // (refused up front where that can't be done).
                            c.can_erase(chunk)?;
                            let heard = c.heard(&format!("UID COPY {set} {target}"))?;
                            c.erase(chunk)?;
                            heard
                        };
                        // Where they went (UIDPLUS's COPYUID), so they show
                        // there before its next check.
                        moved_to = crate::sync::transport::copy_uids(&heard);
                        // The source mailbox now has fewer messages; keep its
                        // saved state in step so the next check stays incremental.
                        if let Some(mut state) =
                            self.store.mailbox_state(&a.id, &first.remote_folder)?
                            && state.validity == selected.validity
                        {
                            state.exists = state.exists.saturating_sub(chunk.len() as u32);
                            self.store.save_mailbox_state(
                                &a.id,
                                &first.remote_folder,
                                Some(&state),
                            )?;
                        }
                        self.extend_layout(
                            a,
                            &first.mailbox(),
                            selected.validity,
                            std::iter::empty(),
                            chunk,
                        );
                    }
                }
                let confirmed: Vec<_> = current
                    .iter()
                    .filter(|m| {
                        m.remote_folder == first.remote_folder
                            && same_validity(m, first)
                            && chunk.contains(&m.uid)
                    })
                    .cloned()
                    .collect();
                if let Change::Pin(pin) = change
                    && (pin_here || !pin)
                {
                    // Kept here where the server can't; an unpin also
                    // drops a pin kept here before.
                    self.store.set_local_pins(&confirmed, pin)?;
                }
                if commit {
                    self.commit_change(&confirmed, change.clone(), true)?;
                    if let (Some((validity, pairs)), Some(target)) = (moved_to.take(), &target) {
                        self.place_moved(a, &confirmed, &change, target, validity, &pairs)?;
                    }
                } else if change.moves() {
                    // Replayed: the cache already shows it moved; the copy
                    // in its new mailbox arrives with that mailbox's sync.
                    self.store.commit_changes(&confirmed, true)?;
                }
            }
        }
        Ok(())
    }
    /// Saves moved messages in the mailbox they went to, under the UIDs the
    /// server gave them there (`pairs`: old UID, new UID; COPYUID), so the
    /// mailbox shows them, with what was downloaded of them, before its
    /// next check. That check lists them again under the same ids.
    fn place_moved(
        &self,
        a: &Account,
        moved: &[Mail],
        change: &Change,
        target: &str,
        validity: u32,
        pairs: &[(u32, u32)],
    ) -> Result<()> {
        let placed: Vec<Mail> = moved
            .iter()
            .filter_map(|m| {
                let (_, uid) = pairs.iter().find(|(old, _)| *old == m.uid)?;
                let mut next = m.clone();
                change.apply(&mut next);
                next.uid = *uid;
                next.remote_folder = target.to_owned().into();
                next.id = format!("{}:{target}:{validity}:{uid}", a.id);
                Some(next)
            })
            .collect();
        if placed.is_empty() {
            return Ok(());
        }
        self.store.save_messages(&placed)?;
        if let Some(mailbox) = placed.first().map(Mail::mailbox) {
            self.extend_layout(a, &mailbox, validity, placed.iter().map(|m| m.uid), &[]);
        }
        Ok(())
    }
    fn commit_change(&self, current: &[Mail], change: Change, remote: bool) -> Result<()> {
        let updated: Vec<_> = current
            .iter()
            .cloned()
            .map(|mut next| {
                change.apply(&mut next);
                next
            })
            .collect();
        self.store
            .commit_changes(&updated, remote && change.moves())
    }
    /// Marks every message in a mailbox read, on the server and in the cache.
    pub fn mark_all_read(&self, a: &Account, mailbox: &Mailbox) -> Result<()> {
        // Proton: every unread message of the mailbox at Proton, Starred
        // and All Mail included (they are labels there).
        if a.provider == Provider::Proton && mailbox.folder() != Folder::Drafts {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return self.mark_all_read_proton(a, mailbox);
        }
        if a.tuta() && mailbox.folder() != Folder::Drafts {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return self.mark_all_read_tuta(a, mailbox);
        }
        // Zero-access Pinal Mail: every unread message of the mailbox.
        if a.zero_access() && mailbox.folder() != Folder::Drafts {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return self.mark_all_read_za(a, mailbox);
        }
        // JMAP: the same, by query.
        if a.provider == Provider::Jmap && mailbox.folder() != Folder::Drafts {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return self.mark_all_read_jmap(a, mailbox);
        }
        if a.ews() && mailbox.folder() != Folder::Drafts && !mailbox.folder().is_virtual() {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return self.mark_all_read_ews(a, mailbox);
        }
        if a.native_api()
            && mailbox.folder() != Folder::Drafts
            && !(a.graph() && mailbox.folder().is_virtual())
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            return if a.gmail_api() {
                self.mark_all_read_gmail(a, mailbox)
            } else {
                self.mark_all_read_graph(a, mailbox)
            };
        }
        if mailbox.folder().is_virtual() {
            // Only the unread ones, without bodies, asked of the cache: every
            // message's text and HTML were read before to find them.
            let unread = self.store.unread_summaries(&a.id, mailbox.clone())?;
            return self.change_many(a, &unread, Change::Read(true));
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        if a.provider != Provider::Pop3 && mailbox.folder() != Folder::Drafts {
            self.with_imap(a, |c| {
                let remote = remote_name(c.names(false)?, a, mailbox)?;
                c.selected(&remote)?;
                c.require_writable(t!("manage-backend-mark-messages-read"))?;
                let unseen: Vec<u32> = c.uid_search("UNSEEN")?.into_iter().collect();
                if !unseen.is_empty() {
                    c.session
                        .uid_store(uid_ranges(&unseen), "+FLAGS.SILENT (\\Seen)")?;
                }
                Ok(())
            })?;
        }
        self.store.mark_mailbox_read(&a.id, mailbox.clone())
    }
    /// Downloads the full content of up to `max` messages that are only known
    /// by their headers. Returns how many were stored.
    pub fn download_batch(&self, a: &Account, max: usize) -> Result<usize> {
        let _route = crate::sync::proxy::scope(&a.id);
        if a.provider == Provider::Pop3 {
            return Ok(0);
        }
        // Only mail inside the account's offline range, or its folder's,
        // downloads ahead of time; the rest downloads when it is opened.
        let plan = self.offline_plan(a);
        if !plan.downloads_any() {
            self.trim_offline(a, &plan);
            return Ok(0);
        }
        let stored = self.download_batch_planned(a, max, &plan)?;
        // Caught up: what fell out of range lets go of its space.
        if stored == 0 {
            self.trim_offline(a, &plan);
        }
        Ok(stored)
    }
    /// How `a`'s mail downloads ahead of time now, folder by folder.
    pub fn offline_plan(&self, a: &Account) -> crate::manage::offline_policy::Plan {
        use crate::manage::offline_policy::{OfflinePolicies, Plan};
        Plan::for_account(
            a,
            &OfflinePolicies::load(&self.store),
            chrono::Utc::now().timestamp(),
        )
    }
    /// Lets go of a batch of what `a` downloaded of mail now outside the
    /// range its plan keeps, where it says to. IMAP's mail without a UID
    /// is kept: it may be only here.
    fn trim_offline(&self, a: &Account, plan: &crate::manage::offline_policy::Plan) {
        if a.provider == Provider::Pop3 || !plan.trims_any() {
            return;
        }
        let need_uid = !Self::uses_api(a);
        let batch = crate::manage::offline_policy::TRIM_BATCH;
        if let Err(e) = self.store.trim_sources(&a.id, plan, need_uid, batch) {
            eprintln!("Picacho: offline contents couldn't be let go: {e:#}");
        }
    }
    fn download_batch_planned(
        &self,
        a: &Account,
        max: usize,
        plan: &crate::manage::offline_policy::Plan,
    ) -> Result<usize> {
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.ensure_background(a)?;
        if a.provider == Provider::Proton {
            return self.download_batch_proton(a, max, plan);
        }
        if a.tuta() {
            return self.download_batch_tuta(a, max, plan);
        }
        if a.zero_access() {
            return self.download_batch_za(a, max, plan);
        }
        if a.provider == Provider::Jmap {
            return self.download_batch_jmap(a, max, plan);
        }
        if a.gmail_api() {
            return self.download_batch_gmail(a, max, plan);
        }
        if a.graph() {
            return self.download_batch_graph(a, max, plan);
        }
        if a.ews() {
            return self.download_batch_ews(a, max, plan);
        }
        // A Gmail message appears once per label; download it only once.
        let mut shared = if a.provider == Provider::Gmail {
            self.store.share_gmail_raw_planned(&a.id, plan)?
        } else {
            0
        };
        let mut budget = 12 * 1024 * 1024usize;
        let mut pending: Vec<Mail> = Vec::new();
        for m in self.store.missing_planned(&a.id, MAX_MESSAGE, max, plan)? {
            if !pending.is_empty() && m.size as usize > budget {
                break;
            }
            if m.gmail_id != 0 && pending.iter().any(|p| p.gmail_id == m.gmail_id) {
                continue;
            }
            // Another mailbox's copy, downloaded already: shared, not fetched.
            if !m.email_id().is_empty() {
                if pending.iter().any(|p| p.email_id() == m.email_id()) {
                    continue;
                }
                if let Some(raw) = self.store.email_raw(&a.id, m.email_id())? {
                    self.store.save_raw(&m.id, &raw)?;
                    shared += 1;
                    continue;
                }
            }
            budget = budget.saturating_sub(m.size as usize);
            pending.push(m);
        }
        if pending.is_empty() {
            return Ok(shared);
        }
        let mut groups: Vec<Vec<&Mail>> = Vec::new();
        for m in &pending {
            match groups
                .iter_mut()
                .find(|g| g[0].remote_folder == m.remote_folder && same_validity(g[0], m))
            {
                Some(group) => group.push(m),
                None => groups.push(vec![m]),
            }
        }
        self.with_imap(a, |c| {
            let mut stored = shared;
            for group in groups {
                c.select_for(group[0])
                    .with_context(|| t!("manage-backend-could-not-download-messages-from-their"))?;
                let uids: Vec<u32> = group.iter().map(|m| m.uid).collect();
                for chunk in uids.chunks(10) {
                    // Someone is opening a message: let them have the
                    // connection; the download picks up after.
                    if stored > shared && self.someone_waiting(&a.id) {
                        return Ok(stored);
                    }
                    // Without attachments ahead of time, mail carrying any
                    // has its text alone read now (`Prefetch::Text`), and
                    // the rest downloads when it is opened.
                    let mut whole: Vec<u32> = chunk.to_vec();
                    if plan.prefetch_of(group[0]) == Prefetch::Text {
                        // A message whose structure can't be read downloads
                        // whole instead.
                        let (parts, unreadable) = crate::sync::transport::structures_or_unreadable(
                            &mut c.session,
                            chunk,
                        )?;
                        whole.clear();
                        whole.extend(unreadable);
                        let mut rows = Vec::new();
                        for &uid in chunk {
                            let Some(m) = group.iter().find(|m| m.uid == uid) else {
                                continue;
                            };
                            match parts.get(&uid) {
                                Some(leaves) if carries_files(leaves) => {
                                    let next = self.read_parts_of(c, a, m, leaves, false)?;
                                    match text_only_row(m, next) {
                                        Some(row) => rows.push(row),
                                        None => whole.push(uid),
                                    }
                                }
                                Some(_) => whole.push(uid),
                                // Gone from the server meanwhile.
                                None => {}
                            }
                        }
                        stored += rows.len();
                        self.store.save_messages(&rows)?;
                    }
                    if whole.is_empty() {
                        continue;
                    }
                    let fetched = fetch_sources(&mut c.session, &whole)?;
                    // The chunk saved in one transaction, not two for each.
                    let mut saving: Vec<(&str, &[u8], Option<Mail>)> = Vec::new();
                    for f in fetched.iter().flat_map(|f| f.iter()) {
                        let (Some(uid), Some(raw)) = (f.uid, f.body()) else {
                            continue;
                        };
                        let Some(m) = group.iter().find(|m| m.uid == uid) else {
                            continue;
                        };
                        self.note_traffic(a, raw.len());
                        if raw.len() > MAX_MESSAGE {
                            continue;
                        }
                        stored += 1;
                        // Encrypted mail stays ciphertext on disk; it is read on open.
                        if crate::manage::crypto::is_encrypted(raw) {
                            saving.push((&m.id, raw, None));
                            continue;
                        }
                        // Keep summaries small: list views load every row's JSON.
                        let row = crate::sync::mime::parse_message_summary(
                            raw,
                            a,
                            &m.id,
                            m.folder,
                            &m.remote_folder,
                            m.uid,
                        )
                        .ok()
                        .map(|mut parsed| {
                            let mut next = (*m).clone();
                            next.has_attachments = !parsed.attachments().is_empty();
                            next.set_attachments(parsed.take_attachments());
                            if next.snippet.is_empty() {
                                next.snippet = parsed.snippet;
                            }
                            next
                        });
                        saving.push((&m.id, raw, row));
                    }
                    self.store.save_raws(&saving)?;
                }
            }
            Ok(stored)
        })
    }
    /// Works out how to unsubscribe from `sub`: from the newest of its
    /// recent messages whose List-Unsubscribe its sender signed, so a forged
    /// message "from" the sender can't redirect it; failing that, from the
    /// latest, without one click. Looks the signatures' keys up in DNS, and
    /// may download a message's source.
    pub fn unsubscribe_plan(
        &self,
        a: &Account,
        sub: &crate::manage::subscriptions::Subscription,
    ) -> Result<crate::manage::subscriptions::Plan> {
        use crate::manage::subscriptions::Plan;
        let messages = self.store.subscription_messages(&a.id, &sub.address, 5)?;
        // Each check waits on the sender's DNS (up to its timeout), so
        // checking the messages one after another could take over a minute.
        // Their sources are gathered first, then checked at once; the newest
        // that verifies is still the one used.
        let sources: Vec<Option<Vec<u8>>> =
            messages.iter().map(|m| self.original(a, m).ok()).collect();
        let checked: Vec<Option<Plan>> = std::thread::scope(|scope| {
            let checks: Vec<_> = sources
                .iter()
                .map(|raw| {
                    scope.spawn(move || {
                        crate::sync::auth::signed_unsubscribe(raw.as_deref()?)
                            .and_then(|signed| Plan::new(Some(&signed), ""))
                    })
                })
                .collect();
            checks
                .into_iter()
                .map(|c| c.join().ok().flatten())
                .collect()
        });
        if let Some((i, plan)) = checked
            .into_iter()
            .enumerate()
            .find_map(|(i, p)| p.map(|p| (i, p)))
        {
            // Proton and Tuta ask the sender themselves, from their own
            // servers.
            if let crate::manage::subscriptions::Method::OneClick(url) = &plan.method
                && let Some(m) = messages.get(i)
            {
                if a.provider == Provider::Proton
                    && let Some(id) = proton::proton_id(a, m)
                {
                    proton_extras::note_one_click(url, &a.id, id);
                } else if a.tuta()
                    && let Some(id) = tuta::tuta_id(a, m)
                {
                    proton_extras::note_one_click(url, &a.id, &crate::sync::tuta::mail_key(&id));
                }
            }
            return Ok(plan);
        }
        let latest = messages
            .first()
            .map_or(sub.unsubscribe.as_str(), |m| m.list_unsubscribe.as_str());
        Plan::new(None, latest).with_context(|| t!("manage-backend-this-sender-offers-no-way-to"))
    }
    /// Carries out a plan from `unsubscribe_plan`: one click, or a message
    /// sent from `a`, or the page to open.
    pub fn unsubscribe(
        &self,
        a: &Account,
        plan: &crate::manage::subscriptions::Plan,
    ) -> Result<crate::manage::subscriptions::Outcome> {
        let _route = crate::sync::proxy::scope(&a.id);
        // A one-click request Proton or Tuta makes from its servers, so the
        // sender doesn't see this device; asked from here where it can't.
        if plan.verified
            && let crate::manage::subscriptions::Method::OneClick(url) = &plan.method
            && let Some(message) = proton_extras::one_click_message(url, &a.id)
        {
            let done = if a.provider == Provider::Proton {
                self.proton_unsubscribe(a, &message).is_ok()
            } else {
                a.tuta() && self.tuta_unsubscribe(a, &message, url).is_ok()
            };
            if done {
                return Ok(crate::manage::subscriptions::Outcome::Done);
            }
        }
        crate::manage::subscriptions::unsubscribe(plan, &a.id, |d| self.send(a, d))
    }
    /// Sends the scheduled draft `id` if it is due. The window and the
    /// background monitor (one taking over from the other) may both find it
    /// due: whichever comes second while the first is sending, or after it
    /// sent (and so discarded) the draft, gets `Ok(None)` and sends nothing.
    /// It is read again here, so a time changed meanwhile counts.
    pub fn send_scheduled(&self, a: &Account, id: &str) -> Result<Option<(Draft, Vec<String>)>> {
        if !self.scheduled_sending.lock().unwrap().insert(id.to_owned()) {
            return Ok(None);
        }
        struct Claim<'a>(&'a Mutex<HashSet<String>>, &'a str);
        impl Drop for Claim<'_> {
            fn drop(&mut self) {
                self.0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(self.1);
            }
        }
        let _claim = Claim(&self.scheduled_sending, id);
        let now = chrono::Utc::now().timestamp();
        let Some(d) = self.store.draft(id)? else {
            return Ok(None);
        };
        if !d.send_at.is_some_and(|t| t <= now) || !d.send_error.is_empty() {
            return Ok(None);
        }
        let notes = self.send_noting(a, &d)?;
        Ok(Some((d, notes)))
    }
    /// Whether the scheduled draft `id` is being sent now (see `send_scheduled`).
    pub fn sending_scheduled(&self, id: &str) -> bool {
        self.scheduled_sending.lock().unwrap().contains(id)
    }
    /// Whether any scheduled draft is being sent now: a background process
    /// handing over to the window waits for it, so it isn't sent twice.
    pub fn sending_any_scheduled(&self) -> bool {
        !self.scheduled_sending.lock().unwrap().is_empty()
    }
    /// A scheduled draft that can't be sent stays in Drafts, saying why,
    /// for the person to fix and send.
    pub fn schedule_failed(&self, id: &str, error: &str) {
        if let Ok(Some(mut d)) = self.store.draft(id) {
            d.send_error = error.to_owned();
            let _ = self.store.save_draft(&d);
        }
    }
    /// Each recipient of `d` with when mail was first heard from their
    /// address in `a` (RRVS, RFC 7293: the mailbox was theirs since then).
    fn recipients_known_since(&self, a: &Account, d: &Draft) -> Vec<(String, i64)> {
        let mut out = Vec::new();
        for list in [&d.to, &d.cc, &d.bcc] {
            for (_, address) in crate::sync::smtp::recipients(list).unwrap_or_default() {
                if let Ok(Some(t)) = self.store.first_heard_from(&a.id, &address) {
                    out.push((address, t));
                }
            }
        }
        out
    }
    pub fn send(&self, a: &Account, d: &Draft) -> Result<()> {
        self.send_noting(a, d).map(|_| ())
    }
    /// Sends a draft. Once the server accepts it, it is sent: anything that
    /// then didn't work (a copy in Sent, receipts) is a note, not an error.
    pub fn send_noting(&self, a: &Account, d: &Draft) -> Result<Vec<String>> {
        let _route = crate::sync::proxy::scope(&a.id);
        self.send_held(a, d, None)
    }
    /// Hands a scheduled draft to its server, which holds it and sends it at
    /// its time even with Picacho closed (SMTP FUTURERELEASE, JMAP
    /// HOLDUNTIL), where the account allows it and the server can. False
    /// when it stays scheduled here (nothing was sent). Once handed over it
    /// is sent as far as Picacho is concerned: it's no longer a draft, and
    /// can't be changed or taken back.
    pub fn hand_to_server(&self, a: &Account, id: &str) -> Result<bool> {
        let _route = crate::sync::proxy::scope(&a.id);
        let now = chrono::Utc::now().timestamp();
        let Some(d) = self.store.draft(id)? else {
            return Ok(false);
        };
        let Some(at) = d.send_at.filter(|t| *t > now + 60) else {
            return Ok(false);
        };
        // Exchange, Proton and Tuta (on plans with scheduled mail) hold
        // scheduled mail (deferred delivery); Gmail's API can't.
        if !a.server_send_later || a.gmail_api() {
            return Ok(false);
        }
        match self.send_held(a, &d, Some(at)) {
            Ok(_) => Ok(true),
            Err(e)
                if e.downcast_ref::<crate::sync::smtp::NoServerHold>()
                    .is_some() =>
            {
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }
    /// Sends `d` as `manage::outgoing` prepares it: its pictures at its
    /// picture size, and, with cloud storage set up, its largest files
    /// shared as links when it would be too large (or, sent, the server
    /// said it was, before taking it).
    /// `send_held_unrecorded`, recorded for Settings → Developer → Sync Diagnostics.
    fn send_held(&self, a: &Account, d: &Draft, hold_until: Option<i64>) -> Result<Vec<String>> {
        crate::manage::diagnostics::refresh(&self.store);
        let started = chrono::Utc::now().timestamp();
        let clock = std::time::Instant::now();
        let result = self.send_held_unrecorded(a, d, hold_until);
        crate::manage::diagnostics::record(
            &self.store,
            &a.id,
            crate::manage::diagnostics::Run {
                kind: "send",
                protocol: crate::manage::diagnostics::outgoing_protocol(a).label(),
                scope: "",
                started,
                took: clock.elapsed(),
                retried: false,
            },
            result.as_ref().map(|_| Some(1)),
        );
        result
    }
    fn send_held_unrecorded(
        &self,
        a: &Account,
        d: &Draft,
        hold_until: Option<i64>,
    ) -> Result<Vec<String>> {
        use crate::manage::outgoing;
        let options: crate::manage::composing::ComposeOptions = self
            .store
            .preference(crate::manage::composing::PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // Recipient rules requiring encryption: turned on here whatever
        // made the draft, or nothing goes (`rules_enforcement`). Before
        // anything is prepared: encrypted files are never shared as links.
        let enforced = self.enforce_rules(a, d)?;
        let d: &Draft = &enforced;
        // iCloud Drive set up on a Mac (settings synced here) shares
        // nothing elsewhere: sent by mail, as without cloud storage.
        let shares =
            options.cloud.configured() && options.cloud.kind.available_here() && !d.encrypt;
        let cloud: std::cell::RefCell<Option<outgoing::Sharer>> = Default::default();
        let share = |path: &std::path::Path, name: &str| -> Result<String> {
            let mut cloud = cloud.borrow_mut();
            if cloud.is_none() {
                *cloud = Some(self.cloud_sharer(&options.cloud, None)?);
            }
            cloud.as_ref().expect("just made").share(path, name)
        };
        // Through an API, whose limits aren't said before sending: shared
        // when larger than mail is taken almost everywhere. By SMTP, the
        // server's SIZE says (shared on a refusal, below), except past what
        // Picacho would build at all.
        let limit = crate::sync::smtp::DEFAULT_LIMIT;
        let api = a.api_sending()
            && !(d.send_as.trim().is_empty()
                && a.identity(&d.identity).is_some_and(|i| i.smtp.is_some()));
        let over = shares.then_some(if api {
            limit * 95 / 100
        } else {
            limit * 4 * 9 / 10
        });
        let mut prepared = outgoing::prepare(&self.store.path, &options, d, over, &share)?;
        let mut result = self.send_held_once(a, &prepared.draft, hold_until);
        if shares
            && prepared.shared.is_empty()
            && let Err(e) = &result
            && let Some(large) = e.downcast_ref::<crate::sync::smtp::MessageTooLarge>()
        {
            let limit = large.limit * 9 / 10;
            drop(prepared);
            prepared = outgoing::prepare(&self.store.path, &options, d, Some(limit), &share)?;
            result = self.send_held_once(a, &prepared.draft, hold_until);
        }
        // A server refusing a shared or another's mailbox says which
        // permission to ask for (`delegation::explain`).
        // A server refusing the plus address in From says so, and replies
        // from that address stop going from plus addresses
        // (`subaddress::after_sending`).
        let result =
            crate::manage::subaddress::after_sending(&self.store, a, &prepared.draft, result);
        let mut notes =
            result.map_err(|e| crate::manage::delegation::explain(a, &prepared.draft, e))?;
        if !prepared.shared.is_empty() {
            let names: Vec<&str> = prepared.shared.iter().map(|s| s.name.as_str()).collect();
            notes.push(t!(
                "manage-backend-shared-as-links",
                count = names.len(),
                names = names.join(", ")
            ));
            if options.cloud.kind == crate::manage::composing::CloudKind::TutaDrive
                && options.cloud.link_password
            {
                notes.push(t!("manage-backend-links-need-password").to_owned());
            }
        }
        Ok(notes)
    }
    /// What uploads large attachments to `storage`: a Nextcloud or WebDAV
    /// folder or an S3 bucket, signed in with `password` (the one kept,
    /// without); a mail account's Google Drive or OneDrive, with its
    /// sign-in; a Proton account's Proton Drive or a Tuta account's Tuta
    /// Drive, over its session; the Dropbox connected; or iCloud Drive.
    pub fn cloud_sharer(
        &self,
        storage: &crate::manage::composing::CloudStorage,
        password: Option<&str>,
    ) -> Result<crate::manage::outgoing::Sharer<'_>> {
        use crate::manage::cloud::{dropbox, icloud, s3};
        use crate::manage::composing::CloudKind;
        use crate::manage::outgoing::{
            AccountCloud, CLOUD_SECRET, Cloud, DRIVE_BASE, GRAPH_BASE, Sharer,
        };
        let kept = || {
            zeroize::Zeroizing::new(
                crate::manage::store::read_secret_text(CLOUD_SECRET)
                    .ok()
                    .flatten()
                    .unwrap_or_default(),
            )
        };
        // Never storage the organization's policy turned off, whatever was
        // set up before it did.
        ensure!(
            storage.kind == CloudKind::None
                || crate::manage::policy::current().cloud_allowed(storage.kind),
            t!("manage-outgoing-cloud-not-allowed")
        );
        match storage.kind {
            CloudKind::None => bail!(t!("manage-outgoing-cloud-not-set-up")),
            CloudKind::ICloudDrive => return Ok(Sharer::ICloud(icloud::ICloud::new(storage)?)),
            CloudKind::ProtonDrive => {
                return Ok(Sharer::ProtonDrive(Box::new(
                    self.proton_drive_sharer(storage)?,
                )));
            }
            CloudKind::TutaDrive => {
                return Ok(Sharer::TutaDrive(Box::new(
                    self.tuta_drive_sharer(storage)?,
                )));
            }
            CloudKind::Dropbox => {
                let kept = dropbox::Kept::parse(&kept())
                    .with_context(|| t!("manage-cloud-dropbox-connect-again"))?;
                let http = dropbox::client(self.tls_connector()?)?;
                let token = dropbox::refresh(&http, dropbox::API, &kept)?;
                return Ok(Sharer::Dropbox(dropbox::Dropbox::new(
                    storage,
                    http,
                    token,
                    dropbox::API,
                    dropbox::CONTENT,
                )?));
            }
            k if k.uses_password() => {
                // Without one kept (or a keychain), the storage says if it needs one.
                let password = match password {
                    Some(p) => zeroize::Zeroizing::new(p.to_owned()),
                    None => kept(),
                };
                return Ok(if k == CloudKind::S3 {
                    Sharer::S3(s3::S3::new(storage, &password, self.tls_connector()?)?)
                } else {
                    Sharer::Dav(Cloud::new(storage, &password, self.tls_connector()?)?)
                });
            }
            _ => {}
        }
        let a = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == storage.account)
            .with_context(|| t!("manage-outgoing-cloud-account-gone"))?;
        let secret = self.credentials(&a)?;
        let base = gmail::api_base(
            &a,
            if storage.kind == CloudKind::GoogleDrive {
                DRIVE_BASE
            } else {
                GRAPH_BASE
            },
        );
        Ok(Sharer::Account(AccountCloud::new(
            storage,
            &secret.access_token,
            &base,
            self.tls_connector()?,
        )?))
    }
    /// Asks Microsoft, in the browser, for `a` to send from shared and
    /// others' mailboxes (`oauth::GRAPH_SEND_SHARED`, `GRAPH_MAIL_SHARED`),
    /// so their copies are kept in their own Sent Items, and keeps the
    /// sign-in that covers it. Already given, or not a Graph account
    /// (Exchange Web Services needs nothing more), nothing is asked.
    pub fn allow_shared_sent_copies(
        &self,
        a: &Account,
        cancel: Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        if !(a.provider == Provider::Outlook && a.graph() && a.oauth) {
            return Ok(());
        }
        if crate::manage::delegation::graph_shared_granted(&self.credentials(a)?.extra_scopes) {
            return Ok(());
        }
        let grant = crate::sync::oauth::authorize_with(
            a,
            &[
                crate::sync::oauth::GRAPH_SEND_SHARED,
                crate::sync::oauth::GRAPH_MAIL_SHARED,
            ],
            cancel,
        )?;
        let (secret, _) = crate::sync::oauth::redeem(a, &grant)?;
        ensure!(
            crate::manage::delegation::graph_shared_granted(&secret.extra_scopes),
            t!("manage-delegation-copy-access-declined")
        );
        self.save_credentials(&a.id, &secret)?;
        self.graph.lock().unwrap().remove(&a.id);
        Ok(())
    }
    /// Asks, in the browser, for access to `a`'s Google Drive or OneDrive
    /// (only Picacho's own files on Drive) on top of its mail, and keeps the
    /// sign-in that covers both. Already given, nothing is asked.
    pub fn connect_cloud(
        &self,
        a: &Account,
        kind: crate::manage::composing::CloudKind,
        cancel: Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        use crate::manage::composing::CloudKind;
        match kind {
            CloudKind::GoogleDrive => {
                ensure!(
                    a.provider == Provider::Gmail && a.oauth && a.sso.is_none(),
                    t!("manage-outgoing-cloud-not-this-account")
                );
                self.grant_google(a, crate::sync::oauth::GOOGLE_DRIVE, cancel)
            }
            CloudKind::OneDrive => {
                ensure!(
                    a.provider == Provider::Outlook && a.graph() && a.oauth,
                    t!("manage-outgoing-cloud-not-this-account")
                );
                if self
                    .credentials(a)?
                    .extra_scopes
                    .split_whitespace()
                    .any(|s| s == crate::sync::oauth::GRAPH_FILES)
                {
                    return Ok(());
                }
                let grant = crate::sync::oauth::authorize_with(
                    a,
                    &[crate::sync::oauth::GRAPH_FILES],
                    cancel,
                )?;
                let (secret, _) = crate::sync::oauth::redeem(a, &grant)?;
                self.save_credentials(&a.id, &secret)?;
                self.graph.lock().unwrap().remove(&a.id);
                Ok(())
            }
            // The account's own session: nothing to ask for, only whether
            // it reaches Drive (made where the account has none yet).
            CloudKind::ProtonDrive => {
                ensure!(
                    a.provider == Provider::Proton,
                    t!("manage-outgoing-cloud-not-this-account")
                );
                self.with_proton(a, |s| s.drive_check())
            }
            CloudKind::TutaDrive => {
                ensure!(a.tuta(), t!("manage-outgoing-cloud-not-this-account"));
                self.with_tuta(a, |s| s.drive_check())
            }
            _ => Ok(()),
        }
    }
    /// Connects Dropbox in the browser, as Picacho's Dropbox app, and keeps
    /// its refresh token in the keychain (in place of any storage's
    /// password). Returns the account's name (its email) to show.
    pub fn connect_dropbox(&self, cancel: Arc<std::sync::atomic::AtomicBool>) -> Result<String> {
        use crate::manage::cloud::dropbox;
        let app_key = crate::sync::app_config::get(dropbox::APP_KEY).unwrap_or_default();
        let grant = crate::sync::oauth::authorize_dropbox(dropbox::AUTHORIZE, &app_key, cancel)?;
        let http = dropbox::client(self.tls_connector()?)?;
        let tokens = dropbox::redeem(
            &http,
            dropbox::API,
            app_key.trim(),
            &grant.code,
            &grant.verifier,
            &grant.redirect,
        )?;
        let storage = crate::manage::composing::CloudStorage {
            kind: crate::manage::composing::CloudKind::Dropbox,
            ..Default::default()
        };
        let account = dropbox::Dropbox::new(
            &storage,
            http,
            tokens.access_token.clone(),
            dropbox::API,
            dropbox::CONTENT,
        )?
        .check()?;
        let kept = dropbox::Kept {
            refresh_token: tokens.refresh_token.to_string(),
            app_key: app_key.trim().to_owned(),
        };
        let text = zeroize::Zeroizing::new(serde_json::to_string(&kept)?);
        crate::manage::store::write_secret_text(crate::manage::outgoing::CLOUD_SECRET, &text)?;
        Ok(if account.is_empty() {
            "Dropbox".to_owned()
        } else {
            account
        })
    }
    /// Disconnects the Dropbox connected, where one is: Dropbox ends the
    /// kept token (best effort: offline, it is forgotten all the same).
    pub fn disconnect_dropbox(&self) {
        use crate::manage::cloud::dropbox;
        let Some(kept) =
            crate::manage::store::read_secret_text(crate::manage::outgoing::CLOUD_SECRET)
                .ok()
                .flatten()
                .map(zeroize::Zeroizing::new)
                .and_then(|t| dropbox::Kept::parse(&t))
        else {
            return;
        };
        let Ok(http) = self.tls_connector().and_then(dropbox::client) else {
            return;
        };
        if let Ok(token) = dropbox::refresh(&http, dropbox::API, &kept) {
            let _ = dropbox::revoke(&http, dropbox::API, &token);
        }
    }
    fn send_held_once(
        &self,
        a: &Account,
        d: &Draft,
        hold_until: Option<i64>,
    ) -> Result<Vec<String>> {
        let _route = crate::sync::proxy::scope(&a.id);
        // Encrypted with Bcc through Proton's API: one message goes to
        // everyone, so it can't be kept from naming the Bcc recipients' keys
        // (RFC 5322 §3.6.3), and Proton rebuilds each submission from its
        // Cc header and files each in Sent, so it can't be sent a copy per
        // recipient either. Refused before anything is sent or filed. A
        // JMAP server is sent a copy per Bcc recipient (`send_jmap_bcc_apart`);
        // a sending address with its own server sends by SMTP, which does
        // the same.
        let own_smtp = d.send_as.trim().is_empty()
            && a.identity(&d.identity).is_some_and(|i| i.smtp.is_some());
        if (a.provider == Provider::Proton
            || a.tuta()
            || a.native_api()
            || a.ews()
            || a.zero_access())
            && !own_smtp
            && d.encrypt
            && !crate::sync::smtp::recipients(&d.bcc)?.is_empty()
        {
            return Err(crate::sync::smtp::EncryptedBccUnsupported {
                service: if a.provider == Provider::Proton {
                    "Proton".into()
                } else {
                    a.service_label().into()
                },
            }
            .into());
        }
        // Sending as an alias asks its service for the routed addresses
        // first, outside the account's lock, once it knows the alias is
        // still there.
        // An account kept to its aliases may still send as its own other
        // addresses: they don't show the mailbox's address either.
        if d.send_as.trim().is_empty() && d.identity.is_empty() {
            let forwarding = crate::manage::forwarding::load(&self.store);
            let accounts = self.store.accounts()?;
            ensure!(
                !crate::manage::forwarding::requires_alias(&forwarding, &accounts, &a.id),
                t!(
                    "manage-backend-sends-only-as-its-aliases-settings",
                    email = a.email
                )
            );
        }
        crate::manage::forwarding::verify_alias(self, d)?;
        let mut routed = crate::manage::forwarding::route(self, d)?;
        // RFC 7293: since when each recipient's address is known to be
        // theirs (kept as mail arrives, so cheap to ask), for an outgoing
        // server that checks; only one that says RRVS is told.
        routed.valid_since = self.recipients_known_since(a, &routed);
        let d = &routed;
        // Encrypting: look up keys not yet known for its recipients first,
        // and note those whose key nobody checked.
        let mut unchecked = Vec::new();
        if d.encrypt && !d.smime {
            let mut to = Vec::new();
            for list in [&d.to, &d.cc, &d.bcc] {
                to.extend(
                    crate::sync::smtp::recipients(list)?
                        .into_iter()
                        .map(|(_, email)| email),
                );
            }
            self.find_keys(&to);
            unchecked = self.keyring().unverified(&to);
        }
        // Requiring encryption all the way: say which recipients' domains
        // publish nothing (MTA-STS or DANE) a server could insist on it by,
        // since mail to them will bounce. Looked up before the account is
        // locked: it can take a few seconds.
        // (Tests stay off the network.)
        let unprotected = if a.require_tls && !cfg!(test) {
            crate::sync::mta_sts::unprotected(&crate::sync::mta_sts::domains(&[
                &d.to, &d.cc, &d.bcc,
            ]))
        } else {
            Vec::new()
        };
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        use crate::sync::smtp::Endpoint;
        // A sending address with its own outgoing server goes through it,
        // signed in with its own password; anything else through the
        // account's server.
        let identity = (d.send_as.trim().is_empty() && !d.identity.is_empty())
            .then(|| a.identity(&d.identity))
            .flatten();
        let own_server =
            identity.and_then(|i| Endpoint::of_identity(i).map(|e| (i, e.routed(&a.id))));
        let (endpoint, secret) = match &own_server {
            Some((i, endpoint)) => (endpoint.clone(), self.identity_secret(i)?.password),
            None => {
                let s = self.credentials(a)?;
                (
                    Endpoint::of(a),
                    if a.oauth { s.access_token } else { s.password },
                )
            }
        };
        // Set where the message went to Sent before it was sent (BURL).
        let mut filed_already = false;
        // Sent as inline PGP, being too large for PGP/MIME (Microsoft).
        let mut sent_inline = false;
        // Where a shared mailbox's copy went, when not where asked.
        let mut copy_notes: Vec<String> = Vec::new();
        let delivered = if a.api_sending() && own_server.is_none() {
            // Through Proton's API: it encrypts for the recipients it can,
            // signs, and files the message in Sent itself. A JMAP server
            // submits it and files it in Sent.
            if a.provider == Provider::Jmap
                && d.encrypt
                && !crate::sync::smtp::recipients(&d.bcc)?.is_empty()
            {
                let options = crate::sync::jmap::SendOptions {
                    require_tls: a.require_tls,
                    receipts: d.asks_delivery_receipt(a).then(|| d.id.clone()),
                    hold_until,
                    deliver_by: crate::sync::smtp::DeliverBy::of(a),
                    ..Self::jmap_envelope_options(a, d)
                };
                if let Some(at) = hold_until {
                    let ahead = (at - chrono::Utc::now().timestamp()).max(0) as u64;
                    let can = self.with_jmap(a, |s| Ok(s.max_delayed_send() >= ahead))?;
                    if !can {
                        return Err(crate::sync::smtp::NoServerHold.into());
                    }
                }
                let (raw, receipts, tracking) = self.send_jmap_bcc_apart(a, d, &options)?;
                filed_already = true;
                crate::sync::smtp::Delivered {
                    raw,
                    receipts_unsupported: d.asks_delivery_receipt(a) && !receipts,
                    tracking,
                    etrn: false,
                    atrn: false,
                }
            } else {
                let message = crate::sync::smtp::build(a, d, false)?;
                let (ring, certs) = (self.keyring(), self.certificates());
                let keys = crate::sync::smtp::Keys {
                    ring: &ring,
                    certs: &certs,
                };
                let mut raw = crate::sync::smtp::protected(&message, d, &keys)?;
                // Too large for Microsoft to take whole, and signed or
                // encrypted: as inline PGP, whose files are each protected on
                // their own, it can go in pieces. Plain text with OpenPGP only.
                if a.graph()
                    && crate::sync::graph::Session::too_large_to_send(&raw)
                    && !d.pgp_inline
                    && !d.formatted
                    && !d.verbatim
                    && !(d.smime || !ring.has_own())
                {
                    // The whole-message form goes before the inline one is made.
                    drop(std::mem::take(&mut raw));
                    raw = crate::sync::smtp::protected(
                        &message,
                        &Draft {
                            pgp_inline: true,
                            ..d.clone()
                        },
                        &keys,
                    )?;
                    sent_inline = true;
                }
                let envelope = message.envelope();
                let from = envelope
                    .from()
                    .map(|f| f.to_string())
                    .with_context(|| t!("manage-backend-the-message-has-no-sender"))?;
                let to: Vec<String> = envelope.to().iter().map(|t| t.to_string()).collect();
                let mut jmap_tracking = Vec::new();
                let receipts = if a.provider == Provider::Jmap {
                    // Encryption all the way and delivery reports, as SMTP
                    // asks for them, where the JMAP server can.
                    let options = crate::sync::jmap::SendOptions {
                        require_tls: a.require_tls,
                        receipts: d.asks_delivery_receipt(a).then(|| d.id.clone()),
                        hold_until,
                        deliver_by: crate::sync::smtp::DeliverBy::of(a),
                        from_parts: true,
                        ..Self::jmap_envelope_options(a, d)
                    };
                    if let Some(at) = hold_until {
                        let ahead = (at - chrono::Utc::now().timestamp()).max(0) as u64;
                        let can = self.with_jmap(a, |s| Ok(s.max_delayed_send() >= ahead))?;
                        if !can {
                            return Err(crate::sync::smtp::NoServerHold.into());
                        }
                    }
                    let submitted = self.send_jmap(a, &from, &to, &raw, &options)?;
                    // Kept by Message-ID, so a sent message can show what became
                    // of it (each recipient's delivery, as the server knows it).
                    self.note_submission(a, &message_id_of(&raw), &submitted.id);
                    jmap_tracking.extend(submitted.tracking);
                    submitted.receipts
                } else if a.gmail_api() {
                    self.send_gmail(a, d, &raw)?;
                    false
                } else if a.graph() {
                    copy_notes.extend(self.send_graph(a, d, &raw, hold_until)?);
                    false
                } else if a.ews() {
                    copy_notes.extend(self.send_ews(a, d, &raw, hold_until)?);
                    false
                } else if a.zero_access() {
                    self.send_za(a, &from, &to, &raw, hold_until)?;
                    false
                } else if a.tuta() {
                    let how = tuta_send::send_how(d, hold_until, a.tuta_contact_passwords);
                    self.send_tuta_with(a, &from, &to, &raw, &how, &d.id)?;
                    false
                } else {
                    let options = proton_extras::send_options(d, hold_until)?;
                    self.send_proton_with(a, &from, &to, &raw, &options, &d.id)?;
                    false
                };
                crate::sync::smtp::Delivered {
                    raw,
                    receipts_unsupported: d.asks_delivery_receipt(a) && !receipts,
                    tracking: jmap_tracking,
                    etrn: false,
                    atrn: false,
                }
            }
        } else {
            let tls = self.tls_connector()?;
            let (ring, certs) = (self.keyring(), self.certificates());
            let keys = crate::sync::smtp::Keys {
                ring: &ring,
                certs: &certs,
            };
            match self.send_by_reference(a, d, &endpoint, &secret, &tls, hold_until, &keys) {
                // RFC 4468 §3: the server wouldn't fetch it, and nobody was
                // sent it (the copy in Sent is gone again): send it as itself.
                Some(Err(e)) if e.downcast_ref::<crate::sync::smtp::BurlRefused>().is_some() => {
                    crate::sync::smtp::deliver(a, d, &endpoint, &secret, &tls, hold_until, &keys)?
                }
                Some(delivered) => {
                    filed_already = true;
                    delivered?
                }
                None => {
                    crate::sync::smtp::deliver(a, d, &endpoint, &secret, &tls, hold_until, &keys)?
                }
            }
        };
        // RFC 1985, RFC 2645: what the server offers for relayed mail,
        // for Settings.
        self.note_relay_offer(a, delivered.etrn, delivered.atrn);
        // RFC 3885: the tracking secret, for a later tracking query (MTQP).
        if !delivered.tracking.is_empty() {
            self.note_tracking(a, &message_id_of(&delivered.raw), &delivered.tracking);
        }
        let sent_raw = delivered.raw;
        let mut notes = copy_notes;
        if !unchecked.is_empty() {
            notes.push(t!(
                "manage-backend-it-was-encrypted-to-keys-found",
                count = unchecked.len(),
                addresses = unchecked.join(", ")
            ));
        }
        if !unprotected.is_empty() {
            notes.push(t!(
                "manage-backend-it-may-bounce-at",
                count = unprotected.len(),
                domains = unprotected.join(", ")
            ));
        }
        if sent_inline {
            notes.push(t!("manage-backend-it-went-as-inline-pgp").to_owned());
        }
        if delivered.receipts_unsupported {
            notes.push(t!(
                "manage-backend-cant-request-delivery-receipts",
                host = a.smtp_host
            ));
        }
        // Gmail and Outlook save what goes through their own servers
        // themselves. Custom IMAP servers do not, nor does anyone save what
        // a sending address sent through another server.
        // Proton files what it sends itself; a copy of what went through
        // another server is added to its Sent, as Bridge does for a mail
        // app's copy.
        let proton_copy = a.provider == Provider::Proton && own_server.is_some();
        let jmap_copy = a.provider == Provider::Jmap && own_server.is_some();
        let tuta_copy = a.tuta() && own_server.is_some();
        let gmail_copy = a.gmail_api() && own_server.is_some();
        let graph_copy = a.graph() && own_server.is_some();
        let ews_copy = a.ews() && !a.activesync() && own_server.is_some();
        // ActiveSync can't add a message to a folder.
        if a.activesync() && own_server.is_some() && !filed_already {
            notes.push(t!(
                "manage-backend-a-copy-wasnt-saved-in-sent",
                error = t!("manage-activesync-not-offered")
            ));
        }
        // Pinal Mail can't file what it sends for a zero-access account
        // (it can't seal a readable copy): Picacho seals and files it.
        let za_copy = a.zero_access();
        if !filed_already
            && ((a.provider == Provider::Imap && !a.zero_access())
                || (a.imap() && own_server.is_some())
                || za_copy
                || proton_copy
                || tuta_copy
                || jmap_copy
                || gmail_copy
                || graph_copy
                || ews_copy)
        {
            // Borrowed: a copy was a whole second message (attachments
            // and all) held while the copy was filed.
            let raw = sent_raw.as_slice();
            let saved = if za_copy {
                self.file_sent_copy_za(a, raw)
            } else if proton_copy {
                self.file_sent_copy_proton(a, raw)
            } else if tuta_copy {
                self.file_sent_copy_tuta(a, raw)
            } else if jmap_copy {
                self.file_sent_copy_jmap(a, raw)
            } else if gmail_copy {
                self.file_sent_copy_gmail(a, raw)
            } else if graph_copy {
                self.file_sent_copy_graph(a, raw)
            } else if ews_copy {
                self.file_sent_copy_ews(a, raw)
            } else {
                self.with_imap(a, |c| self.file_sent_copy(c, a, raw))
            };
            match saved {
                Ok(()) => {}
                // It will never fit: nothing to try again.
                Err(e) if e.is::<TooLargeForSent>() => {
                    notes.push(t!(
                        "manage-backend-a-copy-wasnt-saved-in-sent",
                        error = format!("{:#}", e)
                    ));
                }
                Err(e) => match self.queue_sent_copy(&a.id, raw) {
                    Ok(()) => notes.push(t!(
                        "manage-backend-a-copy-couldnt-be-saved-in",
                        error = format!("{:#}", e)
                    )),
                    Err(_) => notes.push(t!(
                        "manage-backend-a-copy-wasnt-saved-in-sent",
                        error = format!("{:#}", e)
                    )),
                },
            }
        }
        // SMTP acceptance is the delivery boundary. Do not report a send failure
        // after this point, which could encourage a duplicate transmission.
        // Sent with "Remind me if no reply": waited on from now (or from
        // when the server sends it), by its Message-ID.
        if let Some(wait) = d.follow_up.filter(|w| *w > 0) {
            let message_id = message_id_of(&sent_raw);
            if !message_id.is_empty() {
                let sent = hold_until.unwrap_or_else(|| chrono::Utc::now().timestamp());
                let waited = self.note_follow_up(
                    &a.id,
                    FollowUp {
                        message_id,
                        subject: d.subject.clone(),
                        to: d.to.clone(),
                        sent,
                        due: sent + wait,
                        reminded: false,
                        changed: 0,
                    },
                );
                if let Err(e) = waited {
                    notes.push(t!("manage-follow-up-not-noted", error = format!("{:#}", e)));
                }
            }
        }
        if a.provider == Provider::Pop3 {
            let id = format!("{}:sent:{}", a.id, d.id);
            if let Ok(mut sent) = parse_message(&sent_raw, a, &id, Folder::Sent, "Sent", 0) {
                sent.unread = false;
                let _ = self.store.save_messages(&[sent]);
                let _ = self.store.save_raw(&id, &sent_raw);
            }
        }
        let _ = self.discard_draft(&d.id);
        drop(_operation);
        // The message it answers or forwards says so, here and in other
        // mail apps (\\Answered, $Forwarded); offline, that waits.
        self.mark_original(a, d);
        // Rules applied after sending; what they couldn't do is a note.
        notes.extend(crate::manage::rule_effects::after_sending(
            self, a, d, &sent_raw,
        ));
        Ok(notes)
    }
    /// Saves a sent message in the account's Sent folder, unless a copy
    /// with its Message-ID is already there (an earlier try may have
    /// succeeded without its reply arriving).
    fn file_sent_copy(&self, c: &mut Connection, a: &Account, raw: &[u8]) -> Result<()> {
        let sent = c.standard_folder(a.provider, Folder::Sent)?;
        if let Some(limit) = c.append_limit(&sent)?
            && raw.len() as u64 > limit
        {
            return Err(TooLargeForSent(limit).into());
        }
        let id = message_id_of(raw);
        if !id.is_empty() {
            c.select(&sent)?;
            let found = match c.uid_search(&format!("HEADER Message-ID {}", quote(&id)?)) {
                Ok(found) => found,
                // A server that can't search headers: file it anyway.
                Err(ImapError::No(_) | ImapError::Bad(_)) => Default::default(),
                Err(e) => return Err(e.into()),
            };
            if !found.is_empty() {
                return Ok(());
            }
        }
        let wire = c.wire(&sent);
        let heard = c.append_heard(&wire, raw, &[imap_types::flag::Flag::Seen])?;
        // Where it went (UIDPLUS's APPENDUID): Sent shows it at once.
        if let Some((validity, uid)) = crate::sync::transport::append_uid(&heard) {
            let id = format!("{}:{sent}:{validity}:{uid}", a.id);
            if let Ok(mut m) = parse_message(raw, a, &id, Folder::Sent, &sent, uid) {
                m.unread = false;
                self.store.save_messages(&[m])?;
            }
        }
        Ok(())
    }
    /// Sends through the account's own IMAP server's copy (BURL, RFC 4468),
    /// for messages whose attachments add up to `BURL_FROM` or more:
    /// the message is filed in Sent first, and the outgoing server fetches
    /// it from there with an URL the IMAP server authorized (URLAUTH), so a
    /// large message crosses the network once rather than twice. For an
    /// IMAP account sending through its own outgoing server, when both
    /// servers can. `None` where they can't (nothing was done: send as
    /// usual). If the send fails the copy in Sent is removed again.
    #[allow(clippy::too_many_arguments)]
    fn send_by_reference(
        &self,
        a: &Account,
        d: &Draft,
        endpoint: &crate::sync::smtp::Endpoint,
        secret: &str,
        tls: &native_tls::TlsConnector,
        hold_until: Option<i64>,
        keys: &crate::sync::smtp::Keys,
    ) -> Option<Result<crate::sync::smtp::Delivered>> {
        // Only where it saves something: a message with attachments.
        let large = d
            .attachments
            .iter()
            .filter_map(|p| crate::manage::sealed_files::len(p).ok())
            .sum::<u64>()
            >= BURL_FROM;
        if a.provider != Provider::Imap || endpoint.host != a.smtp_host || !large {
            return None;
        }
        if !burl_allowed(d) {
            return None;
        }
        let ready = self.with_imap(a, |c| {
            let ext = c.extensions()?;
            Ok(ext.urlauth && ext.uidplus)
        });
        if !matches!(ready, Ok(true)) {
            return None;
        }
        if !crate::sync::smtp::takes_burl(endpoint, secret, tls).unwrap_or(false) {
            return None;
        }
        let built = crate::sync::smtp::build(a, d, false)
            .and_then(|message| crate::sync::smtp::protected_alone(message, d, keys));
        let (raw, envelope) = match built {
            Ok(b) => b,
            Err(e) => return Some(Err(e)),
        };
        // A forward with the original attached whole, the original on this
        // server: the server puts it in itself (CATENATE), so it isn't sent
        // up again. Only where the attachment is the original as it is.
        let original = self.catenated_original(a, d, &raw);
        // Filed and authorized; nothing has been sent yet.
        let filed = self.with_imap(a, |c| {
            let sent = c.standard_folder(a.provider, Folder::Sent)?;
            if let Some(limit) = c.append_limit(&sent)?
                && raw.len() as u64 > limit
            {
                bail!(TooLargeForSent(limit));
            }
            let wire = c.wire(&sent);
            let flags = [imap_types::flag::Flag::Seen];
            let catenated = match &original {
                Some((m, at)) => c
                    .catenate(
                        &wire,
                        &flags,
                        &raw[..*at],
                        (&c.wire(&m.remote_folder), validity_of(m), m.uid),
                        &raw[at + original_len(m, self)..],
                    )
                    .unwrap_or(None),
                None => None,
            };
            let heard = match catenated {
                Some(heard) => heard,
                None => c.append_heard(&wire, &raw, &flags)?,
            };
            let (validity, uid) = crate::sync::transport::append_uid(&heard)
                .with_context(|| t!("manage-backend-the-server-didnt-say-where-it"))?;
            let url = c.submit_url(
                &a.incoming_host,
                a.incoming_port,
                a.login(),
                &wire,
                validity,
                uid,
            );
            Ok((sent, validity, uid, url))
        });
        let Ok((sent, validity, uid, url)) = filed else {
            return None;
        };
        let remove = || {
            let _ = self.with_imap(a, |c| {
                c.select(&sent)?;
                c.erase(&[uid])
            });
        };
        let Ok(url) = url else {
            remove();
            return None;
        };
        // Given the bytes, not a copy: they come back with what was
        // delivered, for the copy in Sent.
        let delivered = crate::sync::smtp::deliver_bytes(
            a,
            d,
            &envelope,
            raw,
            endpoint,
            secret,
            tls,
            hold_until,
            Some(crate::sync::smtp::Burl { url: &url }),
        );
        match &delivered {
            Ok(delivered) => {
                let id = format!("{}:{sent}:{validity}:{uid}", a.id);
                if let Ok(mut m) = parse_message(&delivered.raw, a, &id, Folder::Sent, &sent, uid) {
                    m.unread = false;
                    let _ = self.store.save_messages(&[m]);
                }
            }
            // Not sent: it isn't in Sent either.
            Err(_) => remove(),
        }
        Some(delivered)
    }
    /// For a forward with its original attached whole (`d.forwarding`, an
    /// `.eml` whose bytes are the original's as kept here): the original,
    /// on this account's server, and where its bytes start in `raw`.
    fn catenated_original(&self, a: &Account, d: &Draft, raw: &[u8]) -> Option<(Mail, usize)> {
        if !d.forwarding || d.original.is_empty() || d.encrypt || d.sign {
            return None;
        }
        let m = self.store.message(&d.original).ok()??;
        if m.account != a.id || m.uid == 0 || validity_of(&m) == 0 {
            return None;
        }
        let source = self.store.raw(&m.id).ok()??;
        // The draft attaches exactly that source; only a file of its size
        // is read to compare.
        let attached = d.attachments.iter().any(|p| {
            p.extension().is_some_and(|e| e.eq_ignore_ascii_case("eml"))
                && crate::manage::sealed_files::len(p).is_ok_and(|n| n == source.len() as u64)
                && crate::manage::sealed_files::read(p).is_ok_and(|bytes| bytes == source)
        });
        if !attached || source.len() < 64 {
            return None;
        }
        // A substring search, not a comparison at every offset (slow on
        // repetitive mail).
        let at = memchr::memmem::find(raw, &source)?;
        Some((m, at))
    }
    /// Where copies for Sent that couldn't be saved yet wait, per account.
    fn sent_queue(&self, account: &str) -> std::path::PathBuf {
        self.file_queue("sent-copies", account)
    }
    /// Where mail taken from the account's relay (ODMR) that couldn't be
    /// put in its inbox yet waits: the relay no longer has it.
    pub(super) fn relayed_queue(&self, account: &str) -> std::path::PathBuf {
        self.file_queue(RELAYED_QUEUE, account)
    }
    /// The account's directory in a queue of messages kept as files.
    fn file_queue(&self, queue: &str, account: &str) -> std::path::PathBuf {
        let safe: String = account
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.store.path.join(queue).join(safe)
    }
    pub(super) fn queue_sent_copy(&self, account: &str, raw: &[u8]) -> Result<()> {
        write_queued(&self.sent_queue(account), raw)
    }
    /// Files left behind by work that was interrupted: downloads not
    /// resumed in a week, and copies for Sent whose writing a crash cut
    /// short. Run when the app starts, off the interface's thread.
    pub fn tidy_files(&self) {
        self.remove_stale_partials();
        self.tidy_opened_attachments();
        for kind in ["sent-copies", RELAYED_QUEUE] {
            let Ok(queues) = std::fs::read_dir(self.store.path.join(kind)) else {
                continue;
            };
            for queue in queues.flatten() {
                large::remove_older_than(
                    &queue.path(),
                    std::time::Duration::from_secs(86_400),
                    |p| p.extension().is_some_and(|x| x == "partial"),
                );
            }
        }
    }
    /// How many copies for Sent are waiting to be saved for an account.
    #[cfg(test)]
    pub fn queued_sent_copies(&self, account: &str) -> usize {
        std::fs::read_dir(self.sent_queue(account))
            .map(|d| {
                d.flatten()
                    .filter(|e| e.path().extension().is_some_and(|x| x == "eml"))
                    .count()
            })
            .unwrap_or(0)
    }
    /// Saves the copies for Sent that are waiting, oldest first, stopping
    /// at the first that fails. Copies that never fit, or that have waited
    /// two weeks, are let go. Returns how many were saved.
    fn file_queued_sent_copies(&self, c: &mut Connection, a: &Account) -> Result<usize> {
        let Ok(entries) = std::fs::read_dir(self.sent_queue(&a.id)) else {
            return Ok(0);
        };
        let mut files: Vec<std::path::PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "eml"))
            .collect();
        files.sort();
        let mut filed = 0;
        for path in files {
            let stale = std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > std::time::Duration::from_secs(14 * 86_400));
            let raw = std::fs::read(&path)?;
            match self.file_sent_copy(c, a, &raw) {
                Ok(()) => {
                    let _ = std::fs::remove_file(&path);
                    filed += 1;
                }
                Err(e) if e.is::<TooLargeForSent>() || stale => {
                    let _ = std::fs::remove_file(&path);
                }
                Err(e) => return Err(e),
            }
        }
        Ok(filed)
    }
    /// Deletes a draft here, and its copy on the server at the next draft
    /// sync (it may have been uploaded since a composer last saved it).
    pub fn discard_draft(&self, id: &str) -> Result<()> {
        // Taken in one step: a sync uploading it now either sees it gone
        // (and removes its new copy, `finish_draft_upload`) or its new copy
        // is the one queued here.
        if let Some(d) = self.store.take_draft(id)? {
            if let Some(remote) = d.remote {
                self.queue_draft_removal(&d.account, remote)?;
            }
            // Files taken from a server draft were kept for it alone.
            let _ = std::fs::remove_dir_all(self.draft_files(id));
        }
        Ok(())
    }
    /// Changes draft `id` as `change` does and saves it, if it is still
    /// here (not discarded meanwhile): the next draft sync uploads it in
    /// place of its earlier copy. `None` when there is no such draft.
    /// Nothing is sent: what would schedule or send it is never touched.
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub fn rewrite_draft(
        &self,
        id: &str,
        change: impl FnOnce(&mut Draft),
    ) -> Result<Option<Draft>> {
        let Some(mut d) = self.store.draft(id)? else {
            return Ok(None);
        };
        let (send_at, outbox) = (d.send_at, d.outbox.clone());
        change(&mut d);
        d.send_at = send_at;
        d.outbox = outbox;
        Ok(self.store.update_draft(&d)?.then_some(d))
    }
    /// Notes a draft's server copy to be removed at the next draft sync.
    pub(super) fn queue_draft_removal(&self, account: &str, remote: RemoteDraft) -> Result<()> {
        let _guard = DRAFT_REMOVALS.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = self.draft_removals(account);
        if !pending.contains(&remote) {
            pending.push(remote);
        }
        self.save_draft_removals(account, &pending)
    }
    /// Forgets the removals `done`, keeping any queued since they were read.
    pub(super) fn clear_draft_removals(&self, account: &str, done: &[RemoteDraft]) -> Result<()> {
        if done.is_empty() {
            return Ok(());
        }
        let _guard = DRAFT_REMOVALS.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = self.draft_removals(account);
        pending.retain(|r| !done.contains(r));
        self.save_draft_removals(account, &pending)
    }
    /// Records a draft's new server copy after an upload. Returns false when
    /// the draft was discarded meanwhile: the caller removes that copy (or,
    /// failing that, queues it), so it doesn't come back as a draft.
    /// A composer may have saved a newer version meanwhile; it keeps its
    /// words, and uploads again next time.
    pub(super) fn finish_draft_upload(
        &self,
        d: &Draft,
        remote: RemoteDraft,
        fingerprint: String,
    ) -> Result<bool> {
        let Some(mut current) = self.store.draft(&d.id)? else {
            return Ok(false);
        };
        current.remote = Some(remote);
        current.uploaded = fingerprint;
        self.store.update_draft(&current)
    }
    /// The copy of a draft kept in the server's Drafts folder. A draft to
    /// be encrypted with OpenPGP is encrypted to your own key first, so the
    /// server never has it readable; other devices with your key open it.
    /// One to be encrypted with S/MIME, or without a key of yours to seal
    /// it with, isn't uploaded (`None`): it stays on this device.
    pub(super) fn draft_upload(&self, a: &Account, d: &Draft) -> Result<Option<Vec<u8>>> {
        // A recipient rule requiring encryption: sealed (or kept here) as
        // a draft to be encrypted is, even before the composer turned
        // encryption on (one written before the rule).
        let required = if d.encrypt {
            None
        } else {
            self.rules_require_encryption(a, d)
        };
        let sealed;
        let d = match required {
            None if !d.encrypt => {
                return Ok(Some(crate::sync::smtp::build(a, d, true)?.formatted()?));
            }
            None => d,
            Some(method) => {
                sealed = Draft {
                    encrypt: true,
                    smime: match method {
                        crate::manage::compose_rules::Method::Smime => true,
                        crate::manage::compose_rules::Method::OpenPgp => false,
                        _ => d.smime,
                    },
                    ..d.clone()
                };
                &sealed
            }
        };
        // Whether it can be sealed is known before the message (with every
        // attachment read from disk) is built, once.
        let Some((me, smime)) = self.draft_seal(a, d)? else {
            return Ok(None);
        };
        let raw = crate::sync::smtp::build(a, d, true)?.formatted()?;
        if smime {
            // Sealed to your own certificate, as S/MIME drafts are.
            let certs = self.certificates();
            return Ok(Some(crate::manage::smime::protect_with(
                &certs,
                &raw,
                &me,
                &[],
                false,
                true,
            )?));
        }
        let ring = self.keyring();
        let how = crate::manage::openpgp::Protect {
            sign: false,
            encrypt: true,
            subject: d.encrypt_subject,
            ..Default::default()
        };
        Ok(Some(crate::manage::openpgp::protect(
            &raw,
            &me,
            &[],
            how,
            &ring,
        )?))
    }
    /// For a draft to be encrypted: the address it is sealed to and whether
    /// with S/MIME, or `None` when this device has no key of yours for it.
    /// The sender comes from the message without its attachments, which
    /// aren't read for it.
    pub(super) fn draft_seal(&self, a: &Account, d: &Draft) -> Result<Option<(String, bool)>> {
        let bare = Draft {
            attachments: Vec::new(),
            ..d.clone()
        };
        let me = crate::sync::smtp::build(a, &bare, true)?
            .envelope()
            .from()
            .map(|f| f.to_string())
            .unwrap_or_default();
        let ring = self.keyring();
        if d.smime || !ring.has_own() {
            return Ok(self.certificates().has_own(&me).then_some((me, true)));
        }
        Ok(ring.own_public(&me).is_some().then_some((me, false)))
    }
    /// After a draft to be encrypted couldn't be sealed: its earlier copy on
    /// the server (perhaps readable) is no longer it, so the draft stays on
    /// this device alone. The caller removes that copy first.
    pub(super) fn keep_draft_here(&self, d: &Draft) -> Result<()> {
        if let Some(mut current) = self.store.draft(&d.id)? {
            current.remote = None;
            current.uploaded.clear();
            self.store.update_draft(&current)?;
        }
        Ok(())
    }
    /// An id for a draft found on the server: the one its header names,
    /// unless that is taken by a draft here (perhaps another account's; a
    /// server chooses the header), or not usable.
    pub(super) fn draft_id_for(&self, named: Option<&str>) -> Result<String> {
        if let Some(id) = named
            && !id.is_empty()
            && id.len() <= 200
            && self.store.draft(id)?.is_none()
        {
            return Ok(id.to_owned());
        }
        Ok(uuid::Uuid::new_v4().to_string())
    }
    /// A file the Android picker copied into the app's cache (`picked/<one
    /// pick>/<name>`), or one macOS's Share extension handed over
    /// (`shared/<one file>/<name>` in Picacho's cache: `shares`), both pruned
    /// after a week, moved among draft `id`'s own files, which last as long
    /// as the draft. Other paths are left as they are: on a computer, a file
    /// attached from anywhere else stays where it is.
    #[cfg_attr(not(any(target_os = "android", target_os = "macos")), allow(dead_code))]
    pub fn adopt_picked(&self, id: &str, path: std::path::PathBuf) -> std::path::PathBuf {
        let picked = path.parent().and_then(|p| p.parent()).is_some_and(|p| {
            #[cfg(target_os = "macos")]
            {
                crate::manage::shares::holds(&self.store.path, p)
            }
            #[cfg(not(target_os = "macos"))]
            {
                p.file_name().is_some_and(|n| n == "picked")
            }
        });
        let Some(name) = path.file_name().filter(|_| picked && path.is_file()) else {
            return path;
        };
        let dir = self.draft_files(id);
        if std::fs::create_dir_all(&dir).is_err() {
            return path;
        }
        let mut used: HashSet<String> = std::fs::read_dir(&dir)
            .map(|e| {
                e.flatten()
                    .map(|e| e.file_name().to_string_lossy().to_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        let target = dir.join(distinct_name(&name.to_string_lossy(), &mut used));
        let moved =
            std::fs::rename(&path, &target).or_else(|_| std::fs::copy(&path, &target).map(|_| ()));
        match moved {
            Ok(()) => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::remove_dir_all(parent);
                }
                target
            }
            Err(_) => path,
        }
    }
    /// Saves bytes pasted into draft `id` (a copied picture) among its own
    /// files, under `name` (made distinct), returning the file.
    pub fn save_pasted(&self, id: &str, name: &str, bytes: &[u8]) -> Result<std::path::PathBuf> {
        let dir = self.draft_files(id);
        std::fs::create_dir_all(&dir)?;
        let mut used: HashSet<String> = std::fs::read_dir(&dir)
            .map(|e| {
                e.flatten()
                    .map(|e| e.file_name().to_string_lossy().to_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        // The name comes from what was pasted (a web page's `data:` URL
        // among them): never a path out of the draft's folder.
        let name = opened::safe_file_name(name);
        let target = dir.join(distinct_name(&name, &mut used));
        crate::manage::sealed_files::write(&target, bytes)?;
        Ok(target)
    }
    /// Puts `bytes` (a picture marked up) in place of the draft's file
    /// `old`, named `name`: over it where it's the draft's own and keeps
    /// its name, else as a new file of the draft's (the old one removed
    /// if it was the draft's; a file of yours elsewhere is never
    /// touched). Returns the file.
    pub fn replace_draft_file(
        &self,
        id: &str,
        old: &std::path::Path,
        name: &str,
        bytes: &[u8],
    ) -> Result<std::path::PathBuf> {
        let dir = self.draft_files(id);
        std::fs::create_dir_all(&dir)?;
        let name = opened::safe_file_name(name);
        let owned = old.parent() == Some(dir.as_path());
        if owned && old.file_name().is_some_and(|n| n.to_string_lossy() == name) {
            // Written beside it, then over it in one step.
            let temporary = dir.join(format!(".{}.part", uuid::Uuid::new_v4().simple()));
            let written = crate::manage::sealed_files::write(&temporary, bytes)
                .and_then(|()| Ok(std::fs::rename(&temporary, old)?));
            if written.is_err() {
                let _ = std::fs::remove_file(&temporary);
            }
            written?;
            return Ok(old.to_path_buf());
        }
        let target = self.save_pasted(id, &name, bytes)?;
        if owned {
            let _ = std::fs::remove_file(old);
        }
        Ok(target)
    }
    fn draft_removals(&self, account: &str) -> Vec<RemoteDraft> {
        self.store
            .preference(&format!("draft_removals:{account}"))
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save_draft_removals(&self, account: &str, pending: &[RemoteDraft]) -> Result<()> {
        self.store.set_preference(
            &format!("draft_removals:{account}"),
            &serde_json::to_string(pending)?,
        )
    }
    /// Where the attachments of a draft found on the server are kept.
    fn draft_files(&self, id: &str) -> std::path::PathBuf {
        self.store.path.join("draft-files").join(draft_folder(id))
    }
    /// Keeps the account's drafts and its server's Drafts folder in step:
    /// drafts written here are uploaded (replacing their earlier copy),
    /// drafts written elsewhere appear here, and drafts sent or deleted on
    /// either side go from the other. A draft changed here since its last
    /// upload is never thrown away. Returns how many drafts changed here.
    pub fn sync_drafts(&self, a: &Account) -> Result<usize> {
        let _route = crate::sync::proxy::scope(&a.id);
        if a.provider == Provider::Pop3 {
            return Ok(0);
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        // Recorded for Settings → Developer → Sync Diagnostics, timed once
        // the account's other work let it start.
        crate::manage::diagnostics::refresh(&self.store);
        let started = chrono::Utc::now().timestamp();
        let clock = std::time::Instant::now();
        let result = self.sync_drafts_locked(a);
        crate::manage::diagnostics::record(
            &self.store,
            &a.id,
            crate::manage::diagnostics::Run {
                kind: "drafts",
                protocol: crate::manage::diagnostics::incoming_protocol(a).label(),
                scope: "drafts",
                started,
                took: clock.elapsed(),
                retried: false,
            },
            result.as_ref().map(|n| Some(*n as u64)),
        );
        result
    }
    /// `sync_drafts`, with the account's lock held.
    fn sync_drafts_locked(&self, a: &Account) -> Result<usize> {
        if a.provider == Provider::Proton {
            return self.sync_drafts_proton(a);
        }
        if a.tuta() {
            return self.sync_drafts_tuta(a);
        }
        if a.zero_access() {
            return self.sync_drafts_za(a);
        }
        if a.provider == Provider::Jmap {
            return self.sync_drafts_jmap(a);
        }
        if a.gmail_api() {
            return self.sync_drafts_gmail(a);
        }
        if a.graph() {
            return self.sync_drafts_graph(a);
        }
        if a.ews() {
            return self.sync_drafts_ews(a);
        }
        self.with_imap(a, |c| {
            // Copies for Sent that couldn't be saved when sent go first; a
            // failure leaves them for the next check without holding up drafts.
            let _ = self.file_queued_sent_copies(c, a);
            let Ok(mailbox) = resolve_in(c.names(false)?, a.provider, Folder::Drafts) else {
                // No Drafts folder on the server: drafts stay here.
                return Ok(0);
            };
            let selected = c.select(&mailbox)?;
            let here = |r: &RemoteDraft| r.mailbox == mailbox && r.validity == selected.validity;
            // Drafts sent or deleted here: their server copies go.
            let pending = self.draft_removals(&a.id);
            let gone: Vec<u32> = pending.iter().filter(|r| here(r)).map(|r| r.uid).collect();
            c.erase(&gone)?;
            self.clear_draft_removals(&a.id, &pending)?;
            // What the server has, and which of Picacho's drafts each is.
            let mut on_server: Vec<u32> = c.uid_search("ALL")?.into_iter().collect();
            on_server.sort_unstable();
            let present: HashSet<u32> = on_server.iter().copied().collect();
            let mut tagged: HashMap<u32, String> = HashMap::new();
            let mut sizes: HashMap<u32, u32> = HashMap::new();
            if !on_server.is_empty() {
                let items = format!(
                    "(UID RFC822.SIZE BODY.PEEK[HEADER.FIELDS ({})])",
                    crate::sync::smtp::DRAFT_HEADER
                );
                // Every draft there may be more than one command names
                // (MESSAGELIMIT): taken up where the server stops.
                for row in c.fetch_rows(&uid_ranges(&on_server), &items)? {
                    if let Some(size) = row.size {
                        sizes.insert(row.uid, size);
                    }
                    let id = row.header.as_deref().and_then(|h| {
                        mailparse::parse_headers(h).ok().and_then(|(headers, _)| {
                            use mailparse::MailHeaderMap;
                            headers.get_first_value(crate::sync::smtp::DRAFT_HEADER)
                        })
                    });
                    if let Some(id) = id.filter(|id| !id.trim().is_empty()) {
                        tagged.insert(row.uid, id.trim().to_owned());
                    }
                }
            }
            let mut changed = 0;
            let mut locals = self.store.drafts(&a.id)?;
            // Copies removed from the server (sent or deleted elsewhere):
            // unchanged drafts go here too; changed ones upload again.
            for d in &mut locals {
                let Some(remote) = d.remote.clone() else {
                    continue;
                };
                if here(&remote) && present.contains(&remote.uid) {
                    continue;
                }
                if here(&remote) && d.uploaded == d.fingerprint() {
                    self.store.delete_draft(&d.id)?;
                    let _ = std::fs::remove_dir_all(self.draft_files(&d.id));
                    d.id.clear();
                    changed += 1;
                } else {
                    d.remote = None;
                }
            }
            locals.retain(|d| !d.id.is_empty());
            // Drafts written elsewhere. Which server copies and ids drafts
            // here already have, looked up rather than searched for each.
            let claimed_uids: HashSet<u32> = locals
                .iter()
                .filter_map(|d| d.remote.as_ref().filter(|r| here(r)).map(|r| r.uid))
                .collect();
            let local_ids: HashSet<&str> = locals.iter().map(|d| d.id.as_str()).collect();
            let mut found = Vec::new();
            for &uid in &on_server {
                if claimed_uids.contains(&uid)
                    || tagged
                        .get(&uid)
                        .is_some_and(|id| local_ids.contains(id.as_str()))
                {
                    continue;
                }
                // Too large to open: skipped before it is downloaded, without
                // holding up the drafts after it.
                if sizes.get(&uid).is_some_and(|&n| n as usize > MAX_MESSAGE) {
                    continue;
                }
                let rows = uid_fetch_rows(
                    &mut c.session,
                    &uid.to_string(),
                    "(UID RFC822.SIZE BODY.PEEK[])",
                )?;
                let Some(raw) = rows
                    .into_iter()
                    .find(|r| r.uid == uid)
                    .and_then(|r| r.header)
                else {
                    continue;
                };
                if raw.len() > MAX_MESSAGE {
                    continue;
                }
                // The id the copy names (a server sets it) is taken only when
                // no draft here, of any account, has it already.
                let id = self.draft_id_for(tagged.get(&uid).map(String::as_str))?;
                let mut d = self.draft_from(a, &id, &raw)?;
                d.remote = Some(RemoteDraft {
                    mailbox: mailbox.clone(),
                    validity: selected.validity,
                    uid,
                });
                d.uploaded = d.fingerprint();
                self.store.save_draft(&d)?;
                found.push(d);
                changed += 1;
            }
            locals.extend(found);
            // Drafts written or changed here.
            let limit = c.append_limit(&mailbox)?;
            // UIDs only grow: anything uploaded from here on is above this.
            let mut floor = on_server.last().copied().unwrap_or(0);
            for d in &locals {
                let fingerprint = d.fingerprint();
                if d.remote.is_some() && d.uploaded == fingerprint {
                    continue;
                }
                // Mail to be encrypted goes up encrypted, or not at all.
                let Some(raw) = self.draft_upload(a, d)? else {
                    // Its earlier copy (perhaps readable) is no longer it.
                    if let Some(old) = d.remote.as_ref().filter(|r| here(r)) {
                        c.erase(&[old.uid])?;
                        self.keep_draft_here(d)?;
                    }
                    continue;
                };
                if limit.is_some_and(|l| raw.len() as u64 > l) {
                    // Too large for the server; it stays here.
                    continue;
                }
                let wire = c.wire(&mailbox);
                let flags = [imap_types::flag::Flag::Seen, imap_types::flag::Flag::Draft];
                // Its copy here replaced in one step (REPLACE, RFC 8508), so
                // no moment has two copies or none; else append, then remove.
                let previous = d.remote.as_ref().filter(|r| here(r)).map(|r| r.uid);
                let replaced = match previous {
                    Some(old) => c.replace(old, &wire, &raw, &flags, None).unwrap_or(None),
                    None => None,
                };
                let given = replaced
                    .as_deref()
                    .and_then(crate::sync::transport::append_uid)
                    .filter(|(v, _)| *v == selected.validity)
                    .map(|(_, uid)| uid);
                if replaced.is_none() {
                    c.append_heard(&wire, &raw, &flags)?;
                }
                // The new copy is the newest message carrying this draft's
                // id: mail another app added meanwhile can't be taken for it.
                let esearch = c.extensions()?.esearch;
                let copies = draft_copies(&mut c.session, esearch, &d.id, floor)?;
                let Some(uid) =
                    given.or_else(|| copies.iter().copied().filter(|u| *u > floor).max())
                else {
                    bail!(t!("manage-backend-the-server-didnt-keep-the-uploaded"));
                };
                floor = floor.max(uid);
                // Earlier copies of this draft, by its id or where it was.
                let mut old: Vec<u32> = copies
                    .iter()
                    .copied()
                    .chain(
                        tagged
                            .iter()
                            .filter(|(_, id)| **id == d.id)
                            .map(|(u, _)| *u),
                    )
                    .chain(d.remote.as_ref().filter(|r| here(r)).map(|r| r.uid))
                    .filter(|u| *u != uid)
                    // Replaced (REPLACE): already gone from the server.
                    .filter(|u| replaced.is_none() || Some(*u) != previous)
                    .collect();
                old.sort_unstable();
                old.dedup();
                c.erase(&old)?;
                let remote = RemoteDraft {
                    mailbox: mailbox.clone(),
                    validity: selected.validity,
                    uid,
                };
                if !self.finish_draft_upload(d, remote.clone(), fingerprint)?
                    && c.erase(&[uid]).is_err()
                {
                    // Discarded while uploading: its new copy goes too.
                    self.queue_draft_removal(&a.id, remote)?;
                }
            }
            Ok(changed)
        })
    }
    /// A draft from a message in the server's Drafts folder.
    fn draft_from(&self, a: &Account, id: &str, raw: &[u8]) -> Result<Draft> {
        // A draft sealed with your OpenPGP key (`draft_upload`).
        // Sealed with your S/MIME certificate.
        if crate::manage::crypto::sender_encrypted(raw)
            && crate::manage::crypto::encrypted_part(raw).is_none()
        {
            let (plain, verdict, _) = crate::manage::smime::open(raw, &self.certificates())
                .with_context(|| t!("manage-backend-a-draft-on-the-server-is"))?;
            ensure!(
                verdict.decrypted,
                t!("manage-backend-a-draft-on-the-server-couldnt")
            );
            let mut d = self.draft_from(a, id, &plain)?;
            d.encrypt = true;
            d.smime = true;
            return Ok(d);
        }
        let sealed = crate::manage::crypto::encrypted_part(raw).is_some();
        if sealed {
            let ring = self.keyring();
            let (plain, verdict) = crate::manage::openpgp::open(raw, &ring)
                .with_context(|| t!("manage-backend-a-draft-on-the-server-is-2"))?;
            ensure!(
                verdict.decrypted,
                t!("manage-backend-a-draft-on-the-server-couldnt")
            );
            let mut d = self.draft_from(a, id, &plain)?;
            d.encrypt = true;
            d.encrypt_subject = mailparse::parse_headers(raw).is_ok_and(|(h, _)| {
                use mailparse::MailHeaderMap;
                h.get_first_value("Subject").as_deref()
                    == Some(crate::manage::openpgp::HIDDEN_SUBJECT)
            });
            return Ok(d);
        }
        self.draft_parts(a, id, raw, true)
    }
    /// A draft `id` from `raw`, a message already decrypted. `own` says it
    /// is one of the person's drafts, so what only Picacho's drafts carry
    /// is read: their format (Markdown, hand-written HTML) and options
    /// (receipts, custom headers, spelling). Other mail (Edit as New, of
    /// mail from anyone) gives only what it shows: its recipients, subject,
    /// text, HTML and attachments.
    pub(super) fn draft_parts(
        &self,
        a: &Account,
        id: &str,
        raw: &[u8],
        own: bool,
    ) -> Result<Draft> {
        use mailparse::MailHeaderMap;
        let parsed = mailparse::parse_mail(raw)?;
        let header = |name: &str| parsed.headers.get_first_value(name).unwrap_or_default();
        let m = parse_message(raw, a, id, Folder::Drafts, "", 0)?;
        let mut d = Draft {
            id: id.into(),
            account: a.id.clone(),
            to: header("To"),
            cc: header("Cc"),
            bcc: header("Bcc"),
            subject: m.subject.clone(),
            body: m.body.clone().unwrap_or_default(),
            reply_id: header("In-Reply-To").trim().to_owned(),
            references: header("References").trim().to_owned(),
            reply_to: header("Reply-To").trim().to_owned(),
            ..Draft::default()
        };
        // Its HTML, formatting and all: Picacho's own formatted drafts, and
        // those written in other apps. Picacho's older drafts kept their
        // formatting as Markdown text instead.
        let format = if own {
            header(crate::sync::smtp::FORMAT_HEADER)
                .trim()
                .to_ascii_lowercase()
        } else {
            String::new()
        };
        let html = if format == "markdown" {
            None
        } else {
            m.html
                .clone()
                .filter(|h| !h.trim().is_empty())
                .into_option()
        };
        d.formatted = format == "markdown" || html.is_some();
        // What the message doesn't show: receipts chosen for it, and which
        // of its headers are the sender's own (checked as they're read).
        if own {
            let options = header(crate::sync::smtp::OPTIONS_HEADER);
            let (read, delivery, names) = crate::sync::smtp::read_draft_options(&options);
            d.spell_language = crate::sync::smtp::read_draft_spelling(&options);
            d.rules = crate::sync::smtp::read_draft_rules(&options);
            d.read_receipt = read;
            d.delivery_receipt = delivery;
            // Written from a plus address of the account's, or of one of
            // its other addresses: it goes from there again.
            let from = crate::sync::smtp::recipients(&header("From"))
                .ok()
                .and_then(|list| list.into_iter().next())
                .map(|(_, email)| email)
                .unwrap_or_default();
            if let Some((identity, tag)) = crate::manage::subaddress::sender_tag(&from, a) {
                d.identity = identity;
                d.plus_tag = tag;
            }
            d.headers = crate::manage::custom_headers::kept(names.into_iter().filter_map(|name| {
                let value = parsed.headers.get_first_value(&name)?;
                Some(crate::manage::custom_headers::CustomHeader { name, value })
            }));
        }
        let mut leaves = Vec::new();
        collect_leaves(&parsed, &mut leaves);
        // The pictures its HTML shows by Content-ID, as the draft's files.
        let lower = html.as_deref().map(str::to_lowercase);
        let wanted = |leaf: &mailparse::ParsedMail| -> Option<String> {
            let html = lower.as_deref()?;
            let id = leaf.headers.get_first_value("Content-ID")?;
            let id = id
                .trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .trim()
                .to_lowercase();
            (!id.is_empty() && html.contains(&format!("cid:{id}"))).then_some(id)
        };
        let mut pictures: Vec<(String, String)> = Vec::new();
        let inline_only: Vec<usize> = (0..leaves.len())
            .filter(|&i| {
                !leaves[i].ctype.mimetype.starts_with("text/")
                    && !m.attachments().iter().any(|a| a.part == i)
                    && wanted(leaves[i]).is_some()
            })
            .collect();
        if !m.attachments().is_empty() || !inline_only.is_empty() {
            let dir = self.draft_files(id);
            std::fs::create_dir_all(&dir)?;
            // Names already given, lowercase as case-insensitive disks see them.
            let mut used = std::collections::HashSet::new();
            let mut save = |part: usize, name: String, d: &mut Draft| -> Result<()> {
                let leaf = leaves[part];
                // Named by the message (a server's draft, written anywhere):
                // never a path out of the draft's folder, a Windows stream
                // or device name.
                let name = opened::safe_file_name(&name);
                // Two attachments of one name each keep their own file.
                let name = distinct_name(&name, &mut used);
                let path = dir.join(&name);
                // Sealed while the database is encrypted: a draft sealed
                // with your key is decrypted here (`sealed_files`).
                crate::manage::sealed_files::write(&path, &leaf.get_body_raw()?)?;
                d.attachments.push(path);
                if let Some(cid) = wanted(leaf) {
                    pictures.push((cid, name));
                }
                Ok(())
            };
            for (i, attachment) in m.attachments().iter().enumerate() {
                if attachment.part >= leaves.len() {
                    continue;
                }
                let name = opened::safe_file_name(&attachment.name);
                let name = if attachment.name.trim().is_empty() || name == "attachment" {
                    format!("attachment-{}", i + 1)
                } else {
                    name
                };
                save(attachment.part, name, &mut d)?;
            }
            // Pictures sent only for the HTML, without a name of their own.
            for (n, part) in inline_only.into_iter().enumerate() {
                let extension = picture_extension(&leaves[part].ctype.mimetype);
                save(part, format!("image-{}.{extension}", n + 1), &mut d)?;
            }
        }
        if let Some(html) = html {
            let (content, text) = if format == "html-source" {
                d.html_source = true;
                draft_source_html(&html, &pictures)
            } else {
                draft_html(&html, &pictures)
            };
            d.html = content;
            d.body = text;
        }
        Ok(d)
    }
    pub fn attachment(&self, a: &Account, m: &Mail, part: usize) -> Result<Vec<u8>> {
        let _route = crate::sync::proxy::scope(&a.id);
        // A message too large to download whole: just this part, from the
        // server, under the account's lock. One downloaded already needs no
        // lock: saving its attachment waited behind a whole sync.
        if let Some(attachment) = m
            .attachments()
            .iter()
            .find(|x| x.part == part && !x.section.is_empty())
            && !self.store.has_raw(&m.id)?
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            let attachment = attachment.clone();
            if a.provider == Provider::Proton {
                return self.proton_attachment(a, m, &attachment.section);
            }
            if a.tuta() {
                return self.tuta_attachment(a, m, &attachment.section);
            }
            if a.provider == Provider::Jmap {
                return self.jmap_attachment(a, &attachment);
            }
            if a.native_api() || a.ews() {
                return self.api_attachment(a, m, &attachment);
            }
            return self.with_imap(a, |c| {
                c.select_for(m)?;
                self.fetch_attachment(c, m, &attachment)
            });
        }
        let raw = self.cached_readable_source(a, m)?;
        let parsed = mailparse::parse_mail(&raw)?;
        let mut leaves = Vec::new();
        collect_leaves(&parsed, &mut leaves);
        leaves
            .get(part)
            .with_context(|| t!("manage-backend-attachment-not-found"))?
            .get_body_raw()
            .map_err(Into::into)
    }
    /// `attachment` of a message downloaded whole, written to `out` as it
    /// is decoded rather than held decoded: the source alone is in memory.
    pub(crate) fn cached_attachment_into(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        let raw = self.cached_readable_source(a, m)?;
        let parsed = mailparse::parse_mail(&raw)?;
        let mut leaves = Vec::new();
        collect_leaves(&parsed, &mut leaves);
        let leaf = leaves
            .get(part)
            .with_context(|| t!("manage-backend-attachment-not-found"))?;
        large::write_body(leaf, out)
    }
    /// Message `m`'s downloaded source, decrypted where it must be: one
    /// copy of it, not the cached one and the readable one both.
    fn cached_readable_source(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let raw = self
            .store
            .raw(&m.id)?
            .with_context(|| t!("manage-backend-open-this-message-first"))?;
        // Decrypting may read the account's keys: briefly, under its lock.
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        Ok(self.plaintext(a, raw)?.1)
    }
}

/// What `Backend::readable` keeps of a decrypted message past the latest
/// `READABLE_BODIES`: what lists show of it (`with_readable_previews`,
/// `real_subject`) and whose and where it is, not its text nor the rest of
/// its headers. Kept as long as the message is (an encrypted mailbox read
/// through over a long session adds one for each).
fn readable_preview(m: &mut Mail) -> Mail {
    let mut kept = Mail {
        id: std::mem::take(&mut m.id),
        account: std::mem::take(&mut m.account),
        remote_folder: std::mem::take(&mut m.remote_folder),
        subject: std::mem::take(&mut m.subject),
        reply_to: std::mem::take(&mut m.reply_to),
        snippet: std::mem::take(&mut m.snippet),
        has_attachments: m.has_attachments,
        ..Mail::default()
    };
    kept.set_attachments(m.attachments().to_vec());
    kept
}

/// A draft's HTML as the formatted composer keeps it, and its text: what
/// `pictures` (Content-ID, the draft's file it was saved as) name by
/// `cid:` shown from those files.
fn draft_html(html: &str, pictures: &[(String, String)]) -> (String, String) {
    use crate::manage::richtext::{Image, html};
    let mut doc = html::parse(html, false);
    for i in 0..doc.blocks.len() {
        if !doc.blocks[i].runs.iter().any(|r| {
            r.image
                .as_ref()
                .is_some_and(|i| i.src.len() > 4 && i.src[..4].eq_ignore_ascii_case("cid:"))
        }) {
            continue;
        }
        for run in &mut doc.block_mut(i).runs {
            let Some(image) = &run.image else { continue };
            let Some(id) = image
                .src
                .get(4..)
                .filter(|_| image.src[..4].eq_ignore_ascii_case("cid:"))
            else {
                continue;
            };
            let id = percent_encoding::percent_decode_str(id)
                .decode_utf8_lossy()
                .trim()
                .to_lowercase();
            if let Some((_, name)) = pictures.iter().find(|(cid, _)| *cid == id) {
                run.image = Some(std::rc::Rc::new(Image {
                    src: format!("file:{name}"),
                    ..(**image).clone()
                }));
            }
        }
    }
    (html::to_html(&doc), doc.to_plain())
}

/// Hand-written HTML (Edit HTML) of a draft, as written, and its text:
/// what `pictures` (Content-ID, the draft's file it was saved as) name by
/// `cid:` shown from those files.
fn draft_source_html(html: &str, pictures: &[(String, String)]) -> (String, String) {
    use crate::manage::richtext::html::{self, SourceImage};
    let source = html::rewrite_source(html, false, &|src| {
        let src = src.trim();
        let Some(id) = src
            .get(..4)
            .filter(|p| p.eq_ignore_ascii_case("cid:"))
            .map(|_| &src[4..])
        else {
            return SourceImage::Keep;
        };
        let id = percent_encoding::percent_decode_str(id)
            .decode_utf8_lossy()
            .trim()
            .to_lowercase();
        pictures
            .iter()
            .find(|(cid, _)| *cid == id)
            .map_or(SourceImage::Keep, |(_, name)| {
                SourceImage::Src(format!("file:{name}"))
            })
    });
    let text = html::parse(&source, true).to_plain();
    (source, text)
}

/// The folder name of draft `id`'s files: the id itself when it is safe as
/// a name (Picacho's own, UUIDs), else a hash of it. Replacing what wasn't
/// safe with `_` gave "a.b" and "a_b" one folder, and a draft's id can come
/// from a server's copy, so one could share (or, discarded, delete)
/// another's files.
fn draft_folder(id: &str) -> String {
    let safe = !id.is_empty()
        && id.len() <= 100
        && !id.starts_with("h-")
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if safe {
        return id.to_owned();
    }
    use sha2::Digest as _;
    let hash: String = sha2::Sha256::digest(id.as_bytes())
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("h-{hash}")
}

/// `name`, or "name (2).ext" and so on when one in `used` is the same
/// ignoring case; the name returned is added to `used`.
/// Cached rows for a page of a listing, read in one query
/// (`Store::messages_by_ids`): the rows a sync builds from a listing
/// (`proton_mail`, `gmail_mail`…) start from the cached row, read one by one
/// before, bodies and all, a query each, while holding the account's lock.
/// How many rows a `Prefetched` reads at once where a listing is long
/// (each is read with its text).
pub(super) const PREFETCH_PAGE: usize = 200;
pub(super) struct Prefetched(std::cell::RefCell<HashMap<String, Mail>>);
impl Prefetched {
    pub(super) fn new(store: &Store, ids: Vec<String>) -> Result<Self> {
        Ok(Self(std::cell::RefCell::new(store.messages_by_ids(&ids)?)))
    }
    /// Row `id` as cached: from the page read, else read now (a row the
    /// page didn't have, or listed twice and taken already: never taken
    /// for uncached, which would build it anew and lose its text).
    pub(super) fn cached(pre: Option<&Self>, store: &Store, id: &str) -> Result<Option<Mail>> {
        if let Some(found) = pre.and_then(|pre| pre.0.borrow_mut().remove(id)) {
            return Ok(Some(found));
        }
        store.message(id)
    }
}

/// A file extension for a picture of type `mime` (`image/svg+xml` gives
/// `svg`): letters and digits only, as the type comes from the message;
/// `png` when there are none.
pub(crate) fn picture_extension(mime: &str) -> String {
    let subtype = mime.rsplit('/').next().unwrap_or_default();
    let subtype = subtype.split(['+', ';']).next().unwrap_or_default();
    let extension: String = subtype
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(16)
        .collect::<String>()
        .to_ascii_lowercase();
    if extension.is_empty() {
        "png".into()
    } else {
        extension
    }
}
fn distinct_name(name: &str, used: &mut std::collections::HashSet<String>) -> String {
    let path = std::path::Path::new(name);
    let (stem, ext) = match (path.file_stem(), path.extension()) {
        (Some(stem), Some(ext)) => (
            stem.to_string_lossy().into_owned(),
            format!(".{}", ext.to_string_lossy()),
        ),
        _ => (name.to_owned(), String::new()),
    };
    let mut candidate = name.to_owned();
    let mut n = 2;
    while !used.insert(candidate.to_lowercase()) {
        candidate = format!("{stem} ({n}){ext}");
        n += 1;
    }
    candidate
}
/// A cached message's UIDVALIDITY, from its id (`account:mailbox:validity:uid`).
fn validity_of(m: &Mail) -> u32 {
    m.id.rsplit(':')
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// The length of the original as kept here.
fn original_len(m: &Mail, b: &Backend) -> usize {
    b.store.raw(&m.id).ok().flatten().map_or(0, |r| r.len())
}

/// Attachments adding up to this make a message worth sending by
/// reference (BURL), so it crosses the network once.
const BURL_FROM: u64 = 1024 * 1024;
/// A sent message larger than the server keeps (APPENDLIMIT).
#[derive(Debug)]
struct TooLargeForSent(u64);
impl std::fmt::Display for TooLargeForSent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!(
            "manage-backend-its-larger-than-the-server-keeps",
            kb = self.0 / 1024
        ))
    }
}
impl std::error::Error for TooLargeForSent {}

/// Whether a draft may go by BURL. Not with Bcc: BURL's server sends the
/// copy in Sent exactly as it is (RFC 4468 §3), so that copy can't keep
/// the Bcc field without showing it to everyone, and RFC 5322 §3.6.3
/// wants it out of what To and Cc get. Encrypted, each Bcc recipient also
/// needs a copy of their own. The cost: a large message with Bcc is
/// uploaded twice (sent, then filed).
fn burl_allowed(d: &Draft) -> bool {
    crate::sync::smtp::recipients(&d.bcc).is_ok_and(|bcc| bcc.is_empty())
}
/// A message's Message-ID header, or empty.
pub(super) fn message_id_of(raw: &[u8]) -> String {
    use mailparse::MailHeaderMap;
    mailparse::parse_headers(raw)
        .ok()
        .and_then(|(headers, _)| headers.get_first_value("Message-ID"))
        .map(|id| id.trim().to_owned())
        .unwrap_or_default()
}

/// Held while a pending list of draft removals is read and written back.
static DRAFT_REMOVALS: Mutex<()> = Mutex::new(());

/// The UIDs of the selected Drafts folder's copies of draft `id`, by its
/// `X-Picacho-Draft` header. The server is asked to search for the header;
/// one that finds nothing (some don't search arbitrary headers) has the
/// messages above `floor` read instead, keeping those that carry the id.
fn draft_copies(
    session: &mut ImapSession,
    esearch: bool,
    id: &str,
    floor: u32,
) -> Result<Vec<u32>> {
    let header = crate::sync::smtp::DRAFT_HEADER;
    let found = match uid_search_any(session, esearch, &format!("HEADER {header} {}", quote(id)?)) {
        Ok(found) => found,
        Err(ImapError::No(_) | ImapError::Bad(_)) => Default::default(),
        Err(e) => return Err(e.into()),
    };
    if !found.is_empty() {
        let mut found: Vec<u32> = found.into_iter().collect();
        found.sort_unstable();
        return Ok(found);
    }
    // `n:*` always includes the highest UID, even below n.
    let newer: Vec<u32> = uid_search_any(
        session,
        esearch,
        &format!("UID {}:*", floor.saturating_add(1)),
    )?
    .into_iter()
    .filter(|u| *u > floor)
    .collect();
    if newer.is_empty() {
        return Ok(vec![]);
    }
    let items = format!("(UID BODY.PEEK[HEADER.FIELDS ({header})])");
    let mut out: Vec<u32> = uid_fetch_rows(session, &uid_ranges(&newer), &items)?
        .into_iter()
        .filter(|row| newer.contains(&row.uid) && draft_id(row.header.as_deref()) == Some(id))
        .map(|row| row.uid)
        .collect();
    out.sort_unstable();
    Ok(out)
}
/// The draft id in a fetched `X-Picacho-Draft` header, if any.
fn draft_id(header: Option<&[u8]>) -> Option<&str> {
    let text = std::str::from_utf8(header?).ok()?;
    let (name, value) = text.split_once(':')?;
    name.trim()
        .eq_ignore_ascii_case(crate::sync::smtp::DRAFT_HEADER)
        .then(|| value.trim())
        .filter(|v| !v.is_empty())
}
/// What a flags-only FETCH asks for: with Gmail, its labels too.
fn flag_items(gmail: bool) -> &'static str {
    if gmail {
        "(UID FLAGS X-GM-LABELS)"
    } else {
        "(UID FLAGS)"
    }
}
/// A flag update from a FETCH row, for the cache.
fn flag_update(r: &crate::sync::transport::Row, gmail: bool) -> store::FlagUpdate {
    store::FlagUpdate {
        uid: r.uid,
        unread: !r.seen(),
        starred: r.flagged(),
        labels: r.labels(gmail),
        answered: r.answered(),
        forwarded: r.forwarded(),
        mdn_sent: r.mdn_sent(),
        pinned: r.pinned(),
    }
}
/// UIDs of the selected mailbox's messages within the account's sync
/// window (only flagged ones for Starred), oldest first.
/// With ESEARCH the reply is compact (`1:90000`); without, a very large
/// mailbox is searched in windows of UIDs (see `search_uids`), so neither
/// outgrows the connection's size limit.
fn search(c: &mut Connection, a: &Account, starred_only: bool) -> Result<Vec<u32>> {
    let query = window_query(a.sync.days, starred_only, chrono::Utc::now());
    let ext = c.extensions()?;
    let selected = c.current().cloned().unwrap_or_default();
    search_uids(&mut c.session, None, &ext, &selected, &query)
}
/// The SEARCH criteria of `search`: every message, or the flagged ones for
/// Starred, within `days` (none: all of them). Older mail stays on the
/// server, and reconciling drops it from the cache, except pinned mail
/// (`$Pinned`), which the folder keeps on top whatever its age.
fn window_query(days: u32, starred_only: bool, now: chrono::DateTime<chrono::Utc>) -> String {
    if days == 0 {
        return if starred_only { "FLAGGED" } else { "ALL" }.to_owned();
    }
    let since = now - chrono::Duration::days(days.into());
    let since = since.format("%-d-%b-%Y");
    if starred_only {
        format!("FLAGGED SINCE {since}")
    } else {
        format!("OR SINCE {since} KEYWORD {PINNED_KEYWORD}")
    }
}

/// The server mailbox behind a mailbox view.
fn remote_name(names: &[Name], a: &Account, mailbox: &Mailbox) -> Result<String> {
    Ok(match mailbox {
        Mailbox::Remote(name) => {
            ensure!(
                names.iter().any(|n| &n.name == name),
                t!("manage-backend-the-folder-no-longer-exists-on", name = name)
            );
            name.clone()
        }
        Mailbox::Standard(folder) => resolve_in(names, a.provider, *folder)?,
    })
}

/// One mailbox generation (ids starting with `prefix`) newest-arrived
/// first by UID; anything else (not yet reconciled) after it, newest first.
fn sort_arrival<T: Arrival>(messages: &mut [T], prefix: &str) {
    messages.sort_by(|a, b| {
        let (ca, cb) = (
            a.arrival_id().starts_with(prefix),
            b.arrival_id().starts_with(prefix),
        );
        cb.cmp(&ca).then_with(|| {
            if ca && cb {
                b.arrival_uid().cmp(&a.arrival_uid())
            } else {
                b.arrival_date()
                    .cmp(&a.arrival_date())
                    .then_with(|| b.arrival_id().cmp(a.arrival_id()))
            }
        })
    });
}

/// What a mailbox's list is put in arrival order by (`Backend::
/// listed_into`): a row's id, UID, date and server folder.
pub trait Arrival {
    fn arrival_id(&self) -> &str;
    fn arrival_uid(&self) -> u32;
    fn arrival_date(&self) -> i64;
    fn arrival_remote(&self) -> &str;
}

impl Arrival for MailRow {
    fn arrival_id(&self) -> &str {
        &self.id
    }
    fn arrival_uid(&self) -> u32 {
        self.uid
    }
    fn arrival_date(&self) -> i64 {
        self.date
    }
    fn arrival_remote(&self) -> &str {
        &self.remote_folder
    }
}

/// The queue of relayed mail waiting for the inbox (`relayed_queue`).
const RELAYED_QUEUE: &str = "relayed-mail";

/// Writes `raw` to the queue directory `dir`, named so the queue is read
/// in the order it was written.
pub(super) fn write_queued(dir: &std::path::Path, raw: &[u8]) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    // Named by when, so they are read in the order they were written.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let name = format!("{nanos:020}-{}.eml", uuid::Uuid::new_v4());
    // Written whole, then named, so a half-written file is never filed.
    // One that fails is removed: queues read only `.eml` files, so it
    // would otherwise stay (see `tidy_files` for one a crash left).
    let partial = dir.join(format!("{name}.partial"));
    let written =
        std::fs::write(&partial, raw).and_then(|()| std::fs::rename(&partial, dir.join(name)));
    if written.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    Ok(written?)
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use std::prelude::v1::test;

    /// Only the latest decrypted messages keep their text in memory; the
    /// rest keep their previews, and lists get previews only.
    #[test]
    fn decrypted_messages_keep_few_bodies() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-readable-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        for i in 0..40 {
            b.keep_readable(Mail {
                id: format!("m{i}"),
                body: "Secret text".into(),
                html: "<p>Secret text</p>".into(),
                snippet: "Secret".into(),
                ..Mail::default()
            });
        }
        let bare = |id: &str| Mail {
            id: id.into(),
            ..Mail::default()
        };
        let old = b.with_readable(vec![bare("m0")]).remove(0);
        assert!(old.body.is_none() && old.html.is_none());
        assert_eq!(old.snippet, "Secret");
        let latest = b.with_readable(vec![bare("m39")]).remove(0);
        assert_eq!(latest.body.as_deref(), Some("Secret text"));
        let listed = b.with_readable_previews(vec![bare("m39")]).remove(0);
        assert!(listed.body.is_none() && listed.html.is_none());
        assert_eq!(listed.snippet, "Secret");
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A mailbox laid out again the same way, or checked with nothing new
    /// or gone, keeps its layout (by identity) and the list revision, so
    /// the list shown from it isn't rebuilt; a real change moves both on.
    #[test]
    fn unchanged_layouts_keep_their_identity() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-layout-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let a = Account::new(Provider::Imap);
        let inbox = Mailbox::Standard(Folder::Inbox);
        b.set_test_layout(&a, &inbox, "INBOX", 1, vec![1, 2, 3]);
        let (first, revision) = (b.layout(&a.id, &inbox).unwrap(), b.list_revision(&a.id));
        b.set_test_layout(&a, &inbox, "INBOX", 1, vec![1, 2, 3]);
        b.extend_layout(&a, &inbox, 1, std::iter::empty(), &[]);
        b.extend_layout(&a, &inbox, 1, [2].into_iter(), &[9]);
        let same = b.layout(&a.id, &inbox).unwrap();
        assert!(Arc::ptr_eq(&first.uids, &same.uids));
        assert_eq!(b.list_revision(&a.id), revision);
        b.extend_layout(&a, &inbox, 1, [4].into_iter(), &[1]);
        let next = b.layout(&a.id, &inbox).unwrap();
        assert_eq!(*next.uids, [2, 3, 4]);
        assert_ne!(b.list_revision(&a.id), revision);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A server's draft naming the id of a draft here (another account's)
    /// gets an id of its own rather than replacing it; a draft discarded
    /// while it uploads isn't saved back; removals queued meanwhile stay.
    #[test]
    fn server_drafts_never_replace_or_revive_drafts_here() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-draft-ids-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let other = Draft {
            id: "shared-id".into(),
            account: "other".into(),
            body: "Mine".into(),
            ..Draft::default()
        };
        b.store.save_draft(&other)?;
        let id = b.draft_id_for(Some("shared-id"))?;
        assert_ne!(id, "shared-id");
        assert_eq!(b.draft_id_for(Some("fresh"))?, "fresh");
        assert_eq!(b.store.draft("shared-id")?.unwrap().body, "Mine");
        // Discarded while uploading: the upload's result isn't saved.
        let remote = |uid| RemoteDraft {
            mailbox: "Drafts".into(),
            validity: 1,
            uid,
        };
        b.discard_draft("shared-id")?;
        assert!(!b.finish_draft_upload(&other, remote(7), "x".into())?);
        assert!(b.store.draft("shared-id")?.is_none());
        // A removal queued while a sync works through earlier ones stays.
        b.queue_draft_removal("other", remote(1))?;
        // Draft ids that differ have folders that differ.
        assert_eq!(draft_folder("6f1c-uuid"), "6f1c-uuid");
        assert_ne!(draft_folder("a.b"), draft_folder("a_b"));
        assert_ne!(draft_folder("h-x"), "h-x");
        assert!(draft_folder("../../etc").starts_with("h-"));
        let seen = b.draft_removals("other");
        b.queue_draft_removal("other", remote(2))?;
        b.clear_draft_removals("other", &seen)?;
        assert_eq!(b.draft_removals("other"), vec![remote(2)]);
        drop(b);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// A Proton account set not to ask for changes gets no event watcher;
    /// the regular check finds its new mail.
    #[test]
    fn proton_events_turned_off_start_no_watcher() -> Result<()> {
        let path = std::env::temp_dir().join(format!("picacho-events-{}", uuid::Uuid::new_v4()));
        let b = Arc::new(Backend::new(Arc::new(Store::open(&path)?)));
        let mut a = Account::new(Provider::Proton);
        a.sync.proton_events_seconds = 0;
        b.watch_inbox(&a, |_| {});
        assert!(b.watching().is_empty());
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }
    /// Other people's OpenPGP keys are kept in the database, not the
    /// keychain: a new Backend on the same store has them again.
    #[test]
    fn others_keys_are_kept_in_the_database() -> Result<()> {
        use pgp::ser::Serialize as _;
        let path = std::env::temp_dir().join(format!("picacho-keys-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open(&path)?);
        let b = Backend::new(store.clone());
        let bo = pgp::composed::SignedPublicKey::from(crate::manage::openpgp::test_key(
            "Bo <bo@example.se>",
            "",
        ))
        .to_bytes()?;
        let mut ring = crate::manage::openpgp::Keyring::clone(&b.keyring());
        ring.add_autocrypt("bo@example.se", &bo)?;
        b.set_keyring(ring.clone())?;
        let kept: crate::manage::openpgp::Keyring =
            serde_json::from_str(&store.preference(OPENPGP_KEYS).unwrap())?;
        assert_eq!(kept, ring.others_part());
        let again = Backend::new(store);
        assert!(again.keyring().key_for("bo@example.se").is_some());
        assert_eq!(*again.keyring(), ring);
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }

    /// Verification results are kept for the most recently read
    /// messages only.
    #[test]
    fn verdicts_are_kept_for_recent_messages_only() {
        let mut recent = Recent::new();
        for i in 0..VERDICTS + 10 {
            recent.insert(format!("m{i}"), i);
        }
        assert_eq!(recent.found.len(), VERDICTS);
        assert!(recent.get("m9").is_none() && recent.get("m10").is_some());
        // Read again, a message is the newest.
        recent.insert("m10".into(), 0);
        recent.insert("new".into(), 1);
        assert!(recent.get("m10").is_some() && recent.get("m11").is_none());
        assert_eq!(recent.order.len(), recent.found.len());
        recent.retain(|m| m != "new");
        assert!(recent.get("new").is_none());
        assert_eq!(recent.order.len(), recent.found.len());
    }

    /// Autocrypt keeps peers by one plain address, trimmed and lowercased;
    /// anything else (lists, names, spaces, controls, too long) isn't one.
    #[test]
    fn autocrypt_addresses_are_plain_addresses() {
        assert_eq!(
            autocrypt_address(" Ana@Example.ORG\t").as_deref(),
            Some("ana@example.org")
        );
        assert_eq!(
            autocrypt_address("a@localhost").as_deref(),
            Some("a@localhost")
        );
        for bad in [
            "",
            "ana",
            "@example.org",
            "ana@",
            "a b@example.org",
            "Ana <ana@example.org>",
            "a@x.org, b@x.org",
            "a@x.org;b@x.org",
            "a\u{0}@x.org",
            "\"a\"@x.org",
        ] {
            assert_eq!(autocrypt_address(bad), None, "{bad:?}");
        }
        let long = format!("{}@example.org", "a".repeat(250));
        assert_eq!(autocrypt_address(&long), None);
    }

    /// Autocrypt 1.1 §2.3 through `learn_autocrypt`: each counted message
    /// updates the sender's peer state, last_seen without a header; an older
    /// header changes neither the state nor the key kept.
    #[test]
    fn received_mail_updates_autocrypt_peer_state() -> Result<()> {
        use crate::manage::openpgp::{Peer, key_fingerprint, peer_preference_key};
        use base64::Engine as _;
        use pgp::ser::Serialize as _;
        let path = std::env::temp_dir().join(format!("picacho-peers-{}", uuid::Uuid::new_v4()));
        let b = Backend::new(Arc::new(Store::open(&path)?));
        let key = |uid: &str| {
            pgp::composed::SignedPublicKey::from(crate::manage::openpgp::test_key(uid, ""))
                .to_bytes()
                .unwrap()
        };
        let (first, second) = (key("Ana <ana@example.org>"), key("Ana <ana@example.org>"));
        let mail = |date: &str, key: Option<&[u8]>, mutual: bool| {
            let header = key.map_or(String::new(), |k| {
                format!(
                    "Autocrypt: addr=ana@example.org;{} keydata={}\r\n",
                    if mutual {
                        " prefer-encrypt=mutual;"
                    } else {
                        ""
                    },
                    base64::engine::general_purpose::STANDARD.encode(k)
                )
            });
            format!("From: Ana <ana@example.org>\r\nDate: {date}\r\n{header}Subject: x\r\n\r\nhi")
                .into_bytes()
        };
        let peer = || {
            Peer::from_preference(
                &b.store
                    .preference(&peer_preference_key("ana@example.org"))
                    .unwrap_or_default(),
            )
        };
        let kept = || {
            b.keyring()
                .key_for("ana@example.org")
                .map(|k| crate::manage::openpgp::key_fingerprint(&k.to_bytes().unwrap()).unwrap())
        };
        b.learn_autocrypt(&mail("Tue, 1 Oct 2024 10:00:00 +0000", Some(&first), true));
        let october = 1_727_776_800;
        assert_eq!(
            peer(),
            Peer {
                last_seen: october,
                autocrypt_timestamp: october,
                mutual: true,
                fingerprint: key_fingerprint(&first).unwrap()
            }
        );
        assert_eq!(kept(), key_fingerprint(&first));
        assert_eq!(b.keyring().autocrypt, [key_fingerprint(&first).unwrap()]);
        // Both prefer encryption: encrypt; without ours, available.
        use crate::manage::openpgp::Recommendation;
        let to = ["Ana@example.org".to_owned(), " ana@example.org ".to_owned()];
        let me = "me@example.com";
        let mutual = |on: bool| {
            let mut ring = crate::manage::openpgp::Keyring::clone(&b.keyring());
            ring.set_prefers_mutual(me, on);
            b.set_keyring(ring).unwrap();
        };
        mutual(true);
        assert_eq!(
            b.autocrypt_recommendation(me, &to, false),
            Some(Recommendation::Encrypt)
        );
        mutual(false);
        assert_eq!(
            b.autocrypt_recommendation(me, &to, false),
            Some(Recommendation::Available)
        );
        mutual(true);
        // Not an address, or too many: no recommendation.
        assert_eq!(b.autocrypt_recommendation(me, &["ana".into()], false), None);
        let many: Vec<String> = (0..=AUTOCRYPT_RECOMMEND_LIMIT)
            .map(|i| format!("p{i}@example.org"))
            .collect();
        assert_eq!(b.autocrypt_recommendation(me, &many, false), None);
        assert_eq!(
            b.autocrypt_recommendation(me, &many[..AUTOCRYPT_RECOMMEND_LIMIT], true),
            Some(Recommendation::Disable)
        );
        // Later mail without a header: last_seen only.
        b.learn_autocrypt(&mail("Fri, 1 Nov 2024 10:00:00 +0000", None, false));
        assert_eq!(
            (peer().last_seen, peer().autocrypt_timestamp),
            (october + 31 * 86_400, october)
        );
        // Silent for 31 days isn't stale yet.
        assert_eq!(
            b.autocrypt_recommendation(me, &to, false),
            Some(Recommendation::Encrypt)
        );
        // An older message with another key: nothing changes.
        b.learn_autocrypt(&mail(
            "Sun, 1 Sep 2024 10:00:00 +0000",
            Some(&second),
            false,
        ));
        assert!(peer().mutual);
        assert_eq!(kept(), key_fingerprint(&first));
        // A newer one: its key and preference.
        b.learn_autocrypt(&mail(
            "Sat, 2 Nov 2024 10:00:00 +0000",
            Some(&second),
            false,
        ));
        assert!(!peer().mutual);
        assert_eq!(peer().fingerprint, key_fingerprint(&second).unwrap());
        assert_eq!(kept(), key_fingerprint(&second));
        // From the future: as if received now.
        b.learn_autocrypt(&mail("Fri, 1 Jan 2100 00:00:00 +0000", None, false));
        assert!(peer().last_seen <= chrono::Utc::now().timestamp());
        // Mail without Autocrypt since, for more than 35 days: stale.
        assert_eq!(
            b.autocrypt_recommendation(me, &to, false),
            Some(Recommendation::Discourage)
        );
        // A reset forgets the state and Autocrypt's key; an older message
        // then counts again.
        assert!(b.reset_autocrypt_peer(" Ana@Example.org")?);
        assert_eq!(peer(), Peer::default());
        assert_eq!(kept(), None);
        assert!(
            b.store
                .preference(&peer_preference_key("ana@example.org"))
                .is_none()
        );
        // Nothing left to forget; not an address: refused.
        assert!(!b.reset_autocrypt_peer("ana@example.org")?);
        assert!(b.reset_autocrypt_peer("ana").is_err());
        assert!(b.reset_autocrypt_peer("a b@example.org").is_err());
        b.learn_autocrypt(&mail("Sun, 1 Sep 2024 10:00:00 +0000", Some(&first), false));
        assert_eq!(kept(), key_fingerprint(&first));
        let _ = std::fs::remove_dir_all(path);
        Ok(())
    }
}
