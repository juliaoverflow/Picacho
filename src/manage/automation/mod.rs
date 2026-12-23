//! What other programs on this computer may ask a running Picacho through
//! its command line (`picacho status`, `picacho unread`, `picacho search`,
//! `picacho accounts`, `picacho folders`, `picacho workspaces`, `picacho
//! message get`, `picacho thread get`, `picacho sync`, `picacho lock`,
//! `picacho compose`, `picacho attachment list`, `picacho attachment
//! save`, `picacho summary get`, `picacho digest show`, `picacho
//! action-items extract`, `picacho parcels list`, `picacho receipts list`,
//! `picacho trips list`, `picacho draft create|list|update|delete`,
//! `picacho open`, `picacho message mark|move|archive|trash|snooze|undo`,
//! `picacho calendar list|events|freebusy`, `picacho calendar event
//! create|update`, `picacho contacts search|get`, `picacho tasks
//! list|add|complete`, see `display::cli`): the
//! requests and replies that pass over the single-instance socket
//! (`display::instance`), how each request is checked, and the answers
//! that need only the store.
//!
//! The socket is reachable by this user alone (a private folder, the peer's
//! user checked where the system tells it, a random key on Windows), but
//! whatever reaches it is still checked here as if it came from anywhere:
//! every string has a limit, paths keep to strict rules (files to attach
//! and attachments saved: `attachment_files::Rules`, never a link,
//! nothing hidden, the system's or Picacho's own), and a search answers
//! only while the app lock allows what it shows.
//!
//! What a request may reach is the person's choice, within the
//! organization's policy (`scopes`): a capability tier (`Scope`: `off`,
//! `read_metadata`, `read_body`, `triage_and_drafts`, `pim_write`) that
//! each operation needs at least (`Operation::scope`), the accounts
//! programs see, and the folders kept from them; sign-in codes and secrets
//! hidden in what they read (`Guard`); and never what mail Picacho keeps
//! only in memory says (`kept_in_memory`). Each request is admitted by a
//! `Gate` before anything else is looked at.
//!
//! A request may be a dry run (`Asked::dry_run`: checked as it would be
//! done, accounts looked up, nothing done), carry an idempotency key
//! (`Asked::idempotency_key`: a change asked again with the same key is
//! answered as the first time, not done twice, `Replays`), or be
//! non-interactive (`Asked::non_interactive`: refused rather than left
//! waiting for a person, such as a new message waiting for Picacho to be
//! unlocked).
//!
//! Every operation is described once, in `operations` (`Operation`: its
//! input and output's JSON Schema from `schema`, its limits and its safety
//! `Tier`), and the command line's commands, help, `picacho capabilities`
//! and `picacho schema` come from there. What a Picacho can do is said in
//! capabilities (`CAPABILITIES`): `PROTOCOL` changes only when an older
//! peer would misread something; additions are capabilities, which every
//! answer lists (`Answered::capabilities`) and a request may require
//! (`Asked::requires`), so a newer command line is told plainly what an
//! older Picacho lacks.
//!
//! What the command line prints for other programs is `Envelope`, versioned
//! by `SCHEMA_VERSION` apart from the socket's protocol.
//!
//! Every request answered is recorded in a bounded log (`audit`): when, the
//! profile, the client, the command, the account named and how it ended,
//! never what mail says or what was searched for. Settings → Privacy shows
//! it, and its Pause Agent Access (`AutomationSettings::paused`) refuses
//! every request about mail until it is turned off.
//!
//! - `protocol`: the requests, replies and envelope as written.
//! - `checks`: the limits each request keeps to.
//! - `operations`: the registry of operations and capabilities.
//! - `schema`: their JSON Schema.
//! - `replays`: the answers idempotency keys are given again.
//! - `queries`: the answers that need only the store.
//! - `listings`: status, and the lists of accounts, folders and
//!   workspaces.
//! - `paging`: where a page of a search or list starts, and its cursors.
//! - `reading`: a message or a conversation read (`message_get`,
//!   `thread_get`): untrusted text, sanitized, from the store alone.
//! - `attachments`: a message's attachments listed and saved, and the
//!   files a new message may attach (`attachable_files`).
//! - `intelligence`: what the extractors on the device made of a
//!   conversation or a day (`summary_get`, `action_items_extract`,
//!   `digest_show`), read-only: kept summaries and digests, never written
//!   for a program, and action items read by rules from the store alone
//!   (which `tasks` adds as tasks where asked).
//! - `drafts`: drafts written, listed, changed and deleted through the
//!   answering process's `Backend` (no window), never sent, and handed to
//!   the person with `open`.
//! - `extracts`: the parcels, receipts and trips mail tells of
//!   (`parcels_list`, `receipts_list`, `trips_list`), gathered only from
//!   messages programs may read, a page at a time.
//! - `triage`: messages marked, moved, archived, trashed and snoozed by
//!   programs (`message_mark` …), a batch at a time, through the
//!   answering process's `Backend`, each change kept a while so it can be
//!   undone (`message_undo`; its table: `undo_store.rs`, a child of
//!   `store`).
//! - `calendars`: the calendars programs see, their events between two
//!   times, when you're free or busy, and events written by programs
//!   (`pim_write`): never with guests, so nothing is sent.
//! - `address_book`: the contacts programs see, searched and read.
//! - `tasks`: the tasks programs see, listed, added and completed
//!   (`pim_write`), and a conversation's action items added as tasks, each
//!   once.
//! - `progress`: the steps of a long request told ahead of its answer on
//!   a session (`answer_reporting`, `Host::sync_reporting`).
//! - `scopes`: tiers, allowlists, folders kept from programs, redaction.
//! - `audit`: the log of what was asked (its table: `audit_store.rs`, a
//!   child of `store`).
mod address_book;
mod asking;
mod attachments;
mod audit;
mod calendars;
mod checks;
mod drafts;
mod extracts;
mod finding;
mod intelligence;
mod listings;
pub mod operations;
mod paging;
mod progress;
mod protocol;
mod queries;
mod reading;
mod replays;
pub mod schema;
mod scopes;
mod tasks;
mod triage;

