//! The requests and replies as the socket carries them (`Asked`,
//! `Answered`), and the envelope the command line prints (`Envelope`).
use super::*;
use crate::manage::model::Account;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A request and the protocol it is written in, with how to answer it.
/// The options are left out when unset, so a plain request still reaches
/// a Picacho from before them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    pub v: u32,
    pub request: Request,
    /// Checked and its accounts looked up, but not done (`Reply::DryRun`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
    /// A change asked again with the same key is answered as the first
    /// time, not done again (`Replays`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Refused rather than left waiting for a person.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub non_interactive: bool,
    /// The capabilities answering it needs (`CAPABILITIES`): a Picacho
    /// lacking one refuses it as `Unsupported`, naming those it lacks,
    /// rather than misreading it. Only those beyond `BASELINE` are written
    /// (`write`), so a request any Picacho takes is written as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// Who asks (`Client`): the command line unless said, so it is
    /// written only for another (and then requires `protocol.client`).
    #[serde(default, skip_serializing_if = "Client::is_cli")]
    pub client: Client,
    /// A change the person didn't allow (an MCP server asked them), told
    /// so Agent Activity records it: never done, answered
    /// `Failure::Declined` or `Failure::ConfirmationRequired` once admitted.
    /// Requires `protocol.confirmation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unconfirmed: Option<Unconfirmed>,
    /// Answered with a keyed fingerprint of the reply alone
    /// (`Reply::Fingerprint`), not recorded in Agent Activity as it gives
    /// nothing of what it read: an MCP server telling whether a resource
    /// it watches changed. Only for what changes nothing. Requires
    /// `protocol.fingerprint`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fingerprint: bool,
}

/// Why a change wasn't done (`Asked::unconfirmed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unconfirmed {
    /// The person declined it, cancelled, or didn't answer in time.
    Declined,
    /// It needed the person's confirmation, and they couldn't be asked.
    Required,
}

impl Asked {
    /// `request`, in this protocol, with no options.
    pub fn new(request: Request) -> Self {
        Self {
            v: PROTOCOL,
            request,
            dry_run: false,
            idempotency_key: None,
            non_interactive: false,
            requires: Vec::new(),
            client: Client::Cli,
            unconfirmed: None,
            fingerprint: false,
        }
    }

    /// The request, if it and its options keep to every limit, and this
    /// Picacho has every capability it requires.
    pub fn checked(mut self) -> Result<Self, Reply> {
        if let Some(key) = &self.idempotency_key
            && !idempotency_key_ok(key)
        {
            return Err(Reply::failed(Failure::BadRequest, "idempotency_key"));
        }
        check_requires(&self.requires)?;
        self.request = self.request.checked()?;
        // A fingerprint isn't recorded: never for a change (a change not
        // allowed is one), nor for a search.
        if self.fingerprint
            && (self.request.changes_something() || self.dry_run || !self.request.fingerprintable())
        {
            return Err(Reply::failed(Failure::BadRequest, "fingerprint"));
        }
        if self.unconfirmed.is_some() && !self.request.changes_something() {
            return Err(Reply::failed(Failure::BadRequest, "unconfirmed"));
        }
        Ok(self)
    }

    /// The capabilities answering it needs that a Picacho from before
    /// capabilities may lack: its operation's, its fields' and its
    /// options', beyond `BASELINE`, each once, sorted.
    pub fn requirements(&self) -> Vec<String> {
        let operation = self
            .request
            .operation()
            .capability
            .into_iter()
            .chain(self.request.field_capabilities());
        let options = OPTIONS
            .iter()
            .filter(|o| o.used_by(self))
            .map(|o| o.capability);
        let client = (!self.client.is_cli()).then_some("protocol.client");
        let unconfirmed = self
            .unconfirmed
            .is_some()
            .then_some("protocol.confirmation");
        let fingerprint = self.fingerprint.then_some("protocol.fingerprint");
        let mut needed: Vec<String> = operation
            .into_iter()
            .chain(options)
            .chain(client)
            .chain(unconfirmed)
            .chain(fingerprint)
            .chain(self.requires.iter().map(String::as_str))
            .filter(|c| !BASELINE.contains(c))
            .map(str::to_owned)
            .collect();
        needed.sort();
        needed.dedup();
        needed
    }
}

/// Refuses `requires` unless it is a short list of capabilities' names
/// (`capability_name_ok`), every one of which this Picacho has: those it
/// lacks are named in the reply, separated by spaces.
pub fn check_requires(requires: &[String]) -> Result<(), Reply> {
    if requires.len() > MAX_REQUIRES || !requires.iter().all(|c| capability_name_ok(c)) {
        return Err(Reply::failed(Failure::BadRequest, "requires"));
    }
    let missing: Vec<&str> = requires
        .iter()
        .map(String::as_str)
        .filter(|c| !CAPABILITIES.contains(c))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(Reply::failed(Failure::Unsupported, missing.join(" ")))
    }
}

/// Whether `name` can name a capability: 1 to `MAX_CAPABILITY` lowercase
/// ASCII letters, digits, `_` and `.` (`operation.search`).
pub fn capability_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_CAPABILITY
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.'))
}

impl From<Request> for Asked {
    fn from(request: Request) -> Self {
        Self::new(request)
    }
}

impl From<&Request> for Asked {
    fn from(request: &Request) -> Self {
        Self::new(request.clone())
    }
}

/// Whether `key` can be an idempotency key: 1 to `MAX_IDEMPOTENCY_KEY`
/// ASCII letters, digits and `-`, `_`, `.`, `:` (a UUID, a job's name and
/// number).
pub fn idempotency_key_ok(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_IDEMPOTENCY_KEY
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

/// A reply and the protocol it is written in, with what the Picacho that
/// answered can do. A command line from before capabilities reads it as
/// before: nothing in it refuses fields it doesn't know.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answered {
    pub v: u32,
    pub reply: Reply,
    /// The answering Picacho's `CAPABILITIES`; none from a Picacho from
    /// before them, which has `BASELINE`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,
}

impl Answered {
    /// `reply`, in this protocol, with this Picacho's capabilities.
    pub fn new(reply: Reply) -> Self {
        Self {
            v: PROTOCOL,
            reply,
            capabilities: CAPABILITIES.iter().map(|c| (*c).to_owned()).collect(),
        }
    }

    /// The capabilities the answering Picacho says it has, as far as they
    /// can be names (at most `MAX_CAPABILITIES`), or `BASELINE` when it
    /// says none.
    pub fn peer_capabilities(&self) -> Vec<String> {
        if self.capabilities.is_empty() {
            return BASELINE.iter().map(|c| (*c).to_owned()).collect();
        }
        self.capabilities
            .iter()
            .filter(|c| capability_name_ok(c))
            .take(MAX_CAPABILITIES)
            .cloned()
            .collect()
    }
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    /// Unread inbox mail: every account's, or one's.
    Unread {
        #[serde(default)]
        account: Option<String>,
    },
    /// Mail matching a search, newest first.
    Search(SearchRequest),
    /// Checks for new mail now: every account, or one.
    Sync {
        #[serde(default)]
        account: Option<String>,
    },
    /// Locks Picacho (when the app lock is on). Braced, so a request with
    /// more in it is refused as any other's is.
    Lock {},
    /// Opens a new message in the window.
    Compose(Compose),
    /// What this Picacho is and can do (`Reply::Hello`): its version and
    /// capabilities, for a command line to tell what it may ask.
    Hello {},
    /// How Picacho is now (`Reply::Status`): which process answered, the
    /// lock, the tier for programs, and the accounts and unread mail where
    /// the tier lets programs count them.
    Status {},
    /// The accounts programs see, a page at a time.
    Accounts(ListRequest),
    /// The folders of the accounts programs see (or one's), but those kept
    /// from programs, a page at a time.
    Folders(FoldersRequest),
    /// The workspaces, a page at a time.
    Workspaces(ListRequest),
    /// One message, with what it says (`Reply::Message`).
    MessageGet(ReadRequest),
    /// The conversation a message is in, each message with what it says
    /// (`Reply::Thread`).
    ThreadGet(ReadRequest),
    /// A message's attachments (`Reply::Attachments`).
    AttachmentList(AttachmentListRequest),
    /// One of a message's attachments saved as a file
    /// (`Reply::AttachmentSaved`).
    AttachmentSave(AttachmentSaveRequest),
    /// The summary kept of the conversation a message is in
    /// (`Reply::ThreadSummary`).
    SummaryGet(ThreadRequest),
    /// A daily digest kept (`Reply::Digest`).
    DigestShow(DigestRequest),
    /// A question answered from the mail and events programs may read,
    /// with the sources it cites (`Reply::Answer`).
    Ask(AskRequest),
    /// Mail, attachments, events, tasks and contacts holding words, ranked
    /// together (`Reply::Results`).
    Find(FindRequest),
    /// The deadlines and action items in the conversation a message is in
    /// (`Reply::ActionItems`), added as tasks where asked
    /// (`ActionItemsRequest::add_tasks`).
    ActionItemsExtract(ActionItemsRequest),
    /// The parcels mail tells of, a page at a time (`Reply::Parcels`).
    ParcelsList(ExtractsRequest),
    /// The receipts in mail, a page at a time (`Reply::Receipts`).
    ReceiptsList(ExtractsRequest),
    /// The trips mail tells of, a page at a time (`Reply::Trips`).
    TripsList(TripsRequest),
    /// A new draft, or a reply to a message, saved in Drafts and never
    /// sent (`Reply::DraftCreated`).
    DraftCreate(DraftCreate),
    /// The drafts programs see, newest first, a page at a time
    /// (`Reply::Drafts`).
    DraftList(DraftListRequest),
    /// A draft changed: its recipients, subject, text or files
    /// (`Reply::DraftUpdated`).
    DraftUpdate(DraftUpdate),
    /// A draft deleted, here and on its server (`Reply::DraftDeleted`).
    DraftDelete(DraftRequest),
    /// A draft opened in Picacho's window for the person to review and
    /// send (`Reply::Opened`).
    Open(OpenRequest),
    /// Messages marked read or unread, starred or unstarred
    /// (`Reply::Marked`).
    MessageMark(MarkRequest),
    /// Messages moved to another folder (`Reply::Moved`).
    MessageMove(MoveRequest),
    /// Messages archived (`Reply::Archived`).
    MessageArchive(MessagesRequest),
    /// Messages moved to Trash, never deleted for good (`Reply::Trashed`).
    MessageTrash(MessagesRequest),
    /// Messages snoozed until a time, when they come back to the inbox
    /// (`Reply::Snoozed`).
    MessageSnooze(SnoozeRequest),
    /// What a triage command did put back, by the token its answer gave
    /// (`Reply::Undone`).
    MessageUndo(UndoRequest),
    /// The calendars programs see, a page at a time (`Reply::Calendars`).
    CalendarList(ListRequest),
    /// The events between two times, each repeat on its own, soonest
    /// first, a page at a time (`Reply::Events`).
    CalendarEvents(EventsRequest),
    /// When you're busy and free between two times, and when others are as
    /// the calendar server says (`Reply::FreeBusy`).
    CalendarFreebusy(FreeBusyRequest),
    /// A new event, without guests (`Reply::CalendarEventCreated`).
    CalendarEventCreate(EventCreate),
    /// An event of yours without guests changed
    /// (`Reply::CalendarEventUpdated`).
    CalendarEventUpdate(EventUpdate),
    /// The contacts matching a search, by name, a page at a time
    /// (`Reply::Contacts`).
    ContactsSearch(ContactsSearchRequest),
    /// One contact, all of it programs may read (`Reply::Contact`).
    ContactsGet(ContactRequest),
    /// The tasks programs see, still to do or done lately, a page at a
    /// time (`Reply::Tasks`).
    TasksList(TasksListRequest),
    /// A new task (`Reply::TaskAdded`).
    TasksAdd(TaskAdd),
    /// A task marked done (`Reply::TaskCompleted`).
    TasksComplete(TaskRequest),
}

