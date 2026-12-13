//! The registry of what the command line and the socket do: one
//! `Operation` for each, with its input's and output's JSON Schema
//! (`schema`), the limits its fields keep to, its safety `Tier` and the
//! capability tier it needs (`Scope`, Settings → Privacy); the
//! request's options (`OPTIONS`); and the capabilities a Picacho has
//! (`CAPABILITIES`), which newer ones add to without changing `PROTOCOL`.
//!
//! The command line's commands, `picacho capabilities` and `picacho schema`
//! are read from here, and `Request::operation` ties each request to its
//! operation, so an operation added to `Request` can't go undescribed.
#![cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
use super::schema;
use super::*;
use serde::Serialize;
use serde_json::Value;

/// How much an operation may do, and so what stands before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Tells about Picacho itself (its version, what it takes), nothing of
    /// the mail.
    Introspect,
    /// Reads counts and accounts' names, never what mail says.
    Metadata,
    /// Reads mail (who wrote it, when, about what; what it says with the
    /// `read_body` tier), calendars' events and free times, or contacts:
    /// refused while Picacho is locked, and beyond what Settings →
    /// Privacy's tier for programs allows.
    Content,
    /// Changes something in Picacho (checks for mail, locks it, saves an
    /// attachment, writes or deletes a draft, marks, moves or snoozes mail
    /// in a way that can be undone, adds or changes an event without
    /// guests, adds or completes a task), never sending mail or deleting it
    /// for good; an idempotency key keeps it from being done twice.
    Action,
    /// Puts something before a person to finish (a new message in the
    /// window, never sent); waits for Picacho to be unlocked unless the
    /// request is non-interactive. An idempotency key keeps it from being
    /// done twice.
    Interactive,
}

impl Tier {
    /// Whether an operation of the tier changes something, rather than
    /// only reading: what an idempotency key keeps from being done twice.
    pub fn changes_something(self) -> bool {
        matches!(self, Tier::Action | Tier::Interactive)
    }
}

/// Where an operation is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Transport {
    /// By the Picacho running on the data directory, over its socket
    /// (`Request`), or by the command line as it would when none runs.
    Socket,
    /// By the command line itself, from this registry: nothing is asked.
    Local,
}

/// What a limit counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// UTF-8 bytes.
    Bytes,
    /// Characters (Unicode scalar values).
    Characters,
    /// Items of a list.
    Items,
}

/// What becomes of a value beyond a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    /// The request is refused (`bad_request`, or `not_a_file`).
    Refused,
    /// It is brought within the limit (a search's number of results).
    Clamped,
    /// It is cut to the limit (a result's preview).
    Cut,
}

/// A limit a field keeps to. `field` is named as in the JSON (`to[]`: each
/// item of `to`; `messages[].preview`: a field of a reply's items).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Limit {
    pub field: &'static str,
    pub min: usize,
    pub max: usize,
    pub unit: Unit,
    pub over: Over,
}

impl Limit {
    /// At most `max` bytes, refused beyond.
    const fn bytes(field: &'static str, max: usize) -> Self {
        Self {
            field,
            min: 0,
            max,
            unit: Unit::Bytes,
            over: Over::Refused,
        }
    }

    /// At most `max` items, refused beyond.
    const fn items(field: &'static str, max: usize) -> Self {
        Self {
            field,
            min: 0,
            max,
            unit: Unit::Items,
            over: Over::Refused,
        }
    }
}

/// One operation: what it is, what it takes and gives, and how far it may
/// reach.
#[derive(Clone, Copy, Debug)]
pub struct Operation {
    /// As typed and as the request's `command` (`search`).
    pub command: &'static str,
    /// What it does, in a line (English: what programs read).
    pub summary: &'static str,
    pub tier: Tier,
    /// The capability tier it needs at least (Settings → Privacy →
    /// Programs on This Computer, within the organization's policy). A
    /// search needs `read_body` too to look at what mail says.
    pub scope: Scope,
    pub transport: Transport,
    /// A command of the command line's (`picacho search`); the socket's
    /// `hello` is asked for by `picacho capabilities` instead.
    pub typed: bool,
    /// The capability a Picacho that answers it has (`operation.search`);
    /// none for what the command line does itself.
    pub capability: Option<&'static str>,
    /// The `reply` tag of its answer on the socket (`found`).
    pub reply: Option<&'static str>,
    pub limits: &'static [Limit],
    /// The JSON Schema of its input: `--input-json`'s object, and the
    /// socket's `request` but its `command`.
    pub input: fn() -> Value,
    /// The JSON Schema of its output: an envelope's `data` when done.
    pub output: fn() -> Value,
    /// The JSON Schema of each kind of `--format jsonl` record it prints,
    /// by `record` (`message`, `summary`).
    pub records: fn() -> Vec<(&'static str, Value)>,
    /// The list it gives a page at a time, whose items' fields `--fields`,
    /// `--compact` and `--full` choose among; `None` for what gives none.
    pub items: Option<&'static Items>,
}

/// The items of an operation's list (`Operation::items`): each page of
/// them starts where `cursor` or `offset` says and ends with `next_cursor`
/// and `has_more`, and `--fields` (or `--compact`, `--full`) chooses which
/// of their fields are printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Items {
    /// The list in its output (`messages`).
    pub list: &'static str,
    /// Each item's `--format jsonl` record (`message`).
    pub record: &'static str,
    /// Every field an item may have, in the order they're written.
    pub fields: &'static [&'static str],
    /// Those every item printed keeps, whatever is chosen: what names it.
    pub key: &'static [&'static str],
    /// Those `--compact` prints (the key among them).
    pub compact: &'static [&'static str],
    /// Those given only when asked for (`--full`, or named by `--fields`):
    /// a message's text.
    pub extra: &'static [&'static str],
}

/// A search's results (`Found`).
pub const MESSAGES: Items = Items {
    list: "messages",
    record: "message",
    fields: &[
        "id",
        "account",
        "account_email",
        "mailbox",
        "date",
        "from",
        "sender",
        "subject",
        "preview",
        "unread",
        "starred",
        "link",
        "body",
        "body_truncated",
    ],
    key: &["id"],
    compact: &["id", "date", "from", "subject", "unread"],
    extra: &["body", "body_truncated"],
};

/// The accounts programs see (`AccountInfo`).
pub const ACCOUNT_ITEMS: Items = Items {
    list: "accounts",
    record: "account",
    fields: &[
        "id",
        "email",
        "name",
        "provider",
        "shown",
        "unread",
        "zero_access",
    ],
    key: &["id"],
    compact: &["id", "email", "name"],
    extra: &[],
};

/// Folders (`FolderInfo`).
pub const FOLDER_ITEMS: Items = Items {
    list: "folders",
    record: "folder",
    fields: &[
        "account",
        "account_email",
        "key",
        "name",
        "kind",
        "depth",
        "virtual",
        "unread",
    ],
    key: &["account", "key"],
    compact: &["account", "key", "name", "unread"],
    extra: &[],
};

/// Workspaces (`WorkspaceInfo`).
pub const WORKSPACE_ITEMS: Items = Items {
    list: "workspaces",
    record: "workspace",
    fields: &[
        "id",
        "name",
        "current",
        "all_accounts",
        "accounts",
        "scheduled",
    ],
    key: &["id"],
    compact: &["id", "name", "current"],
    extra: &[],
};

/// Calendars (`CalendarInfo`).
pub const CALENDAR_ITEMS: Items = Items {
    list: "calendars",
    record: "calendar",
    fields: &[
        "id",
        "name",
        "color",
        "account",
        "writable",
        "events",
        "tasks",
        "default",
        "subscribed",
        "zero_access",
    ],
    key: &["id"],
    compact: &["id", "name", "account", "writable"],
    extra: &[],
};