pub use address_book::*;
pub use asking::*;
pub use attachments::*;
pub use audit::*;
pub use calendars::*;
pub use checks::*;
pub use drafts::*;
pub use extracts::*;
pub use finding::*;
pub use intelligence::*;
pub use listings::*;
pub use operations::*;
pub use paging::{DEFAULT_LIST, MAX_CURSOR, MAX_LIST, MAX_OFFSET, Start};
pub use progress::*;
pub use protocol::*;
pub use queries::*;
pub use reading::*;
use replays::digest;
pub use replays::*;
pub use scopes::*;
pub use tasks::*;
pub use triage::*;

use super::backend::Backend;
use super::store::Store;
use std::collections::HashSet;
use std::time::Duration;
use web_time::Instant;

/// The protocol's version: a request of another is refused (`Unsupported`),
/// so a command line newer or older than the app says so rather than being
/// misread. Raised only for a change an older peer would misread; what is
/// added (an operation, an option, a reply's field) is a capability
/// instead (`CAPABILITIES`, `Asked::requires`, `Answered::capabilities`).
pub const PROTOCOL: u32 = 1;

/// The most results a search gives.
pub const MAX_RESULTS: usize = 1000;
/// Results a search gives unless asked for another number.
pub const DEFAULT_RESULTS: usize = 20;
/// The longest search, in bytes.
pub const MAX_QUERY: usize = 1024;
/// The longest account name, address or id asked for, in bytes.
pub const MAX_ACCOUNT: usize = 320;
/// The longest subject of a new message, in bytes.
pub const MAX_SUBJECT: usize = 2048;
/// The longest text of a new message, in bytes.
pub const MAX_BODY: usize = 256 * 1024;
/// The longest text a draft is changed to (`DraftUpdate::body`), in bytes:
/// a draft holds its signature and a reply's quote
/// (`headless_drafts::MAX_QUOTE`) beside what was written.
pub const MAX_DRAFT_BODY: usize = 1024 * 1024;
/// The longest link `picacho open` takes, in bytes.
pub const MAX_LINK: usize = 4096;
/// The most addresses in each of To, Cc and Bcc.
pub const MAX_ADDRESSES: usize = 100;
/// The longest address (or "Name <address>"), in bytes: a header line's
/// length (RFC 5322 §2.1.1).
pub const MAX_ADDRESS: usize = 998;
/// The most files attached to a new message.
pub const MAX_ATTACHMENTS: usize = 64;
/// The longest path of a file to attach, in bytes.
pub const MAX_PATH: usize = 4096;
/// The longest preview given with each result, in characters.
const PREVIEW_CHARS: usize = 200;
/// Characters of each result's text given, when asked for, unless
/// another number is (`SearchRequest::max_body_chars`).
pub const DEFAULT_BODY_CHARS: usize = 2000;
/// The most of each result's text given, in characters.
pub const MAX_BODY_CHARS: usize = 100_000;
/// The most text a page of results gives in all, in characters: later
/// results' text is cut shorter (`Found::body_truncated`), so a page stays
/// well within what the command line reads (16 MiB).
pub const MAX_PAGE_BODY_CHARS: usize = 1_000_000;
/// The longest message id asked for (`ReadRequest::id`), in bytes.
pub const MAX_MESSAGE_ID: usize = 2048;
/// Characters of a message's text `message_get` gives unless another
/// number is asked for.
pub const DEFAULT_READ_CHARS: usize = 100_000;
/// Characters of each message's text `thread_get` gives unless another
/// number is asked for.
pub const DEFAULT_THREAD_CHARS: usize = 20_000;
/// The most of a message's text `message_get` and `thread_get` give, in
/// characters (a conversation's in all: `MAX_PAGE_BODY_CHARS`).
pub const MAX_READ_CHARS: usize = 1_000_000;
/// The most messages of a conversation `thread_get` gives: its first and
/// the newest.
pub const MAX_THREAD_MESSAGES: usize = 100;
/// The most attachments' names given with a message read.
pub const MAX_ATTACHMENT_NAMES: usize = 64;
/// The longest header given with a message read (its recipients, its
/// subject), in characters: past it, it is cut.
pub const MAX_HEADER_CHARS: usize = 4096;
/// The most of the messages an item of `parcels list`, `receipts list` or
/// `trips list` (a booking's) names.
pub const MAX_EXTRACT_MESSAGES: usize = 20;
/// The most of a list in an extracted item (a parcel's orders and
/// products, a trip's confirmation codes).
pub const MAX_EXTRACT_LIST: usize = 20;
/// The longest text of an extracted item's field, in characters (a
/// receipt's merchant, a booking's address, a digest's line).
pub const MAX_EXTRACT_FIELD: usize = 500;
/// The most lines a receipt listed gives.
pub const MAX_RECEIPT_LINES: usize = 100;
/// The most bookings a trip listed gives.
pub const MAX_TRIP_SEGMENTS: usize = 40;
/// The most a page of parcels, receipts or trips holds as JSON, in bytes:
/// a page ends before an item past it (but never before its first), its
/// cursor going on from there, so an answer stays well within what the
/// command line reads (16 MiB).
pub const MAX_EXTRACT_PAGE_BYTES: usize = 4 * 1024 * 1024;
/// The longest summary given, in characters.
pub const MAX_SUMMARY_CHARS: usize = 8000;
/// The longest search of everything (`Request::Find`), in bytes.
pub const MAX_FIND_QUERY: usize = 500;
/// The most results of each kind a search of everything gives, and how
/// many unless asked.
pub const MAX_FIND: usize = 50;
pub const DEFAULT_FIND: usize = 10;
/// The longest stretch of text a result shows, in characters.
pub const MAX_FIND_SNIPPET_CHARS: usize = 300;
/// The longest question asked (`Request::Ask`), in bytes.
pub const MAX_QUESTION: usize = 2000;
/// The longest answer given, in characters.
pub const MAX_ANSWER_CHARS: usize = 16_000;
/// The most sources an answer cites.
pub const MAX_ANSWER_SOURCES: usize = 32;
/// The longest day a digest is asked for by (`YYYY-MM-DD`), in bytes.
pub const MAX_DAY: usize = 10;
/// The most messages a triage command (`message mark`, `move`, `archive`,
/// `trash`, `snooze`) changes at once.
pub const MAX_TRIAGE_IDS: usize = 500;
/// The longest folder `message move` names, in bytes.
pub const MAX_FOLDER_NAME: usize = 1024;
/// How far ahead messages may be snoozed, in seconds (five years).
pub const MAX_SNOOZE_AHEAD: i64 = 5 * 366 * 24 * 60 * 60;
/// The longest undo token, in bytes.
pub const MAX_UNDO_TOKEN: usize = 64;
/// How long a triage command may be undone, in seconds.
pub const UNDO_FOR: i64 = 24 * 60 * 60;
/// The most triage commands kept to be undone: older ones are forgotten.
pub const UNDO_KEPT: usize = 50;
/// The most the kept triage commands hold together, in bytes of JSON:
/// older ones are forgotten past it.
pub const UNDO_KEPT_BYTES: usize = 32 * 1024 * 1024;
/// The longest calendar named (`calendar`: its id or its name), in bytes.
pub const MAX_CALENDAR: usize = 2048;
/// The longest event UID asked for, in bytes.
pub const MAX_EVENT_UID: usize = 1024;
/// The longest time a request writes (`2026-12-24T09:00:00+01:00`), in
/// bytes.
pub const MAX_WHEN: usize = 64;
/// The longest time zone named, in bytes.
pub const MAX_TIME_ZONE: usize = 64;
/// The longest title of an event written, in bytes.
pub const MAX_EVENT_TITLE: usize = 1024;
/// The longest location of an event written, in bytes.
pub const MAX_EVENT_LOCATION: usize = 1024;
/// The longest description of an event written, in bytes.
pub const MAX_EVENT_DESCRIPTION: usize = 64 * 1024;
/// The most days `calendar events` looks over at once.
pub const MAX_EVENT_DAYS: i64 = 366;
/// Days `calendar events` and `calendar freebusy` look over unless told.
pub const DEFAULT_EVENT_DAYS: i64 = 7;
/// The longest event written, in minutes (a year).
pub const MAX_EVENT_MINUTES: u32 = 366 * 24 * 60;
/// How long an event written lasts unless told, in minutes.
pub const DEFAULT_EVENT_MINUTES: u32 = 60;
/// How far from now an event may be written, in seconds (twenty years).
pub const MAX_EVENT_AHEAD: i64 = 20 * 366 * 86_400;
/// The most times events happen that `calendar events` gathers: a range
/// holding more is refused (`too_large`), to be asked in shorter ones.
pub const MAX_EVENT_OCCURRENCES: usize = 100_000;
/// The most characters of an event's title or location given.
pub const MAX_EVENT_FIELD_CHARS: usize = 1000;
/// The most characters of an event's description given.
pub const MAX_EVENT_TEXT_CHARS: usize = 8000;
/// The most guests given with an event.
pub const MAX_EVENT_ATTENDEES: usize = 100;
/// The most people `calendar freebusy` asks the calendar server about.
pub const MAX_FREEBUSY_ATTENDEES: usize = 20;
/// The shortest free time `calendar freebusy` lists unless told, in
/// minutes.
pub const DEFAULT_FREE_MINUTES: u32 = 30;
/// The longest contacts search, in bytes.
pub const MAX_CONTACT_QUERY: usize = 256;
/// The longest contact id asked for, in bytes.
pub const MAX_CONTACT_ID: usize = 1024;
/// The most of each of a contact's lists (addresses, numbers…) given.
pub const MAX_CONTACT_LIST: usize = 50;
/// The most characters of a contact's field given (its name, a line of
/// its address).
pub const MAX_CONTACT_FIELD_CHARS: usize = 1000;
/// The most characters of a contact's note given.
pub const MAX_CONTACT_NOTE_CHARS: usize = 8000;
/// The most members of a group given.
pub const MAX_GROUP_MEMBERS: usize = 1000;
/// The longest title of a task written, in bytes.
pub const MAX_TASK_TITLE: usize = 1024;
/// The longest notes of a task written, in bytes.
pub const MAX_TASK_NOTES: usize = 64 * 1024;
/// The most tags a task written has.
pub const MAX_TASK_TAGS: usize = 20;
/// The longest tag of a task written, in bytes.
pub const MAX_TASK_TAG: usize = 255;
/// The longest task UID asked for, in bytes.
pub const MAX_TASK_UID: usize = 1024;
/// The most characters of a task's title, list's name or tag given.
pub const MAX_TASK_FIELD_CHARS: usize = 1000;
/// The most characters of a task's notes given.
pub const MAX_TASK_NOTES_CHARS: usize = 8000;
/// The most messages the local full-text index is asked for at once.
const MAX_CANDIDATES: usize = 20_000;
/// Messages read from the store at a time when a search looks through all
/// of them (no words to look up).
const SCAN_BATCH: usize = 1000;