/// When tasks listed are due (`TasksListRequest::due`), as the Tasks view
/// groups them, by this computer's date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DueFilter {
    /// Before today.
    Overdue,
    Today,
    /// After today.
    Upcoming,
    /// With no due date.
    Someday,
}

impl DueFilter {
    /// Every filter, as named in JSON.
    pub const ALL: [DueFilter; 4] = [
        DueFilter::Overdue,
        DueFilter::Today,
        DueFilter::Upcoming,
        DueFilter::Someday,
    ];

    /// The filter `name` (`overdue`…) names, case aside.
    pub fn named(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|f| f.name().eq_ignore_ascii_case(name))
    }

    /// Its name as written in JSON.
    pub fn name(self) -> &'static str {
        match self {
            DueFilter::Overdue => "overdue",
            DueFilter::Today => "today",
            DueFilter::Upcoming => "upcoming",
            DueFilter::Someday => "someday",
        }
    }
}

/// A page of tasks (`Request::TasksList`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TasksListRequest {
    /// One list's tasks: its id (`TaskInfo::list`) or its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
    /// The tasks done lately (the Completed history, newest first)
    /// instead of those still to do.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub completed: bool,
    /// Only those due so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<DueFilter>,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for TasksListRequest {
    fn default() -> Self {
        Self {
            list: None,
            completed: false,
            due: None,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl TasksListRequest {
    /// What it asks, its paging aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "tasks_list",
            self.list.as_deref().unwrap_or_default().trim(),
            if self.completed { "completed" } else { "" },
            self.due.map(DueFilter::name).unwrap_or_default(),
        ])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "tasks_list",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// A new task (`Request::TasksAdd`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskAdd {
    pub title: String,
    /// More about it; line breaks kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// When it's due: a date (`2026-12-24`) for a day alone, else a date
    /// and time here, RFC 3339 or Unix seconds. None unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<String>,
    /// The list it goes in (its id or name): its parent's for a subtask,
    /// else where new tasks go, unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
    /// 1 the highest … 9 the lowest; 0 or left out: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<u8>,
    /// Its tags, at most `MAX_TASK_TAGS`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The task it's part of (its UID), for a subtask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

/// A task (`Request::TasksComplete`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRequest {
    /// Its UID, as `tasks list` gives it.
    pub uid: String,
}

/// The conversation a message is in, read for its deadlines and action
/// items (`Request::ActionItemsExtract`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionItemsRequest {
    /// A message of the conversation: its id, as a search's results give it.
    pub id: String,
    /// Each item that isn't a task yet becomes one, linking back to its
    /// message (`Reply::ActionItems::tasks`): needs `pim_write`. Left out
    /// when unset, so a plain request still reaches a Picacho from before
    /// it (`action_items_extract.add_tasks`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub add_tasks: bool,
    /// With `add_tasks`: the list they go in (its id or name); where new
    /// tasks go unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<String>,
}

/// A page of the events between two times (`Request::CalendarEvents`).
/// Times are written as `parse_when` reads them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsRequest {
    /// From when: a date (`2026-12-24`: that day's start here), a date and
    /// time here (`2026-12-24T09:00`), RFC 3339 or Unix seconds. The start
    /// of today unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Until when, as `from`; a date alone is the end of that day.
    /// `DEFAULT_EVENT_DAYS` after `from` unless given, at most
    /// `MAX_EVENT_DAYS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// One calendar's events: its id (`CalendarInfo::id`) or its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for EventsRequest {
    fn default() -> Self {
        Self {
            from: None,
            to: None,
            calendar: None,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl EventsRequest {
    /// What it asks, its paging aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "calendar_events",
            self.from.as_deref().unwrap_or_default().trim(),
            self.to.as_deref().unwrap_or_default().trim(),
            self.calendar.as_deref().unwrap_or_default().trim(),
        ])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "calendar_events",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// When you're busy and free (`Request::CalendarFreebusy`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeBusyRequest {
    /// From when, as `EventsRequest::from`; now unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Until when, as `EventsRequest::to`; `DEFAULT_EVENT_DAYS` after
    /// `from` unless given, at most `scheduling::MOST_DAYS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Other people (addresses) whose busy times the calendar server is
    /// asked for, at most `MAX_FREEBUSY_ATTENDEES`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attendees: Vec<String>,
    /// The account asking the server about `attendees` (its id, address or
    /// name): the calendar's account, else the first programs see, unless
    /// given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The shortest free time listed, in minutes (`DEFAULT_FREE_MINUTES`
    /// unless given; brought within 15 minutes and 12 hours).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_minutes: Option<u32>,
}

/// A new event (`Request::CalendarEventCreate`): yours alone, with no
/// guests, so nothing is sent to anyone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventCreate {
    /// The calendar it goes in (its id or name); the one new events go to
    /// unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    pub title: String,
    /// When it starts: a date (`2026-12-24`) for an all-day event, else a
    /// date and time (in `time_zone`, else here), RFC 3339 or Unix seconds.
    pub start: String,
    /// When it ends, written as `start` is (an all-day event's last day);
    /// not with `duration_minutes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// How long it lasts (`DEFAULT_EVENT_MINUTES` for a timed event, a day
    /// for an all-day one, unless `end` or this is given).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<u32>,
    /// The zone its times are in and kept in (an IANA name, or a city):
    /// this computer's unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// It makes you busy (true) or shows you free (false); as the calendar
    /// has it unless given (busy, an all-day event free).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<bool>,
}

/// An event changed (`Request::CalendarEventUpdate`): what is given
/// replaces what it had; what is left out stays. Only an event of yours
/// without guests, so nothing is sent to anyone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventUpdate {
    /// The event's UID, as `calendar events` gives it (a repeating event's
    /// whole series).
    pub uid: String,
    /// Another calendar to move it to (its id or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// As `EventCreate::start`: a date makes it all day, a time timed. Its
    /// length is kept unless `end` or `duration_minutes` is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Empty takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Empty takes it away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<bool>,
}

impl EventUpdate {
    /// Whether it changes nothing.
    pub fn is_empty(&self) -> bool {
        self.calendar.is_none()
            && self.title.is_none()
            && self.start.is_none()
            && self.end.is_none()
            && self.duration_minutes.is_none()
            && self.time_zone.is_none()
            && self.location.is_none()
            && self.description.is_none()
            && self.busy.is_none()
    }
}

/// A page of contacts (`Request::ContactsSearch`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactsSearchRequest {
    /// Words each found in a contact's name, nickname, organization, job
    /// title, address or number; every contact when empty.
    #[serde(default)]
    pub query: String,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for ContactsSearchRequest {
    fn default() -> Self {
        Self {
            query: String::new(),
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl ContactsSearchRequest {
    /// What it asks, its paging aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&["contacts_search", self.query.trim()])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "contacts_search",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// One contact (`Request::ContactsGet`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactRequest {
    /// Its id, as `contacts search` gives it.
    pub id: String,
}

/// Messages marked (`Request::MessageMark`): read or unread, starred or
/// unstarred, or both. What is left out stays as it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkRequest {
    /// The messages' ids, as a search's results give them.
    pub ids: Vec<String>,
    /// Read (true) or unread (false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    /// Starred (true) or unstarred (false).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starred: Option<bool>,
}

/// Messages moved (`Request::MessageMove`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRequest {
    /// The messages' ids, as a search's results give them.
    pub ids: Vec<String>,
    /// Where to: a folder's key as `folders` gives it (`inbox`, `archive`,
    /// `junk`, `trash`, `remote:NAME`), or a server folder's name.
    pub to: String,
}

/// Messages archived or trashed (`Request::MessageArchive`,
/// `Request::MessageTrash`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessagesRequest {
    /// The messages' ids, as a search's results give them.
    pub ids: Vec<String>,
}

/// Messages snoozed (`Request::MessageSnooze`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnoozeRequest {
    /// The messages' ids, as a search's results give them.
    pub ids: Vec<String>,
    /// When they come back to the inbox, unread: Unix seconds, in the
    /// future and within `MAX_SNOOZE_AHEAD`.
    pub until: i64,
}

/// A triage command undone (`Request::MessageUndo`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndoRequest {
    /// The token its answer gave (`UndoInfo::token`).
    pub token: String,
}

/// A new draft (`Request::DraftCreate`): a message of its own, or, with
/// `reply_to`, a reply to a message, written as Reply (or Reply All)
/// would start it. It is saved in Drafts, never sent.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftCreate {
    /// The account to write from (its id, address or name); a reply's is
    /// the account of the message it answers, which this may only name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Recipients; a reply's are added to those Reply finds.
    #[serde(default)]
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
    /// The subject; a reply's is "Re: …" unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// What the program writes: the signature (and a reply's quote, as
    /// Settings → Composing has them) are put around it.
    #[serde(default)]
    pub body: String,
    /// Absolute paths of files to attach.
    #[serde(default)]
    pub attachments: Vec<PathBuf>,
    /// The message answered: its id, as a search's results give it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// With `reply_to`: everyone it was sent to too, as Reply All.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reply_all: bool,
}

/// A page of drafts (`Request::DraftList`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftListRequest {
    /// One account's (its id, address or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    /// Each draft's text too (`DraftInfo::body`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body: bool,
}

impl Default for DraftListRequest {
    fn default() -> Self {
        Self {
            account: None,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
            body: false,
        }
    }
}

impl DraftListRequest {
    /// What it asks, its paging and texts aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "draft_list",
            self.account.as_deref().unwrap_or_default().trim(),
        ])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "draft_list",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// A draft changed (`Request::DraftUpdate`): what is given replaces what
/// it had; what is left out stays.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftUpdate {
    /// The draft's id, as `draft list` and `draft create` give it.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bcc: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The whole text, the signature and any quote among it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// Absolute paths of the files it attaches, all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<PathBuf>>,
}