/// Events (`EventInfo`).
pub const EVENT_ITEMS: Items = Items {
    list: "events",
    record: "event",
    fields: &[
        "uid",
        "calendar",
        "calendar_name",
        "account",
        "title",
        "location",
        "description",
        "start",
        "end",
        "all_day",
        "start_local",
        "end_local",
        "time_zone",
        "status",
        "busy",
        "recurring",
        "occurrence",
        "organizer",
        "attendees",
        "url",
        "meeting",
        "categories",
        "writable",
        "content_status",
    ],
    key: &["uid", "start"],
    compact: &["uid", "start", "start_local", "end_local", "title"],
    extra: &[],
};

/// Contacts found (`ContactInfo`).
pub const CONTACT_ITEMS: Items = Items {
    list: "contacts",
    record: "contact",
    fields: &[
        "id",
        "name",
        "emails",
        "phones",
        "org",
        "title",
        "nicknames",
        "group",
        "address_book",
        "account",
    ],
    key: &["id"],
    compact: &["id", "name", "emails"],
    extra: &[],
};

/// Tasks (`TaskInfo`).
pub const TASK_ITEMS: Items = Items {
    list: "tasks",
    record: "task",
    fields: &[
        "uid",
        "list",
        "list_name",
        "account",
        "title",
        "notes",
        "due",
        "due_local",
        "all_day",
        "priority",
        "tags",
        "parent",
        "url",
        "status",
        "completed_at",
        "repeats",
        "writable",
        "content_status",
    ],
    key: &["uid"],
    compact: &["uid", "due_local", "title", "status"],
    extra: &[],
};

/// Parcels (`ParcelInfo`).
pub const PARCEL_ITEMS: Items = Items {
    list: "parcels",
    record: "parcel",
    fields: &[
        "key",
        "title",
        "tracking_number",
        "order",
        "orders",
        "carrier",
        "service",
        "from",
        "status",
        "delivered",
        "assumed_delivered",
        "manual",
        "expected_arrival",
        "tracking_url",
        "contents",
        "products",
        "updated",
        "source",
        "account",
        "account_email",
        "messages",
        "link",
    ],
    key: &["key"],
    compact: &["key", "title", "status", "expected_arrival", "updated"],
    extra: &[],
};

/// Receipts (`ReceiptInfo`).
pub const RECEIPT_ITEMS: Items = Items {
    list: "receipts",
    record: "receipt",
    fields: &[
        "key",
        "merchant",
        "date",
        "kind",
        "total",
        "order",
        "source",
        "lines",
        "account",
        "account_email",
        "messages",
        "link",
    ],
    key: &["key"],
    compact: &["key", "merchant", "date", "kind", "total"],
    extra: &[],
};

/// Trips (`TripInfo`).
pub const TRIP_ITEMS: Items = Items {
    list: "trips",
    record: "trip",
    fields: &[
        "key",
        "title",
        "destination",
        "start",
        "end",
        "first_day",
        "last_day",
        "upcoming",
        "cancelled",
        "confirmations",
        "segments",
        "account",
        "account_email",
        "link",
    ],
    key: &["key"],
    compact: &["key", "title", "first_day", "last_day", "upcoming"],
    extra: &[],
};

/// Drafts (`DraftInfo`).
pub const DRAFT_ITEMS: Items = Items {
    list: "drafts",
    record: "draft",
    fields: &[
        "id",
        "account",
        "account_email",
        "from",
        "to",
        "cc",
        "bcc",
        "subject",
        "preview",
        "body",
        "body_truncated",
        "body_status",
        "attachments",
        "replying_to",
        "forwarding",
        "encrypt",
        "send_at",
        "state",
        "untrusted_content",
        "link",
    ],
    key: &["id"],
    compact: &["id", "to", "subject", "state"],
    extra: &["body", "body_truncated"],
};

impl Operation {
    /// Whether its answer may come from the running Picacho, and so it
    /// takes the request's options (`OPTIONS`).
    pub fn asks(&self) -> bool {
        self.transport == Transport::Socket
    }

    /// Whether an idempotency key keeps it from being done twice.
    pub fn changes_something(&self) -> bool {
        self.tier.changes_something()
    }

    /// The JSON Schema of its input (`input`).
    pub fn input_schema(&self) -> Value {
        (self.input)()
    }

    /// The JSON Schema of its output (`output`).
    pub fn output_schema(&self) -> Value {
        (self.output)()
    }

    /// How it is described by `picacho capabilities`.
    pub fn info(&self) -> OperationInfo {
        OperationInfo {
            command: self.command,
            summary: self.summary,
            tier: self.tier,
            scope: self.scope,
            transport: self.transport,
            typed: self.typed,
            capability: self.capability,
            changes_something: self.changes_something(),
            dry_run: self.asks(),
            pages: self.items.is_some(),
            fields: self.items.map_or(&[], |i| i.fields),
            compact_fields: self.items.map_or(&[], |i| i.compact),
            limits: self.limits,
        }
    }
}

const ACCOUNT: Limit = Limit::bytes("account", MAX_ACCOUNT);
const CURSOR: Limit = Limit::bytes("cursor", MAX_CURSOR);
const OFFSET: Limit = Limit::items("offset", MAX_OFFSET);
/// A list's page: at most so many items, brought within the bounds.
const LIST_LIMIT: Limit = Limit {
    field: "limit",
    min: 1,
    max: MAX_LIST,
    unit: Unit::Items,
    over: Over::Clamped,
};

pub const UNREAD: Operation = Operation {
    command: "unread",
    summary: "How many unread messages the inboxes have",
    tier: Tier::Metadata,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.unread"),
    reply: Some("unread"),
    limits: &[ACCOUNT],
    input: schema::unread_input,
    output: schema::unread_output,
    records: schema::unread_records,
    items: None,
};