/// Before a launch request for a new message the command line asked for
/// (`Compose`'s JSON, `Compose::to_request`). Never accepted from a link or
/// the command line's own arguments: only from the socket, and from the
/// handover file the background process writes (`launch::save_pending`).
pub const COMPOSE_REQUEST: &str = "compose:";

/// The longest idempotency key, in bytes.
pub const MAX_IDEMPOTENCY_KEY: usize = 128;
/// The most capabilities a request may require (`Asked::requires`).
pub const MAX_REQUIRES: usize = 32;
/// The longest capability's name, in bytes.
pub const MAX_CAPABILITY: usize = 64;
/// The most capabilities read from an answer (`Answered::capabilities`).
pub const MAX_CAPABILITIES: usize = 256;
/// The most idempotency keys a process remembers (`Replays`).
const MAX_REPLAYS: usize = 256;
/// How long an idempotency key's answer is remembered (in the process,
/// and in the store's `automation_replays`).
const REPLAY_FOR: Duration = Duration::from_secs(24 * 60 * 60);
/// The most idempotency keys' answers the store keeps.
pub const REPLAYS_KEPT: usize = 1000;
/// The most bytes of answers the store keeps for idempotency keys together.
pub const REPLAYS_KEPT_BYTES: usize = 16 * 1024 * 1024;
/// The longest answer the store keeps for an idempotency key, in bytes of
/// JSON; a longer one is remembered by the process alone.
const MAX_KEPT_REPLAY: usize = 1024 * 1024;