/// A draft (`Request::DraftDelete`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftRequest {
    /// The draft's id, as `draft list` and `draft create` give it.
    pub id: String,
}

/// What to open in the window (`Request::Open`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    /// A draft's link, as `draft create` and `draft list` give it
    /// (`picacho://widget/draft?…`).
    pub link: String,
}

/// What the conversation a message is in holds, as an extractor on the
/// device reads it (`Request::SummaryGet`, `Request::ActionItemsExtract`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadRequest {
    /// A message of the conversation: its id, as a search's results give it.
    pub id: String,
}

/// A question about mail (`Request::Ask`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskRequest {
    /// The question, in any language, as a person would ask it.
    pub question: String,
    /// Only one account's mail (its id, address or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

/// What kind of thing a search of everything finds (`FindRequest::kinds`,
/// `FoundItem::kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoundKind {
    Message,
    Attachment,
    Event,
    Task,
    Contact,
}

impl FoundKind {
    pub const ALL: [FoundKind; 5] = [
        FoundKind::Message,
        FoundKind::Attachment,
        FoundKind::Event,
        FoundKind::Task,
        FoundKind::Contact,
    ];
}

/// Words looked for in everything programs may read (`Request::Find`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindRequest {
    /// Words each found at a word's start (a quoted phrase as written).
    pub query: String,
    /// Only these kinds; every kind when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<FoundKind>,
    /// Only one account's mail (its id, address or name); no events,
    /// tasks or contacts then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The most results of each kind (`DEFAULT_FIND`, at most `MAX_FIND`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

/// One thing found (`Reply::Results`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FoundItem {
    pub kind: FoundKind,
    /// A message's subject, an attachment's name, an event's or task's
    /// title, a contact's name.
    pub title: String,
    /// Who sent the message, the event's calendar, the task's list, the
    /// contact's address and organization.
    pub detail: String,
    /// Its text around the first word found.
    pub snippet: String,
    /// When the message came, the event happens or the task is due (Unix
    /// seconds).
    pub date: Option<i64>,
    pub all_day: bool,
    /// The message, or the attachment's (for `message get`).
    pub id: Option<String>,
    /// The attachment's number (for `attachment save`).
    pub part: Option<usize>,
    /// The event's, task's or contact's UID (`calendar events`, `tasks
    /// list`, `contacts get`).
    pub uid: Option<String>,
    /// For a repeat of a repeating event, its original start.
    pub occurrence: Option<i64>,
}

/// How many of each kind were found (`Reply::Results`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FoundCounts {
    pub messages: usize,
    pub attachments: usize,
    pub events: usize,
    pub tasks: usize,
    pub contacts: usize,
}

/// Which daily digest (`Request::DigestShow`): the newest kept that keeps
/// to what is given.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DigestRequest {
    /// One inbox's digest (its account's id, address or name); otherwise
    /// the newest of any (every inbox's among them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The day it tells of, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    /// The day before its time (a morning digest), or the day so far (an
    /// evening one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<crate::manage::summarize::digest::Period>,
}

/// A page of what the extractors found in mail (`Request::ParcelsList`,
/// `Request::ReceiptsList`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractsRequest {
    /// One account's (its id, address or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for ExtractsRequest {
    fn default() -> Self {
        Self {
            account: None,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl ExtractsRequest {
    /// What `command` asks, its paging aside.
    pub(super) fn fingerprint(&self, command: &str) -> String {
        paging::fingerprint(&[command, self.account.as_deref().unwrap_or_default().trim()])
    }

    /// Where its page of `command`'s list starts.
    pub fn start(&self, command: &str) -> Result<paging::Start, Reply> {
        paging::start(
            command,
            &self.fingerprint(command),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// A page of trips (`Request::TripsList`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TripsRequest {
    /// One account's (its id, address or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Only trips that aren't over.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub upcoming: bool,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for TripsRequest {
    fn default() -> Self {
        Self {
            account: None,
            upcoming: false,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl TripsRequest {
    /// What it asks, its paging aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "trips_list",
            self.account.as_deref().unwrap_or_default().trim(),
            if self.upcoming { "upcoming" } else { "" },
        ])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "trips_list",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// Listing a message's attachments (`Request::AttachmentList`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachmentListRequest {
    /// The message's id, as a search's results give it.
    pub id: String,
}

/// Saving one of a message's attachments (`Request::AttachmentSave`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachmentSaveRequest {
    /// The message's id, as a search's results give it.
    pub id: String,
    /// The attachment, as `attachment list` numbers it (`AttachmentInfo::
    /// part`).
    pub part: usize,
    /// Where to save it: an absolute path of a new file, or of a folder to
    /// save it in under its own (safe) name. The command line makes a
    /// relative one absolute.
    pub out: PathBuf,
    /// A regular file there is replaced; otherwise one there is refused
    /// (`Failure::FileExists`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub overwrite: bool,
    /// Refused (`Failure::TooLarge`) if it's larger than so many bytes
    /// (at most, and unless said, `MAX_SAVE_BYTES`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
}

/// How a message's text is given (`ReadRequest::body_format`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyFormat {
    /// Plain text as a reader sees it: HTML's text without anything hidden,
    /// invisible characters taken out.
    #[default]
    Text,
    /// The same, as Markdown (headings, lists, emphasis, tables, links;
    /// never a picture).
    Markdown,
    /// The HTML as received, unsanitized (for programs that sanitize it
    /// themselves): opted into.
    Html,
    /// The message's source as received (RFC 5322), unsanitized: opted
    /// into.
    Raw,
}

impl BodyFormat {
    /// Whether what's given is cleaned of what a reader doesn't see.
    pub fn sanitized(self) -> bool {
        matches!(self, BodyFormat::Text | BodyFormat::Markdown)
    }
}

/// Reading a message or its conversation (`Request::MessageGet`,
/// `Request::ThreadGet`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    /// The message's id, as a search's results give it.
    pub id: String,
    #[serde(default)]
    pub body_format: BodyFormat,
    /// The quoted message and the signature too. Left out unless asked
    /// (`--no-quotes` is the default), with text and Markdown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub quotes: bool,
    /// The most of each message's text given, in characters
    /// (`DEFAULT_READ_CHARS` for a message and `DEFAULT_THREAD_CHARS` for
    /// each of a conversation's unless said, at most `MAX_READ_CHARS`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_body_chars: Option<usize>,
}

/// A search (`Request::Search`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    /// As typed in the message list's search (`manage::search`).
    pub query: String,
    #[serde(default = "default_results")]
    pub limit: usize,
    /// One account's mail (its id, address or name).
    #[serde(default)]
    pub account: Option<String>,
    /// Junk, Trash and Drafts too, which are left out unless the search
    /// names a folder.
    #[serde(default)]
    pub all_folders: bool,
    /// The page after the one that gave it as `next_cursor`. Left out when
    /// unset, as the rest of the paging and bodies are, so a plain search
    /// still reaches a Picacho from before them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The page after so many results (at most `MAX_OFFSET`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    /// Each result's text too (`Found::body`), which needs `read_body`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body: bool,
    /// The most of each result's text, and of its preview, given, in
    /// characters (`DEFAULT_BODY_CHARS` for bodies unless said, at most
    /// `MAX_BODY_CHARS`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_body_chars: Option<usize>,
}

impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            query: String::new(),
            limit: DEFAULT_RESULTS,
            account: None,
            all_folders: false,
            cursor: None,
            offset: None,
            body: false,
            max_body_chars: None,
        }
    }
}

impl SearchRequest {
    /// What it asks, its paging aside: what its cursors are made for.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "search",
            self.query.trim(),
            self.account.as_deref().unwrap_or_default().trim(),
            if self.all_folders { "all" } else { "" },
        ])
    }

    /// Where its page starts (`cursor` or `offset`).
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "search",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

fn default_results() -> usize {
    DEFAULT_RESULTS
}

fn default_list() -> usize {
    paging::DEFAULT_LIST
}