pub const SEARCH: Operation = Operation {
    command: "search",
    summary: "The newest messages matching a search",
    tier: Tier::Content,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.search"),
    reply: Some("found"),
    limits: &[
        Limit {
            field: "query",
            min: 1,
            max: MAX_QUERY,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        Limit {
            field: "limit",
            min: 1,
            max: MAX_RESULTS,
            unit: Unit::Items,
            over: Over::Clamped,
        },
        ACCOUNT,
        CURSOR,
        OFFSET,
        Limit {
            field: "max_body_chars",
            min: 1,
            max: MAX_BODY_CHARS,
            unit: Unit::Characters,
            over: Over::Clamped,
        },
        Limit {
            field: "messages[].preview",
            min: 0,
            max: PREVIEW_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
        Limit {
            field: "messages[].body",
            min: 0,
            max: MAX_BODY_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::search_input,
    output: schema::search_output,
    records: schema::search_records,
    items: Some(&MESSAGES),
};

pub const SYNC: Operation = Operation {
    command: "sync",
    summary: "Checks the inboxes for new mail now",
    tier: Tier::Action,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.sync"),
    reply: Some("synced"),
    limits: &[ACCOUNT],
    input: schema::sync_input,
    output: schema::sync_output,
    records: schema::sync_records,
    items: None,
};

pub const LOCK: Operation = Operation {
    command: "lock",
    summary: "Locks Picacho, when its app lock is on",
    tier: Tier::Action,
    scope: Scope::Off,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.lock"),
    reply: Some("locked"),
    limits: &[],
    input: schema::lock_input,
    output: schema::lock_output,
    records: schema::lock_records,
    items: None,
};

pub const COMPOSE: Operation = Operation {
    command: "compose",
    summary: "Opens a new message in Picacho's window",
    tier: Tier::Interactive,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.compose"),
    reply: Some("composing"),
    limits: &[
        Limit::bytes("from", MAX_ACCOUNT),
        Limit::items("to", MAX_ADDRESSES),
        Limit::items("cc", MAX_ADDRESSES),
        Limit::items("bcc", MAX_ADDRESSES),
        Limit::bytes("to[]", MAX_ADDRESS),
        Limit::bytes("cc[]", MAX_ADDRESS),
        Limit::bytes("bcc[]", MAX_ADDRESS),
        Limit::bytes("subject", MAX_SUBJECT),
        Limit::bytes("body", MAX_BODY),
        Limit::items("attachments", MAX_ATTACHMENTS),
        Limit::bytes("attachments[]", MAX_PATH),
    ],
    input: schema::compose_input,
    output: schema::compose_output,
    records: schema::compose_records,
    items: None,
};

pub const HELLO: Operation = Operation {
    command: "hello",
    summary: "What the running Picacho is and can do",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Socket,
    typed: false,
    capability: Some("operation.hello"),
    reply: Some("hello"),
    limits: &[],
    input: schema::hello_input,
    output: schema::hello_output,
    records: schema::hello_records,
    items: None,
};

pub const STATUS: Operation = Operation {
    command: "status",
    summary: "How Picacho is now, and what programs may ask",
    tier: Tier::Metadata,
    scope: Scope::Off,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.status"),
    reply: Some("status"),
    limits: &[],
    input: schema::status_input,
    output: schema::status_output,
    records: schema::status_records,
    items: None,
};

pub const ACCOUNTS: Operation = Operation {
    command: "accounts",
    summary: "The accounts programs see",
    tier: Tier::Metadata,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.accounts"),
    reply: Some("accounts"),
    limits: &[LIST_LIMIT, CURSOR, OFFSET],
    input: schema::accounts_input,
    output: schema::accounts_output,
    records: schema::accounts_records,
    items: Some(&ACCOUNT_ITEMS),
};

pub const FOLDERS: Operation = Operation {
    command: "folders",
    summary: "The folders programs may look in",
    tier: Tier::Metadata,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.folders"),
    reply: Some("folders"),
    limits: &[ACCOUNT, LIST_LIMIT, CURSOR, OFFSET],
    input: schema::folders_input,
    output: schema::folders_output,
    records: schema::folders_records,
    items: Some(&FOLDER_ITEMS),
};

pub const WORKSPACES: Operation = Operation {
    command: "workspaces",
    summary: "The workspaces, and which is on",
    tier: Tier::Metadata,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.workspaces"),
    reply: Some("workspaces"),
    limits: &[LIST_LIMIT, CURSOR, OFFSET],
    input: schema::workspaces_input,
    output: schema::workspaces_output,
    records: schema::workspaces_records,
    items: Some(&WORKSPACE_ITEMS),
};

/// What reading a message or a conversation keeps to (`ReadRequest`).
const READ_LIMITS: &[Limit] = &[
    Limit {
        field: "id",
        min: 1,
        max: MAX_MESSAGE_ID,
        unit: Unit::Bytes,
        over: Over::Refused,
    },
    Limit {
        field: "max_body_chars",
        min: 1,
        max: MAX_READ_CHARS,
        unit: Unit::Characters,
        over: Over::Clamped,
    },
];

pub const MESSAGE_GET: Operation = Operation {
    command: "message_get",
    summary: "One message, its text cleaned of what a reader doesn't see",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_get"),
    reply: Some("message"),
    limits: &[
        READ_LIMITS[0],
        READ_LIMITS[1],
        Limit {
            field: "message.body",
            min: 0,
            max: MAX_READ_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
        Limit {
            field: "message.attachments",
            min: 0,
            max: MAX_ATTACHMENT_NAMES,
            unit: Unit::Items,
            over: Over::Cut,
        },
    ],
    input: schema::message_get_input,
    output: schema::message_get_output,
    records: schema::message_get_records,
    items: None,
};

pub const THREAD_GET: Operation = Operation {
    command: "thread_get",
    summary: "The conversation a message is in, each message's text cleaned",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.thread_get"),
    reply: Some("thread"),
    limits: &[
        READ_LIMITS[0],
        READ_LIMITS[1],
        Limit {
            field: "messages",
            min: 1,
            max: MAX_THREAD_MESSAGES,
            unit: Unit::Items,
            over: Over::Cut,
        },
        Limit {
            field: "messages[].body",
            min: 0,
            max: MAX_READ_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::thread_get_input,
    output: schema::thread_get_output,
    records: schema::thread_get_records,
    items: None,
};

pub const ATTACHMENT_LIST: Operation = Operation {
    command: "attachment_list",
    summary: "A message's attachments, and whether each can be saved now",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.attachment_list"),
    reply: Some("attachments"),
    limits: &[
        READ_LIMITS[0],
        Limit {
            field: "attachments",
            min: 0,
            max: MAX_LISTED_ATTACHMENTS,
            unit: Unit::Items,
            over: Over::Cut,
        },
        Limit {
            field: "attachments[].name",
            min: 0,
            max: MAX_ATTACHMENT_NAME,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::attachment_list_input,
    output: schema::attachment_list_output,
    records: schema::attachment_list_records,
    items: None,
};

pub const ATTACHMENT_SAVE: Operation = Operation {
    command: "attachment_save",
    summary: "Saves one of a message's attachments as a file",
    tier: Tier::Action,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.attachment_save"),
    reply: Some("attachment_saved"),
    limits: &[
        READ_LIMITS[0],
        Limit {
            field: "part",
            min: 0,
            max: MAX_PART,
            unit: Unit::Items,
            over: Over::Refused,
        },
        Limit::bytes("out", MAX_PATH),
        Limit {
            field: "max_bytes",
            min: 1,
            max: MAX_SAVE_BYTES as usize,
            unit: Unit::Bytes,
            over: Over::Clamped,
        },
    ],
    input: schema::attachment_save_input,
    output: schema::attachment_save_output,
    records: schema::attachment_save_records,
    items: None,
};

/// What a conversation's summary or action items take (`ThreadRequest`).
const THREAD_LIMITS: &[Limit] = &[READ_LIMITS[0]];

pub const SUMMARY_GET: Operation = Operation {
    command: "summary_get",
    summary: "The summary kept of the conversation a message is in",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.summary_get"),
    reply: Some("thread_summary"),
    limits: &[
        THREAD_LIMITS[0],
        Limit {
            field: "summary.text",
            min: 0,
            max: MAX_SUMMARY_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::summary_get_input,
    output: schema::summary_get_output,
    records: schema::summary_get_records,
    items: None,
};

pub const ASK: Operation = Operation {
    command: "ask",
    summary: "A question answered from mail, attachments and events, citing its sources",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.ask"),
    reply: Some("answer"),
    limits: &[
        Limit::bytes("question", MAX_QUESTION),
        ACCOUNT,
        Limit {
            field: "answer.text",
            min: 0,
            max: MAX_ANSWER_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
        Limit {
            field: "answer.sources",
            min: 0,
            max: MAX_ANSWER_SOURCES,
            unit: Unit::Items,
            over: Over::Cut,
        },
    ],
    input: schema::ask_input,
    output: schema::ask_output,
    records: schema::ask_records,
    items: None,
};

pub const FIND: Operation = Operation {
    command: "find",
    summary: "Mail, attachments, events, tasks and contacts holding the words, ranked together",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.find"),
    reply: Some("results"),
    limits: &[
        Limit {
            field: "query",
            min: 1,
            max: MAX_FIND_QUERY,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        ACCOUNT,
        Limit {
            field: "limit",
            min: 1,
            max: MAX_FIND,
            unit: Unit::Items,
            over: Over::Clamped,
        },
        Limit {
            field: "results[].snippet",
            min: 0,
            max: MAX_FIND_SNIPPET_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::find_input,
    output: schema::find_output,
    records: schema::find_records,
    items: None,
};

pub const DIGEST_SHOW: Operation = Operation {
    command: "digest_show",
    summary: "A daily digest kept, its lines leading to their messages",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.digest_show"),
    reply: Some("digest"),
    limits: &[
        ACCOUNT,
        Limit {
            field: "day",
            min: MAX_DAY,
            max: MAX_DAY,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        Limit {
            field: "digest.primary[].text",
            min: 0,
            max: MAX_EXTRACT_FIELD,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::digest_show_input,
    output: schema::digest_show_output,
    records: schema::digest_show_records,
    items: None,
};

pub const ACTION_ITEMS_EXTRACT: Operation = Operation {
    command: "action_items_extract",
    summary: "The deadlines and action items in the conversation a message is in, added as tasks if asked",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.action_items_extract"),
    reply: Some("action_items"),
    limits: &[
        THREAD_LIMITS[0],
        TASK_LIST,
        Limit {
            field: "items",
            min: 0,
            max: crate::manage::action_items::MAX_ITEMS,
            unit: Unit::Items,
            over: Over::Cut,
        },
        Limit {
            field: "items[].sentence",
            min: 0,
            max: MAX_EXTRACT_FIELD,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::action_items_extract_input,
    output: schema::action_items_extract_output,
    records: schema::action_items_extract_records,
    items: None,
};

/// What a page of parcels, receipts or trips keeps to.
const EXTRACT_LIMITS: &[Limit] = &[ACCOUNT, LIST_LIMIT, CURSOR, OFFSET];

pub const PARCELS_LIST: Operation = Operation {
    command: "parcels_list",
    summary: "The parcels mail tells of, and where each is",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.parcels_list"),
    reply: Some("parcels"),
    limits: EXTRACT_LIMITS,
    input: schema::parcels_list_input,
    output: schema::parcels_list_output,
    records: schema::parcels_list_records,
    items: Some(&PARCEL_ITEMS),
};

pub const RECEIPTS_LIST: Operation = Operation {
    command: "receipts_list",
    summary: "The receipts in mail, and what was spent",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.receipts_list"),
    reply: Some("receipts"),
    limits: EXTRACT_LIMITS,
    input: schema::receipts_list_input,
    output: schema::receipts_list_output,
    records: schema::receipts_list_records,
    items: Some(&RECEIPT_ITEMS),
};

pub const TRIPS_LIST: Operation = Operation {
    command: "trips_list",
    summary: "The trips mail tells of, each booking's details",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.trips_list"),
    reply: Some("trips"),
    limits: EXTRACT_LIMITS,
    input: schema::trips_list_input,
    output: schema::trips_list_output,
    records: schema::trips_list_records,
    items: Some(&TRIP_ITEMS),
};

/// What names a draft (`DraftUpdate::id`, `DraftRequest::id`).
const DRAFT_ID: Limit = READ_LIMITS[0];
/// A draft's text as given back.
const DRAFT_BODY_OUT: Limit = Limit {
    field: "draft.body",
    min: 0,
    max: MAX_READ_CHARS,
    unit: Unit::Characters,
    over: Over::Cut,
};

pub const DRAFT_CREATE: Operation = Operation {
    command: "draft_create",
    summary: "Saves a new draft, or a reply to a message, in Drafts; nothing is sent",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.draft_create"),
    reply: Some("draft_created"),
    limits: &[
        Limit::bytes("from", MAX_ACCOUNT),
        Limit::items("to", MAX_ADDRESSES),
        Limit::items("cc", MAX_ADDRESSES),
        Limit::items("bcc", MAX_ADDRESSES),
        Limit::bytes("to[]", MAX_ADDRESS),
        Limit::bytes("cc[]", MAX_ADDRESS),
        Limit::bytes("bcc[]", MAX_ADDRESS),
        Limit::bytes("subject", MAX_SUBJECT),
        Limit::bytes("body", MAX_BODY),
        Limit::items("attachments", MAX_ATTACHMENTS),
        Limit::bytes("attachments[]", MAX_PATH),
        Limit {
            field: "reply_to",
            min: 1,
            max: MAX_MESSAGE_ID,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        DRAFT_BODY_OUT,
    ],
    input: schema::draft_create_input,
    output: schema::draft_create_output,
    records: schema::draft_create_records,
    items: None,
};

pub const DRAFT_LIST: Operation = Operation {
    command: "draft_list",
    summary: "The drafts programs see, newest first, and which the person has open",
    tier: Tier::Content,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.draft_list"),
    reply: Some("drafts"),
    limits: &[
        ACCOUNT,
        LIST_LIMIT,
        CURSOR,
        OFFSET,
        Limit {
            field: "drafts[].preview",
            min: 0,
            max: PREVIEW_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
        Limit {
            field: "drafts[].body",
            min: 0,
            max: MAX_READ_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::draft_list_input,
    output: schema::draft_list_output,
    records: schema::draft_list_records,
    items: Some(&DRAFT_ITEMS),
};

pub const DRAFT_UPDATE: Operation = Operation {
    command: "draft_update",
    summary: "Changes a draft's recipients, subject, text or files; nothing is sent",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.draft_update"),
    reply: Some("draft_updated"),
    limits: &[
        DRAFT_ID,
        Limit::items("to", MAX_ADDRESSES),
        Limit::items("cc", MAX_ADDRESSES),
        Limit::items("bcc", MAX_ADDRESSES),
        Limit::bytes("to[]", MAX_ADDRESS),
        Limit::bytes("cc[]", MAX_ADDRESS),
        Limit::bytes("bcc[]", MAX_ADDRESS),
        Limit::bytes("subject", MAX_SUBJECT),
        Limit::bytes("body", MAX_DRAFT_BODY),
        Limit::items("attachments", MAX_ATTACHMENTS),
        Limit::bytes("attachments[]", MAX_PATH),
        DRAFT_BODY_OUT,
    ],
    input: schema::draft_update_input,
    output: schema::draft_update_output,
    records: schema::draft_update_records,
    items: None,
};

pub const DRAFT_DELETE: Operation = Operation {
    command: "draft_delete",
    summary: "Deletes a draft, here and from its server's Drafts",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.draft_delete"),
    reply: Some("draft_deleted"),
    limits: &[DRAFT_ID],
    input: schema::draft_delete_input,
    output: schema::draft_delete_output,
    records: schema::draft_delete_records,
    items: None,
};

pub const OPEN: Operation = Operation {
    command: "open",
    summary: "Opens a draft in Picacho's window for the person to review and send",
    tier: Tier::Interactive,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.open"),
    reply: Some("opened"),
    limits: &[Limit {
        field: "link",
        min: 1,
        max: MAX_LINK,
        unit: Unit::Bytes,
        over: Over::Refused,
    }],
    input: schema::open_input,
    output: schema::open_output,
    records: schema::open_records,
    items: None,
};

/// What a triage command takes: its messages' ids.
const TRIAGE_LIMITS: &[Limit] = &[
    Limit {
        field: "ids",
        min: 1,
        max: MAX_TRIAGE_IDS,
        unit: Unit::Items,
        over: Over::Refused,
    },
    Limit {
        field: "ids[]",
        min: 1,
        max: MAX_MESSAGE_ID,
        unit: Unit::Bytes,
        over: Over::Refused,
    },
];

pub const MESSAGE_MARK: Operation = Operation {
    command: "message_mark",
    summary: "Marks messages read or unread, starred or unstarred; can be undone",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_mark"),
    reply: Some("marked"),
    limits: TRIAGE_LIMITS,
    input: schema::message_mark_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

pub const MESSAGE_MOVE: Operation = Operation {
    command: "message_move",
    summary: "Moves messages to another folder; can be undone",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_move"),
    reply: Some("moved"),
    limits: &[
        TRIAGE_LIMITS[0],
        TRIAGE_LIMITS[1],
        Limit {
            field: "to",
            min: 1,
            max: MAX_FOLDER_NAME,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
    ],
    input: schema::message_move_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

pub const MESSAGE_ARCHIVE: Operation = Operation {
    command: "message_archive",
    summary: "Archives messages; can be undone",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_archive"),
    reply: Some("archived"),
    limits: TRIAGE_LIMITS,
    input: schema::message_archive_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

pub const MESSAGE_TRASH: Operation = Operation {
    command: "message_trash",
    summary: "Moves messages to Trash, never deleting them for good; can be undone",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_trash"),
    reply: Some("trashed"),
    limits: TRIAGE_LIMITS,
    input: schema::message_trash_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

pub const MESSAGE_SNOOZE: Operation = Operation {
    command: "message_snooze",
    summary: "Snoozes messages until a time, when they come back to the inbox; can be undone",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_snooze"),
    reply: Some("snoozed"),
    limits: TRIAGE_LIMITS,
    input: schema::message_snooze_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

pub const MESSAGE_UNDO: Operation = Operation {
    command: "message_undo",
    summary: "Puts back what a triage command did, by the undo token it gave",
    tier: Tier::Action,
    scope: Scope::TriageAndDrafts,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.message_undo"),
    reply: Some("undone"),
    limits: &[Limit {
        field: "token",
        min: 1,
        max: MAX_UNDO_TOKEN,
        unit: Unit::Bytes,
        over: Over::Refused,
    }],
    input: schema::message_undo_input,
    output: schema::triage_output,
    records: schema::triage_records,
    items: None,
};

/// The triage commands, and their undo.
pub const TRIAGE_OPERATIONS: &[&Operation] = &[
    &MESSAGE_MARK,
    &MESSAGE_MOVE,
    &MESSAGE_ARCHIVE,
    &MESSAGE_TRASH,
    &MESSAGE_SNOOZE,
    &MESSAGE_UNDO,
];

pub const CALENDAR_LIST: Operation = Operation {
    command: "calendar_list",
    summary: "The calendars programs see, and which they may write",
    tier: Tier::Metadata,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.calendar_list"),
    reply: Some("calendars"),
    limits: &[LIST_LIMIT, CURSOR, OFFSET],
    input: schema::calendar_list_input,
    output: schema::calendar_list_output,
    records: schema::calendar_list_records,
    items: Some(&CALENDAR_ITEMS),
};

/// A calendar named in a request.
const CALENDAR: Limit = Limit::bytes("calendar", MAX_CALENDAR);
/// The times a request names.
const FROM: Limit = Limit::bytes("from", MAX_WHEN);
const TO: Limit = Limit::bytes("to", MAX_WHEN);

pub const CALENDAR_EVENTS: Operation = Operation {
    command: "calendar_events",
    summary: "The events between two times, each repeat on its own",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.calendar_events"),
    reply: Some("events"),
    limits: &[
        FROM,
        TO,
        CALENDAR,
        LIST_LIMIT,
        CURSOR,
        OFFSET,
        Limit {
            field: "events",
            min: 0,
            max: MAX_EVENT_OCCURRENCES,
            unit: Unit::Items,
            over: Over::Refused,
        },
        Limit {
            field: "events[].description",
            min: 0,
            max: MAX_EVENT_TEXT_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
        Limit {
            field: "events[].attendees",
            min: 0,
            max: MAX_EVENT_ATTENDEES,
            unit: Unit::Items,
            over: Over::Cut,
        },
    ],
    input: schema::calendar_events_input,
    output: schema::calendar_events_output,
    records: schema::calendar_events_records,
    items: Some(&EVENT_ITEMS),
};

pub const CALENDAR_FREEBUSY: Operation = Operation {
    command: "calendar_freebusy",
    summary: "When you're busy and free between two times, and others as the calendar server says",
    tier: Tier::Content,
    scope: Scope::ReadMetadata,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.calendar_freebusy"),
    reply: Some("free_busy"),
    limits: &[
        FROM,
        TO,
        Limit::items("attendees", MAX_FREEBUSY_ATTENDEES),
        Limit::bytes("attendees[]", MAX_ADDRESS),
        ACCOUNT,
        Limit {
            field: "length_minutes",
            min: (crate::manage::backend::scheduling::STEP / 60) as usize,
            max: (crate::manage::backend::scheduling::MOST_LENGTH / 60) as usize,
            unit: Unit::Items,
            over: Over::Clamped,
        },
        Limit {
            field: "free",
            min: 0,
            max: crate::manage::backend::scheduling::MOST_WINDOWS,
            unit: Unit::Items,
            over: Over::Cut,
        },
    ],
    input: schema::calendar_freebusy_input,
    output: schema::calendar_freebusy_output,
    records: schema::calendar_freebusy_records,
    items: None,
};

/// What an event written keeps to.
const EVENT_WRITE_LIMITS: &[Limit] = &[
    CALENDAR,
    Limit::bytes("title", MAX_EVENT_TITLE),
    Limit::bytes("start", MAX_WHEN),
    Limit::bytes("end", MAX_WHEN),
    Limit {
        field: "duration_minutes",
        min: 1,
        max: MAX_EVENT_MINUTES as usize,
        unit: Unit::Items,
        over: Over::Refused,
    },
    Limit::bytes("time_zone", MAX_TIME_ZONE),
    Limit::bytes("location", MAX_EVENT_LOCATION),
    Limit::bytes("description", MAX_EVENT_DESCRIPTION),
];

pub const CALENDAR_EVENT_CREATE: Operation = Operation {
    command: "calendar_event_create",
    summary: "Adds an event without guests to a calendar; nothing is sent",
    tier: Tier::Action,
    scope: Scope::PimWrite,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.calendar_event_create"),
    reply: Some("calendar_event_created"),
    limits: EVENT_WRITE_LIMITS,
    input: schema::calendar_event_create_input,
    output: schema::calendar_event_output,
    records: schema::calendar_event_records,
    items: None,
};

pub const CALENDAR_EVENT_UPDATE: Operation = Operation {
    command: "calendar_event_update",
    summary: "Changes an event of yours without guests; nothing is sent",
    tier: Tier::Action,
    scope: Scope::PimWrite,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.calendar_event_update"),
    reply: Some("calendar_event_updated"),
    limits: &[
        Limit {
            field: "uid",
            min: 1,
            max: MAX_EVENT_UID,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        EVENT_WRITE_LIMITS[0],
        EVENT_WRITE_LIMITS[1],
        EVENT_WRITE_LIMITS[2],
        EVENT_WRITE_LIMITS[3],
        EVENT_WRITE_LIMITS[4],
        EVENT_WRITE_LIMITS[5],
        EVENT_WRITE_LIMITS[6],
        EVENT_WRITE_LIMITS[7],
    ],
    input: schema::calendar_event_update_input,
    output: schema::calendar_event_output,
    records: schema::calendar_event_records,
    items: None,
};

/// The calendar's operations that write events.
pub const EVENT_WRITE_OPERATIONS: &[&Operation] = &[&CALENDAR_EVENT_CREATE, &CALENDAR_EVENT_UPDATE];

/// A task list named in a request.
const TASK_LIST: Limit = Limit::bytes("list", MAX_CALENDAR);
/// A task's UID asked for.
const TASK_UID: Limit = Limit {
    field: "uid",
    min: 1,
    max: MAX_TASK_UID,
    unit: Unit::Bytes,
    over: Over::Refused,
};

pub const TASKS_LIST: Operation = Operation {
    command: "tasks_list",
    summary: "The tasks still to do, or done lately, in the lists programs see",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.tasks_list"),
    reply: Some("tasks"),
    limits: &[
        TASK_LIST,
        LIST_LIMIT,
        CURSOR,
        OFFSET,
        Limit {
            field: "tasks[].notes",
            min: 0,
            max: MAX_TASK_NOTES_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::tasks_list_input,
    output: schema::tasks_list_output,
    records: schema::tasks_list_records,
    items: Some(&TASK_ITEMS),
};

pub const TASKS_ADD: Operation = Operation {
    command: "tasks_add",
    summary: "Adds a task to a task list",
    tier: Tier::Action,
    scope: Scope::PimWrite,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.tasks_add"),
    reply: Some("task_added"),
    limits: &[
        Limit {
            field: "title",
            min: 1,
            max: MAX_TASK_TITLE,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        Limit::bytes("notes", MAX_TASK_NOTES),
        Limit::bytes("due", MAX_WHEN),
        TASK_LIST,
        Limit {
            field: "priority",
            min: 0,
            max: 9,
            unit: Unit::Items,
            over: Over::Refused,
        },
        Limit::items("tags", MAX_TASK_TAGS),
        Limit::bytes("tags[]", MAX_TASK_TAG),
        Limit {
            field: "parent",
            min: 1,
            max: MAX_TASK_UID,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
    ],
    input: schema::tasks_add_input,
    output: schema::tasks_add_output,
    records: schema::tasks_add_records,
    items: None,
};

pub const TASKS_COMPLETE: Operation = Operation {
    command: "tasks_complete",
    summary: "Marks a task done; a repeating one comes back for its next time",
    tier: Tier::Action,
    scope: Scope::PimWrite,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.tasks_complete"),
    reply: Some("task_completed"),
    limits: &[TASK_UID],
    input: schema::tasks_complete_input,
    output: schema::tasks_complete_output,
    records: schema::tasks_complete_records,
    items: None,
};

/// The operations that write tasks (`action_items_extract` does too, with
/// `add_tasks`).
pub const TASK_WRITE_OPERATIONS: &[&Operation] = &[&TASKS_ADD, &TASKS_COMPLETE];

pub const CONTACTS_SEARCH: Operation = Operation {
    command: "contacts_search",
    summary: "The contacts whose name, address or number has the words given",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.contacts_search"),
    reply: Some("contacts"),
    limits: &[
        Limit::bytes("query", MAX_CONTACT_QUERY),
        LIST_LIMIT,
        CURSOR,
        OFFSET,
        Limit {
            field: "contacts[].emails",
            min: 0,
            max: MAX_CONTACT_LIST,
            unit: Unit::Items,
            over: Over::Cut,
        },
    ],
    input: schema::contacts_search_input,
    output: schema::contacts_search_output,
    records: schema::contacts_search_records,
    items: Some(&CONTACT_ITEMS),
};

pub const CONTACTS_GET: Operation = Operation {
    command: "contacts_get",
    summary: "One contact: its addresses, numbers, birthday, note and more",
    tier: Tier::Content,
    scope: Scope::ReadBody,
    transport: Transport::Socket,
    typed: true,
    capability: Some("operation.contacts_get"),
    reply: Some("contact"),
    limits: &[
        Limit {
            field: "id",
            min: 1,
            max: MAX_CONTACT_ID,
            unit: Unit::Bytes,
            over: Over::Refused,
        },
        Limit {
            field: "contact.note",
            min: 0,
            max: MAX_CONTACT_NOTE_CHARS,
            unit: Unit::Characters,
            over: Over::Cut,
        },
    ],
    input: schema::contacts_get_input,
    output: schema::contacts_get_output,
    records: schema::contacts_get_records,
    items: None,
};

pub const CAPABILITIES_COMMAND: Operation = Operation {
    command: "capabilities",
    summary: "What this command line and the running Picacho can do",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Local,
    typed: true,
    capability: None,
    reply: None,
    limits: &[],
    input: schema::empty_input,
    output: schema::capabilities_output,
    records: schema::capabilities_records,
    items: None,
};

pub const SCHEMA: Operation = Operation {
    command: "schema",
    summary: "The JSON Schema of each command's input and output",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Local,
    typed: true,
    capability: None,
    reply: None,
    limits: &[],
    input: schema::schema_input,
    output: schema::schema_output,
    records: schema::schema_records,
    items: None,
};

pub const SESSION: Operation = Operation {
    command: "session",
    summary: "Many requests over one connection, answered as each is done",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Local,
    typed: true,
    capability: None,
    reply: None,
    limits: &[],
    input: schema::session_input,
    output: schema::session_output,
    records: schema::session_records,
    items: None,
};

pub const MCP: Operation = Operation {
    command: "mcp",
    summary: "A Model Context Protocol server for AI agents, its tools these commands",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Local,
    typed: true,
    capability: None,
    reply: None,
    limits: &[],
    input: schema::mcp_input,
    output: schema::mcp_output,
    records: schema::mcp_records,
    items: None,
};

pub const VERSION: Operation = Operation {
    command: "version",
    summary: "Picacho's version",
    tier: Tier::Introspect,
    scope: Scope::Off,
    transport: Transport::Local,
    typed: true,
    capability: None,
    reply: None,
    limits: &[],
    input: schema::empty_input,
    output: schema::version_output,
    records: schema::version_records,
    items: None,
};

/// Every operation, in the order the command line lists them.
pub const OPERATIONS: &[&Operation] = &[
    &STATUS,
    &UNREAD,
    &SEARCH,
    &ACCOUNTS,
    &FOLDERS,
    &WORKSPACES,
    &MESSAGE_GET,
    &THREAD_GET,
    &ATTACHMENT_LIST,
    &ATTACHMENT_SAVE,
    &SUMMARY_GET,
    &ASK,
    &FIND,
    &DIGEST_SHOW,
    &ACTION_ITEMS_EXTRACT,
    &PARCELS_LIST,
    &RECEIPTS_LIST,
    &TRIPS_LIST,
    &DRAFT_LIST,
    &DRAFT_CREATE,
    &DRAFT_UPDATE,
    &DRAFT_DELETE,
    &MESSAGE_MARK,
    &MESSAGE_MOVE,
    &MESSAGE_ARCHIVE,
    &MESSAGE_TRASH,
    &MESSAGE_SNOOZE,
    &MESSAGE_UNDO,
    &CALENDAR_LIST,
    &CALENDAR_EVENTS,
    &CALENDAR_FREEBUSY,
    &CALENDAR_EVENT_CREATE,
    &CALENDAR_EVENT_UPDATE,
    &CONTACTS_SEARCH,
    &CONTACTS_GET,
    &TASKS_LIST,
    &TASKS_ADD,
    &TASKS_COMPLETE,
    &SYNC,
    &LOCK,
    &COMPOSE,
    &OPEN,
    &SESSION,
    &MCP,
    &HELLO,
    &CAPABILITIES_COMMAND,
    &SCHEMA,
    &VERSION,
];

/// The operation `command` names, if there is one.
pub fn operation(command: &str) -> Option<&'static Operation> {
    OPERATIONS.iter().copied().find(|o| o.command == command)
}

/// Commands typed as two words, a noun and a verb (`picacho message get`),
/// or three, the verb being two (`picacho calendar event create`): the
/// noun, the verb, and the operation they name.
pub const SUBCOMMANDS: &[(&str, &str, &str)] = &[
    ("message", "get", "message_get"),
    ("thread", "get", "thread_get"),
    ("attachment", "list", "attachment_list"),
    ("attachment", "save", "attachment_save"),
    ("summary", "get", "summary_get"),
    ("digest", "show", "digest_show"),
    ("action-items", "extract", "action_items_extract"),
    ("parcels", "list", "parcels_list"),
    ("receipts", "list", "receipts_list"),
    ("trips", "list", "trips_list"),
    ("draft", "create", "draft_create"),
    ("draft", "list", "draft_list"),
    ("draft", "update", "draft_update"),
    ("draft", "delete", "draft_delete"),
    ("message", "mark", "message_mark"),
    ("message", "move", "message_move"),
    ("message", "archive", "message_archive"),
    ("message", "trash", "message_trash"),
    ("message", "snooze", "message_snooze"),
    ("message", "undo", "message_undo"),
    ("calendar", "list", "calendar_list"),
    ("calendar", "events", "calendar_events"),
    ("calendar", "freebusy", "calendar_freebusy"),
    ("calendar", "event create", "calendar_event_create"),
    ("calendar", "event update", "calendar_event_update"),
    ("contacts", "search", "contacts_search"),
    ("contacts", "get", "contacts_get"),
    ("tasks", "list", "tasks_list"),
    ("tasks", "add", "tasks_add"),
    ("tasks", "complete", "tasks_complete"),
];

/// Whether `noun` is typed before a verb (`message`).
pub fn is_noun(noun: &str) -> bool {
    SUBCOMMANDS.iter().any(|(n, _, _)| *n == noun)
}

/// The operation `noun` and `verb` name (`message`, `get`).
pub fn subcommand(noun: &str, verb: &str) -> Option<&'static Operation> {
    SUBCOMMANDS
        .iter()
        .find(|(n, v, _)| *n == noun && *v == verb)
        .and_then(|(_, _, command)| operation(command))
}

/// How `command` is typed: its words (`message get`), or itself.
pub fn typed_as(command: &str) -> String {
    SUBCOMMANDS
        .iter()
        .find(|(_, _, c)| *c == command)
        .map_or_else(|| command.to_owned(), |(n, v, _)| format!("{n} {v}"))
}

impl Request {
    /// The operation it asks for.
    pub fn operation(&self) -> &'static Operation {
        match self {
            Request::Unread { .. } => &UNREAD,
            Request::Search(_) => &SEARCH,
            Request::Sync { .. } => &SYNC,
            Request::Lock {} => &LOCK,
            Request::Compose(_) => &COMPOSE,
            Request::Hello {} => &HELLO,
            Request::Status {} => &STATUS,
            Request::Accounts(_) => &ACCOUNTS,
            Request::Folders(_) => &FOLDERS,
            Request::Workspaces(_) => &WORKSPACES,
            Request::MessageGet(_) => &MESSAGE_GET,
            Request::ThreadGet(_) => &THREAD_GET,
            Request::AttachmentList(_) => &ATTACHMENT_LIST,
            Request::AttachmentSave(_) => &ATTACHMENT_SAVE,
            Request::SummaryGet(_) => &SUMMARY_GET,
            Request::Ask(_) => &ASK,
            Request::Find(_) => &FIND,
            Request::DigestShow(_) => &DIGEST_SHOW,
            Request::ActionItemsExtract(_) => &ACTION_ITEMS_EXTRACT,
            Request::ParcelsList(_) => &PARCELS_LIST,
            Request::ReceiptsList(_) => &RECEIPTS_LIST,
            Request::TripsList(_) => &TRIPS_LIST,
            Request::DraftCreate(_) => &DRAFT_CREATE,
            Request::DraftList(_) => &DRAFT_LIST,
            Request::DraftUpdate(_) => &DRAFT_UPDATE,
            Request::DraftDelete(_) => &DRAFT_DELETE,
            Request::Open(_) => &OPEN,
            Request::MessageMark(_) => &MESSAGE_MARK,
            Request::MessageMove(_) => &MESSAGE_MOVE,
            Request::MessageArchive(_) => &MESSAGE_ARCHIVE,
            Request::MessageTrash(_) => &MESSAGE_TRASH,
            Request::MessageSnooze(_) => &MESSAGE_SNOOZE,
            Request::MessageUndo(_) => &MESSAGE_UNDO,
            Request::CalendarList(_) => &CALENDAR_LIST,
            Request::CalendarEvents(_) => &CALENDAR_EVENTS,
            Request::CalendarFreebusy(_) => &CALENDAR_FREEBUSY,
            Request::CalendarEventCreate(_) => &CALENDAR_EVENT_CREATE,
            Request::CalendarEventUpdate(_) => &CALENDAR_EVENT_UPDATE,
            Request::ContactsSearch(_) => &CONTACTS_SEARCH,
            Request::ContactsGet(_) => &CONTACTS_GET,
            Request::TasksList(_) => &TASKS_LIST,
            Request::TasksAdd(_) => &TASKS_ADD,
            Request::TasksComplete(_) => &TASKS_COMPLETE,
        }
    }

    /// The capability tier it needs at least: its operation's, raised by
    /// what its fields ask for. Action items added as tasks need
    /// `pim_write` as well as reading the conversation.
    pub fn scope(&self) -> Scope {
        let scope = self.operation().scope;
        match self {
            Request::ActionItemsExtract(r) if r.add_tasks => scope.max(Scope::PimWrite),
            _ => scope,
        }
    }

    /// The capabilities its fields need beyond its operation's: a
    /// search's pages (`search.paging`) and texts (`search.body`), and
    /// action items added as tasks (`action_items_extract.add_tasks`),
    /// which a Picacho from before them would refuse as fields it doesn't
    /// know.
    pub fn field_capabilities(&self) -> Vec<&'static str> {
        let mut needed = Vec::new();
        match self {
            Request::Search(s) => {
                if s.cursor.is_some() || s.offset.is_some() {
                    needed.push("search.paging");
                }
                if s.body || s.max_body_chars.is_some() {
                    needed.push("search.body");
                }
            }
            Request::ActionItemsExtract(r) if r.add_tasks || r.list.is_some() => {
                needed.push("action_items_extract.add_tasks");
            }
            _ => {}
        }
        needed
    }
}

/// The capabilities of fields added to requests that had none
/// (`Request::field_capabilities`), as `CAPABILITIES` lists them.
#[cfg(test)]
pub const FIELD_CAPABILITIES: &[&str] = &[
    "search.paging",
    "search.body",
    "action_items_extract.add_tasks",
];

/// One of a request's options (`Asked`'s fields beside its request).
#[derive(Clone, Copy, Debug)]
pub struct RequestOption {
    /// As named in the request's JSON (`dry_run`).
    pub name: &'static str,
    /// As typed (`--dry-run`).
    pub flag: &'static str,
    /// The capability a Picacho that takes it has.
    pub capability: &'static str,
    pub summary: &'static str,
    /// Whether a request uses it.
    used: fn(&Asked) -> bool,
}

impl RequestOption {
    /// Whether `asked` uses it.
    pub fn used_by(&self, asked: &Asked) -> bool {
        (self.used)(asked)
    }

    fn info(&self) -> OptionInfo {
        OptionInfo {
            name: self.name,
            flag: self.flag,
            capability: self.capability,
            summary: self.summary,
        }
    }
}

/// The request's options.
pub const OPTIONS: &[RequestOption] = &[
    RequestOption {
        name: "dry_run",
        flag: "--dry-run",
        capability: "option.dry_run",
        summary: "Checks the request (accounts, files, the lock) without doing it",
        used: |asked| asked.dry_run,
    },
    RequestOption {
        name: "idempotency_key",
        flag: "--idempotency-key",
        capability: "option.idempotency_key",
        summary: "A change asked again with the same key is answered as the first time",
        used: |asked| asked.idempotency_key.is_some(),
    },
    RequestOption {
        name: "non_interactive",
        flag: "--non-interactive",
        capability: "option.non_interactive",
        summary: "Refused rather than left waiting for a person",
        used: |asked| asked.non_interactive,
    },
];

/// Limits every request keeps to, whatever its operation.
pub const REQUEST_LIMITS: &[Limit] = &[
    Limit::bytes("idempotency_key", MAX_IDEMPOTENCY_KEY),
    Limit::items("requires", MAX_REQUIRES),
    Limit::bytes("requires[]", MAX_CAPABILITY),
];

/// What this Picacho can do: each operation the socket answers, each of
/// the request's options, the fields added to requests that had none
/// (`FIELD_CAPABILITIES`), `protocol.requires` (it reads
/// `Asked::requires`), `protocol.scopes` (it keeps to Settings' tiers for
/// programs and the organization's policy, refusing as `scope` and
/// `policy`), `protocol.client` (it reads `Asked::client`) and
/// `protocol.session` (it keeps a connection open for many requests at
/// once, telling their progress: `display::instance`'s sessions),
/// `protocol.confirmation` (it reads `Asked::unconfirmed`),
/// `protocol.fingerprint` (it reads `Asked::fingerprint`) and
/// `protocol.cancel` (a session's requests may be cancelled, `cancel ID`,
/// and are when it goes away: `automation::Cancel`). Newer
/// Picachos add to it; nothing here goes away
/// without `PROTOCOL` changing.
pub const CAPABILITIES: &[&str] = &[
    "operation.unread",
    "operation.search",
    "operation.sync",
    "operation.lock",
    "operation.compose",
    "operation.hello",
    "operation.status",
    "operation.accounts",
    "operation.folders",
    "operation.workspaces",
    "operation.message_get",
    "operation.thread_get",
    "operation.attachment_list",
    "operation.attachment_save",
    "operation.summary_get",
    "operation.digest_show",
    "operation.action_items_extract",
    "operation.parcels_list",
    "operation.receipts_list",
    "operation.trips_list",
    "operation.draft_create",
    "operation.draft_list",
    "operation.draft_update",
    "operation.draft_delete",
    "operation.open",
    "operation.message_mark",
    "operation.message_move",
    "operation.message_archive",
    "operation.message_trash",
    "operation.message_snooze",
    "operation.message_undo",
    "operation.calendar_list",
    "operation.calendar_events",
    "operation.calendar_freebusy",
    "operation.calendar_event_create",
    "operation.calendar_event_update",
    "operation.contacts_search",
    "operation.contacts_get",
    "operation.tasks_list",
    "operation.tasks_add",
    "operation.tasks_complete",
    "operation.ask",
    "operation.find",
    "search.paging",
    "search.body",
    "action_items_extract.add_tasks",
    "option.dry_run",
    "option.idempotency_key",
    "option.non_interactive",
    "protocol.requires",
    "protocol.scopes",
    "protocol.client",
    "protocol.session",
    "protocol.confirmation",
    "protocol.fingerprint",
    "protocol.cancel",
];

/// What a Picacho from before capabilities can do: one whose answers list
/// none. A request needing nothing more is written as it was then.
pub const BASELINE: &[&str] = &[
    "operation.unread",
    "operation.search",
    "operation.sync",
    "operation.lock",
    "operation.compose",
    "option.dry_run",
    "option.idempotency_key",
    "option.non_interactive",
];

/// An operation as `picacho capabilities` describes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OperationInfo {
    pub command: &'static str,
    pub summary: &'static str,
    pub tier: Tier,
    pub scope: Scope,
    pub transport: Transport,
    pub typed: bool,
    pub capability: Option<&'static str>,
    pub changes_something: bool,
    /// It takes `--dry-run` (and the request's other options).
    pub dry_run: bool,
    /// It gives a page at a time: it takes `cursor` and `offset`, and
    /// answers with `next_cursor` and `has_more`.
    pub pages: bool,
    /// The fields of its items `--fields` chooses among (none when it
    /// gives no list).
    pub fields: &'static [&'static str],
    /// Those `--compact` prints.
    pub compact_fields: &'static [&'static str],
    pub limits: &'static [Limit],
}

/// A request's option as `picacho capabilities` describes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OptionInfo {
    pub name: &'static str,
    pub flag: &'static str,
    pub capability: &'static str,
    pub summary: &'static str,
}

/// An exit status of the command line's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ExitStatus {
    pub name: &'static str,
    pub status: i32,
    pub summary: &'static str,
}

/// What came of asking the running Picacho what it can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InstanceStatus {
    /// It answered.
    Answered,
    /// It didn't answer in time.
    NoAnswer,
    /// It closed the connection without answering: a Picacho from before
    /// the command line, or one quitting.
    Unanswered,
}

/// The most of a running Picacho's version that is shown, in characters.
const MAX_VERSION: usize = 64;

/// The running Picacho, as `picacho capabilities` found it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Instance {
    pub status: InstanceStatus,
    /// Its version, when it said (`hello`).
    pub version: Option<String>,
    /// The protocol it answered in.
    pub protocol: Option<u32>,
    /// It said what it can do (`hello`). Otherwise `capabilities` is
    /// what a Picacho from before capabilities has (`BASELINE`), or
    /// nothing when it didn't answer.
    pub negotiated: bool,
    pub capabilities: Vec<String>,
    /// What this command line can do that it can't: requests needing
    /// these are refused as `unsupported` until it's restarted.
    pub missing: Vec<String>,
}

impl Instance {
    /// What `answered`, the answer to `hello`, says the running Picacho
    /// can do.
    pub fn from_answer(answered: &Answered) -> Self {
        let (version, capabilities, negotiated) = match &answered.reply {
            Reply::Hello(hello) => (
                Some(clean(&hello.version).chars().take(MAX_VERSION).collect()),
                Answered {
                    capabilities: hello.capabilities.clone(),
                    ..answered.clone()
                }
                .peer_capabilities(),
                true,
            ),
            _ => (None, answered.peer_capabilities(), false),
        };
        Self {
            status: InstanceStatus::Answered,
            version,
            protocol: Some(answered.v),
            negotiated,
            missing: missing_from(&capabilities),
            capabilities,
        }
    }

    /// A running Picacho that didn't say (`status`).
    pub fn silent(status: InstanceStatus) -> Self {
        Self {
            status,
            version: None,
            protocol: None,
            negotiated: false,
            capabilities: Vec::new(),
            missing: missing_from(&[]),
        }
    }
}

/// Which of `CAPABILITIES` aren't in `peer`.
pub fn missing_from(peer: &[String]) -> Vec<String> {
    CAPABILITIES
        .iter()
        .filter(|c| !peer.iter().any(|p| p == *c))
        .map(|c| (*c).to_owned())
        .collect()
}

/// What `picacho capabilities` prints: this command line's operations,
/// options, limits and capabilities, and the running Picacho's.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Capabilities {
    pub version: &'static str,
    pub protocol: u32,
    pub schema_version: u32,
    pub capabilities: &'static [&'static str],
    pub baseline: &'static [&'static str],
    pub operations: Vec<OperationInfo>,
    pub options: Vec<OptionInfo>,
    /// Limits every request keeps to (`REQUEST_LIMITS`).
    pub limits: &'static [Limit],
    /// The codes a refused request's error may have from Picacho
    /// (`Failure`); the command line has its own besides.
    pub failures: Vec<String>,
    pub formats: &'static [&'static str],
    pub exit_statuses: &'static [ExitStatus],
    /// The Picacho running on the data directory: `None` when none runs.
    pub instance: Option<Instance>,
}

impl Capabilities {
    /// This command line's, printed in `formats` and exiting with
    /// `exit_statuses`, beside `instance`.
    pub fn here(
        formats: &'static [&'static str],
        exit_statuses: &'static [ExitStatus],
        instance: Option<Instance>,
    ) -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            protocol: PROTOCOL,
            schema_version: SCHEMA_VERSION,
            capabilities: CAPABILITIES,
            baseline: BASELINE,
            operations: OPERATIONS.iter().map(|o| o.info()).collect(),
            options: OPTIONS.iter().map(RequestOption::info).collect(),
            limits: REQUEST_LIMITS,
            failures: Failure::ALL.iter().map(|f| f.code()).collect(),
            formats,
            exit_statuses,
            instance,
        }
    }
}

#[cfg(test)]
#[path = "operations_tests.rs"]
pub(super) mod tests;