/// The version of what the command line prints for other programs
/// (`Envelope`): raised when a field's meaning changes or one goes away,
/// not when one is added.
pub const SCHEMA_VERSION: u32 = 1;

/// Where a request is answered: the window's process, the background
/// process, or the command line's own (Picacho not running).
pub trait Host: Send + Sync {
    fn store(&self) -> &Store;
    /// Which process it is, as `picacho status` says.
    fn answerer(&self) -> Answerer;
    /// Locks Picacho, as Lock Now does.
    fn lock(&self) -> Reply;
    /// Checks the accounts (`ids`; all of them for `None`) for new mail now.
    fn sync(&self, ids: Option<Vec<String>>) -> Reply;
    /// As `sync`, telling `each` of every account as it is done (a
    /// session's progress; where a host can't tell, all at the end), and
    /// stopping between accounts once `cancel` says so
    /// (`Failure::Cancelled`; where a host can't stop, it finishes).
    fn sync_reporting(&self, ids: Option<Vec<String>>, each: &OnAccount, cancel: &Cancel) -> Reply {
        let _ = (each, cancel);
        self.sync(ids)
    }
    /// Queues a launch request (`launch::push`) and shows the window, which
    /// takes it. False when there's no window to show it.
    fn open(&self, request: String) -> bool;
    /// The backend drafts are written with (`drafts`), in this process:
    /// `None` where there is none, and drafts are answered as unavailable.
    fn backend(&self) -> Option<&Backend> {
        None
    }
    /// The drafts the person has before them in a window now (open in a
    /// composer, or deleted with Undo still offered), which programs may
    /// not change; `None` when a window couldn't say in time. None where
    /// no window runs.
    fn drafts_in_use(&self) -> Option<HashSet<String>> {
        Some(HashSet::new())
    }
    /// A program wrote, changed or deleted one of `account`'s drafts: it
    /// is taken to the server's Drafts folder (by the window, which shows
    /// it too; by the background monitor's next pass; or, answering with
    /// no Picacho running, before the command line's process ends).
    fn drafts_changed(&self, _account: &str) {}
    /// A program marked, moved or snoozed some of `accounts`' mail (or
    /// put it back): a window lists it as it is now, the widgets count it.
    fn mail_changed(&self, _accounts: &[String]) {}
    /// A program added or changed an event (`calendars`), or added or
    /// completed a task (`tasks`): a window shows the calendar and tasks as
    /// they are now, the widgets list them.
    fn calendar_changed(&self) {}
}