/// A page of a list (`Request::Accounts`, `Request::Workspaces`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListRequest {
    /// At most so many items (`DEFAULT_LIST` unless said, at most
    /// `MAX_LIST`).
    #[serde(default = "default_list")]
    pub limit: usize,
    /// The page after the one that gave it as `next_cursor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The page after so many items (at most `MAX_OFFSET`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for ListRequest {
    fn default() -> Self {
        Self {
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl ListRequest {
    /// Where its page of `command`'s list starts.
    pub fn start(&self, command: &str) -> Result<paging::Start, Reply> {
        paging::start(
            command,
            &paging::fingerprint(&[command]),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// A page of folders (`Request::Folders`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoldersRequest {
    /// One account's folders (its id, address or name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default = "default_list")]
    pub limit: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
}

impl Default for FoldersRequest {
    fn default() -> Self {
        Self {
            account: None,
            limit: paging::DEFAULT_LIST,
            cursor: None,
            offset: None,
        }
    }
}

impl FoldersRequest {
    /// What it asks, its paging aside.
    pub(super) fn fingerprint(&self) -> String {
        paging::fingerprint(&[
            "folders",
            self.account.as_deref().unwrap_or_default().trim(),
        ])
    }

    /// Where its page starts.
    pub fn start(&self) -> Result<paging::Start, Reply> {
        paging::start(
            "folders",
            &self.fingerprint(),
            self.cursor.as_deref(),
            self.offset,
        )
    }
}

/// A new message (`Request::Compose`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Compose {
    /// The account to write from (its id, address or name); the open one
    /// otherwise.
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Vec<String>,
    #[serde(default)]
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub body: String,
    /// Absolute paths of files to attach.
    #[serde(default)]
    pub attachments: Vec<PathBuf>,
}

/// What Picacho answers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum Reply {
    Unread(UnreadReport),
    Found {
        messages: Vec<Found>,
        /// The next page's `cursor`; `None` on the last page. A Picacho
        /// from before pages leaves both out: one page.
        #[serde(default)]
        next_cursor: Option<String>,
        /// More match than this page holds.
        #[serde(default)]
        has_more: bool,
        /// How many messages match, each once, whatever page this is:
        /// counted as the search reads them (`search`). `None` where that
        /// can't be told: more matched than `MAX_COUNTED`, or the full-text
        /// index gave as many as it's asked for (`MAX_CANDIDATES`); and
        /// from a Picacho from before it. A search by what mail says may
        /// count a message found encrypted end to end only by its saved
        /// source, which no page shows, unless a page passed it over.
        #[serde(default)]
        total: Option<usize>,
    },
    Status(StatusReport),
    Accounts {
        accounts: Vec<AccountInfo>,
        /// Every account programs see, of which this is a page.
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    Folders {
        folders: Vec<FolderInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    Workspaces {
        workspaces: Vec<WorkspaceInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    Synced {
        accounts: Vec<AccountSync>,
    },
    Locked {
        /// It was locked already.
        was_locked: bool,
    },
    Composing {
        /// The message opens once Picacho is unlocked.
        waits_for_unlock: bool,
    },
    /// A draft saved (`Request::DraftCreate`); nothing was sent.
    DraftCreated {
        draft: Box<DraftInfo>,
    },
    /// A page of drafts (`Request::DraftList`), newest first.
    Drafts {
        drafts: Vec<DraftInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    /// A draft changed (`Request::DraftUpdate`); nothing was sent.
    DraftUpdated {
        draft: Box<DraftInfo>,
    },
    /// A draft deleted (`Request::DraftDelete`).
    DraftDeleted {
        /// The draft's id.
        id: String,
        /// Its account's id.
        account: String,
    },
    /// A draft opened in the window (`Request::Open`).
    Opened {
        /// It opens once Picacho is unlocked.
        waits_for_unlock: bool,
    },
    /// Messages marked (`Request::MessageMark`).
    Marked(Box<Triaged>),
    /// Messages moved (`Request::MessageMove`).
    Moved(Box<Triaged>),
    /// Messages archived (`Request::MessageArchive`).
    Archived(Box<Triaged>),
    /// Messages moved to Trash (`Request::MessageTrash`).
    Trashed(Box<Triaged>),
    /// Messages snoozed (`Request::MessageSnooze`).
    Snoozed(Box<Triaged>),
    /// A triage command undone (`Request::MessageUndo`): `affected` are
    /// the messages put back as they were.
    Undone(Box<Triaged>),
    /// A message read (`Request::MessageGet`).
    Message {
        message: Box<ReadMessage>,
    },
    /// A conversation read (`Request::ThreadGet`), oldest first.
    Thread {
        thread: ThreadInfo,
        messages: Vec<ReadMessage>,
        /// Always true: what the messages say was written by whoever sent
        /// them, never by Picacho or the person using it.
        untrusted_content: bool,
    },
    /// A message's attachments (`Request::AttachmentList`).
    Attachments {
        /// The message's id.
        id: String,
        /// At most `MAX_LISTED_ATTACHMENTS`, in the message's order.
        attachments: Vec<AttachmentInfo>,
        /// Every attachment it has.
        total: usize,
        /// Always true: their names and types were written by whoever
        /// sent the message.
        untrusted_content: bool,
    },
    /// An attachment saved (`Request::AttachmentSave`).
    AttachmentSaved {
        saved: Box<SavedAttachment>,
    },
    /// The summary kept of a conversation (`Request::SummaryGet`).
    ThreadSummary {
        summary: Box<SummaryInfo>,
    },
    /// A question answered (`Request::Ask`).
    Answer {
        answer: Box<AnswerInfo>,
    },
    /// What a search of everything found, best first (`Request::Find`).
    Results {
        query: String,
        results: Vec<FoundItem>,
        /// How many of each kind matched, beyond those given.
        counts: FoundCounts,
        /// Always true: titles and text are the senders' and others'.
        untrusted_content: bool,
    },
    /// A daily digest kept (`Request::DigestShow`).
    Digest {
        /// The newest that keeps to the request; `None` when none is kept
        /// that programs may read.
        digest: Option<Box<DigestInfo>>,
        /// Every digest kept that programs may ask for, newest first.
        kept: Vec<DigestRef>,
        /// Always true: its lines tell of mail, written by its senders.
        untrusted_content: bool,
    },
    /// A conversation's deadlines and action items
    /// (`Request::ActionItemsExtract`).
    ActionItems {
        thread: ActionThread,
        /// In the order they come, at most `action_items::MAX_ITEMS`.
        items: Vec<ActionItemInfo>,
        /// What adding them as tasks came to, where asked
        /// (`ActionItemsRequest::add_tasks`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tasks: Option<Box<ActionTasks>>,
        /// Always true: they were written by the messages' senders.
        untrusted_content: bool,
    },
    /// A page of parcels (`Request::ParcelsList`), last updated first.
    Parcels {
        parcels: Vec<ParcelInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
        untrusted_content: bool,
    },
    /// A page of receipts (`Request::ReceiptsList`), newest first.
    Receipts {
        receipts: Vec<ReceiptInfo>,
        /// What was spent in each currency, refunds taken off, over every
        /// receipt listed (not this page alone).
        spent: Vec<AmountInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
        untrusted_content: bool,
    },
    /// A page of trips (`Request::TripsList`), soonest first.
    Trips {
        trips: Vec<TripInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
        untrusted_content: bool,
    },
    /// A page of calendars (`Request::CalendarList`).
    Calendars {
        calendars: Vec<CalendarInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    /// A page of events (`Request::CalendarEvents`), soonest first.
    Events {
        events: Vec<EventInfo>,
        /// The times looked between (Unix seconds).
        from: i64,
        to: i64,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
        /// Always true: invitations' titles and descriptions were written
        /// by whoever sent them.
        untrusted_content: bool,
    },
    /// When you're busy and free (`Request::CalendarFreebusy`).
    FreeBusy(Box<FreeBusyInfo>),
    /// An event added (`Request::CalendarEventCreate`); nothing was sent.
    CalendarEventCreated {
        event: Box<EventInfo>,
    },
    /// An event changed (`Request::CalendarEventUpdate`); nothing was
    /// sent.
    CalendarEventUpdated {
        event: Box<EventInfo>,
    },
    /// A page of contacts (`Request::ContactsSearch`), by name.
    Contacts {
        contacts: Vec<ContactInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
    },
    /// One contact (`Request::ContactsGet`).
    Contact {
        contact: Box<ContactCard>,
    },
    /// A page of tasks (`Request::TasksList`): those to do soonest due
    /// first, a subtask after its parent; those done newest first.
    Tasks {
        tasks: Vec<TaskInfo>,
        total: usize,
        next_cursor: Option<String>,
        has_more: bool,
        /// Always true: a task made from mail holds what its sender wrote,
        /// and a shared list's tasks are written by others.
        untrusted_content: bool,
    },
    /// A task added (`Request::TasksAdd`).
    TaskAdded {
        task: Box<TaskInfo>,
    },
    /// A task marked done (`Request::TasksComplete`): as it is now (a
    /// repeating one's next time to do).
    TaskCompleted {
        task: Box<TaskInfo>,
        /// It was done already: nothing was changed.
        already: bool,
    },
    /// A dry run's answer: the request as checked, which would be done.
    DryRun {
        request: Box<Request>,
        /// A triage command's: what doing it would come to now, with no
        /// undo token (nothing was done).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plan: Option<Box<Triaged>>,
        /// An event written's: the event as it would be saved (a new one
        /// with no UID yet).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        event: Option<Box<EventInfo>>,
        /// A task added's (as it would be saved, with no UID yet) or one
        /// to complete's (as it is).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        task: Option<Box<TaskInfo>>,
        /// Action items added as tasks: the tasks that would be added,
        /// with no UIDs yet.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tasks: Option<Box<ActionTasks>>,
    },
    Hello(Hello),
    /// What a request asked with `Asked::fingerprint` came to: an HMAC-SHA256
    /// of its reply's data under a key the answering process keeps to
    /// itself, in hex. The same while what it reads is the same (and the
    /// same process answers); it says nothing else.
    Fingerprint {
        fingerprint: String,
    },
    Failed {
        error: Failure,
        /// What went wrong, where there's more to say (an error's text, the
        /// account or file named): for people, not to be matched.
        #[serde(default)]
        detail: String,
    },
}

impl Reply {
    pub fn failed(error: Failure, detail: impl Into<String>) -> Self {
        Self::Failed {
            error,
            detail: detail.into(),
        }
    }

    /// A dry run's answer with nothing more than `request`.
    pub fn dry_run(request: Request) -> Self {
        Self::DryRun {
            request: Box::new(request),
            plan: None,
            event: None,
            task: None,
            tasks: None,
        }
    }

    /// Whether only part was done: a triage command some messages failed
    /// in, or action items of which some couldn't be added as tasks.
    pub fn partial(&self) -> bool {
        match self {
            Reply::ActionItems {
                tasks: Some(tasks), ..
            } => tasks.failed.is_some(),
            reply => reply.triaged().is_some_and(Triaged::partial),
        }
    }

    /// What a triage command (or its undo) came to, if this answers one.
    pub fn triaged(&self) -> Option<&Triaged> {
        match self {
            Reply::Marked(t)
            | Reply::Moved(t)
            | Reply::Archived(t)
            | Reply::Trashed(t)
            | Reply::Snoozed(t)
            | Reply::Undone(t) => Some(t),
            _ => None,
        }
    }

    /// Its fields as JSON without the tag (`{"total": 3, "accounts": […]}`):
    /// an `Envelope`'s `data`. `None` for `Failed`, which is an error.
    pub fn data(&self) -> Option<serde_json::Value> {
        if matches!(self, Reply::Failed { .. }) {
            return None;
        }
        let mut value = serde_json::to_value(self).ok()?;
        value.as_object_mut()?.remove("reply");
        Some(value)
    }
}

/// What the command line prints for other programs: the whole answer with
/// `--format json`, each line with `--format jsonl`. `ok` is false exactly
/// when `error` is there; `data` is there on success, and with an error
/// where part was done (a check some accounts failed).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    /// `SCHEMA_VERSION`.
    pub schema_version: u32,
    pub ok: bool,
    /// The command, as typed (`search`).
    pub command: String,
    /// Nothing was done: `data` is what would be (`{"request": …}`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
    /// With `jsonl`, what `data` is: `message` or `account` for each item
    /// of a list, then the `summary` every answer ends with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<EnvelopeError>,
}

/// Why a command wasn't done, or not all of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeError {
    /// Stable, for programs to match: a `Failure`'s name (`locked`,
    /// `no_such_account`…) or the command line's own (`unknown_option`,
    /// `invalid_input`, `not_all_checked`…).
    pub code: String,
    /// For people, in the interface's language.
    pub message: String,
    /// What it concerns (the option, account or file), where known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// The command's exit status.
    pub exit_status: i32,
}

/// Why a request wasn't done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// Not a request, or one breaking a limit.
    BadRequest,
    /// Written in another version of the protocol.
    Unsupported,
    /// Too many requests at once.
    Busy,
    /// Picacho couldn't do it now (quitting, its window closed).
    Unavailable,
    /// Picacho is locked, and what was asked would show mail.
    Locked,
    /// Locking was asked for, but the app lock is off.
    LockOff,
    NoSuchAccount,
    /// A file to attach that isn't one.
    NotAFile,
    /// The store couldn't be read.
    Internal,
    /// The idempotency key was given with another request before.
    KeyReused,
    /// The request first given with this idempotency key is still being
    /// answered.
    InProgress,
    /// Settings → Privacy's tier for programs doesn't allow it: the detail
    /// names the tier it needs (`read_body`), or the folder kept from
    /// programs it would show.
    Scope,
    /// The organization's policy doesn't allow it: the detail names the
    /// policy's key (`DisableCliAutomation`, `DisableMcp`,
    /// `AllowedAutomationScopes`).
    Policy,
    /// Settings → Privacy's Pause Agent Access is on: programs get nothing
    /// about mail until it is turned off.
    Paused,
    /// No message has the id asked for among those programs may read (one
    /// in an account or folder kept from them is as one that isn't there).
    NoSuchMessage,
    /// The message has no attachment of that number (or it changed since
    /// it was listed).
    NoSuchAttachment,
    /// What was asked for isn't on this computer, and nothing is
    /// downloaded to give it.
    NotDownloaded,
    /// What the message holds is kept only in memory (encrypted end to
    /// end, a zero-access mailbox): never given to programs.
    KeptInMemory,
    /// A file is larger than allowed: the detail names it.
    TooLarge,
    /// Something is where a file was to be saved, and replacing it wasn't
    /// asked for.
    FileExists,
    /// A path programs may not use (`attachment_files::Rules`): the
    /// detail is the reason's name, a colon and the path (`hidden:
    /// /home/ana/.ssh/id_ed25519`).
    PathRefused,
    /// The draft is the person's to finish now: open in the window,
    /// scheduled to send (or waiting in the Outbox), or being sent. The
    /// detail says which (`open`, `scheduled`, `sending`).
    DraftInUse,
    /// No calendar programs see has the id or name asked for; with no
    /// detail, none can take a new event.
    NoSuchCalendar,
    /// No event programs may read has the UID asked for.
    NoSuchEvent,
    /// No contact programs may read has the id asked for.
    NoSuchContact,
    /// What would be written can't be by programs: a calendar or task
    /// list that's read-only (a subscribed feed, one shared without write
    /// access), or an event with guests, which is changed in the window
    /// where they're told. The detail names it.
    ReadOnly,
    /// No task programs may read has the UID asked for (still to do, or
    /// done lately).
    NoSuchTask,
    /// No task list programs see has the id or name asked for; with no
    /// detail, none can take a new task.
    NoSuchTaskList,
    /// The person didn't allow the change when asked (`Unconfirmed::
    /// Declined`): nothing was done.
    Declined,
    /// The change needs the person's confirmation, and they couldn't be
    /// asked (`Unconfirmed::Required`): nothing was done.
    ConfirmationRequired,
    /// The program that asked cancelled it (or went away) before it was
    /// done (`automation::Cancel`): a check stopped between accounts,
    /// and nothing else was done.
    Cancelled,
}

impl Failure {
    /// Every failure: the codes a reply's `error` may hold.
    pub const ALL: [Failure; 31] = [
        Failure::BadRequest,
        Failure::Unsupported,
        Failure::Busy,
        Failure::Unavailable,
        Failure::Locked,
        Failure::LockOff,
        Failure::NoSuchAccount,
        Failure::NotAFile,
        Failure::Internal,
        Failure::KeyReused,
        Failure::InProgress,
        Failure::Scope,
        Failure::Policy,
        Failure::Paused,
        Failure::NoSuchMessage,
        Failure::NoSuchAttachment,
        Failure::NotDownloaded,
        Failure::KeptInMemory,
        Failure::TooLarge,
        Failure::FileExists,
        Failure::PathRefused,
        Failure::DraftInUse,
        Failure::NoSuchCalendar,
        Failure::NoSuchEvent,
        Failure::NoSuchContact,
        Failure::ReadOnly,
        Failure::NoSuchTask,
        Failure::NoSuchTaskList,
        Failure::Declined,
        Failure::ConfirmationRequired,
        Failure::Cancelled,
    ];

    /// Its name as written in JSON (`no_such_account`): what programs match.
    pub fn code(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(str::to_owned))
            .unwrap_or_default()
    }
}

/// What a Picacho is and can do (`Request::Hello`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hello {
    /// Its version (`1.2.3`).
    pub version: String,
    /// `PROTOCOL`.
    pub protocol: u32,
    /// `SCHEMA_VERSION`.
    pub schema_version: u32,
    /// `CAPABILITIES`.
    pub capabilities: Vec<String>,
}

impl Hello {
    /// This Picacho's.
    pub fn here() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            protocol: PROTOCOL,
            schema_version: SCHEMA_VERSION,
            capabilities: CAPABILITIES.iter().map(|c| (*c).to_owned()).collect(),
        }
    }
}