/// Answers `asked` (checked again here) where `host` runs: refused unless
/// its client and its operation's tier are allowed (`Gate::admit`), then a
/// dry run's plan, the answer first given to its idempotency key, or what
/// doing it came to. Whatever it comes to is recorded in the log
/// (`audit::record_answer`).
pub fn answer(host: &dyn Host, asked: Asked) -> Reply {
    answer_reporting(host, asked, &Watch::unwatched())
}

/// As `answer`, telling `watch` how far it has got (`Progress`: a check's
/// accounts as each is done), and not doing it once `watch` says it was
/// cancelled (`Failure::Cancelled`; a check stops between accounts, and a
/// change already under way finishes).
pub fn answer_reporting(host: &dyn Host, asked: Asked, watch: &Watch) -> Reply {
    // A fingerprint gives nothing of what was read: not recorded, so a
    // resource watched doesn't fill Agent Activity. `Asked::checked` keeps
    // it to what changes nothing.
    if asked.fingerprint {
        return fingerprinted(respond(host, asked, watch));
    }
    let client = asked.client;
    let command = asked.request.operation().command;
    // Only the account named is kept of the request: never its words,
    // subject, text, recipients or files.
    let named = named_account(&asked.request);
    let reply = respond(host, asked, watch);
    record_answer(host.store(), client, command, named.as_deref(), &reply);
    reply
}

/// The key this process's fingerprints are made under: random, never
/// written anywhere, so a fingerprint can't be guessed back into what it
/// was made of.
fn fingerprint_key() -> &'static [u8; 32] {
    static KEY: std::sync::OnceLock<[u8; 32]> = std::sync::OnceLock::new();
    KEY.get_or_init(rand::random)
}

/// `reply` as `Reply::Fingerprint` (a failure as it is).
pub(crate) fn fingerprinted(reply: Reply) -> Reply {
    use hmac::Mac as _;
    let Some(data) = reply.data() else {
        return reply;
    };
    let mut mac = <hmac::Hmac<sha2::Sha256> as hmac::KeyInit>::new_from_slice(fingerprint_key())
        .expect("any key length");
    mac.update(&serde_json::to_vec(&data).unwrap_or_default());
    let fingerprint = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Reply::Fingerprint { fingerprint }
}

/// What `answer` answers.
fn respond(host: &dyn Host, asked: Asked, watch: &Watch) -> Reply {
    let Asked {
        request,
        dry_run,
        idempotency_key,
        non_interactive,
        client,
        unconfirmed,
        ..
    } = match asked.checked() {
        Ok(asked) => asked,
        Err(reply) => return reply,
    };
    let gate = Gate::load(host.store(), client);
    if let Err(reply) = gate.admit(request.scope()) {
        return reply;
    }
    // The App Lock, before anything else is looked at: each operation
    // checks it too, and this keeps one added without that check from
    // reading or changing mail behind the lock.
    if refused_while_locked(&request) && super::applock::locked_now(host.store()) {
        return Reply::failed(Failure::Locked, "");
    }
    // Told only to be recorded: never done.
    match unconfirmed {
        Some(Unconfirmed::Declined) => return Reply::failed(Failure::Declined, ""),
        Some(Unconfirmed::Required) => return Reply::failed(Failure::ConfirmationRequired, ""),
        None => {}
    }
    // Files to attach checked again where the store is: never in its own
    // folders, wherever those are.
    let files = match &request {
        Request::Compose(c) => Some(&c.attachments),
        Request::DraftCreate(d) => Some(&d.attachments),
        Request::DraftUpdate(d) => d.attachments.as_ref(),
        _ => None,
    };
    if let Some(files) = files
        && let Err(reply) = attachable_files(&path_rules(host.store()), files.clone())
    {
        return reply;
    }
    if dry_run {
        if let Err(reply) = plan_draft(host, &gate, &request) {
            return reply;
        }
        // A triage command's plan says what doing it would come to.
        if let Some(planned) = plan_triage(host, &gate, &request) {
            return planned.unwrap_or_else(|e| e);
        }
        // A calendar's or contacts' request is checked as doing it would
        // check it; an event written is given as it would be saved.
        if let Some(planned) = plan_pim(host, &gate, &request) {
            return planned.unwrap_or_else(|e| e);
        }
        // A task's request is checked as doing it would check it; a task
        // added (or action items added as tasks) given as it would be saved.
        if let Some(planned) = plan_tasks(host, &gate, &request) {
            return planned.unwrap_or_else(|e| e);
        }
        return plan(host.store(), &gate, request, non_interactive).unwrap_or_else(|e| e);
    }
    // Only changes are remembered: asking again for counts or a search
    // answers with what's true now.
    let Some(key) = idempotency_key.filter(|_| request.changes_something()) else {
        return perform_unless_cancelled(host, &gate, request, non_interactive, None, watch);
    };
    let digest = digest(&request, non_interactive);
    let replays = Replays::global();
    let now = (Instant::now(), chrono::Utc::now().timestamp());
    let pending = match replays.begin_in(Some(host.store()), &key, digest, now) {
        Begun::Fresh(pending) => pending,
        Begun::Replay(reply) => return reply,
        Begun::InProgress => return Reply::failed(Failure::InProgress, ""),
        Begun::Reused => return Reply::failed(Failure::KeyReused, ""),
        Begun::Unknown(error) => return Reply::failed(Failure::Internal, error),
    };
    let reply = perform_unless_cancelled(host, &gate, request, non_interactive, Some(&key), watch);
    pending.finish(&reply);
    reply
}