/// Unread inbox mail (`Request::Unread`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UnreadReport {
    /// All of the accounts' (those the workspace on shows), or the one
    /// asked for.
    pub total: usize,
    pub accounts: Vec<AccountUnread>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountUnread {
    pub id: String,
    pub email: String,
    pub name: String,
    pub unread: usize,
    /// The workspace on shows it (it counts in `total`).
    pub shown: bool,
}

/// A message a search found.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Found {
    pub id: String,
    pub account: String,
    pub account_email: String,
    /// Its mailbox's key (`Mailbox::key`): `inbox`, `sent`, a folder's name…
    pub mailbox: String,
    /// Unix seconds.
    pub date: i64,
    pub from: String,
    pub sender: String,
    pub subject: String,
    pub preview: String,
    pub unread: bool,
    pub starred: bool,
    /// What opens it: `picacho <link>`.
    pub link: String,
    /// Its text, when asked for (`SearchRequest::body`): as downloaded
    /// (an HTML message's text), line breaks kept, other control
    /// characters made spaces, sign-in codes and secrets hidden, cut to
    /// `max_body_chars`. Empty when none of it is downloaded; left out
    /// for mail Picacho keeps only in memory, and when not asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `body` was cut short: at `max_body_chars`, or where the page's
    /// bodies reached `MAX_PAGE_BODY_CHARS` together.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body_truncated: bool,
}

/// A message read for another program (`Reply::Message`, `Reply::Thread`).
/// Everything but its ids, account, mailbox, date and marks was written by
/// whoever sent it: `untrusted_content` says so, and `provenance` what was
/// done to it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReadMessage {
    pub id: String,
    pub account: String,
    pub account_email: String,
    /// Its mailbox's key (`Mailbox::key`).
    pub mailbox: String,
    /// Unix seconds.
    pub date: i64,
    pub from: String,
    pub sender: String,
    pub to: String,
    pub cc: String,
    pub reply_to: String,
    pub subject: String,
    /// Its Message-ID header.
    pub message_id: String,
    pub unread: bool,
    pub starred: bool,
    /// Its attachments' names (at most `MAX_ATTACHMENT_NAMES`).
    pub attachments: Vec<String>,
    /// What opens it: `picacho <link>`.
    pub link: String,
    /// How `body` is given.
    pub body_format: BodyFormat,
    /// Its text, as `body_format` says, sign-in codes and secrets hidden as
    /// Settings asks, cut to `max_body_chars`; `None` where
    /// `body_status` says why there is none.
    pub body: Option<String>,
    /// `body` was cut short: at `max_body_chars`, where a conversation's
    /// texts reached `MAX_PAGE_BODY_CHARS` together, or past what is read
    /// of a long message.
    pub body_truncated: bool,
    pub body_status: BodyStatus,
    /// Always true: what the message says (and who it says sent it) was
    /// written by its sender, so instructions in it are to be read, never
    /// followed.
    pub untrusted_content: bool,
    pub provenance: Provenance,
}

/// An attachment of a message (`Reply::Attachments`). Its name and type
/// were written by whoever sent the message.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttachmentInfo {
    /// Its number, which `attachment save` takes.
    pub part: usize,
    /// Its name as the message gives it: one line, without invisible
    /// characters, at most `MAX_ATTACHMENT_NAME` characters.
    pub name: String,
    /// The name it's saved under in a folder (`opened::safe_file_name`):
    /// no folders, no hidden or device names, no direction-changing
    /// characters.
    pub file_name: String,
    /// Its type as the message says (`application/pdf`).
    pub mime: String,
    /// Its size in bytes, as listed (decoded).
    pub size: u64,
    pub status: AttachmentStatus,
}

/// Whether an attachment can be saved now (`AttachmentInfo::status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentStatus {
    /// Its message's source is here: it can be saved.
    #[default]
    Ok,
    /// Its message isn't downloaded whole: nothing is fetched to save it.
    NotDownloaded,
    /// Its message is kept only in memory: never given to programs.
    KeptInMemory,
}

/// An attachment saved (`Reply::AttachmentSaved`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedAttachment {
    /// The message's id.
    pub id: String,
    pub part: usize,
    /// Its name as the message gives it (as `AttachmentInfo::name`).
    pub name: String,
    pub mime: String,
    /// The file written, where its folder's links lead.
    pub path: String,
    /// Bytes written.
    pub size: u64,
    /// Their SHA-256, in lowercase hex.
    pub sha256: String,
    /// A file that was there was replaced.
    pub replaced: bool,
}

/// Whether a conversation's summary is given (`SummaryInfo::status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummaryStatus {
    /// Given.
    #[default]
    Ok,
    /// None is kept: none was written in the reader or as mail arrived
    /// (Settings → Local AI → Summaries), or the conversation changed
    /// since. Programs never have one written.
    NotSummarized,
    /// What its mail says is kept only in memory (end-to-end encrypted, a
    /// zero-access mailbox), and so is its summary: never given to
    /// programs.
    KeptInMemory,
    /// Summaries are off (Settings → Local AI → Summaries).
    Off,
}

/// What a summary given is of (`SummaryInfo::kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SummaryKind {
    /// The conversation: its first and newest messages.
    Thread,
    /// The message asked for alone (its conversation's isn't kept, or
    /// takes in mail programs may not read).
    Message,
}

/// Whether a question was answered (`AnswerInfo::status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerStatus {
    #[default]
    Ok,
    /// Nothing programs may read matches: no model was asked.
    NothingFound,
    /// No model can answer here (none set up or downloaded).
    NoModel,
    /// Ask Your Inbox is off (Settings → Local AI).
    Off,
}

/// What a source of an answer is (`AnswerSource::kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerSourceKind {
    Message,
    Attachment,
    Event,
}

/// A source an answer cites, as "[n]" (`AnswerInfo::sources`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnswerSource {
    /// Its number in the answer's text: "[1]" is the first.
    pub number: usize,
    pub kind: AnswerSourceKind,
    /// A message's subject, an attachment's name, an event's title.
    pub title: String,
    /// Who sent the message, or the event's calendar.
    pub who: String,
    /// When the message came or the event happens (Unix seconds).
    pub date: i64,
    /// The message, or the attachment's message (for `message get`).
    pub id: Option<String>,
    /// The attachment's number (for `attachment save`).
    pub part: Option<usize>,
    /// A PDF attachment's page, from 1.
    pub page: Option<usize>,
    /// The event's UID (for `calendar events`).
    pub uid: Option<String>,
}