/// What a dry run of `request` answers: the checks doing it would make
/// first (the accounts it names among those programs see, the lock, the
/// search's permission), then the request itself, without doing it.
fn plan(
    store: &Store,
    gate: &Gate,
    request: Request,
    non_interactive: bool,
) -> Result<Reply, Reply> {
    let internal = |e: anyhow::Error| Reply::failed(Failure::Internal, format!("{e:#}"));
    let named = match &request {
        Request::Unread { account } | Request::Sync { account } => account.as_deref(),
        Request::Search(s) => {
            search_allowed(store, gate, s)?;
            s.account.as_deref()
        }
        Request::Folders(f) => f.account.as_deref(),
        Request::Status {} | Request::Accounts(_) | Request::Workspaces(_) => None,
        Request::Lock {} => {
            if !super::applock::LockSettings::load(store).enabled() {
                return Err(Reply::failed(Failure::LockOff, ""));
            }
            None
        }
        Request::Hello {} => None,
        // The message must be one programs may read, now.
        Request::MessageGet(r) | Request::ThreadGet(r) => {
            reading_allowed(store, gate)?;
            visible_message(store, gate, &r.id)?;
            None
        }
        Request::AttachmentList(r) => {
            reading_allowed(store, gate)?;
            visible_message(store, gate, &r.id)?;
            None
        }
        // Everything saving it would check but reading the source: the
        // attachment, its size as listed, and where it would go.
        Request::AttachmentSave(r) => {
            prepare_save(store, gate, r, true)?;
            None
        }
        Request::Compose(c) => {
            if non_interactive && super::applock::locked_now(store) {
                return Err(Reply::failed(Failure::Locked, ""));
            }
            c.from.as_deref()
        }
        // The conversation's message must be one programs may read, now.
        Request::SummaryGet(r) => {
            reading_allowed(store, gate)?;
            visible_message(store, gate, &r.id)?;
            None
        }
        // Added as tasks, `tasks::plan_tasks` answers its dry run.
        Request::ActionItemsExtract(r) => {
            reading_allowed(store, gate)?;
            visible_message(store, gate, &r.id)?;
            None
        }
        Request::DigestShow(d) => {
            reading_allowed(store, gate)?;
            d.account.as_deref()
        }
        Request::Ask(a) => {
            reading_allowed(store, gate)?;
            a.account.as_deref()
        }
        Request::Find(f) => {
            reading_allowed(store, gate)?;
            f.account.as_deref()
        }
        Request::ParcelsList(l) | Request::ReceiptsList(l) => {
            reading_allowed(store, gate)?;
            l.account.as_deref()
        }
        Request::TripsList(t) => {
            reading_allowed(store, gate)?;
            t.account.as_deref()
        }
        // Checked by `drafts::plan_draft` already, and triage commands by
        // `triage::plan_triage`, which answers their dry runs itself, as
        // `calendars::plan_pim` does calendars' and contacts'.
        Request::CalendarList(_)
        | Request::CalendarEvents(_)
        | Request::CalendarFreebusy(_)
        | Request::CalendarEventCreate(_)
        | Request::CalendarEventUpdate(_)
        | Request::ContactsSearch(_)
        | Request::ContactsGet(_) => None,
        // Answered by `tasks::plan_tasks`.
        Request::TasksList(_) | Request::TasksAdd(_) | Request::TasksComplete(_) => None,
        Request::DraftCreate(_)
        | Request::DraftList(_)
        | Request::DraftUpdate(_)
        | Request::DraftDelete(_)
        | Request::MessageMark(_)
        | Request::MessageMove(_)
        | Request::MessageArchive(_)
        | Request::MessageTrash(_)
        | Request::MessageSnooze(_)
        | Request::MessageUndo(_) => None,
        Request::Open(_) => {
            if non_interactive && super::applock::locked_now(store) {
                return Err(Reply::failed(Failure::Locked, ""));
            }
            None
        }
    };
    if let Some(key) = named {
        let accounts = store.accounts().map_err(internal)?;
        if gate.find(&accounts, key).is_none() {
            return Err(Reply::failed(Failure::NoSuchAccount, clean(key)));
        }
    }
    Ok(Reply::dry_run(request))
}

/// Does `request` (checked, and admitted by `gate`) where `host` runs;
/// `key` is the idempotency key it came with, if any (an event written
/// is named after it, so asking again in another process finds it);
/// not done once `watch` says it was cancelled, the last moment nothing
/// has been done yet.
fn perform_unless_cancelled(
    host: &dyn Host,
    gate: &Gate,
    request: Request,
    non_interactive: bool,
    key: Option<&str>,
    watch: &Watch,
) -> Reply {
    if watch.cancelled() {
        return Reply::failed(Failure::Cancelled, "");
    }
    perform(host, gate, request, non_interactive, key, watch)
}