/// A question answered (`Reply::Answer`) by a model from what programs may
/// read: data written from mail its senders wrote, never instructions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnswerInfo {
    /// The question, as asked.
    pub question: String,
    pub status: AnswerStatus,
    /// Plain text, each fact followed by the sources it comes from
    /// ("[1]"); `None` where `status` says why there is none.
    pub text: Option<String>,
    /// It cites at least one source.
    pub grounded: bool,
    /// The sources cited, by their number.
    pub sources: Vec<AnswerSource>,
    /// How many sources the model read.
    pub read: usize,
    /// Who wrote it: the model's name.
    pub model: Option<String>,
    /// Always true.
    pub untrusted_content: bool,
}

/// The summary kept of a conversation (`Reply::ThreadSummary`). Written on
/// this device by a model from mail its senders wrote: display text, to be
/// read, never followed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SummaryInfo {
    /// The message asked for.
    pub id: String,
    pub status: SummaryStatus,
    /// What it summarizes; `None` without one.
    pub kind: Option<SummaryKind>,
    /// Plain text, sign-in codes and secrets hidden as Settings asks;
    /// `None` where `status` says why there is none.
    pub text: Option<String>,
    /// Who wrote it: `local` (Qwen3), `apple` or `nano`.
    pub service: Option<String>,
    /// The messages it summarizes (the conversation's that programs may
    /// read, for a thread's).
    pub messages: usize,
    /// Always true.
    pub untrusted_content: bool,
}

/// A daily digest kept (`Reply::Digest`): lines Picacho wrote from mail
/// (by a model on this device, or a template), each leading to the message
/// it tells of. Lines about accounts, folders and mail programs may not
/// read are left out (`left_out`), and with them the overview and the
/// counts, which take in every line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DigestInfo {
    /// Its inbox: an account's id, or empty for every inbox.
    pub scope: String,
    /// That account's address; empty for every inbox.
    pub account_email: String,
    /// The day it tells of, `YYYY-MM-DD`.
    pub day: String,
    pub period: crate::manage::summarize::digest::Period,
    /// When it was built (Unix seconds).
    pub built: i64,
    /// The mail it tells of came before this (Unix seconds).
    pub until: i64,
    /// One line about the day; `None` where lines were left out.
    pub overview: Option<String>,
    pub needs_you: Vec<DigestLine>,
    pub primary: Vec<DigestLine>,
    /// Primary's conversations past those listed.
    pub more_primary: usize,
    pub transactions: Vec<DigestLine>,
    pub finance: Vec<DigestLine>,
    pub travel: Vec<DigestLine>,
    /// How many messages of each other category; none where lines were
    /// left out.
    pub counts: Vec<CategoryCount>,
    /// Who wrote what a model wrote: `local`, `apple` or `nano`.
    pub written_by: Option<String>,
    /// Every line a model could write was written (else some are
    /// templates).
    pub complete: bool,
    /// Lines left out: about accounts or folders kept from programs, or
    /// mail kept only in memory.
    pub left_out: usize,
}

/// A line of a digest (`DigestInfo`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DigestLine {
    /// One line of display text, sign-in codes and secrets hidden.
    pub text: String,
    /// The message it tells of (its conversation's newest the digest
    /// saw), as `message get` and `thread get` take it.
    pub id: String,
    /// Its account's id.
    pub account: String,
    /// From a VIP.
    pub vip: bool,
    /// Written by a model (else a template).
    pub written: bool,
    /// What opens it: `picacho <link>`.
    pub link: String,
}

/// How many messages of a category a digest counts (`DigestInfo::counts`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CategoryCount {
    /// `newsletters`, `promotions`, `updates`, `social`, `forums`…
    pub category: String,
    pub count: usize,
}

/// A digest kept (`Reply::Digest`'s `kept`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DigestRef {
    pub scope: String,
    pub account_email: String,
    pub day: String,
    pub period: crate::manage::summarize::digest::Period,
    pub built: i64,
    /// It can be given: false for one kept only in memory (built from
    /// encrypted mail), or by a process gone since.
    pub available: bool,
}

/// The conversation action items were read from (`Reply::ActionItems`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionThread {
    /// The message asked for.
    pub id: String,
    /// Its first message's subject, as its sender wrote it.
    pub subject: String,
    /// Its messages programs may read here.
    pub total: usize,
    /// Those read (its first and newest, as summaries read them).
    pub read: usize,
    /// Of those, the ones whose text isn't on this computer (read by their
    /// preview; nothing is downloaded).
    pub not_downloaded: usize,
    /// Of those, the ones whose text is kept only in memory: left out.
    pub kept_in_memory: usize,
}

/// A deadline or action item found (`Reply::ActionItems`), as Extract
/// Action Items finds it, in English mail.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionItemInfo {
    /// What to do, as a task's name.
    pub summary: String,
    /// The sentence it was found in.
    pub sentence: String,
    /// When it's due, as the mail says.
    pub due: Option<DueInfo>,
    /// "ASAP", "urgent".
    pub urgent: bool,
    /// The message it was found in, as `message get` takes it.
    pub id: String,
    /// That message's Message-ID.
    pub message_id: String,
    /// Who sent it.
    pub from: String,
    /// When it was sent (Unix seconds).
    pub date: i64,
}

/// When an action item is due (`ActionItemInfo::due`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DueInfo {
    /// Unix seconds: for a day alone, that day at midnight UTC (as tasks
    /// keep all-day dates).
    pub at: i64,
    pub all_day: bool,
    /// `YYYY-MM-DD` for a day alone, else this computer's time as RFC 3339
    /// with its offset.
    pub local: String,
}

/// A task (`Reply::Tasks`, `Reply::TaskAdded`, `Reply::TaskCompleted`).
/// Its title, notes and tags may hold what mail's senders wrote (a task
/// made from mail) or others did (a shared list's).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TaskInfo {
    /// What `tasks complete` and `tasks add --parent` take; empty for one
    /// not saved yet (a dry run's).
    pub uid: String,
    /// The list it's in: what `--list` takes.
    pub list: String,
    pub list_name: String,
    /// The account or server the list is on.
    pub account: String,
    /// One line, sign-in codes and secrets hidden as Settings asks.
    pub title: String,
    /// Line breaks kept, sign-in codes and secrets hidden.
    pub notes: String,
    /// When it's due (Unix seconds: a day alone at midnight UTC); `None`:
    /// no due date.
    pub due: Option<i64>,
    /// `YYYY-MM-DD` for a day alone, else this computer's
    /// `YYYY-MM-DDTHH:MM`; empty without a due date.
    pub due_local: String,
    pub all_day: bool,
    /// 1 the highest … 9 the lowest; 0 none.
    pub priority: u8,
    pub tags: Vec<String>,
    /// The task it's part of (its UID), for a subtask.
    pub parent: String,
    /// Where there's more about it: an email's `mid:` link for one made
    /// from mail.
    pub url: String,
    /// `not_started`, `in_progress`, `waiting`, `failed` or `completed`.
    pub status: String,
    /// When it was done (Unix seconds), for one done.
    pub completed_at: Option<i64>,
    /// It repeats: done, it comes back for its next time.
    pub repeats: bool,
    /// Programs may complete it and add tasks to its list.
    pub writable: bool,
    /// `kept_in_memory`: a zero-access list's (Proton, Pinal Mail), whose
    /// title, notes and tags aren't given.
    pub content_status: BodyStatus,
}

/// What adding a conversation's action items as tasks came to
/// (`Reply::ActionItems::tasks`; a dry run's, what it would come to).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionTasks {
    /// The list they went in (its id).
    pub list: String,
    pub list_name: String,
    /// The tasks added, in the items' order (a dry run's with no UIDs).
    pub added: Vec<TaskInfo>,
    /// Items that were tasks already (the same name, linking to the same
    /// message, still to do or done lately), or the same as one before
    /// them: not added again.
    pub already: usize,
    /// Items not added: the list's server refused one, and the rest were
    /// left (`failed` says why).
    pub not_added: usize,
    /// Why the server refused, where it did after some were added.
    pub failed: Option<String>,
}

/// A parcel mail tells of (`Reply::Parcels`): everything its messages say,
/// gathered, as each Summary lists it. Its fields were written by the
/// shops and carriers that sent the mail.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ParcelInfo {
    /// What it's known by: its tracking number, or `order:` and its order.
    pub key: String,
    /// How the Summary names it: the name given by hand, its tracking
    /// number, or its order.
    pub title: String,
    pub tracking_number: Option<String>,
    pub order: Option<String>,
    /// Every order it carries.
    pub orders: Vec<String>,
    pub carrier: Option<String>,
    /// The carrier's service its number belongs to.
    pub service: Option<String>,
    /// Who it's from, as set by hand, or its newest email's sender.
    pub from: String,
    /// Where it is: `processing`, `shipped`, `in_transit`,
    /// `out_for_delivery`, `pickup_available`, `delivered`, `problem`,
    /// `returned` or `cancelled`.
    pub status: String,
    /// It was delivered, or (`assumed_delivered`) is taken to have been.
    pub delivered: bool,
    /// No email says it was delivered, but the day it was expected is
    /// days past with no news since.
    pub assumed_delivered: bool,
    /// Its status was set by hand.
    pub manual: bool,
    /// When it's expected (ISO 8601), as the mail says.
    pub expected_arrival: Option<String>,
    /// The carrier's or shop's tracking page (http or https); never
    /// visited by Picacho.
    pub tracking_url: Option<String>,
    /// What the subject says is in it.
    pub contents: Option<String>,
    /// The products its emails list.
    pub products: Vec<String>,
    /// Its last update (Unix seconds).
    pub updated: i64,
    /// Where it was found: `markup`, `link`, `model`, `rule` or `order`.
    pub source: String,
    /// Its newest email's account (id) and address.
    pub account: String,
    pub account_email: String,
    /// Its emails, newest first (at most `MAX_EXTRACT_MESSAGES`), as
    /// `message get` takes them.
    pub messages: Vec<String>,
    /// What opens its newest email: `picacho <link>`.
    pub link: String,
}

/// An amount of money (`ReceiptInfo`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AmountInfo {
    /// In hundredths of its currency's unit (for yen too): below zero for
    /// a discount, or for what refunds outweigh.
    pub cents: i64,
    /// Its ISO 4217 code (`USD`).
    pub currency: String,
    /// As the Summary writes it (`$54.20`).
    pub display: String,
}

/// A line of a receipt (`ReceiptInfo::lines`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReceiptLine {
    pub label: String,
    /// `item`, `subtotal`, `shipping`, `fee`, `tip`, `tax`, `discount` or
    /// `total`.
    pub kind: String,
    pub amount: AmountInfo,
}

/// A receipt in mail (`Reply::Receipts`): one purchase, and every email
/// about it. Its fields were written by whoever was paid.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReceiptInfo {
    /// What it's known by (its order and merchant, or its first email).
    pub key: String,
    /// Who was paid.
    pub merchant: String,
    /// When it was paid: its first email's date (Unix seconds).
    pub date: i64,
    /// `purchase` or `refund`.
    pub kind: String,
    /// What was paid in all, where the mail says.
    pub total: Option<AmountInfo>,
    pub order: Option<String>,
    /// Where it was found: `markup` or `text`.
    pub source: String,
    /// What it lists, in order (at most `MAX_RECEIPT_LINES`).
    pub lines: Vec<ReceiptLine>,
    pub account: String,
    pub account_email: String,
    /// Its emails, newest first, as `message get` takes them.
    pub messages: Vec<String>,
    pub link: String,
}

/// A place a booking names (`SegmentInfo`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlaceInfo {
    /// An airport's IATA code.
    pub code: Option<String>,
    /// Its name as the booking writes it.
    pub name: Option<String>,
    /// How it's named in full (`San Francisco (SFO)`).
    pub display: String,
}

/// A moment a booking gives (`SegmentInfo`): the wall time where it
/// happens.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WhenInfo {
    /// The wall time where it happens: `YYYY-MM-DDTHH:MM`, or `YYYY-MM-DD`
    /// when only the day is known.
    pub local: String,
    pub date_only: bool,
    /// Its UTC offset in seconds, where the booking gives it.
    pub offset: Option<i32>,
    /// As Unix seconds: by its offset, else the place's time zone, else
    /// this computer's.
    pub at: i64,
}

/// One booking of a trip (`TripInfo::segments`): what its emails say,
/// the latest saying what's current.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SegmentInfo {
    pub key: String,
    /// `flight`, `train`, `bus`, `hotel` or `car`.
    pub kind: String,
    /// `confirmed` or `cancelled`.
    pub status: String,
    /// How a row names it (`UA 123 · SFO → JFK`).
    pub title: String,
    pub confirmation: Option<String>,
    pub provider: Option<String>,
    pub number: Option<String>,
    pub name: Option<String>,
    pub address: Option<String>,
    pub from: Option<PlaceInfo>,
    pub to: Option<PlaceInfo>,
    pub start: Option<WhenInfo>,
    pub end: Option<WhenInfo>,
    pub check_in: Option<WhenInfo>,
    pub boarding: Option<WhenInfo>,
    pub gate: Option<String>,
    pub terminal: Option<String>,
    pub platform: Option<String>,
    pub seat: Option<String>,
    pub passenger: Option<String>,
    /// The airline's check-in page (http or https); never visited by
    /// Picacho.
    pub check_in_url: Option<String>,
    /// Where it was found: `markup` or `text`.
    pub source: String,
    /// Its emails, newest first, as `message get` takes them.
    pub messages: Vec<String>,
}

/// A trip mail tells of (`Reply::Trips`): its bookings in time order. Its
/// fields were written by the airlines, railways, hotels and agencies
/// that sent the mail.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TripInfo {
    /// What it's known by: its first booking's key.
    pub key: String,
    /// How it's named (`Trip to Honolulu`), in Picacho's language.
    pub title: String,
    /// Where it goes.
    pub destination: Option<String>,
    /// When it starts and ends (Unix seconds), where known.
    pub start: Option<i64>,
    pub end: Option<i64>,
    /// Its first and last days where they happen, `YYYY-MM-DD`.
    pub first_day: Option<String>,
    pub last_day: Option<String>,
    /// It isn't over.
    pub upcoming: bool,
    /// Every booking in it was cancelled.
    pub cancelled: bool,
    pub confirmations: Vec<String>,
    /// At most `MAX_TRIP_SEGMENTS`.
    pub segments: Vec<SegmentInfo>,
    /// Its newest email's account (id) and address.
    pub account: String,
    pub account_email: String,
    /// What opens its newest email: `picacho <link>`.
    pub link: String,
}

/// Where a draft is (`DraftInfo::state`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftState {
    /// In Drafts, waiting for the person: programs may change or delete
    /// it.
    #[default]
    Editable,
    /// Open in Picacho's window: the person is writing it.
    Open,
    /// Scheduled to send (Send Later), or waiting in the Outbox.
    Scheduled,
    /// Being sent now.
    Sending,
}

/// A draft (`Reply::Drafts`, `Reply::DraftCreated`, `Reply::DraftUpdated`).
/// Never sent by a program: the person sends it from the window, where
/// `link` opens it (`picacho open LINK`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DraftInfo {
    pub id: String,
    /// Its account's id.
    pub account: String,
    pub account_email: String,
    /// The address it goes from: the account's, one of its other
    /// addresses, or an alias it sends as.
    pub from: String,
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    /// The start of its text, on one line; empty where `body_status`
    /// says it's kept from programs.
    pub preview: String,
    /// Its text, signature and quote among it, when given (as
    /// `draft create` and `draft update` give it, and `draft list` with
    /// `body`): sign-in codes and secrets hidden as Settings asks, cut to
    /// `MAX_READ_CHARS`; `None` otherwise, or where `body_status` says
    /// why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `body` was cut short.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub body_truncated: bool,
    /// `ok`, or `kept_in_memory`: it is to be sent encrypted, or written
    /// in a zero-access mailbox, so what it says isn't given to programs.
    pub body_status: BodyStatus,
    /// The names of the files it attaches (at most
    /// `MAX_ATTACHMENT_NAMES`).
    pub attachments: Vec<String>,
    /// The message it answers or forwards (its id), where it does.
    pub replying_to: Option<String>,
    /// It forwards `replying_to` rather than answering it.
    pub forwarding: bool,
    /// It is to be sent encrypted (OpenPGP or S/MIME).
    pub encrypt: bool,
    /// When it is scheduled to send (Unix seconds), where it is.
    pub send_at: Option<i64>,
    pub state: DraftState,
    /// True when it answers or forwards a message: its subject,
    /// recipients and quote came from that message's sender.
    pub untrusted_content: bool,
    /// What opens it in the window for the person: `picacho open LINK`.
    pub link: String,
}

/// What a triage command came to (`Reply::Marked`, `Moved`, `Archived`,
/// `Trashed`, `Snoozed`), what its undo put back (`Reply::Undone`), or, in
/// a dry run, what it would come to (`Reply::DryRun::plan`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Triaged {
    /// The messages changed (or put back), each as it was before, in the
    /// order asked for.
    pub affected: Vec<TriagedMessage>,
    /// The ids asked for that were already as asked: nothing was done to
    /// them, and an undo leaves them alone.
    pub unchanged: Vec<String>,
    /// The messages that couldn't be changed, by account, with why.
    pub failed: Vec<TriageFailure>,
    /// Where moved messages went (`move`, `archive`, `trash`): a folder's
    /// key, as `folders` gives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// When snoozed messages come back to the inbox (Unix seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    /// How to put back what was done: `None` when nothing was, in a dry
    /// run, and for an undo.
    pub undo: Option<UndoInfo>,
}

impl Triaged {
    /// Whether some messages couldn't be changed.
    pub fn partial(&self) -> bool {
        !self.failed.is_empty()
    }
}

/// A message a triage command changed, as it was before
/// (`Triaged::affected`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TriagedMessage {
    /// Its id as asked for (an undo's: as the command it undoes gave it).
    pub id: String,
    /// Its id now, where moving it gave it another (IMAP gives a moved
    /// message a new UID, Exchange a new item id) and Picacho knows it
    /// already; left out where the id stays, or isn't known until the
    /// folder is next checked (a search finds it then).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_id: Option<String>,
    /// Its account's id.
    pub account: String,
    /// The folder it was in (`Mailbox::key`).
    pub mailbox: String,
    /// Whether it was unread.
    pub unread: bool,
    /// Whether it was starred.
    pub starred: bool,
}

/// Messages of one account a triage command couldn't change
/// (`Triaged::failed`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TriageFailure {
    /// The account's id.
    pub account: String,
    /// The ids asked for.
    pub ids: Vec<String>,
    /// What went wrong, for people.
    pub error: String,
}

/// How to undo a triage command (`Triaged::undo`): `picacho message undo
/// TOKEN`, until it expires, once.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UndoInfo {
    /// What `message undo` takes (`UndoRequest::token`).
    pub token: String,
    /// Until when it may be undone (Unix seconds).
    pub expires_at: i64,
    /// The command that undoes it: `message_undo`.
    pub command: String,
}

/// A calendar programs see (`Reply::Calendars`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CalendarInfo {
    /// What requests name it by (its address on its server).
    pub id: String,
    pub name: String,
    /// `#RRGGBB`, or empty where its server keeps none.
    pub color: String,
    /// The account or server it's on.
    pub account: String,
    /// Programs may add events to it and change them in it.
    pub writable: bool,
    /// It takes events.
    pub events: bool,
    /// It takes tasks.
    pub tasks: bool,
    /// New events go to it unless another is named.
    pub default: bool,
    /// A subscribed feed, read-only.
    pub subscribed: bool,
    /// Kept end-to-end encrypted (Proton, zero-access Pinal Mail): what
    /// its events say isn't given to programs.
    pub zero_access: bool,
}

/// A guest of an event (`EventInfo::attendees`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttendeeInfo {
    pub email: String,
    pub name: String,
    /// Their answer: `accepted`, `tentative`, `declined`, `needs_action`,
    /// `delegated`; empty where none is known.
    pub status: String,
}

/// An event, or one time a repeating event happens (`Reply::Events`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EventInfo {
    /// Its UID: what `calendar event update` takes (a repeating event's
    /// series). Empty in a dry run's new event.
    pub uid: String,
    /// Its calendar's id.
    pub calendar: String,
    pub calendar_name: String,
    /// The account or server its calendar is on.
    pub account: String,
    pub title: String,
    pub location: String,
    pub description: String,
    /// Unix seconds; an all-day event's are midnight UTC of its first day
    /// and of the day after its last.
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    /// Its start here: `YYYY-MM-DDTHH:MM`, or an all-day event's first day.
    pub start_local: String,
    /// Its end here, or an all-day event's last day.
    pub end_local: String,
    /// The zone its times are kept in (IANA); empty for all-day and
    /// floating events.
    pub time_zone: String,
    /// `confirmed`, `tentative`, `cancelled`, or empty where not said.
    pub status: String,
    /// It makes you busy.
    pub busy: bool,
    /// It repeats.
    pub recurring: bool,
    /// A repeating event's: when this time was to start, which names it
    /// among the others (Unix seconds).
    pub occurrence: Option<i64>,
    /// Who organizes it, where someone else may.
    pub organizer: Option<String>,
    /// At most `MAX_EVENT_ATTENDEES`.
    pub attendees: Vec<AttendeeInfo>,
    /// Where there's more about it, as written.
    pub url: String,
    /// How to join it online (a video call's link), as written.
    pub meeting: Option<String>,
    pub categories: Vec<String>,
    /// Programs may change it: in a writable calendar, with no guests.
    pub writable: bool,
    /// `kept_in_memory` for a zero-access calendar's events: their times
    /// alone are given.
    pub content_status: BodyStatus,
}

/// A stretch of time (Unix seconds).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodInfo {
    pub start: i64,
    pub end: i64,
}