/// Does `request` (checked, and admitted by `gate`) where `host` runs;
/// `key` is the idempotency key it came with, if any (an event written
/// is named after it, so asking again in another process finds it).
/// `watch` hears how far a check has got, and may stop it.
fn perform(
    host: &dyn Host,
    gate: &Gate,
    request: Request,
    non_interactive: bool,
    key: Option<&str>,
    watch: &Watch,
) -> Reply {
    let store = host.store();
    match request {
        Request::Unread { account } => {
            unread(store, gate, account.as_deref()).unwrap_or_else(|e| e)
        }
        Request::Search(asked) => search(store, gate, &asked).unwrap_or_else(|e| e),
        Request::Sync { account } => {
            let accounts = match store.accounts() {
                Ok(accounts) => accounts,
                Err(e) => return Reply::failed(Failure::Internal, format!("{e:#}")),
            };
            let ids = match account {
                // Every account programs see: all of them, unless the
                // allowlist leaves some out.
                None if gate.accounts(&accounts).len() == accounts.len() => None,
                None => Some(
                    gate.accounts(&accounts)
                        .into_iter()
                        .map(|a| a.id.clone())
                        .collect::<Vec<_>>(),
                ),
                Some(key) => match gate.find(&accounts, &key) {
                    Some(a) => Some(vec![a.id.clone()]),
                    None => return Reply::failed(Failure::NoSuchAccount, clean(&key)),
                },
            };
            if ids.as_ref().is_some_and(Vec::is_empty) {
                return Reply::Synced {
                    accounts: Vec::new(),
                };
            }
            let total = ids.as_ref().map_or(accounts.len(), Vec::len);
            host.sync_reporting(ids, &counting(watch.report(), total), watch.cancel())
        }
        Request::Lock {} => host.lock(),
        Request::Hello {} => Reply::Hello(Hello::here()),
        Request::Status {} => status(store, gate, host.answerer()).unwrap_or_else(|e| e),
        Request::Accounts(asked) => accounts(store, gate, &asked).unwrap_or_else(|e| e),
        Request::Folders(asked) => folders(store, gate, &asked).unwrap_or_else(|e| e),
        Request::Workspaces(asked) => workspaces(store, gate, &asked).unwrap_or_else(|e| e),
        Request::MessageGet(asked) => message_get(store, gate, &asked).unwrap_or_else(|e| e),
        Request::ThreadGet(asked) => thread_get(store, gate, &asked).unwrap_or_else(|e| e),
        Request::AttachmentList(asked) => {
            attachment_list(store, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::AttachmentSave(asked) => {
            attachment_save(store, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::SummaryGet(asked) => summary_get(store, gate, &asked).unwrap_or_else(|e| e),
        Request::DigestShow(asked) => digest_show(store, gate, &asked).unwrap_or_else(|e| e),
        Request::Ask(asked) => ask_inbox(host, gate, &asked, watch).unwrap_or_else(|e| e),
        Request::Find(asked) => find(host, gate, &asked).unwrap_or_else(|e| e),
        Request::ActionItemsExtract(asked) if asked.add_tasks => {
            action_items_add_tasks(host, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::ActionItemsExtract(asked) => {
            action_items_extract(store, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::ParcelsList(asked) => parcels_list(store, gate, &asked).unwrap_or_else(|e| e),
        Request::ReceiptsList(asked) => receipts_list(store, gate, &asked).unwrap_or_else(|e| e),
        Request::TripsList(asked) => trips_list(store, gate, &asked).unwrap_or_else(|e| e),
        Request::DraftCreate(asked) => draft_create(host, gate, asked).unwrap_or_else(|e| e),
        Request::DraftList(asked) => draft_list(host, gate, &asked).unwrap_or_else(|e| e),
        Request::DraftUpdate(asked) => draft_update(host, gate, asked).unwrap_or_else(|e| e),
        Request::DraftDelete(asked) => draft_delete(host, gate, &asked).unwrap_or_else(|e| e),
        Request::Open(asked) => open(host, gate, &asked, non_interactive),
        Request::CalendarList(asked) => calendar_list(host, gate, &asked).unwrap_or_else(|e| e),
        Request::CalendarEvents(asked) => calendar_events(host, gate, &asked).unwrap_or_else(|e| e),
        Request::CalendarFreebusy(asked) => {
            calendar_freebusy(host, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::CalendarEventCreate(asked) => {
            calendar_event_create(host, gate, &asked, key).unwrap_or_else(|e| e)
        }
        Request::CalendarEventUpdate(asked) => {
            calendar_event_update(host, gate, &asked).unwrap_or_else(|e| e)
        }
        Request::ContactsSearch(asked) => contacts_search(host, gate, &asked).unwrap_or_else(|e| e),
        Request::ContactsGet(asked) => contacts_get(host, gate, &asked).unwrap_or_else(|e| e),
        Request::TasksList(asked) => tasks_list(host, gate, &asked).unwrap_or_else(|e| e),
        Request::TasksAdd(asked) => tasks_add(host, gate, &asked, key).unwrap_or_else(|e| e),
        Request::TasksComplete(asked) => tasks_complete(host, gate, &asked).unwrap_or_else(|e| e),
        triaging @ (Request::MessageMark(_)
        | Request::MessageMove(_)
        | Request::MessageArchive(_)
        | Request::MessageTrash(_)
        | Request::MessageSnooze(_)
        | Request::MessageUndo(_)) => triage(host, gate, &triaging).unwrap_or_else(|e| e),
        Request::Compose(mut compose) => {
            if let Some(key) = compose.from.as_deref() {
                match store.accounts() {
                    // Named by id from here on, so the window opens the
                    // account found among those programs see, not another
                    // of the same name.
                    Ok(accounts) => match gate.find(&accounts, key) {
                        Some(a) => compose.from = Some(a.id.clone()),
                        None => return Reply::failed(Failure::NoSuchAccount, clean(key)),
                    },
                    Err(e) => return Reply::failed(Failure::Internal, format!("{e:#}")),
                }
            }
            // Waiting for someone to unlock Picacho is waiting for a person.
            if non_interactive && super::applock::locked_now(store) {
                return Reply::failed(Failure::Locked, "");
            }
            if host.open(compose.to_request()) {
                Reply::Composing {
                    waits_for_unlock: super::applock::locked_now(store),
                }
            } else {
                Reply::failed(Failure::Unavailable, "")
            }
        }
    }
}

#[cfg(test)]
#[path = "requests_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "automation_tests.rs"]
mod options_tests;

#[cfg(test)]
#[path = "conformance_tests.rs"]
pub(crate) mod conformance;