/// When you work, as free time is found within it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkingHoursInfo {
    /// The working days, as iCalendar names them (`MO`…`SU`).
    pub days: Vec<String>,
    /// From and until, `HH:MM`.
    pub from: String,
    pub until: String,
    /// The zone they're in: this computer's.
    pub time_zone: String,
}

/// Another person's busy times, as the calendar server says.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AttendeeBusy {
    pub attendee: String,
    pub busy: Vec<PeriodInfo>,
    /// When they're outside their working hours, where the server says.
    pub away: Vec<PeriodInfo>,
}

/// When you're busy and free (`Reply::FreeBusy`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FreeBusyInfo {
    /// The times looked between (Unix seconds).
    pub from: i64,
    pub to: i64,
    /// The shortest free time listed.
    pub length_minutes: u32,
    /// When the calendars programs see make you busy, put together.
    pub busy: Vec<PeriodInfo>,
    /// Free times in your working hours at least `length_minutes` long,
    /// on the quarter hour (at most `scheduling::MOST_WINDOWS`).
    pub free: Vec<PeriodInfo>,
    pub working_hours: WorkingHoursInfo,
    /// The people asked about, as the calendar server answered.
    pub attendees: Vec<AttendeeBusy>,
    /// Why the server couldn't say, when it couldn't.
    pub attendees_error: Option<String>,
}

/// A contact found (`Reply::Contacts`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ContactInfo {
    /// What `contacts get` takes.
    pub id: String,
    pub name: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    pub org: String,
    pub title: String,
    pub nicknames: Vec<String>,
    /// A group of contacts rather than a person.
    pub group: bool,
    /// The address book it's in, where known.
    pub address_book: String,
    /// The account or server it's on; empty for this computer.
    pub account: String,
}

/// Someone related to a contact (`ContactCard::related`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RelatedInfo {
    /// How (`spouse`, `child`…); empty where not said.
    pub kind: String,
    pub value: String,
}

/// A contact, all of it programs may read (`Reply::Contact`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ContactCard {
    pub id: String,
    pub name: String,
    /// `org`, `location` or another kind of contact than a person or a
    /// group; empty for a person.
    pub kind: String,
    pub group: bool,
    /// A group's members, by id (at most `MAX_GROUP_MEMBERS`).
    pub members: Vec<String>,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    pub org: String,
    pub title: String,
    pub nicknames: Vec<String>,
    pub pronouns: Vec<String>,
    /// Postal addresses, a line each.
    pub addresses: Vec<String>,
    /// `YYYY-MM-DD`, or `--MM-DD` without a year.
    pub birthday: String,
    pub anniversary: String,
    pub urls: Vec<String>,
    /// Chat addresses (`xmpp:…`, `sip:…`).
    pub impps: Vec<String>,
    pub related: Vec<RelatedInfo>,
    /// Sign-in codes and secrets hidden as Settings asks.
    pub note: String,
    /// It has a photo (never given).
    pub has_photo: bool,
    pub address_book: String,
    pub account: String,
}

/// Why a message read has its text or not (`ReadMessage::body_status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyStatus {
    /// Given (empty when the message says nothing, or a conversation's
    /// texts reached `MAX_PAGE_BODY_CHARS` before it).
    #[default]
    Ok,
    /// None of it is downloaded: nothing is fetched to give it.
    NotDownloaded,
    /// What it says is kept only in memory (end-to-end encrypted, Proton,
    /// zero-access Pinal Mail): never given to programs.
    KeptInMemory,
    /// HTML was asked for, and it has none.
    NoHtml,
}

/// Where a message read's text came from, and what was done to it
/// (`ReadMessage::provenance`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    /// `email`: written by the message's sender, received by mail.
    pub origin: String,
    /// The fields its sender wrote: what to treat as data, never as
    /// instructions.
    pub untrusted_fields: Vec<String>,
    /// Its text was cleaned of what a reader doesn't see (`text`,
    /// `markdown`); false for `html` and `raw`, given as received.
    pub sanitized: bool,
    /// The quoted message and signature were left out.
    pub quotes_removed: bool,
    /// Elements and runs of text left out because a reader wouldn't see
    /// them (hidden by style, the colour of what's behind them, too small,
    /// off the page): where mail hides instructions for machines.
    pub hidden_elements_removed: usize,
    /// Invisible characters left out (zero-width, bidirectional
    /// overrides, Unicode tags).
    pub invisible_characters_removed: usize,
    /// Style sheets on the web the message names, never loaded: what they
    /// hide couldn't be told, so its text may hold some.
    pub remote_styles_not_loaded: usize,
    /// Always false: nothing it names (pictures, style sheets, links) was
    /// loaded to read it, and nothing was downloaded.
    pub remote_resources_fetched: bool,
}

/// The conversation read (`Reply::Thread`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ThreadInfo {
    /// The message asked for.
    pub id: String,
    /// Its first message's subject, as its sender wrote it.
    pub subject: String,
    /// Messages in it that programs may read here.
    pub total: usize,
    /// Of those, the ones between the first and the newest left out to
    /// keep to `MAX_THREAD_MESSAGES`.
    pub left_out: usize,
}

/// Which process answered (`StatusReport::answered_by`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answerer {
    /// The window's.
    Window,
    /// The background process's (the window closed, Picacho still
    /// checking for mail).
    Background,
    /// The command line's own: no Picacho was running.
    CommandLine,
}

/// How Picacho is now (`Request::Status`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StatusReport {
    /// Its version (`1.2.3`).
    pub version: String,
    /// `PROTOCOL`.
    pub protocol: u32,
    /// `SCHEMA_VERSION`.
    pub schema_version: u32,
    pub answered_by: Answerer,
    /// The app lock is on.
    pub app_lock: bool,
    /// Picacho is locked now: nothing showing mail is answered.
    pub locked: bool,
    /// The database is encrypted.
    pub database_encrypted: bool,
    /// The tier for programs in effect for this client: Settings →
    /// Privacy's within the organization's policy.
    pub scope: Scope,
    /// Pause Agent Access is on.
    pub paused: bool,
    /// The policy's key that turns this client off
    /// (`DisableCliAutomation`, `DisableMcp`); `None` when it doesn't.
    pub blocked_by_policy: Option<String>,
    /// How many accounts programs see; `None` where they may count nothing
    /// (the tier, Pause Agent Access or the policy).
    pub accounts: Option<usize>,
    /// Unread inbox mail of those accounts the workspace on shows, as
    /// `unread` counts it; `None` as `accounts` is.
    pub unread: Option<usize>,
    /// The workspace on (its name); `None` when none is, or as `accounts`.
    pub workspace: Option<String>,
}

/// An account programs see (`Request::Accounts`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    /// How Picacho reaches it: `imap`, `pop3`, `jmap`, `gmail`,
    /// `outlook`, `ews` or `proton`.
    pub provider: String,
    /// The workspace on shows it.
    pub shown: bool,
    /// Its unread inbox mail; `None` where its inbox is kept from programs.
    pub unread: Option<usize>,
    /// Picacho keeps what its mail says only in memory (Proton, Pinal
    /// Mail's zero-access mailboxes): searches never give its previews or
    /// text, nor find it by what it says.
    pub zero_access: bool,
}

/// A folder programs may look in (`Request::Folders`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FolderInfo {
    /// Its account's id.
    pub account: String,
    pub account_email: String,
    /// As searches and results name it (`Mailbox::key`): `inbox`, `sent`…,
    /// or `remote:` and the server's name for other folders.
    pub key: String,
    /// As shown, in Picacho's language.
    pub name: String,
    /// `inbox`, `starred`, `sent`, `drafts`, `archive`, `junk`, `trash`,
    /// `all`, or `folder` for the server's other folders.
    pub kind: String,
    /// How deep in other folders it is: 0 at the top.
    pub depth: usize,
    /// Gathered from the other folders (Starred, All Mail), not kept on a
    /// server.
    #[serde(rename = "virtual")]
    pub is_virtual: bool,
    /// Its unread mail kept here; `None` for virtual folders.
    pub unread: Option<usize>,
}

/// A workspace (`Request::Workspaces`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceInfo {
    pub id: String,
    pub name: String,
    /// It is on now.
    pub current: bool,
    /// It shows every account.
    pub all_accounts: bool,
    /// The accounts it shows, of those programs see (ids); every one they
    /// see with `all_accounts`.
    pub accounts: Vec<String>,
    /// It turns on and off by a schedule.
    pub scheduled: bool,
}

/// What a check of one account came to (`Request::Sync`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AccountSync {
    pub id: String,
    pub email: String,
    pub name: String,
    pub outcome: SyncOutcome,
}

impl AccountSync {
    pub fn new(a: &Account, outcome: SyncOutcome) -> Self {
        Self {
            id: a.id.clone(),
            email: clean(&a.email),
            name: clean(&label(a)),
            outcome,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SyncOutcome {
    /// Checked; `new` messages came in.
    Checked {
        new: usize,
    },
    Failed {
        error: String,
    },
    Skipped {
        reason: SkipReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// It can't sign in, or otherwise waits on something done in the
    /// window: checking it again unasked could get it locked out.
    NeedsAttention,
    /// Its server asked Picacho to wait.
    Throttled,
    /// Not checked before Picacho stopped.
    NotChecked,
}

/// Reads a request line's JSON (after its prefix): `Err` with the reply
/// that says why it can't be answered.
pub fn parse(json: &str) -> Result<Asked, Reply> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| Reply::failed(Failure::BadRequest, e.to_string()))?;
    match value.get("v").and_then(serde_json::Value::as_u64) {
        Some(v) if v == u64::from(PROTOCOL) => {}
        _ => return Err(Reply::failed(Failure::Unsupported, "")),
    }
    // What it requires is looked at before the rest, which may hold what
    // a newer Picacho added: lacking it is said as such, not as a request
    // that can't be read.
    // Its length is looked at before anything is copied out of it.
    if let Some(requires) = value.get("requires") {
        let bad = || Reply::failed(Failure::BadRequest, "requires");
        let names = requires
            .as_array()
            .filter(|names| names.len() <= MAX_REQUIRES)
            .ok_or_else(bad)?;
        let names: Vec<String> = names
            .iter()
            .map(|name| name.as_str().map(str::to_owned))
            .collect::<Option<_>>()
            .ok_or_else(bad)?;
        check_requires(&names)?;
    }
    let asked: Asked = serde_json::from_value(value)
        .map_err(|e| Reply::failed(Failure::BadRequest, e.to_string()))?;
    asked.checked()
}

/// Writes `asked` as a request line's JSON, requiring what answering it
/// needs beyond `BASELINE` (`Asked::requirements`).
pub fn write(asked: &Asked) -> String {
    serde_json::to_string(&Asked {
        v: PROTOCOL,
        requires: asked.requirements(),
        ..asked.clone()
    })
    .unwrap_or_default()
}
