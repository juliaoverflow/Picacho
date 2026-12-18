//! JMAP (RFC 8620, the core; RFC 8621, mail): mail over HTTPS and JSON,
//! the protocol Fastmail, Stalwart, Cyrus and Apache James speak.
//!
//! A session starts from `https://<server>/.well-known/jmap`, which says
//! where to send method calls (`apiUrl`), where blobs download and upload,
//! and where pushed changes arrive (`eventSourceUrl`). Every request after
//! that is a batch of method calls, POSTed together; later calls can use
//! earlier ones' results (back-references), so a listing is one round trip.
//! Where the server has JMAP over WebSocket (RFC 8887), requests go over
//! a few kept-open sockets instead, saving each one's HTTP round trip and
//! headers; HTTP stays the fallback.
//!
//! A server may have calendars, contacts or task lists and no mail: such
//! an account signs in all the same, and its session reads those alone.
//!
//! Signing in is HTTP Basic with the address (or user name) and password,
//! or a bearer token: Fastmail's API tokens, which some servers require in
//! place of a password. Picacho tries Basic, then the password as a token.
//!
//! These helpers only talk to the server; Manage keeps the result
//! (`manage/jmap.rs`).
use crate::manage::status::AccessFailure;
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    sync::Mutex,
    time::Duration,
};

mod filenode;
mod link;
mod mail_sharing;
mod push;
pub(crate) mod states;
mod structured;
pub use mail_sharing::GROUPS as SHARE_GROUPS;
pub use push::{PushMessage, device_client_id, read_push};
use states::{ChangedSince, Recheck};

pub const CORE: &str = "urn:ietf:params:jmap:core";
pub const MAIL: &str = "urn:ietf:params:jmap:mail";
pub const SUBMISSION: &str = "urn:ietf:params:jmap:submission";
pub const QUOTA: &str = "urn:ietf:params:jmap:quota";
/// JMAP for Sieve Scripts (RFC 9661).
pub const SIEVE: &str = "urn:ietf:params:jmap:sieve";
/// The automatic reply while away (RFC 8621 §8).
pub const VACATION: &str = "urn:ietf:params:jmap:vacationresponse";
/// Method calls and pushed changes over a WebSocket (RFC 8887).
pub const WEBSOCKET: &str = "urn:ietf:params:jmap:websocket";
/// Read receipts (RFC 9007).
pub const MDN: &str = "urn:ietf:params:jmap:mdn";
/// Blob management: copying and reading parts of blobs (RFC 9404).
pub const BLOB: &str = "urn:ietf:params:jmap:blob";
/// Address books and contact cards (RFC 9610), as JSContact (RFC 9553).
pub const CONTACTS: &str = "urn:ietf:params:jmap:contacts";
/// Calendars and events (JMAP for Calendars), as JSCalendar (RFC 8984).
pub const CALENDARS: &str = "urn:ietf:params:jmap:calendars";
/// Task lists and tasks (JMAP for Task Lists, draft-ietf-jmap-tasks), as
/// JSCalendar Tasks.
pub const TASKS: &str = "urn:ietf:params:jmap:tasks";
/// Who an account belongs to and shares with (JMAP Sharing, RFC 9670).
pub const PRINCIPALS: &str = "urn:ietf:params:jmap:principals";
/// RFC 9670 §2.2: a principal's busy times (Principal/getAvailability).
pub const PRINCIPALS_AVAILABILITY: &str = "urn:ietf:params:jmap:principals:availability";
/// Who owns an account shared with the sign-in (RFC 9670 §1.5.2): its
/// principal, in an account of the principals capability.
pub const PRINCIPALS_OWNER: &str = "urn:ietf:params:jmap:principals:owner";
/// S/MIME signatures checked by the server (RFC 9219).
pub const SMIME_VERIFY: &str = "urn:ietf:params:jmap:smimeverify";
/// Requests as REST calls, one method a request, to `apiUrlRest`
/// (draft-ietf-jmap-rest).
pub const REST: &str = "urn:ietf:params:jmap:rest";
/// What software the server runs (draft-ietf-jmap-portability-extensions
/// §1.2.1), for Sync Diagnostics.
pub const BACKEND_INFO: &str = "urn:ietf:params:jmap:backendinfo";
/// Log lines with responses (draft-ietf-jmap-portability-extensions
/// §1.2.2), asked for only while Sync Diagnostics record.
pub const DEBUG: &str = "urn:ietf:params:jmap:debug";
pub use filenode::{FILENODE, FileAccount, SavedFile, ServerFile};
/// The server snoozes mail itself (draft-ietf-extra-email-snooze §4): a
/// mailbox with the `snoozed` role, and each message's `snoozed` details.
pub const SNOOZE: &str = "urn:ietf:params:jmap:mail:snooze";
/// The key push messages are signed with, for push services that ask
/// (VAPID, RFC 9749).
pub const WEBPUSH_VAPID: &str = "urn:ietf:params:jmap:webpush-vapid";
/// Whether a method belongs to JMAP Mail (RFC 8621).
fn mail_method(name: &str) -> bool {
    [
        "Mailbox/",
        "Thread/",
        "Email/",
        "SearchSnippet/",
        "Identity/",
        "EmailSubmission/",
        "VacationResponse/",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// What a listing asks of each message: what the message list shows, and
/// the headers Picacho keeps from a source it hasn't downloaded.
pub const LIST_PROPERTIES: &[&str] = &[
    "id",
    "threadId",
    "mailboxIds",
    "keywords",
    "size",
    "receivedAt",
    "messageId",
    "references",
    "inReplyTo",
    "from",
    "to",
    "cc",
    // Named only in the sender's own copy (Sent, Drafts), for `bcc:`.
    "bcc",
    "replyTo",
    "subject",
    "sentAt",
    "hasAttachment",
    "preview",
    // RFC 8621 §4.1.2: List-Unsubscribe is an RFC 2369 header, which may
    // only be asked for as URLs; servers such as Fastmail refuse `asText`.
    // The other two are from later RFCs, so any form will do.
    "header:List-Unsubscribe:asURLs",
    "header:List-Unsubscribe-Post:asText",
    "header:Disposition-Notification-To:asText",
    "header:Auto-Submitted:asText",
    // How urgent it is (`mime::PRIORITY_HEADERS`), for sorting by priority.
    "header:X-Priority:asText",
    "header:Importance:asText",
    "header:Priority:asText",
    "header:X-MSMail-Priority:asText",
    "header:MT-Priority:asText",
    // RFC 9228: the address it was delivered to (the newest, first).
    "header:Delivered-To:asText",
    // The receiving server's spam filter's verdict (`junk::headers`):
    // every instance (`:all`), as without it a server gives the last, the
    // oldest, which the sender may have written; the first is the server's.
    "header:X-Spam-Status:asText:all",
    "header:X-Spam-Flag:asText:all",
    "header:X-Spam-Score:asText:all",
    "header:X-Spamd-Result:asText:all",
    "header:X-Rspamd-Score:asText:all",
    "header:X-Spam:asText:all",
    // Its verdict on the sender (`mime::sender_authenticated`): the first,
    // the server's own, as with the spam headers.
    "header:Authentication-Results:asText:all",
];

/// What a listing asks besides, where the server checks S/MIME
/// signatures (RFC 9219 §4.1): its verdict, and what was wrong.
const SMIME_PROPERTIES: &[&str] = &[
    "smimeStatus",
    "smimeErrors",
    "smimeStatusAtDelivery",
    "smimeVerifiedAt",
];

/// How long an ordinary request may take, and a download.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
/// How often the event stream is asked to send a ping, so a stopped watch
/// notices within this long and a dead connection is found.
const PING_SECONDS: u32 = 30;
/// How long requests go over HTTP after the WebSocket failed (it couldn't
/// be opened, or broke mid-request) before it is tried again.
const SOCKET_REST: Duration = Duration::from_secs(10 * 60);
/// `Session::socket_way`'s values.
const SOCKET_UNTRIED: u8 = 0;
const SOCKET_OVER_H2: u8 = 1;
const SOCKET_OVER_H1: u8 = 2;

/// A JMAP mailbox (a folder), as the server describes it.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Mailbox {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    /// `inbox`, `sent`, `drafts`, `archive`, `junk`, `trash`… (RFC 8457).
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub sort_order: u32,
    #[serde(default)]
    pub total_emails: u64,
    #[serde(default)]
    pub unread_emails: u64,
    /// RFC 8621 §2: conversations with a message in it, and with an
    /// unread one.
    #[serde(default)]
    pub total_threads: u64,
    #[serde(default)]
    pub unread_threads: u64,
    /// What the sign-in may do with it (RFC 8621 §2: `myRights`); `None`
    /// where the server doesn't say, which is taken as allowing all.
    #[serde(default)]
    pub my_rights: Option<MailboxRights>,
    /// RFC 8621 §2: whether the user has subscribed to it.
    #[serde(default)]
    pub is_subscribed: Option<bool>,
}

/// A mailbox's rights for the sign-in (RFC 8621 §2: `MailboxRights`).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MailboxRights {
    pub may_read_items: bool,
    pub may_add_items: bool,
    pub may_remove_items: bool,
    pub may_set_seen: bool,
    pub may_set_keywords: bool,
    pub may_create_child: bool,
    pub may_rename: bool,
    pub may_delete: bool,
    pub may_submit: bool,
}
impl Mailbox {
    /// Whether the sign-in may rename (or move) it.
    pub fn may_rename(&self) -> bool {
        self.my_rights.is_none_or(|r| r.may_rename)
    }
    /// Whether the sign-in may delete it.
    pub fn may_delete(&self) -> bool {
        self.my_rights.is_none_or(|r| r.may_delete)
    }
    /// Whether the sign-in may make folders inside it.
    pub fn may_create_child(&self) -> bool {
        self.my_rights.is_none_or(|r| r.may_create_child)
    }
    /// Whether messages may be added to it (filed, moved or copied there).
    pub fn may_add_items(&self) -> bool {
        self.my_rights.is_none_or(|r| r.may_add_items)
    }
}

/// A name and address.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize, PartialEq)]
pub struct Address {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
}
impl Address {
    pub fn email(&self) -> &str {
        self.email.as_deref().unwrap_or("")
    }
    pub fn name(&self) -> &str {
        self.name.as_deref().map(str::trim).unwrap_or("")
    }
    /// `Name <address>`, or the address alone.
    pub fn display(&self) -> String {
        if self.name().is_empty() {
            self.email().to_owned()
        } else {
            format!("{} <{}>", self.name(), self.email())
        }
    }
}
/// A list of addresses as one header value.
pub fn addresses(list: &Option<Vec<Address>>) -> String {
    list.iter()
        .flatten()
        .map(Address::display)
        .collect::<Vec<_>>()
        .join(", ")
}

/// A message as a listing describes it (`LIST_PROPERTIES`).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Email {
    pub id: String,
    #[serde(default)]
    pub thread_id: String,
    #[serde(default)]
    pub mailbox_ids: HashMap<String, bool>,
    #[serde(default)]
    pub keywords: HashMap<String, bool>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub received_at: Option<String>,
    #[serde(default)]
    pub sent_at: Option<String>,
    #[serde(default)]
    pub message_id: Option<Vec<String>>,
    #[serde(default)]
    pub in_reply_to: Option<Vec<String>>,
    #[serde(default)]
    pub references: Option<Vec<String>>,
    #[serde(default)]
    pub from: Option<Vec<Address>>,
    #[serde(default)]
    pub to: Option<Vec<Address>>,
    #[serde(default)]
    pub cc: Option<Vec<Address>>,
    #[serde(default)]
    pub bcc: Option<Vec<Address>>,
    #[serde(default)]
    pub reply_to: Option<Vec<Address>>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub has_attachment: bool,
    #[serde(default)]
    pub preview: Option<String>,
    #[serde(default, rename = "header:List-Unsubscribe:asURLs")]
    pub list_unsubscribe: Option<Vec<String>>,
    #[serde(default, rename = "header:List-Unsubscribe-Post:asText")]
    pub list_unsubscribe_post: Option<String>,
    #[serde(default, rename = "header:Disposition-Notification-To:asText")]
    pub receipt_to: Option<String>,
    #[serde(default, rename = "header:Auto-Submitted:asText")]
    pub auto_submitted: Option<String>,
    #[serde(default, rename = "header:X-Priority:asText")]
    pub x_priority: Option<String>,
    #[serde(default, rename = "header:Importance:asText")]
    pub importance: Option<String>,
    #[serde(default, rename = "header:Priority:asText")]
    pub priority: Option<String>,
    #[serde(default, rename = "header:X-MSMail-Priority:asText")]
    pub x_msmail_priority: Option<String>,
    #[serde(default, rename = "header:MT-Priority:asText")]
    pub mt_priority: Option<String>,
    #[serde(default, rename = "header:Delivered-To:asText")]
    pub delivered_to: Option<String>,
    #[serde(default, rename = "header:X-Spam-Status:asText:all")]
    pub x_spam_status: Option<Vec<String>>,
    #[serde(default, rename = "header:X-Spam-Flag:asText:all")]
    pub x_spam_flag: Option<Vec<String>>,
    #[serde(default, rename = "header:X-Spam-Score:asText:all")]
    pub x_spam_score: Option<Vec<String>>,
    #[serde(default, rename = "header:X-Spamd-Result:asText:all")]
    pub x_spamd_result: Option<Vec<String>>,
    #[serde(default, rename = "header:X-Rspamd-Score:asText:all")]
    pub x_rspamd_score: Option<Vec<String>>,
    #[serde(default, rename = "header:X-Spam:asText:all")]
    pub x_spam: Option<Vec<String>>,
    #[serde(default, rename = "header:Authentication-Results:asText:all")]
    pub authentication_results: Option<Vec<String>>,
    /// RFC 9219 §4.1: the server's verdict on its S/MIME signature
    /// (`signed/verified`, `signed/failed`, `signed`, `unknown`…), where
    /// it checks them; `None` unsigned or not asked.
    #[serde(default)]
    pub smime_status: Option<String>,
    /// What was wrong with a signature that failed, in words.
    #[serde(default)]
    pub smime_errors: Option<Vec<String>>,
    /// RFC 9219 §4.1: the verdict when the message was delivered, which a
    /// later one (`smime_status`, a certificate revoked since) may differ
    /// from.
    #[serde(default)]
    pub smime_status_at_delivery: Option<String>,
    /// RFC 9219 §4.1: when the server last checked the signature.
    #[serde(default)]
    pub smime_verified_at: Option<String>,
}
impl Email {
    /// A priority header asked for in a listing, by name; empty where the
    /// message has none.
    pub fn priority_header(&self, name: &str) -> String {
        let value = match name.to_ascii_lowercase().as_str() {
            "x-priority" => &self.x_priority,
            "importance" => &self.importance,
            "priority" => &self.priority,
            "x-msmail-priority" => &self.x_msmail_priority,
            "mt-priority" => &self.mt_priority,
            _ => &None,
        };
        value.clone().unwrap_or_default()
    }
    /// The first (topmost) instance of a spam filter's header asked for
    /// in a listing, by name.
    pub fn spam_header(&self, name: &str) -> Option<String> {
        let all = match name.to_ascii_lowercase().as_str() {
            "x-spam-status" => &self.x_spam_status,
            "x-spam-flag" => &self.x_spam_flag,
            "x-spam-score" => &self.x_spam_score,
            "x-spamd-result" => &self.x_spamd_result,
            "x-rspamd-score" => &self.x_rspamd_score,
            "x-spam" => &self.x_spam,
            _ => return None,
        };
        all.as_ref()?.first().cloned()
    }
    /// The List-Unsubscribe header as mail carries it: each address in
    /// angle brackets.
    pub fn unsubscribe(&self) -> String {
        self.list_unsubscribe
            .iter()
            .flatten()
            .map(|u| u.trim())
            .filter(|u| !u.is_empty())
            .map(|u| format!("<{u}>"))
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub fn has_keyword(&self, k: &str) -> bool {
        self.keywords
            .iter()
            .any(|(key, on)| *on && key.eq_ignore_ascii_case(k))
    }
    pub fn in_mailbox(&self, id: &str) -> bool {
        self.mailbox_ids.get(id).copied().unwrap_or(false)
    }
    /// When it arrived, in seconds since the epoch; 0 when unknown.
    pub fn time(&self) -> i64 {
        self.received_at
            .as_deref()
            .or(self.sent_at.as_deref())
            .and_then(timestamp)
            .unwrap_or(0)
    }
}
/// An RFC 3339 date in seconds since the epoch.
pub fn timestamp(date: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(date)
        .ok()
        .map(|d| d.timestamp())
}
/// Seconds since the epoch as JMAP's UTCDate.
pub fn utc_date(seconds: i64) -> String {
    chrono::DateTime::from_timestamp(seconds, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// One page of a query, with the messages it found.
#[derive(Debug, Default)]
pub struct Page {
    pub emails: Vec<Email>,
    /// How many messages match, where asked for and the server says.
    pub total: Option<usize>,
    /// The Email state these were read in.
    pub state: String,
    /// The query's state, to ask later what changed in its results.
    pub query_state: String,
}

/// What changed since an Email state (`Email/changes`).
#[derive(Debug, Default)]
pub struct Changes {
    pub created: Vec<String>,
    pub updated: Vec<String>,
    pub destroyed: Vec<String>,
    pub new_state: String,
    pub has_more: bool,
}
impl Changes {
    pub fn is_empty(&self) -> bool {
        self.created.is_empty() && self.updated.is_empty() && self.destroyed.is_empty()
    }
}

/// An address the account may send as.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
pub struct Identity {
    pub id: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub name: String,
    /// Whether this account may remove it (`mayDelete`).
    #[serde(default, rename = "mayDelete")]
    pub may_delete: bool,
    /// RFC 8621 §6: the Reply-To and Bcc its messages get by default.
    #[serde(default, rename = "replyTo")]
    pub reply_to: Option<Vec<Address>>,
    #[serde(default)]
    pub bcc: Option<Vec<Address>>,
    /// RFC 8621 §6: its signatures, as plain text and as HTML.
    #[serde(default, rename = "textSignature")]
    pub text_signature: String,
    #[serde(default, rename = "htmlSignature")]
    pub html_signature: String,
}
impl Identity {
    /// Whether it sends as `address`: the same address, or a whole domain
    /// (`*@example.com`).
    pub fn covers(&self, address: &str) -> bool {
        if self.email.eq_ignore_ascii_case(address) {
            return true;
        }
        match (self.email.strip_prefix("*@"), address.rsplit_once('@')) {
            (Some(domain), Some((_, theirs))) => domain.eq_ignore_ascii_case(theirs),
            _ => false,
        }
    }
}

/// The body of a message too large to download whole.
#[derive(Debug, Default)]
pub struct Parts {
    pub text: String,
    pub html: String,
    /// (blob id, name, size, type).
    pub attachments: Vec<(String, String, usize, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Auth {
    Basic,
    Bearer,
}

/// A signed-in JMAP session.
pub struct Session {
    http: reqwest::blocking::Client,
    /// Verifies the server, for connections outside `http` (the WebSocket).
    tls: crate::sync::trust::Tls,
    auth: Auth,
    login: String,
    password: String,
    /// The key a DPoP-bound access token (RFC 9449) is sent with.
    dpop: Option<std::sync::Arc<crate::sync::oauth::dpop::DpopKey>>,
    api_url: String,
    /// Where requests go one method at a time where the server has no
    /// `apiUrl` (draft-ietf-jmap-rest's `apiUrlRest`, a template).
    rest_url: String,
    /// Empty where the server takes none (a JMAP Essential server,
    /// draft-ietf-jmap-essential §3.2.1.1): blobs then go through the Blob
    /// extension's methods where it has them.
    download_url: String,
    upload_url: String,
    event_source_url: String,
    /// Where the session resource was read, after any redirects.
    resource_url: String,
    /// The last event's id from the event source, sent back when it is
    /// opened again.
    last_event_id: std::sync::Mutex<String>,
    account_id: String,
    /// Capabilities the server and the mail account have.
    submission: bool,
    /// The SMTP extensions submissions may use, with their arguments
    /// (`submissionExtensions`, RFC 8621 §1.3.2): DSN, REQUIRETLS,
    /// FUTURERELEASE…, by upper-case name.
    submission_extensions: HashMap<String, Vec<String>>,
    /// How far ahead a submission may be held for sending later, in
    /// seconds (`maxDelayedSend`); 0 where it can't.
    max_delayed_send: u64,
    quota: bool,
    /// The account has the automatic reply while away.
    vacation: bool,
    max_get: usize,
    max_set: usize,
    max_upload: usize,
    /// The most method calls one request may hold, and its largest size in
    /// bytes (`maxCallsInRequest`, `maxSizeRequest`).
    max_calls: usize,
    max_request: usize,
    /// RFC 8620 §2: the most requests the server takes at once from one
    /// client (`maxConcurrentRequests`), and uploads (`maxConcurrentUpload`):
    /// more wait here for a turn rather than being refused there.
    max_concurrent_requests: usize,
    requests: Slots,
    uploads: Slots,
    /// The session resource's state when it was read. A response naming
    /// another one means the session changed (new addresses, limits or
    /// accounts): `stale` is set, and the session is read again.
    session_state: String,
    stale: std::sync::atomic::AtomicBool,
    /// The server's WebSocket (RFC 8887 §4.1), for requests and, where it
    /// pushes there (`supportsPush`), pushed changes; empty: none.
    socket_url: String,
    socket_pushes: bool,
    /// The one WebSocket open to it, carrying both (`link.rs`).
    link: Mutex<Option<std::sync::Arc<link::Link>>>,
    /// How the WebSocket opens: not tried yet, as an HTTP/2 stream, or
    /// over HTTP/1.1 (`SOCKET_*`).
    socket_way: std::sync::atomic::AtomicU8,
    /// Until when requests go over HTTP, after the WebSocket failed.
    socket_rest_until: Mutex<Option<std::time::Instant>>,
    /// The next request's id over the WebSocket (RFC 8887 §4.3.1).
    next_request: std::sync::atomic::AtomicU64,
    /// The session reads a mail account (`account_id`); without, it is a
    /// calendars, contacts or tasks server's (`account_id` is the first
    /// of those), and mail methods are refused here.
    mail: bool,
    /// RFC 8887 §4.3.5: the last `pushState` the WebSocket gave, sent back
    /// when it is opened again so changes missed meanwhile come at once.
    push_state: Mutex<String>,
    /// Other accounts with mail that this sign-in reaches (shared with
    /// it): (id, name, what it is to the sign-in: shared, read-only). The
    /// one used is `account_id`.
    other_accounts: Vec<(String, String, &'static str)>,
    /// Who owns the accounts others share with the sign-in, where the
    /// server says (RFC 9670 §1.5.2, `principals:owner`): by account id,
    /// the principals account and the owner's principal id there.
    owners: HashMap<String, (String, String)>,
    /// The owners' names (`owner_name`), once read: by account id.
    owner_names: Mutex<Option<HashMap<String, String>>>,
    /// Other accounts whose calendars, task lists or address books are
    /// shared with this sign-in (RFC 8620 §2: listed with `isPersonal`
    /// false, and JMAP Sharing, RFC 9670): (id, name, which of
    /// `CALENDARS`, `TASKS` and `CONTACTS` each offers). At most
    /// `MAX_SHARED_ACCOUNTS`, in the order the server lists them.
    shared_accounts: Vec<(String, String, Vec<&'static str>)>,
    /// RFC 8621 §1.3.1: the mail account's limits: how many mailboxes a
    /// message may be in (`maxMailboxesPerEmail`, `None` for no limit),
    /// how deep folders may go (`maxMailboxDepth`), how long a folder's
    /// name may be in bytes (`maxSizeMailboxName`), how large a message's
    /// attachments may be together (`maxSizeAttachmentsPerEmail`), and
    /// whether folders may be made at the top (`mayCreateTopLevelMailbox`).
    mail_limits: MailLimits,
    /// What Email/query sorts by here (RFC 8621 §1.3.1:
    /// `emailQuerySortOptions`).
    sort_options: Vec<String>,
    /// The accounts the sign-in may only read (RFC 8620 §2: `isReadOnly`),
    /// whose /set, /copy, /import and the like are refused here rather
    /// than sent.
    read_only: std::collections::HashSet<String>,
    mailboxes: Mutex<Vec<Mailbox>>,
    /// The capabilities the server and the mail account have (session and
    /// account capability URIs), for the extensions used when there.
    capabilities: std::collections::HashSet<String>,
    /// The sign-in's own accounts for contacts and calendars
    /// (`primaryAccounts`), where the server has them.
    contacts_account: Option<String>,
    primary_mail: String,
    calendars_account: Option<String>,
    /// The sign-in's own account for tasks (JMAP for Task Lists).
    tasks_account: Option<String>,
    /// Whether task lists may be made in it (`mayCreateTaskList`,
    /// draft-ietf-jmap-tasks-07 §1.5.1).
    may_create_task_list: bool,
    /// The sign-in's principals account (JMAP Principals, RFC 9670).
    principals_account: Option<String>,
    /// The sign-in's own principal in that account's directory
    /// (`currentUserPrincipalId`, RFC 9670 §1.5.1), where the server says.
    current_principal: Option<String>,
    /// Fastmail's Masked Email account, where the sign-in may use it
    /// (`sync/masked_email.rs`).
    masked_email_account: Option<String>,
    /// The Mailbox state `mailboxes` was read in, for Mailbox/changes.
    mailbox_state: Mutex<String>,
    /// The states identities, Sieve scripts and the away reply were last
    /// read in for showing, by type: what writes of them are conditional
    /// on (`ifInState`, `states.rs`).
    seen_states: Mutex<HashMap<String, String>>,
    /// The Sieve scripts and the away reply as they were when their state
    /// was noted: a write refused for its `ifInState` compares them with
    /// what's there now, and goes again where nothing it would undo
    /// changed (`sieve_unchanged`, the reply itself).
    shown_scripts: Mutex<Option<Vec<SieveScript>>>,
    shown_vacation: Mutex<Option<VacationResponse>>,
    /// The quotas as last read, and the Quota state then (Quota/changes).
    quotas: Mutex<(Option<String>, Vec<Value>)>,
    /// The account's name for itself (the session's `username`).
    username: String,
    /// The Sieve extensions of the account's filters, where it has JMAP
    /// for Sieve Scripts.
    sieve: Option<Vec<String>>,
    /// RFC 9404 §4.1: the largest blob Blob/upload makes (`maxSizeBlobSet`,
    /// `None` for no limit), and the digest algorithms Blob/get offers
    /// (`supportedDigestAlgorithms`).
    blob_max_set: Option<usize>,
    blob_digests: Vec<String>,
    /// RFC 9661 §1.3.1: the largest script in bytes (`maxSizeScript`), the
    /// longest script name (`maxSizeScriptName`), and how many scripts the
    /// account may keep (`maxNumberScripts`); `None` where unlimited.
    sieve_limits: (Option<usize>, Option<usize>, Option<usize>),
    /// The mail account's server checks S/MIME signatures (RFC 9219 §3).
    smime_verify: bool,
    /// RFC 9749 §3: the key the server signs push messages with, for a
    /// push service that wants it (base64url, uncompressed P-256).
    vapid_key: Option<String>,
    /// What Sync Diagnostics noted of the session at sign-in, which the
    /// server's log lines are noted with (`note_logs`).
    health_note: Mutex<Option<crate::sync::health::Server>>,
    /// The server refused a /query's `anchor` (a JMAP Essential server):
    /// pages are asked for by position.
    anchors_refused: std::sync::atomic::AtomicBool,
    /// The server refused a /query's paging or a /get's `properties` (JMAP
    /// Essential): those are left out and done here (`request_bare`).
    bare: std::sync::atomic::AtomicBool,
    /// The sign-in's account with files (draft-ietf-jmap-filenode), where
    /// the server has one.
    files: Option<FileAccount>,
}

/// A mail account's limits (RFC 8621 §1.3.1), where it says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MailLimits {
    pub max_mailboxes_per_email: Option<usize>,
    pub max_mailbox_depth: Option<usize>,
    pub max_size_mailbox_name: usize,
    pub max_size_attachments_per_email: usize,
    pub may_create_top_level_mailbox: bool,
}
impl MailLimits {
    fn read(caps: &Value) -> Self {
        let n = |k: &str| caps[k].as_u64().and_then(|n| usize::try_from(n).ok());
        Self {
            max_mailboxes_per_email: n("maxMailboxesPerEmail").filter(|n| *n > 0),
            max_mailbox_depth: n("maxMailboxDepth"),
            // RFC 8621 §1.3.1: at least 100 octets.
            max_size_mailbox_name: n("maxSizeMailboxName").unwrap_or(usize::MAX).max(100),
            max_size_attachments_per_email: n("maxSizeAttachmentsPerEmail")
                .filter(|n| *n > 0)
                .unwrap_or(usize::MAX),
            may_create_top_level_mailbox: caps["mayCreateTopLevelMailbox"]
                .as_bool()
                .unwrap_or(true),
        }
    }
}

/// A Sieve script on the server (RFC 9661).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SieveScript {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    pub blob_id: String,
    #[serde(default)]
    pub is_active: bool,
}

/// Notes what a JMAP session document (`session`, from `at`) says the
/// server can do, for Settings → Developer → Sync Diagnostics: its capability URIs, and
/// the core limits it sets (RFC 8620 §2), which decide how requests are
/// split. Nothing of the accounts it names, nor the user name.
fn note_session(at: &url::Url, session: &Value) -> Option<crate::sync::health::Server> {
    if !crate::sync::health::enabled() {
        return None;
    }
    let caps = &session["capabilities"];
    let listed: Vec<&str> = caps
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k.as_str())
        .collect();
    let mut server = crate::sync::health::Server::new(
        crate::sync::health::Protocol::Jmap,
        at.host_str().unwrap_or_default(),
        at.port_or_known_default().unwrap_or(443),
        listed,
        std::iter::empty::<&str>(),
    );
    let core = &caps[CORE];
    for key in [
        "maxSizeUpload",
        "maxConcurrentUpload",
        "maxSizeRequest",
        "maxConcurrentRequests",
        "maxCallsInRequest",
        "maxObjectsInGet",
        "maxObjectsInSet",
    ] {
        if let Some(n) = core[key].as_u64() {
            server = server.detail(key, n.to_string());
        }
    }
    let push = [
        ("eventSourceUrl", session["eventSourceUrl"].is_string()),
        ("WebSocket", caps.get(WEBSOCKET).is_some()),
    ];
    let offered: Vec<&str> = push
        .iter()
        .filter(|(_, offered)| *offered)
        .map(|(name, _)| *name)
        .collect();
    if !offered.is_empty() {
        server = server.detail("push", offered.join(", "));
    }
    if caps[WEBSOCKET]["url"].is_string() {
        server = server.detail("requests", "WebSocket");
    } else if session["apiUrl"].as_str().is_none_or(str::is_empty) {
        server = server.detail("requests", "REST");
    }
    // draft-ietf-jmap-portability-extensions §1.2.1 (its example names the
    // capability under `core:`): what the server runs, for telling one
    // product's quirks from another's.
    let info = caps
        .get(BACKEND_INFO)
        .or_else(|| caps.get("urn:ietf:params:jmap:core:backendinfo"));
    for part in ["product", "backend", "environment"] {
        let Some(software) = info.map(|i| &i[part]) else {
            break;
        };
        let name = software["name"].as_str().unwrap_or_default();
        let version = software["version"].as_str().unwrap_or_default();
        if !name.is_empty() {
            server = server.detail(part, format!("{name} {version}").trim());
        }
    }
    crate::sync::health::note_server(server.clone());
    Some(server)
}

/// The session resource's address for a server.
pub fn session_url(host: &str, port: u16) -> String {
    if port == 443 || port == 0 {
        format!("https://{host}/.well-known/jmap")
    } else {
        format!("https://{host}:{port}/.well-known/jmap")
    }
}

/// Whether sign-in may follow the session resource's redirect from
/// `first` (the address entered) to `next`, taking the credentials along
/// (RFC 8620 §2.2). Only to https, and only within the entered host's
/// registrable domain (the Public Suffix List's, private names included,
/// so one `github.io` site can't send Picacho to another); an IP address
/// only to itself.
pub(crate) fn session_redirect_allowed(first: &url::Url, next: &url::Url) -> Result<()> {
    let target = next
        .host_str()
        .unwrap_or(t!("sync-jmap-another-server"))
        .to_owned();
    ensure!(
        next.scheme() == "https" || (cfg!(test) && next.scheme() == first.scheme()),
        t!("sync-jmap-the-jmap-server-sent-picacho-on", target = target)
    );
    let same = match (first.host(), next.host()) {
        (Some(url::Host::Domain(a)), Some(url::Host::Domain(b))) => {
            let (a, b) = (
                a.trim_end_matches('.').to_ascii_lowercase(),
                b.trim_end_matches('.').to_ascii_lowercase(),
            );
            a == b
                || matches!(
                    (psl::domain_str(&a), psl::domain_str(&b)),
                    (Some(x), Some(y)) if x == y
                )
        }
        (Some(a), Some(b)) => a == b,
        _ => false,
    };
    ensure!(
        same,
        t!(
            "sync-jmap-the-jmap-server-sent-picacho-on-2",
            target = target
        )
    );
    Ok(())
}

/// A transport failure in the terms Picacho's retries understand: nothing
/// reached (try later), or the connection broke (a read may be repeated).
/// The most read of a JMAP session document or upload answer: a few
/// kilobytes are usual.
const SESSION_LIMIT: u64 = 16 * 1024 * 1024;
/// The most others' accounts read for shared calendars, task lists and
/// address books (each costs requests on every refresh).
pub const MAX_SHARED_ACCOUNTS: usize = 50;
/// Messages `Session::message_ids_in` lists at most.
pub const MAX_LISTED_IDS: usize = 2_000_000;
/// The piece of a blob read with each Blob/get where the server has no
/// download address: 4 MiB, some 5.5 MiB as base64 in the reply.
const BLOB_PIECE: usize = 4 * 1024 * 1024;
/// The most read of a method call's reply: a page of messages' properties,
/// which is far less however many it lists.
const REPLY_LIMIT: u64 = 256 * 1024 * 1024;
/// The most read of an error's text.
const ERROR_LIMIT: u64 = 64 * 1024;

/// `what`: the step that failed, one of the keys `sync-jmap-jmap-failed`
/// selects on (sign-in, request, download, upload, event-stream).
fn transport(e: reqwest::Error, what: &'static str) -> anyhow::Error {
    let kind = if e.is_timeout() {
        Some(std::io::ErrorKind::TimedOut)
    } else if e.is_connect() {
        return anyhow::Error::new(crate::sync::retry::Unreachable(t!(
            "sync-jmap-couldnt-reach-the-jmap-server",
            error = e.to_string()
        )));
    } else if e.is_request() || e.is_body() {
        Some(std::io::ErrorKind::ConnectionAborted)
    } else {
        None
    };
    match kind {
        Some(kind) => anyhow::Error::new(std::io::Error::new(kind, e.to_string()))
            .context(t!("sync-jmap-jmap-failed", what = what)),
        None => anyhow::Error::new(e).context(t!("sync-jmap-jmap-failed", what = what)),
    }
}

/// A server's refusal of a whole request (RFC 7807 problem details). A
/// server that is limiting requests (429) or busy (503) is reported as
/// `[THROTTLED]`, so the account's background work pauses as it does for
/// IMAP servers that say so (`imap::throttled`).
fn problem(status: reqwest::StatusCode, body: &str) -> anyhow::Error {
    if status == reqwest::StatusCode::TOO_MANY_REQUESTS
        || status == reqwest::StatusCode::SERVICE_UNAVAILABLE
    {
        // The code stays outside the words: `imap::throttled` looks for it.
        return anyhow::anyhow!(
            "[THROTTLED] {}",
            t!(
                "sync-jmap-the-jmap-server-is-limiting-requests",
                status = status
            )
        );
    }
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let detail = v["detail"]
        .as_str()
        .or(v["title"].as_str())
        .or(v["type"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| body.chars().take(200).collect());
    anyhow::anyhow!(t!(
        "sync-jmap-the-jmap-server-answered",
        status = status,
        detail = detail
    ))
}

/// The account a session reads, and whether it is a mail account: the
/// shared mail account `chosen`, else the sign-in's own mail account, else
/// (a server with calendars, contacts or task lists and no mail, or an
/// account without mail on one that has it) its account for those.
fn session_account(v: &Value, chosen: &str) -> Result<(String, bool)> {
    let caps = &v["capabilities"];
    let has_mail = caps.get(MAIL).is_some();
    if !chosen.is_empty() {
        ensure!(has_mail, t!("sync-jmap-this-jmap-server-doesnt-offer-mail"));
        ensure!(
            v["accounts"][chosen]["accountCapabilities"]
                .get(MAIL)
                .is_some(),
            t!("sync-jmap-this-shared-mail-account-is-no")
        );
        return Ok((chosen.to_owned(), true));
    }
    let primary = |cap: &str| {
        v["primaryAccounts"][cap]
            .as_str()
            .filter(|id| !id.is_empty() && caps.get(cap).is_some())
    };
    if let Some(id) = primary(MAIL) {
        return Ok((id.to_owned(), true));
    }
    match [CALENDARS, CONTACTS, TASKS].into_iter().find_map(primary) {
        Some(id) => Ok((id.to_owned(), false)),
        None if has_mail => bail!(t!("sync-jmap-this-jmap-account-has-no-mail")),
        None => bail!(t!("sync-jmap-this-jmap-server-doesnt-offer-mail")),
    }
}

/// Whether the `wss://` address `socket` is on the same server (host and
/// port) as the `https://` address `at`.
fn same_origin(socket: &str, at: &str) -> bool {
    match (url::Url::parse(socket), url::Url::parse(at)) {
        (Ok(a), Ok(b)) => {
            a.host_str().is_some()
                && a.host_str() == b.host_str()
                && a.port_or_known_default() == b.port_or_known_default()
        }
        _ => false,
    }
}

fn usize_of(v: &Value, default: usize) -> usize {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n > 0)
        .unwrap_or(default)
}

impl Session {
    /// Signs in: reads the session resource at `start` (`session_url` of
    /// the server, or where an earlier sign-in's redirects ended, so later
    /// ones don't depend on them) and picks the account to read: its mail,
    /// else its calendars, contacts or tasks (`session_account`).
    /// `tls` verifies the server (the system's roots).
    pub fn open_at(
        start: &str,
        login: &str,
        password: &str,
        account: &str,
        tls: crate::sync::trust::Tls,
    ) -> Result<Self> {
        ensure!(
            !password.is_empty(),
            t!("sync-jmap-enter-your-password-or-api-token")
        );
        // Fastmail's API tokens are bearer tokens: no need to try Basic first.
        let order = if password.starts_with("fmu") && !password.contains(char::is_whitespace) {
            [Auth::Bearer, Auth::Basic]
        } else {
            [Auth::Basic, Auth::Bearer]
        };
        Self::open_with(start, login, password, None, account, &order, tls)
    }
    /// Signs in with an OAuth access token, from the session resource at
    /// `start` (`session_url`, or an earlier session's `resource_url`);
    /// with `dpop`, the token is bound to that key (RFC 9449).
    pub fn open_token(
        start: &str,
        token: &str,
        dpop: Option<crate::sync::oauth::dpop::DpopKey>,
        account: &str,
        tls: crate::sync::trust::Tls,
    ) -> Result<Self> {
        ensure!(
            !token.is_empty(),
            t!("sync-jmap-your-sign-in-expired-reconnect-the")
        );
        let dpop = dpop.map(std::sync::Arc::new);
        Self::open_with(start, "", token, dpop, account, &[Auth::Bearer], tls)
    }
    fn open_with(
        start: &str,
        login: &str,
        password: &str,
        dpop: Option<std::sync::Arc<crate::sync::oauth::dpop::DpopKey>>,
        account: &str,
        order: &[Auth],
        tls: crate::sync::trust::Tls,
    ) -> Result<Self> {
        let http = crate::sync::trust::http_client(tls.clone())
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(Duration::from_secs(12))
            // Redirects are followed here, keeping credentials on one host.
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(crate::sync::USER_AGENT)
            .https_only(!cfg!(test))
            .build()?;
        let mut tried = Vec::new();
        for &auth in order {
            if auth == Auth::Bearer && password.chars().any(char::is_whitespace) {
                break;
            }
            let key = dpop.as_deref();
            match Self::fetch_session(&http, start, auth, login, password, key) {
                Ok((resource, at, version)) => {
                    let mut session = Self::from_resource(
                        http, tls, auth, login, password, account, &resource, &at,
                    )?;
                    // A WebSocket's handshake has no place for a proof.
                    if dpop.is_some() {
                        session.socket_url.clear();
                    }
                    session.dpop = dpop.clone();
                    // A WebSocket on the server the session came from over
                    // HTTP/1.1 can't be an HTTP/2 stream: not tried, which
                    // would cost a connection to find out.
                    if version != reqwest::Version::HTTP_2 && same_origin(&session.socket_url, &at)
                    {
                        session
                            .socket_way
                            .store(SOCKET_OVER_H1, std::sync::atomic::Ordering::Release);
                    }
                    session.resource_url = at;
                    return Ok(session);
                }
                Err(e) if e.downcast_ref::<AccessFailure>().is_some() => tried.push(e),
                Err(e) => return Err(e),
            }
        }
        Err(tried
            .pop()
            .unwrap_or_else(|| anyhow::Error::new(AccessFailure::Authentication)))
    }

    fn fetch_session(
        http: &reqwest::blocking::Client,
        start: &str,
        auth: Auth,
        login: &str,
        password: &str,
        dpop: Option<&crate::sync::oauth::dpop::DpopKey>,
    ) -> Result<(Value, String, reqwest::Version)> {
        let mut url = url::Url::parse(start)?;
        let host = url.host_str().unwrap_or_default().to_owned();
        let first = url.clone();
        // RFC 8620 §2.2: the well-known address may redirect; at most five
        // hops are followed.
        for _ in 0..=5 {
            let request = http.get(url.clone()).header("Accept", "application/json");
            let response = Self::send_signed(request, auth, login, password, dpop)
                .map_err(|e| transport(e, "sign-in"))?;
            let status = response.status();
            let version = response.version();
            if status.is_redirection() {
                let next = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|l| l.to_str().ok())
                    .with_context(|| t!("sync-jmap-the-jmap-server-redirected-without-saying"))?;
                let next = url.join(next)?;
                session_redirect_allowed(&first, &next)?;
                url = next;
                continue;
            }
            if status == reqwest::StatusCode::UNAUTHORIZED
                || status == reqwest::StatusCode::FORBIDDEN
            {
                return Err(anyhow::Error::new(AccessFailure::Authentication)
                    .context(t!("sync-jmap-the-jmap-server-didnt-accept-the")));
            }
            if status == reqwest::StatusCode::NOT_FOUND {
                bail!(t!("sync-jmap-doesnt-offer-jmap-no-well-known", host = host));
            }
            let body = crate::sync::public_net::bounded_text(response, SESSION_LIMIT)
                .with_context(|| t!("sync-jmap-couldnt-read-the-jmap-servers-session"))?;
            if !status.is_success() {
                return Err(problem(status, &body));
            }
            let resource = serde_json::from_str(&body)
                .with_context(|| t!("sync-jmap-the-jmap-servers-session-isnt-json"))?;
            return Ok((resource, url.to_string(), version));
        }
        bail!(t!("sync-jmap-the-jmap-server-redirected-too-many"))
    }

    /// The session for the mail account `chosen` (empty: the sign-in's
    /// own, its primary mail account; where it has none, its calendars',
    /// contacts' or tasks' account, read without mail).
    #[allow(clippy::too_many_arguments)]
    fn from_resource(
        http: reqwest::blocking::Client,
        tls: crate::sync::trust::Tls,
        auth: Auth,
        login: &str,
        password: &str,
        chosen: &str,
        v: &Value,
        at: &str,
    ) -> Result<Self> {
        let caps = &v["capabilities"];
        // The session's endpoints get the credentials with every request,
        // and may be on another domain than the session resource: Fastmail's
        // downloads are at a data centre's host under
        // `fastmailusercontent.com`. They're taken as the session document
        // names them (RFC 8620 §2), over https: it came from the server
        // that was just given the credentials, reached over verified TLS
        // through redirects kept within the entered domain
        // (`session_redirect_allowed`), so naming another host grants it
        // nothing it doesn't already have.
        let home = url::Url::parse(at)
            .with_context(|| t!("sync-jmap-the-jmap-sessions-isnt-an-address", key = "url"))?;
        let health_note = note_session(&home, v);
        let (account_id, mail) = session_account(v, chosen)?;
        let files = FileAccount::read(v, &account_id);
        let account = &v["accounts"][&account_id]["accountCapabilities"];
        let other_accounts = v["accounts"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(id, a)| {
                **id != account_id
                    && a["accountCapabilities"].get(MAIL).is_some()
                    && Some(id.as_str()) != v["primaryAccounts"][MAIL].as_str()
            })
            .map(|(id, a)| {
                let name = a["name"].as_str().unwrap_or(id).to_owned();
                // RFC 8620 §2: `isPersonal` false is another's account
                // shared with the sign-in; read-only ones say so too.
                let what = match (a["isPersonal"].as_bool(), a["isReadOnly"].as_bool()) {
                    (_, Some(true)) => "shared, read-only",
                    (Some(false), _) => "shared",
                    _ => "",
                };
                (id.clone(), name, what)
            })
            .take(MAX_SHARED_ACCOUNTS)
            .collect();
        // RFC 9670 §1.5.2: each shared account's owner, as a principal.
        let owners = v["accounts"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, a)| a["isPersonal"].as_bool() != Some(true))
            .filter_map(|(id, a)| {
                let owner = &a["accountCapabilities"][PRINCIPALS_OWNER];
                let account = owner["accountIdForPrincipal"].as_str()?;
                let principal = owner["principalId"].as_str()?;
                let fits =
                    |x: &str| !x.is_empty() && x.len() <= 255 && !x.contains(char::is_control);
                (fits(account) && fits(principal))
                    .then(|| (id.clone(), (account.to_owned(), principal.to_owned())))
            })
            .take(2 * MAX_SHARED_ACCOUNTS)
            .collect();
        // Others' accounts with calendars, task lists or address books:
        // what they share with the sign-in, read alongside its own.
        let shared_accounts: Vec<(String, String, Vec<&'static str>)> = v["accounts"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(id, a)| {
                let offers: Vec<&'static str> = [CALENDARS, TASKS, CONTACTS]
                    .into_iter()
                    .filter(|cap| {
                        a["accountCapabilities"].get(*cap).is_some()
                            && v["primaryAccounts"][*cap].as_str() != Some(id.as_str())
                    })
                    .collect();
                (!offers.is_empty() && a["isPersonal"].as_bool() != Some(true)).then(|| {
                    let name = a["name"].as_str().unwrap_or(id).to_owned();
                    (id.clone(), name, offers)
                })
            })
            .take(MAX_SHARED_ACCOUNTS)
            .collect();
        let read_only = v["accounts"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, a)| a["isReadOnly"].as_bool() == Some(true))
            .map(|(id, _)| id.clone())
            .collect();
        let submission_caps = &account[SUBMISSION];
        let submission_extensions = submission_caps["submissionExtensions"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, args)| {
                let args = args
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.as_str().map(str::to_owned))
                    .collect();
                (name.to_ascii_uppercase(), args)
            })
            .collect();
        let core = &caps[CORE];
        let url = |key: &str| -> Result<String> {
            let u = v[key]
                .as_str()
                .with_context(|| t!("sync-jmap-the-jmap-session-has-no", key = key))?;
            let parsed = url::Url::parse(u)
                .with_context(|| t!("sync-jmap-the-jmap-sessions-isnt-an-address", key = key))?;
            ensure!(
                parsed.scheme() == "https" || cfg!(test),
                t!("sync-jmap-the-jmap-servers-doesnt-use-https", key = key)
            );
            Ok(u.to_owned())
        };
        // An address the session may leave empty (JMAP Essential): "".
        let optional = |key: &str| -> Result<String> {
            match v[key].as_str() {
                None | Some("") => Ok(String::new()),
                Some(_) => url(key),
            }
        };
        let rest_url = if caps.get(REST).is_some() {
            optional("apiUrlRest")?
        } else {
            String::new()
        };
        let api_url = match optional("apiUrl")? {
            u if !u.is_empty() || !rest_url.is_empty() => u,
            _ => url("apiUrl")?,
        };
        // REST calls carry one method each.
        let max_calls = if api_url.is_empty() {
            1
        } else {
            usize_of(&core["maxCallsInRequest"], 16)
        };
        Ok(Self {
            http,
            tls,
            auth,
            login: login.to_owned(),
            password: password.to_owned(),
            dpop: None,
            api_url,
            rest_url,
            download_url: optional("downloadUrl")?,
            upload_url: optional("uploadUrl")?,
            event_source_url: url("eventSourceUrl").unwrap_or_default(),
            resource_url: String::new(),
            last_event_id: Default::default(),
            submission: mail
                && caps.get(SUBMISSION).is_some()
                && (account.get(SUBMISSION).is_some() || account.is_null()),
            submission_extensions,
            max_delayed_send: submission_caps["maxDelayedSend"].as_u64().unwrap_or(0),
            quota: caps.get(QUOTA).is_some(),
            vacation: mail
                && caps.get(VACATION).is_some()
                && (account.get(VACATION).is_some() || account.is_null()),
            max_get: usize_of(&core["maxObjectsInGet"], 500).min(500),
            max_set: usize_of(&core["maxObjectsInSet"], 500).min(500),
            max_upload: usize_of(&core["maxSizeUpload"], 50_000_000),
            // RFC 8620 asks servers for at least 16 calls and 10 MB.
            max_calls,
            max_request: usize_of(&core["maxSizeRequest"], 10_000_000),
            // RFC 8620 §2: servers SHOULD take at least 4; more than 8 at
            // once is never needed here.
            max_concurrent_requests: usize_of(&core["maxConcurrentRequests"], 4).min(8),
            requests: Slots::new(usize_of(&core["maxConcurrentRequests"], 4)),
            uploads: Slots::new(usize_of(&core["maxConcurrentUpload"], 4)),
            session_state: v["state"].as_str().unwrap_or_default().to_owned(),
            stale: std::sync::atomic::AtomicBool::new(false),
            socket_url: caps[WEBSOCKET]["url"]
                .as_str()
                .filter(|u| u.starts_with("wss://"))
                .filter(|u| url::Url::parse(u).is_ok_and(|u| u.host_str().is_some()))
                .unwrap_or_default()
                .to_owned(),
            // RFC 8887 §4.2: `supportsPush` false means the WebSocket takes
            // requests but pushes nothing; it's no use for following changes.
            socket_pushes: caps[WEBSOCKET]["supportsPush"].as_bool() != Some(false),
            link: Mutex::new(None),
            socket_way: std::sync::atomic::AtomicU8::new(SOCKET_UNTRIED),
            socket_rest_until: Mutex::new(None),
            next_request: std::sync::atomic::AtomicU64::new(0),
            mail,
            push_state: Mutex::new(String::new()),
            other_accounts,
            owners,
            owner_names: Mutex::new(None),
            shared_accounts,
            read_only,
            mail_limits: MailLimits::read(&account[MAIL]),
            sort_options: account[MAIL]["emailQuerySortOptions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().filter(|p| p.len() <= 64).map(str::to_owned))
                .take(64)
                .collect(),
            username: v["username"].as_str().unwrap_or_default().to_owned(),
            sieve: caps.get(SIEVE).map(|_| {
                let ext = &account[SIEVE]["sieveExtensions"];
                let ext = if ext.is_array() {
                    ext
                } else {
                    &caps[SIEVE]["sieveExtensions"]
                };
                ext.as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|e| e.as_str().map(str::to_owned))
                    .collect()
            }),
            blob_max_set: account[BLOB]["maxSizeBlobSet"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok()),
            blob_digests: account[BLOB]["supportedDigestAlgorithms"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d.as_str().map(str::to_ascii_lowercase))
                .collect(),
            sieve_limits: {
                let caps = &account[SIEVE];
                let n = |k: &str| {
                    caps[k]
                        .as_u64()
                        .and_then(|n| usize::try_from(n).ok())
                        .filter(|n| *n > 0)
                };
                (
                    n("maxSizeScript"),
                    n("maxSizeScriptName"),
                    n("maxNumberScripts"),
                )
            },
            smime_verify: mail
                && caps.get(SMIME_VERIFY).is_some()
                && (account.get(SMIME_VERIFY).is_some() || account.is_null()),
            health_note: Mutex::new(health_note),
            anchors_refused: std::sync::atomic::AtomicBool::new(false),
            bare: std::sync::atomic::AtomicBool::new(false),
            files,
            vapid_key: caps[WEBPUSH_VAPID]["applicationServerKey"]
                .as_str()
                .and_then(crate::sync::webpush::application_server_key),
            account_id,
            mailboxes: Mutex::new(Vec::new()),
            capabilities: caps
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, _)| k.clone())
                .filter(|k| {
                    // Mail-account extensions the account itself must have.
                    ![MDN, BLOB, SNOOZE].contains(&k.as_str())
                        || account.get(k).is_some()
                        || account.is_null()
                })
                // Without a mail account, nothing mail's is offered.
                .filter(|k| {
                    mail || ![MAIL, SUBMISSION, VACATION, MDN, SMIME_VERIFY, SNOOZE]
                        .contains(&k.as_str())
                })
                .collect(),
            contacts_account: v["primaryAccounts"][CONTACTS].as_str().map(str::to_owned),
            primary_mail: v["primaryAccounts"][MAIL]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            calendars_account: v["primaryAccounts"][CALENDARS].as_str().map(str::to_owned),
            tasks_account: v["primaryAccounts"][TASKS].as_str().map(str::to_owned),
            may_create_task_list: v["primaryAccounts"][TASKS]
                .as_str()
                .and_then(|id| {
                    v["accounts"][id]["accountCapabilities"][TASKS]["mayCreateTaskList"].as_bool()
                })
                .unwrap_or(true),
            principals_account: v["primaryAccounts"][PRINCIPALS].as_str().map(str::to_owned),
            current_principal: v["primaryAccounts"][PRINCIPALS]
                .as_str()
                .and_then(|id| {
                    v["accounts"][id]["accountCapabilities"][PRINCIPALS]["currentUserPrincipalId"]
                        .as_str()
                })
                .filter(|p| !p.is_empty())
                .map(str::to_owned),
            masked_email_account: v["primaryAccounts"][crate::sync::masked_email::CAPABILITY]
                .as_str()
                .filter(|_| caps.get(crate::sync::masked_email::CAPABILITY).is_some())
                .map(str::to_owned),
            mailbox_state: Mutex::new(String::new()),
            seen_states: Mutex::new(HashMap::new()),
            shown_scripts: Mutex::new(None),
            shown_vacation: Mutex::new(None),
            quotas: Mutex::new((None, Vec::new())),
        })
    }

    fn authorize(
        r: reqwest::blocking::RequestBuilder,
        auth: Auth,
        login: &str,
        password: &str,
        dpop: Option<&crate::sync::oauth::dpop::DpopKey>,
    ) -> reqwest::blocking::RequestBuilder {
        match (auth, dpop) {
            (Auth::Basic, _) => r.basic_auth(login, Some(password)),
            (Auth::Bearer, Some(key)) => crate::sync::oauth::dpop::authorize(r, key, password),
            (Auth::Bearer, None) => r.bearer_auth(password),
        }
    }
    /// Sends `r` signed in; with DPoP, once more with the nonce a server
    /// asks for (RFC 9449 §9).
    fn send_signed(
        r: reqwest::blocking::RequestBuilder,
        auth: Auth,
        login: &str,
        password: &str,
        dpop: Option<&crate::sync::oauth::dpop::DpopKey>,
    ) -> reqwest::Result<reqwest::blocking::Response> {
        match (auth, dpop) {
            (Auth::Bearer, Some(key)) => crate::sync::oauth::dpop::send(r, key, password),
            _ => Self::authorize(r, auth, login, password, dpop).send(),
        }
    }
    fn signed(&self, r: reqwest::blocking::RequestBuilder) -> reqwest::blocking::RequestBuilder {
        Self::authorize(
            r,
            self.auth,
            &self.login,
            &self.password,
            self.dpop.as_deref(),
        )
    }

    /// Where the session resource was read, after any redirects: kept, so
    /// later sign-ins start there (`open_at`).
    pub fn resource_url(&self) -> &str {
        &self.resource_url
    }
    /// The account's name for itself: its address, on most servers.
    pub fn username(&self) -> &str {
        &self.username
    }
    /// Other accounts with mail this sign-in reaches: (id, name), the
    /// name with its owner's where the server says who that is.
    pub fn other_accounts(&self) -> Vec<(String, String)> {
        self.other_accounts
            .iter()
            .map(|(id, name, what)| {
                let owner = self.owner_name(id).filter(|o| o != name);
                let about: Vec<&str> = owner
                    .as_deref()
                    .into_iter()
                    .chain([*what])
                    .filter(|x| !x.is_empty())
                    .collect();
                let shown = if about.is_empty() {
                    name.clone()
                } else {
                    format!("{name} ({})", about.join(", "))
                };
                (id.clone(), shown)
            })
            .collect()
    }
    /// Who owns `account` (shared with the sign-in), where the server says
    /// (RFC 9670 §1.5.2): the principals account and the principal's id.
    pub fn owner_of(&self, account: &str) -> Option<(&str, &str)> {
        self.owners
            .get(account)
            .map(|(a, p)| (a.as_str(), p.as_str()))
    }
    /// The name (else address) of whoever owns `account`, shared with the
    /// sign-in: their principal's (RFC 9670 §1.5.2), the owners' read
    /// once together (Principal/get). `None` where the server doesn't say
    /// or can't be asked.
    pub fn owner_name(&self, account: &str) -> Option<String> {
        if !self.owners.contains_key(account) || !self.has(PRINCIPALS) {
            return None;
        }
        let mut names = self.owner_names.lock().unwrap_or_else(|e| e.into_inner());
        if names.is_none() {
            // Not kept when it fails: asked again next time.
            *names = self.read_owner_names().ok();
        }
        names.as_ref()?.get(account).cloned()
    }
    fn read_owner_names(&self) -> Result<HashMap<String, String>> {
        let mut by_account: HashMap<&str, Vec<&str>> = HashMap::new();
        for (principals, principal) in self.owners.values() {
            let list = by_account.entry(principals.as_str()).or_default();
            if !list.contains(&principal.as_str()) {
                list.push(principal);
            }
        }
        let mut named: HashMap<(String, String), String> = HashMap::new();
        for (principals, ids) in by_account {
            for chunk in ids.chunks(self.max_get()) {
                let v = self.one(
                    "Principal/get",
                    json!({ "accountId": principals, "ids": chunk, "properties": ["id", "name", "email"] }),
                )?;
                for p in v["list"].as_array().into_iter().flatten() {
                    let Some(id) = p["id"].as_str() else { continue };
                    let name = [&p["name"], &p["email"]]
                        .into_iter()
                        .filter_map(Value::as_str)
                        .map(|n| {
                            n.chars()
                                .filter(|c| !c.is_control())
                                .take(256)
                                .collect::<String>()
                                .trim()
                                .to_owned()
                        })
                        .find(|n| !n.is_empty());
                    if let Some(name) = name {
                        named.insert((principals.to_owned(), id.to_owned()), name);
                    }
                }
            }
        }
        Ok(self
            .owners
            .iter()
            .filter_map(|(account, key)| Some((account.clone(), named.get(key)?.clone())))
            .collect())
    }
    /// Others' accounts sharing calendars (`CALENDARS`), task lists
    /// (`TASKS`) or address books (`CONTACTS`) with this sign-in, where
    /// the server has that kind: (id, name).
    pub fn shared_accounts(&self, cap: &str) -> Vec<(&str, &str)> {
        if !self.has(cap) {
            return Vec::new();
        }
        self.shared_accounts
            .iter()
            .filter(|(_, _, offers)| offers.contains(&cap))
            .map(|(id, name, _)| (id.as_str(), name.as_str()))
            .collect()
    }
    /// Whether `account` is another's sharing `cap` with this sign-in.
    pub fn shares(&self, account: &str, cap: &str) -> bool {
        self.shared_accounts(cap)
            .iter()
            .any(|(id, _)| *id == account)
    }
    /// The session changed at the server since it was read (a response
    /// named another session state): it should be read again.
    pub fn stale(&self) -> bool {
        self.stale.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// Whether submissions may use this SMTP extension (DSN, REQUIRETLS,
    /// FUTURERELEASE…).
    pub fn submits_with(&self, extension: &str) -> bool {
        self.submission_extensions
            .contains_key(&extension.to_ascii_uppercase())
    }
    /// How far ahead the server holds a submission for sending later, in
    /// seconds; 0 where it doesn't (FUTURERELEASE).
    pub fn max_delayed_send(&self) -> u64 {
        if self.submits_with("FUTURERELEASE") {
            self.max_delayed_send.max(
                self.submission_extensions["FUTURERELEASE"]
                    .first()
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(0),
            )
        } else {
            0
        }
    }
    /// Whether the account has the automatic reply while away.
    pub fn has_vacation(&self) -> bool {
        self.vacation
    }
    /// Whether the server pushes changes (an event source or a WebSocket).
    pub fn pushes(&self) -> bool {
        !self.event_source_url.is_empty() || (!self.socket_url.is_empty() && self.socket_pushes)
    }

    /// Sends method calls in one request, returning what the server
    /// answered each, in the calls' order. One method's error is that
    /// call's answer alone: the others' results still come back (RFC 8620
    /// §3.6.2), so what an earlier call made isn't lost.
    pub fn call(&self, calls: &[(&str, Value)]) -> Result<Vec<Answer>> {
        // More calls than the server takes at once go in several requests.
        // A result back-reference (`#ids`) can't cross requests, so then
        // they go one at a time with the results they name put in here
        // (RFC 8620 §3.7), as a server taking one call a request (JMAP
        // Essential, REST) needs; creation ids (`"#m"`) cross requests,
        // carried in `createdIds` (RFC 8620 §3.3).
        if calls.len() > self.max_calls {
            if calls.iter().any(|(_, args)| uses_result_references(args)) {
                return self.call_one_by_one(calls);
            }
            let mut created = Some(Map::new());
            let mut out = Vec::with_capacity(calls.len());
            for chunk in calls.chunks(self.max_calls) {
                out.extend(self.request(chunk, &mut created)?);
            }
            return Ok(out);
        }
        self.request(calls, &mut None)
    }
    /// `calls` one request each, every result reference in a call's
    /// arguments replaced by what the earlier call it names answered. A
    /// reference that can't be followed fails that call alone, as a server
    /// would (`invalidResultReference`).
    fn call_one_by_one(&self, calls: &[(&str, Value)]) -> Result<Vec<Answer>> {
        let mut created = Some(Map::new());
        let mut out: Vec<Answer> = Vec::with_capacity(calls.len());
        for (name, args) in calls {
            let answer = match resolve_references(args, &out) {
                Some(args) => self
                    .request(&[(name, args)], &mut created)?
                    .into_iter()
                    .next()
                    .with_context(|| {
                        t!("sync-jmap-the-jmap-server-didnt-answer-2", method = *name)
                    })?,
                None => Answer {
                    method: (*name).to_owned(),
                    responses: Vec::new(),
                    error: Some(MethodError::from_response(
                        (*name).to_owned(),
                        &json!({ "type": "invalidResultReference" }),
                    )),
                },
            };
            out.push(answer);
        }
        Ok(out)
    }
    /// One request of `calls`. `created`, where there, is sent as
    /// `createdIds` and replaced by the server's (RFC 8620 §3.3), so the
    /// next request can name what this one made.
    fn request(
        &self,
        calls: &[(&str, Value)],
        created: &mut Option<Map<String, Value>>,
    ) -> Result<Vec<Answer>> {
        use std::sync::atomic::Ordering;
        if self.bare.load(Ordering::Relaxed) {
            return self.request_bare(calls, created);
        }
        let answers = self.send_request(calls, created)?;
        // A server of JMAP Essential's simplest profiles refuses a /query's
        // paging and a /get's `properties` (draft-ietf-jmap-essential
        // §3.2.1): from then on they're left out and done here. Only a
        // request changing nothing is sent again.
        let refused = calls
            .iter()
            .zip(&answers)
            .any(|((name, args), answer)| bare_refusal(name, args, answer));
        if refused && !calls.iter().any(|(name, _)| writes(name)) {
            self.bare.store(true, Ordering::Relaxed);
            return self.request_bare(calls, created);
        }
        Ok(answers)
    }
    /// `request` for a server that takes no paging in /query nor
    /// `properties` in /get: those are left out, and each /query's page
    /// (`position` or `anchor`, `limit`) and `total` worked out here from
    /// the whole list it gives. Calls naming results go one at a time, so
    /// each names the page rather than the whole list.
    fn request_bare(
        &self,
        calls: &[(&str, Value)],
        created: &mut Option<Map<String, Value>>,
    ) -> Result<Vec<Answer>> {
        if calls.len() > 1 && calls.iter().any(|(_, args)| uses_result_references(args)) {
            return self.call_one_by_one(calls);
        }
        let bare: Vec<(&str, Value)> = calls
            .iter()
            .map(|(name, args)| (*name, bare_arguments(name, args)))
            .collect();
        let mut answers = self.send_request(&bare, created)?;
        for ((name, args), answer) in calls.iter().zip(&mut answers) {
            if name.ends_with("/query") {
                page_here(name, args, answer);
            }
        }
        Ok(answers)
    }
    /// One request of `calls` as they are.
    fn send_request(
        &self,
        calls: &[(&str, Value)],
        created: &mut Option<Map<String, Value>>,
    ) -> Result<Vec<Answer>> {
        // RFC 8620 §2: an account that is `isReadOnly` refuses every change;
        // asked here, so the user hears why rather than "forbidden".
        if let Some((name, _)) = calls.iter().find(|(name, args)| {
            writes(name)
                && args["accountId"]
                    .as_str()
                    .is_some_and(|a| self.read_only.contains(a))
        }) {
            bail!(ReadOnly {
                method: (*name).to_owned()
            });
        }
        let mut using = vec![CORE, MAIL];
        if calls
            .iter()
            .any(|(n, _)| n.starts_with("EmailSubmission/") || n.starts_with("Identity/"))
        {
            using.push(SUBMISSION);
        }
        if calls.iter().any(|(n, _)| n.starts_with("Quota/")) {
            using.push(QUOTA);
        }
        if calls.iter().any(|(n, _)| n.starts_with("SieveScript/")) {
            using.push(SIEVE);
        }
        if calls
            .iter()
            .any(|(n, _)| n.starts_with("VacationResponse/"))
        {
            using.push(VACATION);
        }
        if self.has(SNOOZE)
            && calls
                .iter()
                .any(|(n, _)| n.starts_with("Email/") || n.starts_with("Mailbox/"))
        {
            using.push(SNOOZE);
        }
        if calls.iter().any(|(n, _)| n.starts_with("MDN/")) {
            using.push(MDN);
        }
        if calls
            .iter()
            .any(|(n, _)| n.starts_with("Blob/") && *n != "Blob/copy")
        {
            using.push(BLOB);
        }
        if calls
            .iter()
            .any(|(n, _)| n.starts_with("AddressBook/") || n.starts_with("ContactCard/"))
        {
            using.push(CONTACTS);
        }
        if calls.iter().any(|(n, _)| {
            n.starts_with("Calendar/")
                || n.starts_with("CalendarEvent/")
                || n.starts_with("ParticipantIdentity/")
        }) {
            using.push(CALENDARS);
        }
        if calls
            .iter()
            .any(|(n, _)| n.starts_with("CalendarEventNotification/"))
        {
            using.push(CALENDARS);
        }
        if calls.iter().any(|(n, _)| {
            n.starts_with("TaskList/")
                || n.starts_with("Task/")
                || n.starts_with("TaskNotification/")
        }) {
            using.push(TASKS);
        }
        // RFC 9670 §3: calendars', task lists', address books' and
        // mailboxes' `shareWith` names principals, read and set with the
        // principals capability in use.
        if calls.iter().any(|(n, args)| {
            n.starts_with("Principal/")
                || n.starts_with("ShareNotification/")
                || (self.has(PRINCIPALS)
                    && (n.starts_with("Calendar/")
                        || n.starts_with("AddressBook/")
                        || n.starts_with("TaskList/")
                        // Mailboxes only where it's their sharing.
                        || (n.starts_with("Mailbox/") && names_share_with(args))))
        }) {
            using.push(PRINCIPALS);
        }
        if calls.iter().any(|(n, _)| n.starts_with("FileNode/")) {
            using.push(FILENODE);
        }
        if calls.iter().any(|(n, _)| n.starts_with("MaskedEmail/")) {
            using.push(crate::sync::masked_email::CAPABILITY);
        }
        // The S/MIME verdict's properties and filters (RFC 9219 §4) are
        // the smimeverify capability's: named wherever mail is read.
        if self.smime_verify && calls.iter().any(|(n, _)| n.starts_with("Email/")) {
            using.push(SMIME_VERIFY);
        }
        // Principal/getAvailability is its own capability (RFC 9670 §2.2).
        if calls.iter().any(|(n, _)| *n == "Principal/getAvailability") {
            using.push(PRINCIPALS_AVAILABILITY);
        }
        // Mail only where the server has it: a contacts- or calendars-
        // only server would refuse a request naming it.
        if !self.has(MAIL) && !calls.iter().any(|(n, _)| mail_method(n)) {
            using.retain(|c| *c != MAIL);
        }
        // A session without a mail account says so rather than sending
        // what the server would refuse with `accountNotFound`.
        ensure!(
            self.mail || !calls.iter().any(|(n, _)| mail_method(n)),
            t!("sync-jmap-this-jmap-account-has-no-mail")
        );
        let method_calls: Vec<Value> = calls
            .iter()
            .enumerate()
            .map(|(i, (name, args))| json!([name, args, format!("c{i}")]))
            .collect();
        let mut request = json!({ "using": using, "methodCalls": method_calls });
        if let Some(ids) = created.as_ref() {
            request["createdIds"] = Value::Object(ids.clone());
        }
        let _turn = self.requests.take();
        let changes = calls.iter().any(|(name, _)| writes(name));
        if self.has(DEBUG)
            && crate::sync::health::enabled()
            && let Some(list) = request["using"].as_array_mut()
        {
            list.push(json!(DEBUG));
        }
        let text = match self.over_socket(&mut request, changes) {
            Some(answer) => {
                let v = answer?;
                return self.read_reply(calls, created, v);
            }
            None if self.api_url.is_empty() => {
                // A REST call is one method (draft-ietf-jmap-rest §2).
                ensure!(
                    calls.len() == 1,
                    t!(
                        "sync-jmap-this-jmap-server-takes-only-method",
                        max_calls = 1
                    )
                );
                let (name, args) = &calls[0];
                let url = rest_address(&self.rest_url, name, &request["using"], args);
                self.post_request(&url, &request)?
            }
            None => self.post_request(&self.api_url, &request)?,
        };
        let v: Value = serde_json::from_str(&text)
            .with_context(|| t!("sync-jmap-the-jmap-servers-reply-isnt-json"))?;
        // Parsed: the text (up to `REPLY_LIMIT`) goes before the answers
        // are taken out of the value.
        drop(text);
        self.read_reply(calls, created, v)
    }
    /// Each call's answer from a request's reply, noting what it says of
    /// the session and the ids it made.
    fn read_reply(
        &self,
        calls: &[(&str, Value)],
        created: &mut Option<Map<String, Value>>,
        mut v: Value,
    ) -> Result<Vec<Answer>> {
        if !v["logs"].is_null() {
            self.note_logs(&v["logs"]);
        }
        if let Some(state) = v["sessionState"].as_str()
            && !self.session_state.is_empty()
            && state != self.session_state
        {
            self.stale.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if let (Some(ids), Some(back)) = (created.as_mut(), v["createdIds"].as_object()) {
            ids.extend(back.clone());
        }
        let responses = v
            .get_mut("methodResponses")
            .and_then(Value::as_array_mut)
            .with_context(|| t!("sync-jmap-the-jmap-servers-reply-has-no"))?;
        Ok(answers(calls, std::mem::take(responses)))
    }
    /// What the server logged with a response (draft-ietf-jmap-
    /// portability-extensions §2, the debug capability, asked for only
    /// while Sync Diagnostics record), noted with the session for Sync
    /// Diagnostics, whose bundle scrubs what it may say of people.
    fn note_logs(&self, logs: &Value) {
        if !crate::sync::health::enabled() {
            return;
        }
        let lines = log_lines(logs);
        if !lines.is_empty() {
            self.note_detail("server log", &lines.join("\n"));
        }
    }
    /// A request POSTed to `url` (`apiUrl`, or a REST call's address):
    /// the reply's text.
    fn post_request(&self, url: &str, request: &Value) -> Result<String> {
        let body = serde_json::to_vec(request)?;
        ensure!(
            body.len() <= self.max_request,
            t!(
                "sync-jmap-this-request-is-larger-than-the",
                max_request = self.max_request
            )
        );
        let request = self
            .http
            .post(url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json")
            .body(body);
        let response = Self::send_signed(
            request,
            self.auth,
            &self.login,
            &self.password,
            self.dpop.as_deref(),
        )
        .map_err(|e| transport(e, "request"))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("sync-jmap-the-jmap-server-no-longer-accepts")));
        }
        let text = crate::sync::public_net::bounded_text(response, REPLY_LIMIT)
            .with_context(|| t!("sync-jmap-couldnt-read-the-jmap-servers-reply"))?;
        if !status.is_success() {
            return Err(problem(status, &text));
        }
        Ok(text)
    }
    /// A request sent over the session's WebSocket (RFC 8887 §4.3): the
    /// Response, which reads as an HTTP reply does. `None` where it should
    /// go over HTTP instead: the server has no WebSocket, it failed a short
    /// while ago, or it failed with this request before the server could
    /// have acted on it, or (`changes` false) at all, as a request that
    /// changes nothing may be repeated.
    fn over_socket(&self, request: &mut Value, changes: bool) -> Option<Result<Value>> {
        use std::sync::atomic::Ordering;
        if self.socket_url.is_empty() {
            return None;
        }
        {
            let mut rest = self
                .socket_rest_until
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            match *rest {
                Some(until) if std::time::Instant::now() < until => return None,
                Some(_) => *rest = None,
                None => {}
            }
        }
        let id = format!("r{}", self.next_request.fetch_add(1, Ordering::Relaxed));
        request["@type"] = json!("Request");
        request["id"] = json!(id);
        let body = serde_json::to_string(&*request);
        // The HTTP fallback sends the request as RFC 8620 has it.
        if let Some(fields) = request.as_object_mut() {
            fields.remove("@type");
            fields.remove("id");
        }
        let body = match body {
            Ok(body) => body,
            Err(e) => return Some(Err(e.into())),
        };
        // RFC 8887 §4.3.1: `maxSizeRequest` holds for the message.
        if body.len() > self.max_request {
            return Some(Err(anyhow::anyhow!(t!(
                "sync-jmap-this-request-is-larger-than-the",
                max_request = self.max_request
            ))));
        }
        let Ok(link) = self.link() else {
            self.rest_socket();
            return None;
        };
        let failed = match link.request(&id, body, REQUEST_TIMEOUT) {
            link::Outcome::Answer(v) => match socket_answer(v, &id) {
                Some(answer) => return Some(answer),
                None => "an answer of another kind".to_owned(),
            },
            link::Outcome::NotSent => {
                if link.faulty() {
                    self.rest_socket();
                }
                return None;
            }
            link::Outcome::Broken(why) => why,
        };
        // One that never worked, or answered what can't be followed: HTTP
        // for a while. One that worked and closed is the server's
        // housekeeping; the next request opens another.
        if link.faulty() {
            self.rest_socket();
        }
        if changes {
            // Whether the server made the changes can't be told: said as
            // a broken connection, as over HTTP.
            return Some(Err(anyhow::Error::new(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                failed,
            ))
            .context(t!("sync-jmap-jmap-failed", what = "request"))));
        }
        None
    }
    /// The session's WebSocket, opened where none is (or the last ended).
    /// Opened one at a time: callers wait for the one being opened.
    fn link(&self) -> Result<std::sync::Arc<link::Link>> {
        let mut kept = self.link.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(l) = kept.as_ref().filter(|l| l.alive()) {
            return Ok(l.clone());
        }
        *kept = None;
        let socket = self.open_websocket()?;
        let l = std::sync::Arc::new(link::Link::start(socket)?);
        *kept = Some(l.clone());
        Ok(l)
    }
    /// Opens the WebSocket: as a stream of the HTTP/2 connection the
    /// session's other requests use (RFC 8441), where it can be, so
    /// requests, pushes, uploads, downloads and the event stream share one
    /// connection; else over HTTP/1.1 on a connection of its own. Which one
    /// worked is kept for the session's next.
    fn open_websocket(&self) -> Result<super::websocket::AnySocket> {
        use std::sync::atomic::Ordering;
        // The handshake's wait; the link's thread polls far shorter.
        const OPENING: Duration = Duration::from_secs(15);
        if self.socket_way.load(Ordering::Acquire) != SOCKET_OVER_H1 {
            match super::websocket::connect_h2(
                &self.http,
                &self.socket_url,
                "jmap",
                &self.authorization(),
                OPENING,
                REPLY_LIMIT,
            ) {
                Ok(socket) => {
                    if self.socket_way.swap(SOCKET_OVER_H2, Ordering::AcqRel) != SOCKET_OVER_H2 {
                        self.note_detail("websocket", "HTTP/2 stream (RFC 8441)");
                    }
                    return Ok(socket);
                }
                Err(e)
                    if e.downcast_ref::<super::websocket::NoExtendedConnect>()
                        .is_some() =>
                {
                    self.socket_way.store(SOCKET_OVER_H1, Ordering::Release);
                }
                Err(e) => return Err(e),
            }
        }
        let socket = super::websocket::connect(
            &self.socket_url,
            "jmap",
            &self.authorization(),
            &self.tls,
            OPENING,
            REPLY_LIMIT,
        )?;
        self.note_detail("websocket", "HTTP/1.1 Upgrade");
        Ok(socket)
    }
    /// Notes `value` as the session's server's `key` for Sync Diagnostics,
    /// while they record.
    fn note_detail(&self, key: &str, value: &str) {
        if !crate::sync::health::enabled() {
            return;
        }
        let noted = self
            .health_note
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(server) = noted {
            crate::sync::health::note_server(server.detail(key, value));
        }
    }
    /// Requests go over HTTP for a while (`SOCKET_REST`). The WebSocket
    /// stays for pushes, if a listener uses it.
    fn rest_socket(&self) {
        *self
            .socket_rest_until
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(std::time::Instant::now() + SOCKET_REST);
    }
    /// The `Authorization` header's value, for connections made outside
    /// `http` (the WebSockets).
    fn authorization(&self) -> String {
        use base64::Engine as _;
        match self.auth {
            Auth::Basic => format!(
                "Basic {}",
                base64::engine::general_purpose::STANDARD
                    .encode(format!("{}:{}", self.login, self.password))
            ),
            Auth::Bearer => format!("Bearer {}", self.password),
        }
    }
    /// Whether the session reads a mail account; without, it's for a
    /// server's calendars, contacts or task lists alone.
    pub fn has_mail(&self) -> bool {
        self.mail
    }
    /// RFC 8620 §4: Core/echo, which every server has, with a value of its
    /// own: the server answers requests, signed in, with what was sent.
    /// What checks a sign-in to an account without mail.
    pub fn echo(&self) -> Result<()> {
        let sent = json!({ "hello": "Picacho", "nonce": rand::random::<u64>().to_string() });
        let back = self.one("Core/echo", sent.clone())?;
        ensure!(
            back == sent,
            t!("sync-jmap-the-jmap-server-didnt-answer", name = "Core/echo")
        );
        Ok(())
    }
    /// One method call's response arguments.
    fn one(&self, name: &str, args: Value) -> Result<Value> {
        self.call(&[(name, args)])?
            .into_iter()
            .next()
            .with_context(|| t!("sync-jmap-the-jmap-server-didnt-answer", name = name))?
            .into_value()
    }

    // Mailboxes.

    /// Reads the account's mailboxes again: once read, only those changed
    /// since (Mailbox/changes, then Mailbox/get of those in one request),
    /// else all of them.
    pub fn reload_mailboxes(&self) -> Result<Vec<Mailbox>> {
        const PROPERTIES: [&str; 11] = [
            "id",
            "name",
            "parentId",
            "role",
            "sortOrder",
            "totalEmails",
            "unreadEmails",
            "totalThreads",
            "unreadThreads",
            "myRights",
            "isSubscribed",
        ];
        let since = self.mailbox_state.lock().unwrap().clone();
        let known = self.mailboxes.lock().unwrap().clone();
        if !since.is_empty() && !known.is_empty() {
            match self.mailbox_changes(&since, &PROPERTIES, known) {
                Ok(Some(list)) => return Ok(list),
                Ok(None) => {}
                Err(e) => return Err(e),
            }
        }
        let v = self.one(
            "Mailbox/get",
            json!({ "accountId": self.account_id, "ids": null, "properties": PROPERTIES }),
        )?;
        let list: Vec<Mailbox> = serde_json::from_value(v["list"].clone())
            .with_context(|| t!("sync-jmap-the-jmap-servers-mailboxes-arent-in"))?;
        *self.mailboxes.lock().unwrap() = list.clone();
        *self.mailbox_state.lock().unwrap() = v["state"].as_str().unwrap_or_default().to_owned();
        Ok(list)
    }
    /// `known` brought up to date by Mailbox/changes since `since`, or
    /// `None` when the server can't say (or there are too many changes).
    fn mailbox_changes(
        &self,
        since: &str,
        properties: &[&str],
        known: Vec<Mailbox>,
    ) -> Result<Option<Vec<Mailbox>>> {
        // Two calls, so servers that take few at a time still answer in one
        // request (back-references can't cross requests).
        let changes = match self.one(
            "Mailbox/changes",
            json!({ "accountId": self.account_id, "sinceState": since, "maxChanges": 500 }),
        ) {
            Ok(v) => v,
            // Too old a state, or a server without it: read them all.
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let ids: Vec<&str> = ["created", "updated"]
            .iter()
            .flat_map(|k| changes[*k].as_array().into_iter().flatten())
            .filter_map(Value::as_str)
            .collect();
        let mut responses = vec![("Mailbox/changes".to_owned(), changes.clone())];
        for chunk in ids.chunks(self.max_get) {
            responses.push((
                "Mailbox/get".to_owned(),
                self.one(
                    "Mailbox/get",
                    json!({ "accountId": self.account_id, "ids": chunk, "properties": properties }),
                )?,
            ));
        }
        let Some((_, changes)) = responses.iter().find(|(n, _)| n == "Mailbox/changes") else {
            return Ok(None);
        };
        if changes["hasMoreChanges"].as_bool().unwrap_or(false) {
            return Ok(None);
        }
        let destroyed: Vec<&str> = changes["destroyed"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut fresh: Vec<Mailbox> = Vec::new();
        for (name, v) in &responses {
            if name == "Mailbox/get" {
                fresh.extend(
                    serde_json::from_value::<Vec<Mailbox>>(v["list"].clone())
                        .with_context(|| t!("sync-jmap-the-jmap-servers-mailboxes-arent-in"))?,
                );
            }
        }
        let mut list: Vec<Mailbox> = known
            .into_iter()
            .filter(|m| !destroyed.contains(&m.id.as_str()))
            .filter(|m| !fresh.iter().any(|f| f.id == m.id))
            .collect();
        list.extend(fresh);
        *self.mailboxes.lock().unwrap() = list.clone();
        *self.mailbox_state.lock().unwrap() =
            changes["newState"].as_str().unwrap_or_default().to_owned();
        Ok(Some(list))
    }
    /// The mailboxes, as last read (reading them the first time).
    pub fn mailboxes(&self) -> Result<Vec<Mailbox>> {
        let known = self.mailboxes.lock().unwrap().clone();
        if known.is_empty() {
            self.reload_mailboxes()
        } else {
            Ok(known)
        }
    }
    pub fn create_mailbox(&self, name: &str, parent: Option<&str>) -> Result<String> {
        let limits = self.mail_limits;
        ensure!(
            name.len() <= limits.max_size_mailbox_name,
            t!(
                "sync-jmap-this-server-takes-folder-names-of",
                max_size_mailbox_name = limits.max_size_mailbox_name
            )
        );
        ensure!(
            parent.is_some() || limits.may_create_top_level_mailbox,
            t!("sync-jmap-this-server-makes-new-folders-only")
        );
        if let Some(p) = parent {
            let boxes = self.mailboxes.lock().unwrap();
            if let Some(m) = boxes.iter().find(|m| m.id == p) {
                ensure!(
                    m.may_create_child(),
                    t!("sync-jmap-you-may-not-make-folders-inside", name = m.name)
                );
            }
            // RFC 8621 §1.3.1: `maxMailboxDepth` counts the top as 1.
            if let Some(most) = limits.max_mailbox_depth {
                let mut depth = 1;
                let mut at = Some(p.to_owned());
                while let Some(id) = at.take() {
                    depth += 1;
                    at = boxes
                        .iter()
                        .find(|m| m.id == id)
                        .and_then(|m| m.parent_id.clone());
                    if depth > 64 {
                        break;
                    }
                }
                ensure!(
                    depth <= most,
                    t!("sync-jmap-this-server-takes-folders-only-deep", most = most)
                );
            }
        }
        // Made meanwhile elsewhere, or its parent gone: not made twice.
        let v = self.mailbox_set(
            json!({
                "accountId": self.account_id,
                "create": { "new": { "name": name, "parentId": parent } },
            }),
            &mut |now| {
                let parent_there = parent.is_none_or(|p| now.iter().any(|m| m.id == p));
                let taken = now
                    .iter()
                    .any(|m| m.parent_id.as_deref() == parent && m.name == name);
                if parent_there && !taken {
                    Recheck::Again
                } else {
                    Recheck::Conflict
                }
            },
        )?;
        if let Some(e) = v["notCreated"].get("new") {
            bail!(t!(
                "sync-jmap-the-server-didnt-make-the-folder",
                error = set_error(e)
            ));
        }
        let id = v["created"]["new"]["id"]
            .as_str()
            .with_context(|| t!("sync-jmap-the-server-didnt-say-which-folder"))?
            .to_owned();
        self.reload_mailboxes()?;
        Ok(id)
    }
    /// Whether the mail account snoozes mail itself (`SNOOZE`).
    pub fn snoozes(&self) -> bool {
        self.mail && self.has(SNOOZE)
    }
    /// The mailbox with the `snoozed` role (draft-ietf-extra-email-snooze
    /// §4.1), made as `name` inside `parent` where there's none; `None`
    /// where the server won't give one that role.
    pub fn snoozed_mailbox(&self, name: &str, parent: Option<&str>) -> Result<Option<String>> {
        let found = |boxes: &[Mailbox]| {
            boxes
                .iter()
                .find(|m| {
                    m.role
                        .as_deref()
                        .is_some_and(|r| r.eq_ignore_ascii_case("snoozed"))
                })
                .map(|m| m.id.clone())
        };
        let boxes = self.mailboxes()?;
        if let Some(id) = found(&boxes) {
            return Ok(Some(id));
        }
        // One of that name there already (snoozed into by Picacho before
        // the server snoozed itself) is given the role, where it may be.
        if let Some(existing) = boxes
            .iter()
            .find(|m| m.parent_id.as_deref() == parent && m.name.eq_ignore_ascii_case(name))
        {
            let v = self.one(
                "Mailbox/set",
                json!({ "accountId": self.account_id, "update": { &existing.id: { "role": "snoozed" } } }),
            )?;
            let given = v["updated"].get(&existing.id).is_some();
            self.reload_mailboxes()?;
            return Ok(given.then(|| existing.id.clone()));
        }
        let v = self.one(
            "Mailbox/set",
            json!({
                "accountId": self.account_id,
                "create": { "z": { "name": name, "parentId": parent, "role": "snoozed" } },
            }),
        )?;
        let made = v["created"]["z"]["id"].as_str().map(str::to_owned);
        let boxes = self.reload_mailboxes()?;
        Ok(made.or_else(|| found(&boxes)))
    }
    /// Snoozes messages at the server until `until`: into the `snoozed`
    /// mailbox, to be moved by the server to `wake_to` then, unread
    /// (draft-ietf-extra-email-snooze §4.2, `snoozed`).
    pub fn snooze(&self, ids: &[String], snoozed: &str, until: i64, wake_to: &str) -> Result<()> {
        ensure!(
            self.snoozes(),
            t!("sync-jmap-this-jmap-server-doesnt-snooze")
        );
        let until = chrono::DateTime::from_timestamp(until, 0)
            .with_context(|| t!("sync-jmap-the-time-to-send-is-out"))?
            .format("%Y-%m-%dT%H:%M:%SZ")
            .to_string();
        for chunk in ids.chunks(self.max_set.max(1)) {
            let patches: Map<String, Value> = chunk
                .iter()
                .map(|id| {
                    (
                        id.clone(),
                        json!({
                            "mailboxIds": { snoozed: true },
                            "snoozed": {
                                "until": until,
                                "moveToMailboxId": wake_to,
                                "setKeywords": { "$seen": false },
                            },
                        }),
                    )
                })
                .collect();
            let v = self.one(
                "Email/set",
                json!({ "accountId": self.account_id, "update": patches }),
            )?;
            if let Some((_, e)) = v["notUpdated"].as_object().and_then(|n| n.iter().next()) {
                bail!(t!(
                    "sync-jmap-the-server-didnt-snooze",
                    error = set_error(e)
                ));
            }
        }
        Ok(())
    }
    pub fn rename_mailbox(&self, id: &str, name: &str) -> Result<()> {
        self.update_mailbox(id, json!({ "name": name }), "rename")
    }
    /// Moves a mailbox under `parent`, or (`None`) to the top (RFC 8621
    /// §2: `parentId`); the server refuses a move into itself or one of
    /// its own folders.
    pub fn move_mailbox(&self, id: &str, parent: Option<&str>) -> Result<()> {
        self.update_mailbox(id, json!({ "parentId": parent }), "move")
    }
    /// Subscribes to a mailbox, or not (RFC 8621 §2: `isSubscribed`).
    pub fn subscribe_mailbox(&self, id: &str, subscribed: bool) -> Result<()> {
        self.update_mailbox(id, json!({ "isSubscribed": subscribed }), "subscribe")
    }
    /// `what`: rename, move or subscribe (the keys the messages select on).
    fn update_mailbox(&self, id: &str, patch: Value, what: &'static str) -> Result<()> {
        if let Some(name) = patch["name"].as_str() {
            ensure!(
                name.len() <= self.mail_limits.max_size_mailbox_name,
                t!(
                    "sync-jmap-this-server-takes-folder-names-of",
                    max_size_mailbox_name = self.mail_limits.max_size_mailbox_name
                )
            );
        }
        let known = self
            .mailboxes
            .lock()
            .unwrap()
            .iter()
            .find(|m| m.id == id)
            .cloned();
        // RFC 8621 §2: moving and renaming both need `mayRename`.
        if let Some(m) = &known
            && (patch.get("name").is_some() || patch.get("parentId").is_some())
        {
            ensure!(
                m.may_rename(),
                t!(
                    "sync-jmap-you-may-not-the-folder",
                    what = what,
                    name = m.name
                )
            );
        }
        // Changed meanwhile elsewhere in what this changes: not overwritten.
        let changes: Vec<String> = patch
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.clone())
            .collect();
        let v = self.mailbox_set(
            json!({ "accountId": self.account_id, "update": { id: patch } }),
            &mut |now| {
                let Some(before) = &known else {
                    return Recheck::Again;
                };
                let Some(m) = now.iter().find(|m| m.id == id) else {
                    return Recheck::Conflict;
                };
                let same = changes.iter().all(|k| match k.as_str() {
                    "name" => m.name == before.name,
                    "parentId" => m.parent_id == before.parent_id,
                    "isSubscribed" => m.is_subscribed == before.is_subscribed,
                    _ => true,
                });
                if same {
                    Recheck::Again
                } else {
                    Recheck::Conflict
                }
            },
        )?;
        if let Some(e) = v["notUpdated"].get(id) {
            bail!(t!(
                "sync-jmap-the-server-didnt-the-folder",
                what = what,
                error = set_error(e)
            ));
        }
        self.reload_mailboxes()?;
        Ok(())
    }
    /// A Mailbox/set sent while the mailboxes are as last read
    /// (`ifInState`); where they changed, `still` says from the mailboxes
    /// now whether it goes again.
    fn mailbox_set(
        &self,
        args: Value,
        still: &mut dyn FnMut(&[Mailbox]) -> Recheck,
    ) -> Result<Value> {
        let state = self.mailbox_state.lock().unwrap().clone();
        self.set_in_state("Mailbox/set", args, Some(state), &mut |_, _| {
            let now = self.reload_mailboxes()?;
            Ok(still(&now))
        })
    }
    /// The ids of mailboxes matching `filter`, in `sort` order
    /// (Mailbox/query, RFC 8621 §2.3), and the query state.
    pub fn query_mailboxes(
        &self,
        filter: Value,
        sort_as_tree: bool,
    ) -> Result<(Vec<String>, String)> {
        let v = self.one(
            "Mailbox/query",
            json!({
                "accountId": self.account_id,
                "filter": filter,
                "sort": [{ "property": "sortOrder" }, { "property": "name" }],
                "sortAsTree": sort_as_tree,
            }),
        )?;
        let ids = v["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str().map(str::to_owned))
            .collect();
        Ok((ids, v["queryState"].as_str().unwrap_or_default().to_owned()))
    }
    /// What changed in a Mailbox/query's results since `since`
    /// (Mailbox/queryChanges, RFC 8620 §5.6); `None` where the server can't
    /// say, and the query is read again.
    pub fn mailbox_query_changes(
        &self,
        filter: Value,
        since: &str,
    ) -> Result<Option<QueryChanges>> {
        let v = match self.one(
            "Mailbox/queryChanges",
            json!({
                "accountId": self.account_id,
                "filter": filter,
                "sort": [{ "property": "sortOrder" }, { "property": "name" }],
                "sinceQueryState": since,
            }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        Ok(Some(read_query_changes(&v)))
    }
    /// Deletes a mailbox; with `remove_emails`, its messages go too where
    /// they are in no other mailbox (RFC 8621 §2.5: `onDestroyRemoveEmails`),
    /// rather than the server refusing a mailbox with mail in it.
    pub fn destroy_mailbox_with(&self, id: &str, remove_emails: bool) -> Result<()> {
        if let Some(m) = self.mailboxes.lock().unwrap().iter().find(|m| m.id == id) {
            ensure!(
                m.may_delete(),
                t!("sync-jmap-you-may-not-delete-the-folder", name = m.name)
            );
        }
        let v = self.mailbox_set(
            json!({
                "accountId": self.account_id,
                "destroy": [id],
                "onDestroyRemoveEmails": remove_emails,
            }),
            // Gone already, or changed: the server still says whether it
            // can go (children, mail).
            &mut |_| Recheck::Again,
        )?;
        if let Some(e) = v["notDestroyed"].get(id)
            && e["type"] != "notFound"
        {
            if e["type"] == "mailboxHasEmail" {
                bail!(t!("sync-jmap-the-folder-still-has-mail-in"));
            }
            if e["type"] == "mailboxHasChild" {
                bail!(t!("sync-jmap-the-folder-has-folders-inside-it"));
            }
            bail!(t!(
                "sync-jmap-the-server-didnt-delete-the-folder",
                error = set_error(e)
            ));
        }
        self.reload_mailboxes()?;
        Ok(())
    }

    // Messages.

    /// One page of the messages matching `filter`, newest first, with
    /// their listing properties: a query and a get in one request.
    pub fn query(
        &self,
        filter: &Value,
        position: usize,
        limit: usize,
        total: bool,
    ) -> Result<Page> {
        self.query_after(filter, None, position, limit, total)
    }
    /// As `query`, from just past the message `after` (the last one of
    /// the page before) where given: see `paged`.
    pub fn query_after(
        &self,
        filter: &Value,
        after: Option<&str>,
        position: usize,
        limit: usize,
        total: bool,
    ) -> Result<Page> {
        self.paged(after, position, |start| {
            self.query_from(filter, start, limit, total)
        })
    }
    /// The first page of the conversations matching `filter`, newest
    /// first: each one's newest message alone (RFC 8621 §4.4.3,
    /// `collapseThreads`), and how many conversations match.
    pub fn query_conversations(&self, filter: &Value, limit: usize) -> Result<Page> {
        self.query_with(filter, Map::new(), limit, true, true)
    }
    fn query_from(
        &self,
        filter: &Value,
        start: Map<String, Value>,
        limit: usize,
        total: bool,
    ) -> Result<Page> {
        self.query_with(filter, start, limit, total, false)
    }
    fn query_with(
        &self,
        filter: &Value,
        start: Map<String, Value>,
        limit: usize,
        total: bool,
        collapse: bool,
    ) -> Result<Page> {
        let limit = limit.clamp(1, self.max_get);
        let mut query = json!({
            "accountId": self.account_id,
            "filter": filter,
            "sort": [{ "property": "receivedAt", "isAscending": false }],
            "limit": limit,
            "calculateTotal": total,
        });
        if collapse {
            query["collapseThreads"] = json!(true);
        }
        if let Some(args) = query.as_object_mut() {
            args.extend(start);
        }
        let responses = self.call(&[
            ("Email/query", query),
            (
                "Email/get",
                json!({
                    "accountId": self.account_id,
                    "#ids": { "resultOf": "c0", "name": "Email/query", "path": "/ids" },
                    "properties": self.list_properties(),
                }),
            ),
        ])?;
        let query = responses
            .first()
            .with_context(|| t!("sync-jmap-the-jmap-server-didnt-answer-the"))?
            .value()?;
        let get = responses
            .get(1)
            .with_context(|| t!("sync-jmap-the-jmap-server-didnt-answer-the"))?
            .value()?;
        let order: Vec<&str> = query["ids"]
            .as_array()
            .map(|ids| ids.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let mut emails: Vec<Email> = serde_json::from_value(get["list"].clone())
            .with_context(|| t!("sync-jmap-the-jmap-servers-messages-arent-in"))?;
        // In the query's order, which Email/get needn't keep.
        emails.sort_by_key(|e| {
            order
                .iter()
                .position(|id| *id == e.id)
                .unwrap_or(usize::MAX)
        });
        Ok(Page {
            emails,
            total: query["total"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok()),
            state: get["state"].as_str().unwrap_or_default().to_owned(),
            query_state: query["queryState"].as_str().unwrap_or_default().to_owned(),
        })
    }
    /// Whether Email/query sorts by `property` here (RFC 8621 §1.3.1:
    /// the mail account's `emailQuerySortOptions`).
    pub fn sorts_by(&self, property: &str) -> bool {
        self.sort_options.iter().any(|p| p == property)
    }
    /// The ids of the messages matching `filter` in the server's order by
    /// `property` (`from`, `to`, `subject`, `size`…; RFC 8621 §4.4.2),
    /// `ascending` or not, the newest first where they tie: at most
    /// `most`, a page at a time from the last one's final id, and whether
    /// that was all of them.
    pub fn sorted_ids(
        &self,
        filter: &Value,
        property: &str,
        ascending: bool,
        most: usize,
    ) -> Result<(Vec<String>, bool)> {
        ensure!(
            self.sorts_by(property),
            t!("sync-jmap-this-server-cant-sort-mail-so")
        );
        let page = self.max_get.clamp(1, 1_000);
        let mut ids: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut total = None;
        loop {
            let v = self.query_page(
                "Email/query",
                json!({
                    "accountId": self.account_id,
                    "filter": filter,
                    "sort": [
                        { "property": property, "isAscending": ascending },
                        { "property": "receivedAt", "isAscending": false },
                    ],
                    "limit": page,
                    "calculateTotal": total.is_none(),
                }),
                ids.last().map(String::as_str),
                ids.len(),
            )?;
            if total.is_none() {
                total = v["total"].as_u64().and_then(|t| usize::try_from(t).ok());
            }
            let got: Vec<String> = v["ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                // RFC 8620 §1.2: at most 255 octets, none of them controls.
                .filter(|i| !i.is_empty() && i.len() <= 255 && !i.contains(char::is_control))
                .map(str::to_owned)
                .collect();
            let n = got.len();
            let before = ids.len();
            for id in got {
                if ids.len() == most {
                    return Ok((ids, false));
                }
                if seen.insert(id.clone()) {
                    ids.push(id);
                }
            }
            // A server giving the same page again would never end.
            if n > 0 && ids.len() == before {
                return Ok((ids, false));
            }
            let done = match total {
                Some(t) => ids.len() >= t,
                None => n < page,
            };
            if n == 0 || done {
                return Ok((ids, true));
            }
        }
    }
    /// Just the ids of the messages matching `filter`, from `position`.
    pub fn query_ids(&self, filter: &Value, position: usize, limit: usize) -> Result<Vec<String>> {
        self.query_ids_after(filter, None, position, limit)
    }
    /// As `query_ids`, from just past the message `after` where given
    /// (see `paged`).
    pub fn query_ids_after(
        &self,
        filter: &Value,
        after: Option<&str>,
        position: usize,
        limit: usize,
    ) -> Result<Vec<String>> {
        let v = self.query_page(
            "Email/query",
            json!({
                "accountId": self.account_id,
                "filter": filter,
                "sort": [{ "property": "receivedAt", "isAscending": false }],
                "limit": limit.max(1),
            }),
            after,
            position,
        )?;
        Ok(v["ids"]
            .as_array()
            .map(|ids| {
                ids.iter()
                    .filter_map(|i| i.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default())
    }
    /// One page of any /query (`method`, with `args`), from just past the
    /// id `after` where given, else at `position` (see `paged`): the
    /// response's arguments.
    pub fn query_page(
        &self,
        method: &str,
        args: Value,
        after: Option<&str>,
        position: usize,
    ) -> Result<Value> {
        self.paged(after, position, |start| {
            let mut args = args.clone();
            if let Some(fields) = args.as_object_mut() {
                fields.extend(start);
            }
            self.one(method, args)
        })
    }
    /// Runs a /query with where its page starts (RFC 8620 §5.5): just past
    /// `after`, the id the page before ended with (`anchor`, and
    /// `anchorOffset` 1), so messages arriving or going meanwhile don't
    /// shift the next page (repeating or skipping some, as a `position`
    /// would); without one, or where the results no longer hold it
    /// (`anchorNotFound`), at `position`.
    fn paged<T>(
        &self,
        after: Option<&str>,
        position: usize,
        run: impl Fn(Map<String, Value>) -> Result<T>,
    ) -> Result<T> {
        use std::sync::atomic::Ordering;
        if let Some(anchor) = after.filter(|_| !self.anchors_refused.load(Ordering::Relaxed)) {
            let mut start = Map::new();
            start.insert("anchor".into(), json!(anchor));
            start.insert("anchorOffset".into(), json!(1));
            match run(start) {
                Err(e) if anchor_lost(&e) => {}
                // A server without anchors (JMAP Essential §3.2.2 refuses
                // them as invalidArguments): positions from now on.
                Err(e)
                    if e.downcast_ref::<MethodError>()
                        .is_some_and(|m| m.is("invalidArguments")) =>
                {
                    self.anchors_refused.store(true, Ordering::Relaxed);
                }
                other => return other,
            }
        }
        let mut start = Map::new();
        start.insert("position".into(), json!(position));
        run(start)
    }
    /// The listing properties of messages by id; those gone are left out.
    pub fn emails(&self, ids: &[String]) -> Result<Vec<Email>> {
        let mut out = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(self.max_get) {
            let v = self.one(
                "Email/get",
                json!({ "accountId": self.account_id, "ids": chunk, "properties": self.list_properties() }),
            )?;
            let list: Vec<Email> = serde_json::from_value(v["list"].clone())
                .with_context(|| t!("sync-jmap-the-jmap-servers-messages-arent-in"))?;
            out.extend(list);
        }
        Ok(out)
    }
    /// The Message-IDs of every message in `mailbox` (an id), at most
    /// `MAX_LISTED_IDS` of them: for telling which messages a mailbox
    /// already has before adding more.
    pub fn message_ids_in(&self, mailbox: &str) -> Result<Vec<String>> {
        let page = self.max_get.clamp(1, 1_000);
        let filter = json!({ "inMailbox": mailbox });
        let mut out = Vec::new();
        let mut position = 0;
        let mut last: Option<String> = None;
        while position < MAX_LISTED_IDS {
            let ids = self.query_ids_after(&filter, last.as_deref(), position, page)?;
            if ids.is_empty() {
                break;
            }
            position += ids.len();
            last = ids.last().cloned();
            let v = self.one(
                "Email/get",
                json!({ "accountId": self.account_id, "ids": ids, "properties": ["messageId"] }),
            )?;
            for email in v["list"].as_array().into_iter().flatten() {
                let first = email["messageId"].as_array().and_then(|l| l.first());
                if let Some(id) = first.and_then(Value::as_str).filter(|i| i.len() <= 998) {
                    out.push(id.to_owned());
                }
            }
            if ids.len() < page {
                break;
            }
        }
        Ok(out)
    }
    /// The account's current Email state.
    pub fn state(&self) -> Result<String> {
        let v = self.one(
            "Email/get",
            json!({ "accountId": self.account_id, "ids": [], "properties": ["id"] }),
        )?;
        Ok(v["state"].as_str().unwrap_or_default().to_owned())
    }
    /// What changed since `since`, or `None` when the server can no longer
    /// say (the state is too old): then everything is read again.
    pub fn changes(&self, since: &str) -> Result<Option<Changes>> {
        let v = match self.one(
            "Email/changes",
            json!({ "accountId": self.account_id, "sinceState": since, "maxChanges": 500 }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let ids = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|i| i.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        Ok(Some(Changes {
            created: ids("created"),
            updated: ids("updated"),
            destroyed: ids("destroyed"),
            new_state: v["newState"].as_str().unwrap_or_default().to_owned(),
            has_more: v["hasMoreChanges"].as_bool().unwrap_or(false),
        }))
    }
    /// Changes messages: each id with its patch (`keywords/$seen`: true…).
    pub fn update(&self, patches: Map<String, Value>) -> Result<()> {
        self.update_if(patches, None, &HashMap::new())
    }
    /// `update`, sent only while the account's Email state is `seen` (the
    /// state the messages were read in; RFC 8620 §5.3 `ifInState`), or,
    /// without one, the state now once the messages a patch moves were
    /// checked to be still where `expected` says (`precheck_emails`). Where
    /// it moved on, a message changed since that a patch replaces the
    /// mailboxes of is a `StateConflict` unless it's still in the mailbox
    /// `expected` names for it; the rest goes again from the newer state.
    pub fn update_if(
        &self,
        patches: Map<String, Value>,
        seen: Option<&str>,
        expected: &HashMap<String, String>,
    ) -> Result<()> {
        // RFC 8621 §2: a mailbox without `mayAddItems` takes no messages;
        // said here rather than as the server's "forbidden".
        {
            let boxes = self.mailboxes.lock().unwrap();
            for patch in patches.values() {
                let targets = patch
                    .as_object()
                    .into_iter()
                    .flatten()
                    .flat_map(|(path, v)| {
                        let one = path
                            .strip_prefix("mailboxIds/")
                            .filter(|_| v == &Value::Bool(true))
                            .map(str::to_owned);
                        let all: Vec<String> = if path == "mailboxIds" {
                            v.as_object()
                                .into_iter()
                                .flatten()
                                .map(|(k, _)| k.clone())
                                .collect()
                        } else {
                            Vec::new()
                        };
                        one.into_iter().chain(all)
                    });
                for id in targets {
                    if let Some(m) = boxes.iter().find(|m| m.id == id) {
                        ensure!(
                            m.may_add_items(),
                            t!("sync-jmap-you-may-not-put-messages-in", name = m.name)
                        );
                    }
                }
                if let Some(all) = patch["mailboxIds"].as_object() {
                    self.check_mailbox_count(all.len())?;
                }
            }
        }
        let mut patches = patches;
        let mut state = seen.map(str::to_owned);
        // Never synced where they were seen: checked against the state now,
        // all at once, before the first piece changes it.
        let replaces = patches.values().any(|p| {
            p.as_object()
                .is_some_and(|p| p.keys().any(|k| !k.contains('/')))
        });
        if state.is_none() && !expected.is_empty() && replaces {
            let mut args = json!({ "update": Value::Object(patches) });
            state = self.precheck_emails(&mut args, "update", expected)?;
            patches = match args["update"].take() {
                Value::Object(m) => m,
                _ => Map::new(),
            };
        }
        let all: Vec<(String, Value)> = patches.into_iter().collect();
        for chunk in all.chunks(self.max_set) {
            let update: Map<String, Value> = chunk.iter().cloned().collect();
            let v = self.set_in_state(
                "Email/set",
                json!({ "accountId": self.account_id, "update": update }),
                state.clone(),
                &mut |since, args| self.recheck_emails(since, args, "update", expected),
            )?;
            // The next piece from the state this one left.
            state = state.and(v["newState"].as_str().map(str::to_owned));
            // Every refusal counts, not the first alone; a message that's
            // gone has nothing left to change.
            let failed: Vec<String> = v["notUpdated"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, e)| e["type"] != "notFound")
                .map(|(id, e)| format!("{id}: {}", set_error(e)))
                .collect();
            if !failed.is_empty() {
                bail!(t!(
                    "sync-jmap-the-server-didnt-change",
                    count = failed.len(),
                    reasons = failed.join("; ")
                ));
            }
        }
        Ok(())
    }
    /// Deletes messages for good.
    pub fn destroy(&self, ids: &[String]) -> Result<()> {
        self.destroy_if(ids, None, &HashMap::new()).map(drop)
    }
    /// `destroy`, sent only while the account's Email state is `seen`
    /// (`ifInState`). Where it moved on, a message changed since that is
    /// no longer in the mailbox `expected` names for it (moved out of
    /// Trash elsewhere, say) is left alone; gone ones need nothing. Without
    /// `seen`, messages with an `expected` mailbox are checked against the
    /// state now first (`precheck_emails`). The Email state after the last
    /// deletion, where one was used.
    pub fn destroy_if(
        &self,
        ids: &[String],
        seen: Option<&str>,
        expected: &HashMap<String, String>,
    ) -> Result<Option<String>> {
        let mut state = seen.map(str::to_owned);
        let mut ids = ids.to_vec();
        // Never synced where they were seen: those moved since are left.
        if state.is_none() && !expected.is_empty() {
            let mut args = json!({ "destroy": ids });
            state = self.precheck_emails(&mut args, "destroy", expected)?;
            ids = args["destroy"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect();
        }
        for chunk in ids.chunks(self.max_set) {
            let v = self.set_in_state(
                "Email/set",
                json!({ "accountId": self.account_id, "destroy": chunk }),
                state.clone(),
                &mut |since, args| self.recheck_emails(since, args, "destroy", expected),
            )?;
            state = state.and(v["newState"].as_str().map(str::to_owned));
            let failed: Vec<String> = v["notDestroyed"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, e)| e["type"] != "notFound")
                .map(|(id, e)| format!("{id}: {}", set_error(e)))
                .collect();
            if !failed.is_empty() {
                bail!(t!(
                    "sync-jmap-the-server-didnt-delete",
                    count = failed.len(),
                    reasons = failed.join("; ")
                ));
            }
        }
        Ok(state)
    }
    /// The blob ids of messages' sources, by message id.
    pub fn blob_ids(&self, ids: &[String]) -> Result<HashMap<String, String>> {
        let mut out = HashMap::new();
        for chunk in ids.chunks(self.max_get) {
            let v = self.one(
                "Email/get",
                json!({ "accountId": self.account_id, "ids": chunk, "properties": ["id", "blobId"] }),
            )?;
            for e in v["list"].as_array().into_iter().flatten() {
                if let (Some(id), Some(blob)) = (e["id"].as_str(), e["blobId"].as_str()) {
                    out.insert(id.to_owned(), blob.to_owned());
                }
            }
        }
        Ok(out)
    }
    /// A message's source (its blob).
    pub fn source(&self, id: &str, limit: usize) -> Result<Vec<u8>> {
        let blob = self
            .blob_ids(&[id.to_owned()])?
            .remove(id)
            .with_context(|| t!("sync-jmap-message-no-longer-exists-on-the"))?;
        self.download(&blob, "message.eml", "message/rfc822", limit)
    }
    /// The header block of a message's source, without downloading the
    /// rest, where the server has the Blob extension (RFC 9404): what the
    /// sender check and details read from a message too large to keep.
    pub fn header_block(&self, id: &str) -> Result<Option<Vec<u8>>> {
        let blob = self
            .blob_ids(&[id.to_owned()])?
            .remove(id)
            .with_context(|| t!("sync-jmap-message-no-longer-exists-on-the"))?;
        // Headers rarely run past 64 KiB, even with long Received chains.
        let Some(start) = self.blob_range(&blob, 0, 64 * 1024)? else {
            return Ok(None);
        };
        let end = start
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|i| i + 4)
            .unwrap_or(start.len());
        Ok(Some(start[..end].to_vec()))
    }
    /// Downloads a blob, refusing one larger than `limit`.
    pub fn download(&self, blob: &str, name: &str, kind: &str, limit: usize) -> Result<Vec<u8>> {
        self.download_in(&self.account_id.clone(), blob, name, kind, limit)
    }
    /// As `download`, written to `out` as it arrives (see `download_into`).
    pub fn download_to(
        &self,
        blob: &str,
        name: &str,
        kind: &str,
        limit: usize,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        self.download_into(&self.account_id.clone(), blob, name, kind, limit, out)
    }
    /// As `download`, from another of the sign-in's accounts (contacts'
    /// or calendars', which may not be the mail account).
    pub fn download_in(
        &self,
        account: &str,
        blob: &str,
        name: &str,
        kind: &str,
        limit: usize,
    ) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.download_into(account, blob, name, kind, limit, &mut bytes)?;
        Ok(bytes)
    }
    /// As `download_in`, written to `out` as it arrives rather than held
    /// whole in memory (an attachment saved or opened, which may be
    /// large). Returns its size. What was written before a failure stays
    /// in `out`; the caller drops it.
    pub fn download_into(
        &self,
        account: &str,
        blob: &str,
        name: &str,
        kind: &str,
        limit: usize,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        if self.download_url.is_empty() {
            return self.download_by_blob_get(account, blob, limit, out);
        }
        let url = expand_template(
            &self.download_url,
            &[
                ("accountId", account),
                ("blobId", blob),
                ("name", name),
                ("type", kind),
            ],
        );
        let response = self.get_following(&url)?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("sync-jmap-the-jmap-server-no-longer-accepts")));
        }
        if status == reqwest::StatusCode::NOT_FOUND {
            bail!(t!("sync-jmap-message-no-longer-exists-on-the"));
        }
        if !status.is_success() {
            let body =
                crate::sync::public_net::bounded_text(response, ERROR_LIMIT).unwrap_or_default();
            return Err(problem(status, &body));
        }
        if response
            .content_length()
            .is_some_and(|n| n as usize > limit)
        {
            bail!(t!("sync-jmap-message-exceeds-the-download-limit"));
        }
        use std::io::Read;
        let mut response = response.take(limit as u64 + 1);
        let mut buffer = vec![0u8; 256 * 1024];
        let mut written: u64 = 0;
        loop {
            let n = response
                .read(&mut buffer)
                .map_err(|e| anyhow::Error::new(e).context(t!("sync-jmap-jmap-download-failed")))?;
            if n == 0 {
                break;
            }
            written += n as u64;
            ensure!(
                written <= limit as u64,
                t!("sync-jmap-message-exceeds-the-download-limit")
            );
            out.write_all(&buffer[..n])?;
        }
        Ok(written)
    }
    /// A download where the server has no download address (a JMAP
    /// Essential server): read with Blob/get (RFC 9404) in pieces of
    /// `BLOB_PIECE`, written to `out` as they come.
    fn download_by_blob_get(
        &self,
        account: &str,
        blob: &str,
        limit: usize,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        ensure!(
            self.has(BLOB),
            t!("sync-jmap-this-jmap-server-offers-no-downloads")
        );
        let mut written = 0usize;
        loop {
            let piece = self
                .blob_range_in(account, blob, written, BLOB_PIECE)?
                .with_context(|| t!("sync-jmap-message-no-longer-exists-on-the"))?;
            written += piece.len();
            ensure!(
                written <= limit,
                t!("sync-jmap-message-exceeds-the-download-limit")
            );
            out.write_all(&piece)?;
            if piece.len() < BLOB_PIECE {
                return Ok(written as u64);
            }
        }
    }
    /// GETs a download, following redirects (a CDN's, or a presigned
    /// address) over https, at most five. Credentials go only to the
    /// download address's own origin: a redirect elsewhere is followed
    /// without them, as such addresses carry their own authorization.
    fn get_following(&self, start: &str) -> Result<reqwest::blocking::Response> {
        let origin = url::Url::parse(start)
            .with_context(|| t!("sync-jmap-the-jmap-download-address-isnt-an"))?;
        let mut url = origin.clone();
        // For hops elsewhere (a CDN): only on the internet, the names
        // checked as they are looked up. The server's own may be anywhere
        // (one at home is on the local network).
        let mut elsewhere: Option<reqwest::blocking::Client> = None;
        for _ in 0..=5 {
            let request = if url.origin() == origin.origin() {
                self.signed(self.http.get(url.clone()))
            } else {
                ensure!(
                    !crate::sync::public_net::reaches_inside(&url),
                    t!("sync-jmap-the-jmap-server-redirected-the-download-2")
                );
                let client = match &elsewhere {
                    Some(client) => client,
                    None => elsewhere.insert(
                        crate::sync::trust::http_client_public(self.tls.clone())
                            .connect_timeout(Duration::from_secs(12))
                            .redirect(reqwest::redirect::Policy::none())
                            .user_agent(crate::sync::USER_AGENT)
                            .https_only(!cfg!(test))
                            .dns_resolver(std::sync::Arc::new(crate::sync::public_net::PublicOnly))
                            .build()?,
                    ),
                };
                client.get(url.clone())
            };
            let request = request.timeout(DOWNLOAD_TIMEOUT);
            let response = request.send().map_err(|e| transport(e, "download"))?;
            if !response.status().is_redirection() {
                return Ok(response);
            }
            let next = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|l| l.to_str().ok())
                .with_context(|| t!("sync-jmap-the-jmap-server-redirected-the-download"))?;
            let next = url.join(next)?;
            ensure!(
                next.scheme() == "https" || (cfg!(test) && url.scheme() == next.scheme()),
                t!("sync-jmap-the-jmap-server-redirected-the-download-2")
            );
            url = next;
        }
        bail!(t!("sync-jmap-the-jmap-server-redirected-the-download-3"))
    }
    /// Uploads a blob, returning its id.
    pub fn upload(&self, bytes: &[u8], kind: &str) -> Result<String> {
        self.upload_in(&self.account_id, bytes, kind)
    }
    /// Uploads a blob into `account` (a contacts or calendars account, a
    /// shared one), returning its id.
    pub fn upload_in(&self, account: &str, bytes: &[u8], kind: &str) -> Result<String> {
        ensure!(
            bytes.len() <= self.max_upload,
            t!("sync-jmap-the-message-is-larger-than-the")
        );
        // A server without an upload address (JMAP Essential) may still
        // take data with Blob/upload (RFC 9404).
        if self.upload_url.is_empty() && self.has(BLOB) {
            return self.blob_upload_in(account, bytes, kind);
        }
        ensure!(
            !self.upload_url.is_empty(),
            t!("sync-jmap-this-jmap-server-takes-no-uploads")
        );
        self.post_upload(account, reqwest::blocking::Body::from(bytes.to_vec()), kind)
    }
    /// As `upload_in`, `len` bytes read from `reader` as they are sent
    /// rather than held whole (a file kept on the server).
    pub fn upload_reader_in(
        &self,
        account: &str,
        reader: Box<dyn std::io::Read + Send>,
        len: u64,
        kind: &str,
    ) -> Result<String> {
        ensure!(
            len <= self.max_upload as u64,
            t!("sync-jmap-the-message-is-larger-than-the")
        );
        if self.upload_url.is_empty() && self.has(BLOB) {
            use std::io::Read as _;
            let most = self.blob_max_set.unwrap_or(usize::MAX) as u64;
            ensure!(len <= most, t!("sync-jmap-the-message-is-larger-than-the"));
            let mut bytes = Vec::with_capacity(len as usize);
            reader.take(len).read_to_end(&mut bytes)?;
            return self.blob_upload_in(account, &bytes, kind);
        }
        ensure!(
            !self.upload_url.is_empty(),
            t!("sync-jmap-this-jmap-server-takes-no-uploads")
        );
        use std::io::Read as _;
        self.post_upload(
            account,
            reqwest::blocking::Body::sized(reader.take(len), len),
            kind,
        )
    }
    /// An upload POSTed to the session's upload address for `account`:
    /// the blob's id.
    fn post_upload(
        &self,
        account: &str,
        body: reqwest::blocking::Body,
        kind: &str,
    ) -> Result<String> {
        let url = expand_template(&self.upload_url, &[("accountId", account)]);
        let _turn = self.uploads.take();
        let response = self
            .signed(self.http.post(&url))
            .timeout(DOWNLOAD_TIMEOUT)
            .header("Content-Type", kind)
            .body(body)
            .send()
            .map_err(|e| transport(e, "upload"))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("sync-jmap-the-jmap-server-no-longer-accepts")));
        }
        let text = crate::sync::public_net::bounded_text(response, SESSION_LIMIT)
            .with_context(|| t!("sync-jmap-couldnt-read-the-jmap-servers-answer"))?;
        if !status.is_success() {
            return Err(problem(status, &text));
        }
        let v: Value = serde_json::from_str(&text)
            .with_context(|| t!("sync-jmap-the-jmap-uploads-reply-isnt-json"))?;
        Ok(v["blobId"]
            .as_str()
            .with_context(|| t!("sync-jmap-the-jmap-server-didnt-say-where"))?
            .to_owned())
    }
    /// Adds a message to mailboxes from its source, with keywords
    /// (`$seen`, `$draft`). Returns its id.
    /// Adds a message already uploaded (a blob) to `mailboxes`.
    pub fn import_blob(&self, blob: &str, mailboxes: &[&str], keywords: &[&str]) -> Result<String> {
        self.check_mailbox_count(mailboxes.len())?;
        let v = self.one(
            "Email/import",
            json!({ "accountId": self.account_id, "emails": { "m": import_args(blob, mailboxes, keywords) } }),
        )?;
        imported(&v, "m")
    }
    pub fn import(&self, raw: &[u8], mailboxes: &[&str], keywords: &[&str]) -> Result<String> {
        self.import_received(raw, mailboxes, keywords, None)
    }
    /// Adds a message Picacho wrote to `mailboxes`, with `keywords`: made
    /// from its parts (RFC 8621 §4.6, Email/set `create`; see
    /// `structured.rs`) where it can be exactly, else uploaded whole and
    /// imported. Returns its id.
    pub fn create_email(
        &self,
        raw: &[u8],
        mailboxes: &[&str],
        keywords: &[&str],
    ) -> Result<String> {
        self.check_mailbox_count(mailboxes.len())?;
        if let Some(email) = self.made_of_parts(raw, mailboxes, keywords)? {
            let v = self.one(
                "Email/set",
                json!({ "accountId": self.account_id, "create": { "m": email } }),
            )?;
            match v["notCreated"].get("m") {
                Some(e) if structured::retry_whole(e) => {}
                _ => return imported(&v, "m"),
            }
        }
        self.import(raw, mailboxes, keywords)
    }
    /// `raw` as an Email/set `create` object in `mailboxes` with
    /// `keywords`, its attachments uploaded; `None` where it goes up whole.
    fn made_of_parts(
        &self,
        raw: &[u8],
        mailboxes: &[&str],
        keywords: &[&str],
    ) -> Result<Option<Map<String, Value>>> {
        let Some(planned) = structured::plan(raw) else {
            return Ok(None);
        };
        let mut email = planned.into_email(&mut |bytes, kind| self.upload_inline(bytes, kind))?;
        let args = import_args("", mailboxes, keywords);
        email.insert("mailboxIds".into(), args["mailboxIds"].clone());
        email.insert("keywords".into(), args["keywords"].clone());
        Ok(Some(email))
    }
    /// `import`, dated as having arrived at `received` (an RFC 3339 UTC
    /// date, as `Email::received_at` gives it) rather than now: a message
    /// rewritten in place (attachments removed) keeps its place in lists.
    pub fn import_received(
        &self,
        raw: &[u8],
        mailboxes: &[&str],
        keywords: &[&str],
        received: Option<&str>,
    ) -> Result<String> {
        self.check_mailbox_count(mailboxes.len())?;
        let blob = self.upload(raw, "message/rfc822")?;
        let mut args = import_args(&blob, mailboxes, keywords);
        // RFC 8621 §4.8: a UTCDate; anything else is left to the server.
        if let Some(at) = received
            .filter(|at| at.ends_with('Z') && chrono::DateTime::parse_from_rfc3339(at).is_ok())
        {
            args["receivedAt"] = Value::String(at.to_owned());
        }
        let v = self.one(
            "Email/import",
            json!({
                "accountId": self.account_id,
                "emails": { "m": args },
            }),
        )?;
        imported(&v, "m")
    }
    /// RFC 8621 §1.3.1: a message may be in at most `maxMailboxesPerEmail`.
    fn check_mailbox_count(&self, n: usize) -> Result<()> {
        if let Some(most) = self.mail_limits.max_mailboxes_per_email {
            ensure!(
                n <= most,
                t!("sync-jmap-this-server-keeps-a-message-in", most = most)
            );
        }
        Ok(())
    }
    /// RFC 8621 §1.3.1: a message's attachments together may be at most
    /// `maxSizeAttachmentsPerEmail` (their decoded size); said before the
    /// upload rather than as the server's refusal.
    fn check_attachments(&self, raw: &[u8]) -> Result<()> {
        let most = self.mail_limits.max_size_attachments_per_email;
        if most == usize::MAX || raw.len() <= most {
            return Ok(());
        }
        let Ok(parsed) = mailparse::parse_mail(raw) else {
            return Ok(());
        };
        let mut total = 0usize;
        let mut stack = vec![&parsed];
        while let Some(part) = stack.pop() {
            stack.extend(part.subparts.iter());
            if part.subparts.is_empty()
                && part.get_content_disposition().disposition
                    == mailparse::DispositionType::Attachment
            {
                total += part.get_body_raw().map(|b| b.len()).unwrap_or(0);
            }
        }
        ensure!(
            total <= most,
            t!(
                "sync-jmap-the-attachments-are-larger-than-this",
                megabytes = most / 1_000_000
            )
        );
        Ok(())
    }
    /// The bodies of a message too large to download whole: its text and
    /// HTML parts' values, and its attachments' blobs.
    pub fn parts(&self, id: &str) -> Result<Parts> {
        let v = self.one(
            "Email/get",
            json!({
                "accountId": self.account_id,
                "ids": [id],
                "properties": ["id", "textBody", "htmlBody", "attachments", "bodyValues"],
                "fetchTextBodyValues": true,
                "fetchHTMLBodyValues": true,
                "maxBodyValueBytes": 4 * 1024 * 1024,
            }),
        )?;
        let e = v["list"]
            .get(0)
            .with_context(|| t!("sync-jmap-message-no-longer-exists-on-the"))?;
        let values = &e["bodyValues"];
        let joined = |key: &str, kind: &str| -> String {
            e[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| {
                    p["type"]
                        .as_str()
                        .is_some_and(|t| t.eq_ignore_ascii_case(kind))
                })
                .filter_map(|p| p["partId"].as_str())
                .filter_map(|part| values[part]["value"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        };
        Ok(Parts {
            text: joined("textBody", "text/plain"),
            html: joined("htmlBody", "text/html"),
            attachments: e["attachments"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    Some((
                        p["blobId"].as_str()?.to_owned(),
                        p["name"].as_str().unwrap_or("attachment").to_owned(),
                        usize_of(&p["size"], 0),
                        p["type"]
                            .as_str()
                            .unwrap_or("application/octet-stream")
                            .to_owned(),
                    ))
                })
                .collect(),
        })
    }

    // Sending.

    pub fn identities(&self) -> Result<Vec<Identity>> {
        Ok(self.identities_with_state()?.0)
    }
    /// The identities and the Identity state they were read in.
    pub fn identities_with_state(&self) -> Result<(Vec<Identity>, String)> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let v = self.one(
            "Identity/get",
            json!({ "accountId": self.account_id, "ids": null }),
        )?;
        let list = serde_json::from_value(v["list"].clone())
            .with_context(|| t!("sync-jmap-the-jmap-servers-identities-arent-in"))?;
        Ok((list, v["state"].as_str().unwrap_or_default().to_owned()))
    }
    /// `known` brought up to date with what changed since `since`
    /// (Identity/changes, RFC 8620 §5.2, then Identity/get of those), and
    /// the new state; `None` where the server can't say.
    pub fn identity_changes(
        &self,
        since: &str,
        known: &[Identity],
    ) -> Result<Option<(Vec<Identity>, String)>> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let v = match self.one(
            "Identity/changes",
            json!({ "accountId": self.account_id, "sinceState": since }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        if v["hasMoreChanges"].as_bool().unwrap_or(false) {
            return Ok(None);
        }
        let ids = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        };
        let changed: Vec<String> = ids("created").into_iter().chain(ids("updated")).collect();
        let destroyed = ids("destroyed");
        let mut list: Vec<Identity> = known
            .iter()
            .filter(|i| !destroyed.contains(&i.id) && !changed.contains(&i.id))
            .cloned()
            .collect();
        if !changed.is_empty() {
            let got = self.one(
                "Identity/get",
                json!({ "accountId": self.account_id, "ids": changed }),
            )?;
            let fresh: Vec<Identity> = serde_json::from_value(got["list"].clone())
                .with_context(|| t!("sync-jmap-the-jmap-servers-identities-arent-in"))?;
            list.extend(fresh);
        }
        Ok(Some((
            list,
            v["newState"].as_str().unwrap_or_default().to_owned(),
        )))
    }
    /// Sends a finished message: it is added to `drafts` (or `sent`, where
    /// there's no Drafts) and submitted, and once the server accepts it,
    /// moved to `sent`. The server delivers it to `to` from `from`.
    #[allow(clippy::too_many_arguments)]
    pub fn send(
        &self,
        identity: &str,
        from: &str,
        to: &[String],
        raw: &[u8],
        drafts: Option<&str>,
        sent: Option<&str>,
        options: &SendOptions,
    ) -> Result<Submitted> {
        self.send_as(identity, from, to, raw, drafts, sent, options, false)
    }
    /// `send`, the message made from its parts unless `whole`.
    #[allow(clippy::too_many_arguments)]
    fn send_as(
        &self,
        identity: &str,
        from: &str,
        to: &[String],
        raw: &[u8],
        drafts: Option<&str>,
        sent: Option<&str>,
        options: &SendOptions,
        whole: bool,
    ) -> Result<Submitted> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let (mail_from, rcpt_to, tracking) = self.envelope(from, to, raw, options)?;
        let receipts = options.receipts.is_some() && self.submits_with("DSN");
        self.check_attachments(raw)?;
        let first: Vec<&str> = drafts.or(sent).into_iter().collect();
        ensure!(
            !first.is_empty(),
            t!("sync-jmap-the-account-has-neither-a-drafts")
        );
        let keywords = ["$seen", "$draft"];
        // Made from its parts where it can be (RFC 8621 §4.6), else
        // uploaded whole and imported.
        let parts = if whole || !options.from_parts {
            None
        } else {
            self.made_of_parts(raw, &first, &keywords)?
        };
        let by_parts = parts.is_some();
        let adding = match parts {
            Some(email) => (
                "Email/set",
                json!({ "accountId": self.account_id, "create": { "m": email } }),
            ),
            None => {
                let blob = self.upload(raw, "message/rfc822")?;
                (
                    "Email/import",
                    json!({
                        "accountId": self.account_id,
                        "emails": { "m": import_args(&blob, &first, &keywords) },
                    }),
                )
            }
        };
        let mut after = Map::new();
        after.insert("keywords/$draft".into(), Value::Null);
        if let (Some(d), Some(s)) = (drafts, sent) {
            after.insert(format!("mailboxIds/{d}"), Value::Null);
            after.insert(format!("mailboxIds/{s}"), Value::Bool(true));
        }
        let responses = self.call(&[
            adding,
            (
                "EmailSubmission/set",
                json!({
                    "accountId": self.account_id,
                    "create": { "s": {
                        "identityId": identity,
                        "emailId": "#m",
                        "envelope": { "mailFrom": mail_from, "rcptTo": rcpt_to },
                    } },
                    // RFC 8621 §7.5: once sent, the copy is filed in Sent,
                    // or (`keep_no_copy`) removed.
                    "onSuccessUpdateEmail": if options.keep_no_copy { Value::Null } else { json!({ "#s": after }) },
                    "onSuccessDestroyEmail": if options.keep_no_copy { json!(["#s"]) } else { Value::Null },
                }),
            ),
        ])?;
        let [import, submission] = <[Answer; 2]>::try_from(responses)
            .map_err(|_| anyhow::anyhow!(t!("sync-jmap-the-jmap-server-didnt-answer-the-2")))?;
        // Its parts taken amiss: nothing was made, so nothing was sent
        // (the submission named what wasn't made); it goes up whole.
        if by_parts
            && import.value()?["notCreated"]
                .get("m")
                .is_some_and(structured::retry_whole)
        {
            return self.send_as(identity, from, to, raw, drafts, sent, options, true);
        }
        let id = imported(import.value()?, "m")?;
        // The submission refused as a whole (RFC 8620 §3.6.2): the copy
        // the import added goes again, as for a refused creation.
        let submission = match submission.into_value() {
            Ok(v) => v,
            Err(e) => {
                let _ = self.destroy(&[id]);
                return Err(e.context(t!("sync-jmap-the-server-didnt-send-the-message")));
            }
        };
        if let Some(e) = submission["notCreated"].get("s") {
            // Not sent: the copy added for sending goes again.
            let _ = self.destroy(&[id]);
            bail!(t!(
                "sync-jmap-the-server-didnt-send-the-message-2",
                error = set_error(e)
            ));
        }
        let created = submission["created"]
            .get("s")
            .with_context(|| t!("sync-jmap-the-server-didnt-say-whether-it"))?;
        Ok(Submitted {
            receipts,
            id: created["id"].as_str().unwrap_or_default().to_owned(),
            tracking,
        })
    }
    /// A submission's envelope (RFC 8621 §7: `mailFrom` and `rcptTo`, each
    /// with SMTP parameters, their values xtext-decoded), from what the
    /// server's `submissionExtensions` offer, as SMTP's MAIL FROM and RCPT
    /// TO would carry them; and the tracking (MTRK) it was sent with.
    fn envelope(
        &self,
        from: &str,
        to: &[String],
        raw: &[u8],
        options: &SendOptions,
    ) -> Result<(Value, Vec<Value>, Option<Tracking>)> {
        use crate::sync::smtp;
        let mut from_params = Map::new();
        if options.require_tls {
            ensure!(
                self.submits_with("REQUIRETLS"),
                t!("sync-jmap-this-jmap-server-cant-promise-this")
            );
            from_params.insert("REQUIRETLS".into(), Value::Null);
        }
        let receipts = options
            .receipts
            .as_ref()
            .filter(|_| self.submits_with("DSN"));
        // RFC 3885: with delivery reports, tracked where the server keeps
        // tracking data; its ENVID is then unique (§3.2).
        let tracking = receipts
            .filter(|_| options.track && self.submits_with("MTRK"))
            .map(|draft| smtp::tracking_secret(draft, from));
        if let Some(draft) = receipts {
            let envid = tracking
                .as_ref()
                .map_or(draft.as_str(), |(e, _)| e.as_str());
            from_params.insert(
                "RET".into(),
                json!(options.ret.as_deref().unwrap_or("HDRS")),
            );
            from_params.insert("ENVID".into(), json!(envid));
        }
        if let Some((_, secret)) = &tracking {
            from_params.insert("MTRK".into(), json!(smtp::tracking_certifier(secret)));
        }
        // RFC 4405 §4.1: the message's purported responsible address.
        if self.submits_with("SUBMITTER")
            && let Some(pra) = smtp::responsible_address(raw)
        {
            from_params.insert("SUBMITTER".into(), json!(pra));
        }
        // RFC 4141 §4.2: parts that say which conversions they permit.
        if self.submits_with("CONPERM") && smtp::converts(raw) {
            from_params.insert("CONPERM".into(), Value::Null);
        }
        if let Some(at) = options.hold_until {
            let now = chrono::Utc::now().timestamp();
            let ahead = (at - now).max(1) as u64;
            let longest = self.max_delayed_send();
            ensure!(
                longest >= ahead,
                t!("sync-jmap-this-jmap-server-cant-hold-a")
            );
            let when = chrono::DateTime::from_timestamp(at, 0)
                .with_context(|| t!("sync-jmap-the-time-to-send-is-out"))?;
            // RFC 4865 §4: HOLDFOR where a clock a few minutes off could
            // matter (due soon, or near the server's longest hold), as SMTP
            // does; HOLDUNTIL names the moment otherwise.
            let margin = smtp::HOLD_CLOCK_MARGIN as u64;
            if ahead <= margin || ahead.saturating_add(margin) > longest {
                from_params.insert("HOLDFOR".into(), json!(ahead.to_string()));
            } else {
                from_params.insert(
                    "HOLDUNTIL".into(),
                    json!(when.format("%Y-%m-%dT%H:%M:%SZ").to_string()),
                );
            }
        }
        // RFC 6710: only where it isn't the default, in the server's
        // profile's range (MIXER's -4 and 4; STANAG 4406's and NSEP's from 0).
        if let Some(level) = options.priority.filter(|p| *p != 0)
            && self.submits_with("MT-PRIORITY")
        {
            let profile = self.submission_extensions["MT-PRIORITY"]
                .first()
                .map(|p| p.to_ascii_uppercase())
                .unwrap_or_default();
            let level = match (profile.as_str(), level) {
                ("STANAG4406", p) if p < 0 => 0,
                ("STANAG4406", _) => 5,
                ("NSEP", p) if p < 0 => 0,
                ("NSEP", _) => 3,
                (_, p) => p.clamp(-9, 9),
            };
            from_params.insert("MT-PRIORITY".into(), json!(level.to_string()));
        }
        // RFC 2852 §4 through RFC 8621 §7's envelope parameters: the
        // server's least by-time is its DELIVERBY argument. Not with a
        // hold, whose wait would count against the limit.
        if let Some(by) = options.deliver_by
            && options.hold_until.is_none()
            && self.submits_with("DELIVERBY")
        {
            let minimum = self.submission_extensions["DELIVERBY"]
                .first()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            from_params.insert("BY".into(), json!(by.parameter(minimum)));
        }
        let mail_from = if from_params.is_empty() {
            json!({ "email": from })
        } else {
            json!({ "email": from, "parameters": from_params })
        };
        let rrvs = self.submits_with("RRVS");
        let rcpt_to = to
            .iter()
            .map(|t| {
                let mut params = Map::new();
                if receipts.is_some() {
                    params.insert(
                        "NOTIFY".into(),
                        json!(options.notify.as_deref().unwrap_or("SUCCESS,FAILURE,DELAY")),
                    );
                    // RFC 3461 §4.2 (RFC 6533 for UTF-8): the address as
                    // written, so a report names it.
                    let kind = if t.is_ascii() { "rfc822" } else { "utf-8" };
                    params.insert("ORCPT".into(), json!(format!("{kind};{t}")));
                }
                // RFC 7293 §3.1: refused if the mailbox changed owner since.
                if rrvs
                    && let Some((_, since)) = options
                        .valid_since
                        .iter()
                        .find(|(a, _)| a.eq_ignore_ascii_case(t))
                {
                    params.insert("RRVS".into(), json!(smtp::rrvs_time(*since)));
                }
                if params.is_empty() {
                    json!({ "email": t })
                } else {
                    json!({ "email": t, "parameters": params })
                }
            })
            .collect();
        let tracking = tracking.map(|(envid, secret)| Tracking {
            envid,
            secret,
            server: url::Url::parse(&self.api_url)
                .ok()
                .and_then(|u| u.host_str().map(str::to_owned))
                .unwrap_or_default(),
        });
        Ok((mail_from, rcpt_to, tracking))
    }
    /// One method call's response arguments, for callers outside this
    /// module (calendars and contacts: `jscal`).
    pub fn call_one(&self, name: &str, args: Value) -> Result<Value> {
        self.one(name, args)
    }
    /// The most ids one /get may name (`maxObjectsInGet`).
    pub fn max_get(&self) -> usize {
        self.max_get.max(1)
    }
    /// The most objects one /set may create, change or destroy
    /// (`maxObjectsInSet`).
    pub fn max_set(&self) -> usize {
        self.max_set.max(1)
    }
    /// Runs `work` on each item, as many at once as the server takes
    /// requests (RFC 8620 §2: `maxConcurrentRequests`), returning the
    /// results in the items' order.
    pub fn in_parallel<T: Sync, R: Send>(
        &self,
        items: &[T],
        work: impl Fn(&T) -> R + Sync,
    ) -> Vec<R> {
        bounded_parallel(items, self.max_concurrent_requests, work)
    }
    /// Fastmail's Masked Email account, where the sign-in may use it.
    pub fn masked_email_account(&self) -> Option<&str> {
        self.masked_email_account.as_deref()
    }
    /// The sign-in's calendar account, where the server has calendars.
    pub fn calendars_account(&self) -> Option<&str> {
        self.calendars_account
            .as_deref()
            .filter(|_| self.has(CALENDARS))
    }
    /// The sign-in's tasks account, where the server has task lists (JMAP
    /// for Task Lists).
    pub fn tasks_account(&self) -> Option<&str> {
        self.tasks_account.as_deref().filter(|_| self.has(TASKS))
    }
    /// Whether task lists may be made in the tasks account (where the
    /// server doesn't say: yes).
    pub fn may_create_task_list(&self) -> bool {
        self.may_create_task_list
    }
    /// The sign-in's principals account, where the server has a directory
    /// of people (JMAP Principals).
    pub fn principals_account(&self) -> Option<&str> {
        self.principals_account
            .as_deref()
            .filter(|_| self.has(PRINCIPALS))
    }
    /// The sign-in's own principal (`currentUserPrincipalId`), where the
    /// server has a directory and says which one it is.
    pub fn current_principal(&self) -> Option<&str> {
        self.current_principal
            .as_deref()
            .filter(|_| self.principals_account().is_some())
    }
    /// The sign-in's contacts account, where the server has contacts.
    pub fn contacts_account(&self) -> Option<&str> {
        self.contacts_account
            .as_deref()
            .filter(|_| self.has(CONTACTS))
    }
    /// The mail account this session reads.
    pub fn account(&self) -> &str {
        &self.account_id
    }
    /// The sign-in's own mail account (`primaryAccounts`).
    pub fn primary_mail_account(&self) -> &str {
        &self.primary_mail
    }
    /// What a listing asks of each message (`LIST_PROPERTIES`, and the
    /// server's S/MIME verdict where it gives one, RFC 9219).
    pub fn list_properties(&self) -> Vec<&'static str> {
        let mut out = LIST_PROPERTIES.to_vec();
        if self.smime_verify {
            out.extend_from_slice(SMIME_PROPERTIES);
        }
        out
    }
    /// The server's VAPID key (RFC 9749 §3), where it signs its pushes.
    pub fn vapid_key(&self) -> Option<&str> {
        self.vapid_key.as_deref()
    }
    /// Whether the server and account have the capability `uri`.
    pub fn has(&self, uri: &str) -> bool {
        self.capabilities.contains(uri)
    }
    /// Whether the server verifies S/MIME signatures (RFC 9219), and can
    /// filter by them.
    pub fn smime_verify(&self) -> bool {
        self.smime_verify
    }
    /// What became of a submission, and whether it can still be cancelled
    /// (`undoStatus`). `None` once the server no longer has it.
    pub fn submission_status(&self, id: &str) -> Result<Option<SubmissionStatus>> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let v = self.one(
            "EmailSubmission/get",
            json!({
                "accountId": self.account_id,
                "ids": [id],
                "properties": ["id", "undoStatus", "deliveryStatus"],
            }),
        )?;
        let Some(s) = v["list"].as_array().and_then(|l| l.first()) else {
            return Ok(None);
        };
        let mut delivery: Vec<(String, String, String)> = s["deliveryStatus"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(to, d)| {
                (
                    to.clone(),
                    d["delivered"].as_str().unwrap_or("unknown").to_owned(),
                    d["smtpReply"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        delivery.sort();
        let mut displayed: Vec<String> = s["deliveryStatus"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, d)| d["displayed"] == "yes")
            .map(|(to, _)| to.clone())
            .collect();
        displayed.sort();
        Ok(Some(SubmissionStatus {
            undo: s["undoStatus"].as_str().unwrap_or("final").to_owned(),
            delivery,
            displayed,
        }))
    }
    /// The submissions changed since `since` (ids), and the new state, for
    /// following what was sent; `None` where the server can't say.
    pub fn submission_changes(&self, since: &str) -> Result<Option<(Vec<String>, String)>> {
        let v = match self.one(
            "EmailSubmission/changes",
            json!({ "accountId": self.account_id, "sinceState": since, "maxChanges": 200 }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let ids = ["created", "updated"]
            .iter()
            .flat_map(|k| v[*k].as_array().into_iter().flatten())
            .filter_map(|i| i.as_str().map(str::to_owned))
            .collect();
        Ok(Some((
            ids,
            v["newState"].as_str().unwrap_or_default().to_owned(),
        )))
    }
    /// The submissions not yet final (held for later, or still being
    /// tried), newest first: EmailSubmission/query on `undoStatus`.
    pub fn pending_submissions(&self) -> Result<Vec<String>> {
        let v = self.one(
            "EmailSubmission/query",
            json!({
                "accountId": self.account_id,
                "filter": { "undoStatus": "pending" },
                "sort": [{ "property": "sendAt", "isAscending": false }],
                "limit": 100,
            }),
        )?;
        Ok(v["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str().map(str::to_owned))
            .collect())
    }
    /// Removes the server's record of submissions (EmailSubmission/set
    /// destroy, RFC 8621 §7.5): those `final` or `canceled`, whose
    /// record is no longer needed. Their messages stay.
    pub fn forget_submissions(&self, ids: &[String]) -> Result<()> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        for chunk in ids.chunks(self.max_set()) {
            let v = self.one(
                "EmailSubmission/set",
                json!({ "accountId": self.account_id, "destroy": chunk }),
            )?;
            let failed: Vec<String> = v["notDestroyed"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, e)| e["type"] != "notFound")
                .map(|(id, e)| format!("{id}: {}", set_error(e)))
                .collect();
            ensure!(
                failed.is_empty(),
                t!(
                    "sync-jmap-the-server-kept-its-record-of",
                    error = failed.join("; ")
                )
            );
        }
        Ok(())
    }
    /// Takes back a submission the server still holds (`undoStatus`
    /// `pending`: held for later with HOLDUNTIL, or in the server's own
    /// undo window), and moves its message back to `drafts` as a draft.
    /// False if it had already gone.
    pub fn cancel_submission(&self, id: &str, drafts: Option<&str>) -> Result<bool> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let v = self.one(
            "EmailSubmission/set",
            json!({
                "accountId": self.account_id,
                "update": { id: { "undoStatus": "canceled" } },
            }),
        )?;
        if let Some(e) = v["notUpdated"].get(id) {
            if e["type"] == "cannotUnsend" || e["type"] == "notFound" {
                return Ok(false);
            }
            bail!(t!(
                "sync-jmap-the-server-couldnt-take-the-message",
                error = set_error(e)
            ));
        }
        // Its message, back as a draft where it was moved to Sent.
        let got = self.one(
            "EmailSubmission/get",
            json!({ "accountId": self.account_id, "ids": [id], "properties": ["emailId"] }),
        )?;
        if let (Some(email), Some(drafts)) = (got["list"][0]["emailId"].as_str(), drafts) {
            let mut patch = Map::new();
            patch.insert("keywords/$draft".into(), Value::Bool(true));
            patch.insert("mailboxIds".into(), json!({ drafts: true }));
            let mut update = Map::new();
            update.insert(email.to_owned(), Value::Object(patch));
            let _ = self.update(update);
        }
        Ok(true)
    }
    /// Changes a sending identity: its name, Reply-To and signatures.
    /// Sent while the identities are as read in state `seen` where given
    /// (`ifInState`): one changed elsewhere since isn't overwritten.
    pub fn update_identity(
        &self,
        id: &str,
        change: &IdentityChange,
        seen: Option<&str>,
    ) -> Result<()> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let mut patch = Map::new();
        if let Some(name) = &change.name {
            patch.insert("name".into(), json!(name));
        }
        for (key, list) in [("replyTo", &change.reply_to), ("bcc", &change.bcc)] {
            let Some(list) = list else { continue };
            let list: Vec<Value> = list
                .iter()
                .map(|(name, email)| json!({ "name": name, "email": email }))
                .collect();
            patch.insert(
                key.into(),
                if list.is_empty() {
                    Value::Null
                } else {
                    Value::Array(list)
                },
            );
        }
        if let Some(text) = &change.text_signature {
            patch.insert("textSignature".into(), json!(text));
        }
        if let Some(html) = &change.html_signature {
            patch.insert("htmlSignature".into(), json!(html));
        }
        let v = self.set_in_state(
            "Identity/set",
            json!({ "accountId": self.account_id, "update": { id: patch } }),
            seen.map(str::to_owned),
            &mut |since, _| Ok(identity_recheck(since, id)),
        )?;
        if let Some(e) = v["notUpdated"].get(id) {
            bail!(t!(
                "sync-jmap-the-server-didnt-change-the-sending",
                error = set_error(e)
            ));
        }
        Ok(())
    }
    /// Adds a sending identity for `email` (which the server must allow
    /// this account to send as), returning its id.
    /// Sent while the identities are as read in `seen` where given
    /// (`ifInState`), or one for the address made meanwhile is a conflict.
    pub fn create_identity(&self, email: &str, name: &str, seen: Option<&str>) -> Result<String> {
        ensure!(
            self.submission,
            t!("sync-jmap-this-jmap-server-doesnt-send-mail")
        );
        let v = self.set_in_state(
            "Identity/set",
            json!({
                "accountId": self.account_id,
                "create": { "i": { "email": email, "name": name } },
            }),
            seen.map(str::to_owned),
            &mut |since, _| {
                let made: Vec<String> = since
                    .ids
                    .iter()
                    .flat_map(|(changed, _)| changed.iter().cloned())
                    .take(self.max_get())
                    .collect();
                if made.is_empty() && since.ids.is_some() {
                    return Ok(Recheck::Again);
                }
                let v = self.one(
                    "Identity/get",
                    json!({
                        "accountId": self.account_id,
                        "ids": if since.ids.is_some() { json!(made) } else { Value::Null },
                        "properties": ["id", "email"],
                    }),
                )?;
                let doubled = v["list"].as_array().into_iter().flatten().any(|i| {
                    i["email"]
                        .as_str()
                        .is_some_and(|e| e.eq_ignore_ascii_case(email))
                });
                Ok(if doubled {
                    Recheck::Conflict
                } else {
                    Recheck::Again
                })
            },
        )?;
        if let Some(e) = v["notCreated"].get("i") {
            if e["type"] == "forbiddenFrom" {
                bail!(t!(
                    "sync-jmap-the-server-doesnt-let-this-account",
                    email = email
                ));
            }
            bail!(t!(
                "sync-jmap-the-server-didnt-add-the-sending",
                error = set_error(e)
            ));
        }
        Ok(v["created"]["i"]["id"]
            .as_str()
            .with_context(|| t!("sync-jmap-the-server-didnt-say-which-sending"))?
            .to_owned())
    }
    /// Removes a sending identity, while the identities are as read in
    /// `seen` where given (`ifInState`): one changed elsewhere since stays.
    pub fn destroy_identity(&self, id: &str, seen: Option<&str>) -> Result<()> {
        let v = self.set_in_state(
            "Identity/set",
            json!({ "accountId": self.account_id, "destroy": [id] }),
            seen.map(str::to_owned),
            &mut |since, _| {
                let gone = since
                    .ids
                    .as_ref()
                    .is_some_and(|(_, gone)| gone.contains(id));
                Ok(if gone {
                    Recheck::Again
                } else {
                    identity_recheck(since, id)
                })
            },
        )?;
        if let Some(e) = v["notDestroyed"].get(id)
            && e["type"] != "notFound"
        {
            bail!(t!(
                "sync-jmap-the-server-didnt-remove-the-sending",
                error = set_error(e)
            ));
        }
        Ok(())
    }
    /// The messages of conversations, by thread id: each thread's message
    /// ids, oldest first (Thread/get).
    pub fn threads(&self, ids: &[String]) -> Result<HashMap<String, Vec<String>>> {
        let mut out = HashMap::new();
        for chunk in ids.chunks(self.max_get) {
            let v = self.one(
                "Thread/get",
                json!({ "accountId": self.account_id, "ids": chunk }),
            )?;
            for t in v["list"].as_array().into_iter().flatten() {
                let Some(id) = t["id"].as_str() else { continue };
                let emails = t["emailIds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|e| e.as_str().map(str::to_owned))
                    .collect();
                out.insert(id.to_owned(), emails);
            }
        }
        Ok(out)
    }
    /// Which conversations changed since `since` (Thread/changes): their
    /// ids, and the new state; `None` where the server can't say.
    pub fn thread_changes(&self, since: &str) -> Result<Option<ThreadChanges>> {
        let v = match self.one(
            "Thread/changes",
            json!({ "accountId": self.account_id, "sinceState": since, "maxChanges": 500 }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        if v["hasMoreChanges"].as_bool().unwrap_or(false) {
            return Ok(None);
        }
        let ids = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        };
        let mut changed = ids("created");
        changed.extend(ids("updated"));
        Ok(Some((
            changed,
            ids("destroyed"),
            v["newState"].as_str().unwrap_or_default().to_owned(),
        )))
    }
    /// What changed in a query's results since `since_query_state`
    /// (Email/queryChanges): ids removed, and ids added with where. `None`
    /// where the server can't say; the query is then read again.
    pub fn query_changes(
        &self,
        filter: &Value,
        since_query_state: &str,
        up_to: Option<&str>,
    ) -> Result<Option<QueryChanges>> {
        let mut args = json!({
            "accountId": self.account_id,
            "filter": filter,
            "sort": [{ "property": "receivedAt", "isAscending": false }],
            "sinceQueryState": since_query_state,
            "maxChanges": 500,
            "calculateTotal": true,
        });
        if let Some(id) = up_to {
            args["upToId"] = json!(id);
        }
        let v = match self.one("Email/queryChanges", args) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        Ok(Some(read_query_changes(&v)))
    }
    /// Copies messages from another account this sign-in reaches (shared
    /// with it) into this one, in `mailbox` (Email/copy, RFC 8621 §4.7).
    /// The originals stay. Returns the new ids, by original id.
    pub fn copy_from(
        &self,
        from_account: &str,
        ids: &[String],
        mailbox: &str,
        keywords: &[&str],
    ) -> Result<HashMap<String, String>> {
        let kw: Map<String, Value> = keywords
            .iter()
            .map(|k| ((*k).to_owned(), json!(true)))
            .collect();
        let mut copied = HashMap::new();
        let mut refused = None;
        // RFC 8620 §5.4: /copy creates as /set does, so at most
        // `maxObjectsInSet` at a time.
        for chunk in ids.chunks(self.max_set()) {
            let create: Map<String, Value> = chunk
                .iter()
                .map(|id| {
                    // Without keywords, a copy keeps the original's (RFC 8621
                    // §4.7: read, starred and labels stay as they were).
                    let mut o = json!({ "id": id, "mailboxIds": { mailbox: true } });
                    if !kw.is_empty() {
                        o["keywords"] = Value::Object(kw.clone());
                    }
                    (id.clone(), o)
                })
                .collect();
            let v = self.one(
                "Email/copy",
                json!({
                    "fromAccountId": from_account,
                    "accountId": self.account_id,
                    "create": create,
                }),
            )?;
            if refused.is_none()
                && let Some((id, e)) = v["notCreated"].as_object().and_then(|m| m.iter().next())
            {
                refused = Some(t!(
                    "sync-jmap-the-server-didnt-copy-message",
                    id = id,
                    error = set_error(e)
                ));
            }
            copied.extend(
                v["created"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(k, c)| Some((k.clone(), c["id"].as_str()?.to_owned()))),
            );
        }
        if let Some(refused) = refused {
            bail!(refused);
        }
        Ok(copied)
    }
    /// Reads a message kept as a blob (an attached `.eml`) without adding
    /// it to the mailbox (Email/parse, RFC 8621 §4.9): its headers, text
    /// and attachments as for any message.
    /// With `text_bytes`, the start of its text too: up to that many bytes
    /// of its text parts' values (Email/parse takes `fetchTextBodyValues`
    /// and `maxBodyValueBytes` as Email/get does); without, none.
    pub fn parse_blob_with_text(
        &self,
        blob: &str,
        text_bytes: usize,
    ) -> Result<Option<(Email, String)>> {
        let mut properties: Vec<&str> = self
            .list_properties()
            .into_iter()
            .filter(|p| {
                ![
                    "id",
                    "blobId",
                    "threadId",
                    "mailboxIds",
                    "keywords",
                    "receivedAt",
                    "size",
                ]
                .contains(p)
            })
            .collect();
        let mut args = json!({ "accountId": self.account_id, "blobIds": [blob] });
        if text_bytes > 0 {
            properties.extend(["textBody", "bodyValues"]);
            args["fetchTextBodyValues"] = json!(true);
            args["maxBodyValueBytes"] = json!(text_bytes);
        }
        args["properties"] = json!(properties);
        let v = self.one("Email/parse", args)?;
        let Some(parsed) = v["parsed"].get(blob) else {
            return Ok(None);
        };
        let text = parsed["textBody"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| {
                p["type"]
                    .as_str()
                    .is_none_or(|t| t.eq_ignore_ascii_case("text/plain"))
            })
            .filter_map(|p| p["partId"].as_str())
            .filter_map(|id| parsed["bodyValues"][id]["value"].as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let mut parsed = parsed.clone();
        // What Email/get always gives, which a parsed blob has not.
        for (k, d) in [
            ("id", json!(blob)),
            ("blobId", json!(blob)),
            ("threadId", json!("")),
            ("mailboxIds", json!({})),
            ("keywords", json!({})),
        ] {
            if parsed.get(k).is_none_or(Value::is_null) {
                parsed[k] = d;
            }
        }
        let email = serde_json::from_value(parsed)
            .with_context(|| t!("sync-jmap-the-jmap-servers-reading-of-the"))?;
        Ok(Some((email, text)))
    }
    /// Copies blobs from another account this sign-in reaches (Blob/copy,
    /// RFC 8620 §6.3), returning the new ids by old id.
    pub fn copy_blobs(
        &self,
        from_account: &str,
        blobs: &[String],
    ) -> Result<HashMap<String, String>> {
        let mut copied = HashMap::new();
        // RFC 8620 §6.3: Blob/copy is bounded as a /set is
        // (`maxObjectsInSet`).
        for chunk in blobs.chunks(self.max_set()) {
            let v = self.one(
                "Blob/copy",
                json!({ "fromAccountId": from_account, "accountId": self.account_id, "blobIds": chunk }),
            )?;
            copied.extend(
                v["copied"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(k, n)| Some((k.clone(), n.as_str()?.to_owned()))),
            );
        }
        Ok(copied)
    }
    /// Uploads small data in the API request itself, where the server has
    /// the Blob extension (Blob/upload, RFC 9404), rather than a separate
    /// upload; otherwise as `upload` does. Returns its blob id.
    pub fn upload_inline(&self, bytes: &[u8], kind: &str) -> Result<String> {
        // Small data inline, within what Blob/upload takes (RFC 9404 §4.1:
        // `maxSizeBlobSet`, counted as the bytes, not their base64).
        let most = self.blob_max_set.unwrap_or(usize::MAX).min(256 * 1024);
        if !self.has(BLOB) || bytes.len() > most {
            return self.upload(bytes, kind);
        }
        self.blob_upload_in(&self.account_id, bytes, kind)
    }
    /// Data made a blob of `account` with Blob/upload (RFC 9404 §4.1), sent
    /// in the request as base64; its id.
    fn blob_upload_in(&self, account: &str, bytes: &[u8], kind: &str) -> Result<String> {
        use base64::Engine as _;
        ensure!(
            bytes.len() <= self.blob_max_set.unwrap_or(usize::MAX),
            t!("sync-jmap-the-message-is-larger-than-the")
        );
        let v = self.one(
            "Blob/upload",
            json!({
                "accountId": account,
                "create": { "b": {
                    "data": [{ "data:asBase64": base64::engine::general_purpose::STANDARD.encode(bytes) }],
                    "type": kind,
                } },
            }),
        )?;
        if let Some(e) = v["notCreated"].get("b") {
            bail!(t!(
                "sync-jmap-the-server-didnt-take-the-data",
                error = set_error(e)
            ));
        }
        Ok(v["created"]["b"]["id"]
            .as_str()
            .with_context(|| t!("sync-jmap-the-server-didnt-say-where-it"))?
            .to_owned())
    }
    /// Part of a blob, where the server has the Blob extension (Blob/get
    /// with `offset` and `length`, RFC 9404): the start of a large message
    /// without downloading it all.
    pub fn blob_range(&self, blob: &str, offset: usize, length: usize) -> Result<Option<Vec<u8>>> {
        self.blob_range_in(&self.account_id.clone(), blob, offset, length)
    }
    /// `blob_range` in `account`.
    fn blob_range_in(
        &self,
        account: &str,
        blob: &str,
        offset: usize,
        length: usize,
    ) -> Result<Option<Vec<u8>>> {
        use base64::Engine as _;
        if !self.has(BLOB) {
            return Ok(None);
        }
        // RFC 9404 §4.2: a digest of the range read, where the server
        // offers SHA-256 (or SHA-1), to check what came.
        let digest = ["sha-256", "sha"]
            .into_iter()
            .find(|d| self.blob_digests.iter().any(|x| x == d));
        let mut properties = vec!["data:asBase64".to_owned()];
        properties.extend(digest.map(|d| format!("digest:{d}")));
        let v = self.one(
            "Blob/get",
            json!({
                "accountId": account,
                "ids": [blob],
                "properties": properties,
                "offset": offset,
                "length": length,
            }),
        )?;
        let got = &v["list"][0];
        let Some(data) = got["data:asBase64"].as_str() else {
            return Ok(None);
        };
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .with_context(|| t!("sync-jmap-the-servers-data-isnt-base64"))?;
        if let Some(d) = digest
            && let Some(said) = got[format!("digest:{d}")].as_str()
        {
            ensure!(
                blob_digest(d, &bytes) == said,
                t!("sync-jmap-the-servers-data-doesnt-match-its")
            );
        }
        Ok(Some(bytes))
    }
    /// Sends a read receipt for message `id` (MDN/send, RFC 9007), from
    /// `identity`; the server marks the message `$mdnsent`.
    pub fn send_receipt(&self, id: &str, identity: &str, receipt: &Receipt) -> Result<()> {
        ensure!(
            self.has(MDN),
            t!("sync-jmap-this-jmap-server-cant-send-read")
        );
        // RFC 9007 §2: the MDN object; the server fills in what's left out
        // (`reportingUA`, `finalRecipient`, `originalMessageId`).
        let mut mdn = json!({
            "forEmailId": id,
            "subject": receipt.subject,
            "textBody": receipt.text,
            "includeOriginalMessage": receipt.include_original,
            "disposition": {
                "actionMode": if receipt.automatic { "automatic-action" } else { "manual-action" },
                "sendingMode": if receipt.automatic { "mdn-sent-automatically" } else { "mdn-sent-manually" },
                "type": receipt.disposition,
            },
        });
        for (key, value) in [
            ("reportingUA", &receipt.reporting_ua),
            ("finalRecipient", &receipt.final_recipient),
            ("originalRecipient", &receipt.original_recipient),
        ] {
            if !value.is_empty() {
                mdn[key] = json!(value);
            }
        }
        if !receipt.extension.is_empty() {
            mdn["extensionFields"] = json!(receipt.extension);
        }
        let v = self.one(
            "MDN/send",
            json!({
                "accountId": self.account_id,
                "identityId": identity,
                "send": { "r": mdn },
                "onSuccessUpdateEmail": { "#r": { "keywords/$mdnsent": true } },
            }),
        )?;
        if let Some(e) = v["notSent"].get("r") {
            bail!(t!(
                "sync-jmap-the-server-didnt-send-the-read",
                error = set_error(e)
            ));
        }
        Ok(())
    }
    /// The automatic reply while away (RFC 8621 §8), where the account has
    /// it.
    pub fn vacation(&self) -> Result<Option<VacationResponse>> {
        if !self.vacation {
            return Ok(None);
        }
        let v = self.one(
            "VacationResponse/get",
            json!({ "accountId": self.account_id, "ids": ["singleton"] }),
        )?;
        let reply: Option<VacationResponse> = v["list"]
            .get(0)
            .map(|r| serde_json::from_value(r.clone()))
            .transpose()
            .with_context(|| t!("sync-jmap-the-jmap-servers-away-reply-isnt"))?;
        // What setting it again is conditional on.
        self.note_state("VacationResponse", v["state"].as_str().unwrap_or_default());
        *self
            .shown_vacation
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = reply.clone();
        Ok(reply)
    }
    /// Turns off the automatic reply while away, leaving what it says.
    pub fn turn_off_vacation(&self) -> Result<()> {
        if let Some(reply) = self.vacation()? {
            self.set_vacation(&VacationResponse {
                is_enabled: false,
                ..reply
            })?;
        }
        Ok(())
    }
    /// Sets the automatic reply while away, while it is as last read
    /// (`vacation`; `ifInState`): one changed elsewhere since isn't
    /// overwritten (`StateConflict`).
    pub fn set_vacation(&self, reply: &VacationResponse) -> Result<()> {
        ensure!(
            self.vacation,
            t!("sync-jmap-this-jmap-server-doesnt-offer-an")
        );
        let v = self.set_in_state(
            "VacationResponse/set",
            json!({
                "accountId": self.account_id,
                "update": { "singleton": {
                    "isEnabled": reply.is_enabled,
                    "fromDate": reply.from_date,
                    "toDate": reply.to_date,
                    "subject": reply.subject,
                    "textBody": reply.text_body,
                    // RFC 8621 §8.1: an HTML reply is sent where there is
                    // one, so it is the text's own (kept, or made from it).
                    "htmlBody": reply.html_body,
                } },
            }),
            self.known_state("VacationResponse"),
            // The state moved on: a conflict only where the reply itself
            // isn't as it was read (or as this would make it).
            &mut |_, _| {
                let shown = self
                    .shown_vacation
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                let v = self.one(
                    "VacationResponse/get",
                    json!({ "accountId": self.account_id, "ids": ["singleton"] }),
                )?;
                let now: Option<VacationResponse> = v["list"]
                    .get(0)
                    .and_then(|r| serde_json::from_value(r.clone()).ok());
                Ok(match (shown, now) {
                    (Some(shown), Some(now)) if now == shown || now == *reply => Recheck::Again,
                    _ => Recheck::Conflict,
                })
            },
        )?;
        if let Some(e) = v["notUpdated"].get("singleton") {
            bail!(t!(
                "sync-jmap-the-server-didnt-save-the-away",
                error = set_error(e)
            ));
        }
        if let Some(state) = v["newState"].as_str() {
            self.note_state("VacationResponse", state);
        }
        *self
            .shown_vacation
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(reply.clone());
        Ok(())
    }

    /// The parts of each message that matched a search (SearchSnippet/get,
    /// RFC 8621 §5), by message id: its subject and preview, each with the
    /// matches marked.
    pub fn search_snippets(
        &self,
        filter: &Value,
        ids: &[String],
    ) -> Result<HashMap<String, SearchSnippet>> {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut out = HashMap::new();
        for chunk in ids.chunks(self.max_get) {
            let v = self.one(
                "SearchSnippet/get",
                json!({ "accountId": self.account_id, "filter": filter, "emailIds": chunk }),
            )?;
            for snippet in v["list"].as_array().into_iter().flatten() {
                let Some(id) = snippet["emailId"].as_str() else {
                    continue;
                };
                out.insert(
                    id.to_owned(),
                    SearchSnippet {
                        subject: snippet["subject"].as_str().map(Marked::parse),
                        preview: snippet["preview"].as_str().map(Marked::parse),
                    },
                );
            }
        }
        Ok(out)
    }

    /// Storage used and allowed, in bytes (RFC 9425), where the server
    /// has quotas.
    pub fn quota(&self) -> Result<Option<(u64, u64)>> {
        if !self.quota {
            return Ok(None);
        }
        // Once read, only what changed since (Quota/changes, RFC 9425 §4.2):
        // nothing changed, nothing more is asked.
        let (since, known) = self.quotas.lock().unwrap().clone();
        let list = match since
            .as_deref()
            .map(|since| self.quota_changes(since, &known))
        {
            Some(Ok(Some(list))) => list,
            Some(Err(e)) => return Err(e),
            _ => {
                let v = self.one(
                    "Quota/get",
                    json!({ "accountId": self.account_id, "ids": null }),
                )?;
                let list = v["list"].as_array().cloned().unwrap_or_default();
                *self.quotas.lock().unwrap() =
                    (v["state"].as_str().map(str::to_owned), list.clone());
                list
            }
        };
        Ok(mail_quota(&list))
    }
    /// The quotas brought up to date from `since`, or `None` where the server
    /// can't say.
    fn quota_changes(&self, since: &str, known: &[Value]) -> Result<Option<Vec<Value>>> {
        let v = match self.one(
            "Quota/changes",
            json!({ "accountId": self.account_id, "sinceState": since }),
        ) {
            Ok(v) => v,
            Err(e) if must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        if v["hasMoreChanges"] == true {
            return Ok(None);
        }
        let ids = |k: &str| -> Vec<String> {
            v[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        };
        let changed: Vec<String> = ids("created").into_iter().chain(ids("updated")).collect();
        let destroyed = ids("destroyed");
        let mut list: Vec<Value> = known
            .iter()
            .filter(|q| {
                q["id"].as_str().is_none_or(|id| {
                    !changed.iter().any(|c| c == id) && !destroyed.iter().any(|d| d == id)
                })
            })
            .cloned()
            .collect();
        if !changed.is_empty() {
            let got = self.one(
                "Quota/get",
                json!({ "accountId": self.account_id, "ids": changed }),
            )?;
            list.extend(got["list"].as_array().cloned().unwrap_or_default());
        }
        *self.quotas.lock().unwrap() = (v["newState"].as_str().map(str::to_owned), list.clone());
        Ok(Some(list))
    }
}

/// A blob digest as RFC 9404 §4.2 writes it: the base64 of the hash
/// (`sha` is SHA-1, RFC 3230's name).
fn blob_digest(algorithm: &str, bytes: &[u8]) -> String {
    use base64::Engine as _;
    use sha2::Digest as _;
    let hash: Vec<u8> = match algorithm {
        "sha" => sha1::Sha1::digest(bytes).to_vec(),
        _ => sha2::Sha256::digest(bytes).to_vec(),
    };
    base64::engine::general_purpose::STANDARD.encode(hash)
}

/// Mail's storage used and allowed among `list` (RFC 9425 §4.1).
fn mail_quota(list: &[Value]) -> Option<(u64, u64)> {
    list.iter()
        .filter(|q| q["resourceType"] == "octets")
        .filter(|q| q["scope"] != "global")
        // Mail's quota (RFC 9425 §4.1: `types` names what it counts), not a
        // calendar's or contacts' alone.
        .filter(|q| {
            q["types"]
                .as_array()
                .is_none_or(|t| t.is_empty() || t.iter().any(|v| v == "Mail" || v == "Email"))
        })
        .find_map(|q| Some((q["used"].as_u64()?, q["hardLimit"].as_u64()?)))
}

impl Session {
    /// Follows the server's pushed changes (an event source, or the
    /// WebSocket) for the data types `push` names, until `stop` or the
    /// connection ends (or, where `push` says, after the first change);
    /// `heard` is told what each change was to (`Heard`).
    pub fn listen_for(
        &self,
        push: &Push,
        stop: &std::sync::atomic::AtomicBool,
        heard: &mut dyn FnMut(Heard) -> Result<()>,
    ) -> Result<()> {
        ensure!(
            self.pushes(),
            t!("sync-jmap-this-jmap-server-doesnt-push-changes")
        );
        if self.event_source_url.is_empty() {
            return self.listen_websocket(push, stop, heard);
        }
        // RFC 8620 §7.3: `types` is a comma-separated list, or `*` for all;
        // `closeafter` is `state` (end after one change) or `no`.
        let types = push.names().join(",");
        let url = expand_template(
            &self.event_source_url,
            &[
                ("types", &types),
                (
                    "closeafter",
                    if push.close_after_state {
                        "state"
                    } else {
                        "no"
                    },
                ),
                ("ping", &PING_SECONDS.to_string()),
            ],
        );
        let last_id = self
            .last_event_id
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let mut request = self
            .signed(self.http.get(&url))
            .header("Accept", "text/event-stream");
        // Where the last stream left off (HTML's event source, which RFC
        // 8620 §7.3 follows), so the server can send what was missed.
        if !last_id.is_empty() {
            request = request.header("Last-Event-ID", last_id);
        }
        let response = request
            // Reconnected now and then, as servers and proxies end long
            // streams anyway.
            .timeout(Duration::from_secs(10 * 60))
            .send()
            .map_err(|e| transport(e, "event-stream"))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow::Error::new(AccessFailure::Authentication)
                .context(t!("sync-jmap-the-jmap-server-no-longer-accepts")));
        }
        ensure!(
            status.is_success(),
            t!("sync-jmap-the-jmap-event-stream-answered", status = status)
        );
        // RFC 8620 §7.3: the server pings every `ping` seconds, so a stream
        // silent for a few intervals is dead. Blocking reads have no
        // timeout of their own: they are watched from here instead.
        let silence = Duration::from_secs(u64::from(PING_SECONDS) * 3);
        let reader = Watched::new(response, stop, silence);
        let mut heard_for = |h: Heard| -> Result<bool> {
            heard(h)?;
            Ok(!push.close_after_state)
        };
        read_events(
            BufReader::new(reader),
            stop,
            &|data: &str| self.heard(data, push),
            &self.last_event_id,
            &mut heard_for,
        )
    }
}

/// What pushed changes are followed for (RFC 8620 §7.3, RFC 8887 §4.3.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Push {
    /// The data types (`Email`, `Mailbox`, `CalendarEvent`…), or `*` for
    /// all; empty: mail's (`Email` and `Mailbox`).
    pub types: Vec<String>,
    /// End after the first change (`closeafter=state`), rather than
    /// following until stopped.
    pub close_after_state: bool,
    /// Calendars, tasks and contacts too (`PIM_TYPES`), in the sign-in's
    /// own accounts for them and in others' sharing them with it.
    pub pim: bool,
}
/// The types of calendars, task lists and address books, and what's in
/// them, followed for `Push::pim`.
pub const PIM_TYPES: [&str; 6] = [
    "Calendar",
    "CalendarEvent",
    "TaskList",
    "Task",
    "AddressBook",
    "ContactCard",
];
/// Which kinds of data a pushed change (RFC 8620 §7.1) is to, among what
/// this session reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// Followed in the mail account (as `Push` says).
    pub mail: bool,
    pub calendars: bool,
    pub tasks: bool,
    pub contacts: bool,
}
impl Heard {
    /// Anything heard of.
    pub fn any(self) -> bool {
        self.mail || self.pim()
    }
    /// Calendars, tasks or contacts.
    pub fn pim(self) -> bool {
        self.calendars || self.tasks || self.contacts
    }
    /// Both together.
    pub fn and(self, other: Heard) -> Heard {
        Heard {
            mail: self.mail || other.mail,
            calendars: self.calendars || other.calendars,
            tasks: self.tasks || other.tasks,
            contacts: self.contacts || other.contacts,
        }
    }
}
impl Push {
    /// Mail: messages and mailboxes, followed until stopped.
    pub const MAIL: Push = Push {
        types: Vec::new(),
        close_after_state: false,
        pim: false,
    };
    /// Mail, and calendars, tasks and contacts, followed until stopped.
    pub const MAIL_AND_PIM: Push = Push {
        types: Vec::new(),
        close_after_state: false,
        pim: true,
    };
    /// Whether a change to `kind` is one followed.
    fn wants(&self, kind: &str) -> bool {
        if self.types.is_empty() {
            // `MAIL`'s types, as a const can't hold a non-empty Vec.
            return kind == "Email" || kind == "Mailbox";
        }
        self.types.iter().any(|t| t == "*" || t == kind)
    }
    /// The types to ask the server for.
    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = if self.types.is_empty() {
            vec!["Email".into(), "Mailbox".into()]
        } else {
            self.types.clone()
        };
        if self.pim && !names.iter().any(|t| t == "*") {
            for t in PIM_TYPES {
                if !names.iter().any(|n| n == t) {
                    names.push(t.to_owned());
                }
            }
        }
        names
    }
}

/// A response body read on a thread of its own, so that a stream which
/// goes silent (a dead connection, which a blocking read waits on for
/// good) ends after `silence`, and `stop` is noticed within a second.
///
/// The reading thread can't be interrupted: given up on, it ends when the
/// connection does, at the request's own timeout at the latest.
struct Watched<'a> {
    chunks: std::sync::mpsc::Receiver<Vec<u8>>,
    pending: Vec<u8>,
    at: usize,
    stop: &'a std::sync::atomic::AtomicBool,
    silence: Duration,
}
impl<'a> Watched<'a> {
    fn new(
        mut body: impl std::io::Read + Send + 'static,
        stop: &'a std::sync::atomic::AtomicBool,
        silence: Duration,
    ) -> Self {
        let (tx, chunks) = std::sync::mpsc::sync_channel::<Vec<u8>>(4);
        std::thread::spawn(move || {
            let mut buf = vec![0; 8192];
            // Ends with the body, or once nobody reads (the receiver gone);
            // a dead connection's read ends at the request's own timeout.
            while let Ok(n) = body.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Self {
            chunks,
            pending: Vec::new(),
            at: 0,
            stop,
            silence,
        }
    }
}
impl std::io::Read for Watched<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        use std::sync::mpsc::RecvTimeoutError;
        if self.at >= self.pending.len() {
            let since = std::time::Instant::now();
            loop {
                if self.stop.load(std::sync::atomic::Ordering::Acquire) {
                    return Ok(0);
                }
                match self.chunks.recv_timeout(Duration::from_secs(1)) {
                    Ok(chunk) => {
                        self.pending = chunk;
                        self.at = 0;
                        break;
                    }
                    Err(RecvTimeoutError::Disconnected) => return Ok(0),
                    Err(RecvTimeoutError::Timeout) if since.elapsed() >= self.silence => {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::TimedOut,
                            t!("sync-jmap-the-jmap-event-stream-went-silent"),
                        ));
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                }
            }
        }
        let n = out.len().min(self.pending.len() - self.at);
        out[..n].copy_from_slice(&self.pending[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// Expands a URI template (RFC 6570) with string values, as RFC 8620 §2
/// asks of `downloadUrl`, `uploadUrl` and `eventSourceUrl`: every operator
/// (`{+x}`, `{#x}`, `{?x,y}`, `{&x}`, `{/x}`, `{.x}`, `{;x}`) and the
/// prefix modifier (`{x:3}`). Variables without a value are left out, as
/// §3.2.1 says of undefined ones.
pub fn expand_template(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let expression = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        // §3.2.1: (operator, first, separator, named, if empty, reserved).
        let (op, body) = match expression.chars().next() {
            Some(c @ ('+' | '#' | '.' | '/' | ';' | '?' | '&')) => (Some(c), &expression[1..]),
            _ => (None, expression),
        };
        let (first, sep, named, if_empty, reserved) = match op {
            None => ("", ",", false, "", false),
            Some('+') => ("", ",", false, "", true),
            Some('#') => ("#", ",", false, "", true),
            Some('.') => (".", ".", false, "", false),
            Some('/') => ("/", "/", false, "", false),
            Some(';') => (";", ";", true, "", false),
            Some('?') => ("?", "&", true, "=", false),
            _ => ("&", "&", true, "=", false),
        };
        let mut parts = Vec::new();
        for spec in body.split(',') {
            // `*` (explode) changes nothing for a string value.
            let spec = spec.trim_end_matches('*');
            let (name, prefix) = match spec.split_once(':') {
                Some((n, len)) => (n, len.parse::<usize>().ok()),
                None => (spec, None),
            };
            let Some((_, value)) = vars.iter().find(|(n, _)| *n == name) else {
                continue;
            };
            let value: String = match prefix {
                Some(len) => value.chars().take(len).collect(),
                None => (*value).to_owned(),
            };
            let encoded = template_encode(&value, reserved);
            parts.push(if !named {
                encoded
            } else if value.is_empty() {
                format!("{name}{if_empty}")
            } else {
                format!("{name}={encoded}")
            });
        }
        if !parts.is_empty() {
            out.push_str(first);
            out.push_str(&parts.join(sep));
        }
    }
    out.push_str(rest);
    out
}
/// RFC 6570 §1.5: everything but unreserved characters percent-encoded;
/// with `reserved` (`{+x}`, `{#x}`), reserved characters and existing
/// percent-encodings too are kept.
fn template_encode(value: &str, reserved: bool) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let unreserved = b.is_ascii_alphanumeric() || b"-._~".contains(&b);
        let kept_reserved = reserved && b":/?#[]@!$&'()*+,;=".contains(&b);
        let pct = reserved
            && b == b'%'
            && bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
            && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit);
        if unreserved || kept_reserved || pct {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        i += 1;
    }
    out
}

/// Reads an event stream (`text/event-stream`) until `stop` or its end,
/// calling `heard` for each state change `classify` says is to something
/// followed; `heard` answering false ends it.
fn read_events(
    mut reader: impl BufRead,
    stop: &std::sync::atomic::AtomicBool,
    classify: &dyn Fn(&str) -> Heard,
    last_id: &std::sync::Mutex<String>,
    heard: &mut dyn FnMut(Heard) -> Result<bool>,
) -> Result<()> {
    use std::io::Read as _;
    use std::sync::atomic::Ordering;
    let mut event = String::new();
    let mut data = String::new();
    // A state change is a few hundred bytes: a stream that sends more
    // than this without ending an event (or a line) is cut off rather
    // than held in memory as it grows.
    const MOST: u64 = 1 << 20;
    let mut line = String::new();
    loop {
        if stop.load(Ordering::Acquire) {
            return Ok(());
        }
        line.clear();
        match (&mut reader).take(MOST).read_line(&mut line) {
            // The stream ended (a timeout, or the server closed it).
            Ok(0) | Err(_) => return Ok(()),
            Ok(_) => {}
        }
        if !line.ends_with('\n') || data.len() as u64 > MOST {
            bail!(t!("sync-jmap-the-jmap-event-stream-sent-more"));
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            let h = if event.is_empty() || event == "state" {
                classify(&data)
            } else {
                Heard::default()
            };
            if h.any() && !heard(h)? {
                return Ok(());
            }
            event.clear();
            data.clear();
        } else if let Some(v) = line.strip_prefix("event:") {
            event = v.trim().to_owned();
        } else if let Some(v) = line.strip_prefix("id:") {
            // Kept for the next stream's Last-Event-ID.
            let v = v.strip_prefix(' ').unwrap_or(v);
            if !v.contains('\0') && v.len() < 1024 {
                *last_id.lock().unwrap_or_else(|e| e.into_inner()) = v.to_owned();
            }
        } else if let Some(v) = line.strip_prefix("data:") {
            // A field's lines are one value, joined by line feeds.
            if !data.is_empty() {
                data.push('\n');
            }
            // One space after the colon is the field's, not the value's.
            data.push_str(v.strip_prefix(' ').unwrap_or(v));
        }
    }
}

impl Session {
    /// The Sieve extensions the account's filters can use, or `None` when
    /// the server has no JMAP for Sieve Scripts.
    pub fn sieve_extensions(&self) -> Option<&[String]> {
        self.sieve.as_deref()
    }
    fn require_sieve(&self) -> Result<()> {
        ensure!(
            self.sieve.is_some(),
            t!("sync-jmap-this-jmap-server-doesnt-offer-server")
        );
        Ok(())
    }
    /// The account's Sieve scripts.
    pub fn sieve_scripts(&self) -> Result<Vec<SieveScript>> {
        let (list, state) = self.read_sieve_scripts()?;
        // Saving is conditional on what was shown, else on this read.
        if self.known_state("SieveScript").is_none() {
            self.note_scripts(&list, &state);
        }
        Ok(list)
    }
    /// The account's Sieve scripts as shown to be changed: saving them is
    /// conditional on their being as read now (`ifInState`).
    pub fn sieve_scripts_shown(&self) -> Result<Vec<SieveScript>> {
        let (list, state) = self.read_sieve_scripts()?;
        self.note_scripts(&list, &state);
        Ok(list)
    }
    fn note_scripts(&self, list: &[SieveScript], state: &str) {
        self.note_state("SieveScript", state);
        *self.shown_scripts.lock().unwrap_or_else(|e| e.into_inner()) = Some(list.to_vec());
    }
    /// The scripts as shown, changed as a write of this session left them.
    fn shown_scripts_after(&self, change: impl FnOnce(&mut Vec<SieveScript>)) {
        if let Some(list) = self
            .shown_scripts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
        {
            change(list);
        }
    }
    fn read_sieve_scripts(&self) -> Result<(Vec<SieveScript>, String)> {
        self.require_sieve()?;
        let v = self.one(
            "SieveScript/get",
            json!({ "accountId": self.account_id, "ids": null }),
        )?;
        let list = serde_json::from_value(v["list"].clone())
            .with_context(|| t!("sync-jmap-the-jmap-servers-filter-scripts-arent"))?;
        Ok((list, v["state"].as_str().unwrap_or_default().to_owned()))
    }
    /// A SieveScript/set sent while the scripts are as last shown
    /// (`ifInState`). Where they changed since, it goes again unless what
    /// it would undo did (`sieve_unchanged`: which script is active, and
    /// the script `name` it writes); else it's a `StateConflict`.
    fn sieve_set(&self, args: Value, name: Option<&str>) -> Result<Value> {
        let v = self.set_in_state(
            "SieveScript/set",
            args,
            self.known_state("SieveScript"),
            &mut |since, _| {
                if since.nothing() {
                    return Ok(Recheck::Again);
                }
                let shown = self
                    .shown_scripts
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                let Some(shown) = shown else {
                    return Ok(Recheck::Conflict);
                };
                let (now, _) = self.read_sieve_scripts()?;
                Ok(if sieve_unchanged(&shown, &now, name) {
                    Recheck::Again
                } else {
                    Recheck::Conflict
                })
            },
        )?;
        if let Some(state) = v["newState"].as_str() {
            self.note_state("SieveScript", state);
        }
        Ok(v)
    }
    /// A script's text.
    pub fn sieve_text(&self, script: &SieveScript) -> Result<String> {
        let name = script.name.as_deref().unwrap_or("script");
        let bytes = self.download(&script.blob_id, name, "application/sieve", 1 << 20)?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
    /// Uploads a script's text, returning its blob id, which validating
    /// and saving then both name (RFC 9661 §2.2, §2.3): it goes up once.
    pub fn sieve_upload(&self, text: &str) -> Result<String> {
        self.require_sieve()?;
        if let Some(most) = self.sieve_limits.0 {
            ensure!(
                text.len() <= most,
                t!("sync-jmap-these-filters-are-larger-than-the", most = most)
            );
        }
        self.upload_inline(text.as_bytes(), "application/sieve")
    }
    fn check_sieve_name(&self, name: &str) -> Result<()> {
        if let Some(most) = self.sieve_limits.1 {
            ensure!(
                name.len() <= most,
                t!("sync-jmap-this-server-takes-filter-names-of", most = most)
            );
        }
        Ok(())
    }
    /// Checks a script the server would run (uploaded as `blob`), without
    /// saving it.
    pub fn sieve_validate(&self, blob: &str) -> Result<()> {
        self.require_sieve()?;
        let v = self.one(
            "SieveScript/validate",
            json!({ "accountId": self.account_id, "blobId": blob }),
        )?;
        if !v["error"].is_null() {
            bail!(t!(
                "sync-jmap-the-filter-server-rejected-the-filters",
                error = set_error(&v["error"])
            ));
        }
        Ok(())
    }
    /// Saves the script uploaded as `blob` under `name` (replacing
    /// `existing`, its id if it is there) and makes it the active one.
    pub fn sieve_put(&self, name: &str, blob: &str, existing: Option<&str>) -> Result<()> {
        self.require_sieve()?;
        if existing.is_none() {
            self.check_sieve_name(name)?;
            if let Some(most) = self.sieve_limits.2 {
                ensure!(
                    self.sieve_scripts()?.len() < most,
                    t!("sync-jmap-the-server-keeps-at-most-filter", most = most)
                );
            }
        }
        let (args, key, activate) = match existing {
            Some(id) => (
                json!({ "update": { id: { "blobId": blob } } }),
                id.to_owned(),
                id.to_owned(),
            ),
            None => (
                json!({ "create": { "s": { "name": name, "blobId": blob } } }),
                "s".to_owned(),
                "#s".to_owned(),
            ),
        };
        let mut args = args;
        args["accountId"] = json!(self.account_id);
        args["onSuccessActivateScript"] = json!(activate);
        let v = self.sieve_set(args, Some(name))?;
        for failed in ["notCreated", "notUpdated"] {
            if let Some(e) = v[failed].get(&key) {
                bail!(t!(
                    "sync-jmap-the-server-didnt-save-the-filters",
                    error = set_error(e)
                ));
            }
        }
        let id = match existing {
            Some(id) => Some(id.to_owned()),
            None => v["created"]["s"]["id"].as_str().map(str::to_owned),
        };
        if let Some(id) = id {
            self.shown_scripts_after(|list| {
                list.retain(|x| x.id != id && x.name.as_deref() != Some(name));
                for x in list.iter_mut() {
                    x.is_active = false;
                }
                list.push(SieveScript {
                    id,
                    name: Some(name.to_owned()),
                    blob_id: blob.to_owned(),
                    is_active: true,
                });
            });
        }
        Ok(())
    }
    /// Makes the script `id` the active one, or (`None`) none.
    pub fn sieve_activate(&self, id: Option<&str>) -> Result<()> {
        self.require_sieve()?;
        let mut args = json!({ "accountId": self.account_id });
        match id {
            Some(id) => args["onSuccessActivateScript"] = json!(id),
            None => args["onSuccessDeactivateScript"] = json!(true),
        }
        self.sieve_set(args, None)?;
        self.shown_scripts_after(|list| {
            for x in list.iter_mut() {
                x.is_active = Some(x.id.as_str()) == id;
            }
        });
        Ok(())
    }
}

impl Session {
    /// Follows pushed changes over the session's WebSocket (RFC 8887),
    /// the one its requests use, where the server has no event source: as
    /// `listen_for`.
    fn listen_websocket(
        &self,
        push: &Push,
        stop: &std::sync::atomic::AtomicBool,
        heard: &mut dyn FnMut(Heard) -> Result<()>,
    ) -> Result<()> {
        use std::sync::atomic::Ordering;
        let link = self.link()?;
        let pushed = link.listen();
        // RFC 8887 §4.3.5: `dataTypes` null means every type; `pushState`,
        // where one was given before, has the server send what changed
        // since at once.
        let mut enable = json!({
            "@type": "WebSocketPushEnable",
            "dataTypes": if push.types.iter().any(|t| t == "*") { Value::Null } else { json!(push.names()) },
        });
        let since = self
            .push_state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if !since.is_empty() {
            enable["pushState"] = json!(since);
        }
        if let Err(e) = link.send(enable.to_string()) {
            link.unlisten();
            return Err(e.into());
        }
        // Followed anew now and then, as `listen_for`'s callers expect it
        // to end.
        let until = std::time::Instant::now() + Duration::from_secs(10 * 60);
        let result = (|| -> Result<()> {
            while std::time::Instant::now() < until && !stop.load(Ordering::Acquire) {
                let text = match pushed.recv_timeout(Duration::from_secs(1)) {
                    Ok(text) => text,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    // The connection ended.
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
                };
                if let Some(state) = push_state_of(&text) {
                    *self.push_state.lock().unwrap_or_else(|e| e.into_inner()) = state;
                }
                let h = self.heard(&text, push);
                if h.any() {
                    heard(h)?;
                    if push.close_after_state {
                        return Ok(());
                    }
                }
            }
            Ok(())
        })();
        // RFC 8887 §4.3.5: pushes stop, while the requests' connection
        // stays.
        link.unlisten();
        let _ = link.send(r#"{"@type":"WebSocketPushDisable"}"#.to_owned());
        result
    }
}

/// What a message on the WebSocket says of request `id` (RFC 8887 §4.3.3,
/// §4.3.4): its Response (as HTTP's reply), or the
/// RequestError refusing it, as HTTP's problem details would. `None`: a
/// message about something else.
fn socket_answer(v: Value, id: &str) -> Option<Result<Value>> {
    match v["@type"].as_str()? {
        "Response" if v["requestId"] == id => Some(Ok(v)),
        "RequestError" if v["requestId"] == id => {
            let status = v["status"]
                .as_u64()
                .and_then(|s| u16::try_from(s).ok())
                .and_then(|s| reqwest::StatusCode::from_u16(s).ok())
                .unwrap_or(reqwest::StatusCode::BAD_REQUEST);
            if status == reqwest::StatusCode::UNAUTHORIZED
                || status == reqwest::StatusCode::FORBIDDEN
            {
                return Some(Err(anyhow::Error::new(AccessFailure::Authentication)
                    .context(t!("sync-jmap-the-jmap-server-no-longer-accepts"))));
            }
            Some(Err(problem(status, &v.to_string())))
        }
        _ => None,
    }
}

/// A StateChange's `pushState` (RFC 8887 §4.3.5), to resume from.
fn push_state_of(data: &str) -> Option<String> {
    let v: Value = serde_json::from_str(data).ok()?;
    (v["@type"] == "StateChange")
        .then(|| v["pushState"].as_str().map(str::to_owned))
        .flatten()
}

/// Whether a StateChange (RFC 8620 §7.1) says a type `push` follows
/// changed in `account`.
fn state_change_for(data: &str, account: &str, push: &Push) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(data) else {
        return false;
    };
    v["changed"][account]
        .as_object()
        .is_some_and(|types| types.keys().any(|k| push.wants(k)))
}

impl Session {
    /// What a StateChange (as sent) is to, for `push`: mail followed in
    /// the mail account, and (`push.pim`) calendars, tasks and contacts in
    /// the sign-in's accounts for them and others' sharing them.
    pub fn heard(&self, data: &str, push: &Push) -> Heard {
        let mut h = Heard {
            mail: self.mail && state_change_for(data, &self.account_id, push),
            ..Default::default()
        };
        if !push.pim {
            return h;
        }
        let Ok(v) = serde_json::from_str::<Value>(data) else {
            return h;
        };
        for (account, types) in v["changed"].as_object().into_iter().flatten() {
            let types: Vec<&str> = types
                .as_object()
                .into_iter()
                .flatten()
                .map(|(t, _)| t.as_str())
                .collect();
            h = h.and(self.heard_in(account, &types));
        }
        h
    }
    /// What changes to `types` in `account` are to among calendars, tasks
    /// and contacts this session reads.
    pub fn heard_in(&self, account: &str, types: &[&str]) -> Heard {
        let reads =
            |own: Option<&str>, cap: &str| own == Some(account) || self.shares(account, cap);
        let any = |names: &[&str]| types.iter().any(|t| names.contains(t));
        Heard {
            mail: false,
            calendars: any(&["Calendar", "CalendarEvent"])
                && reads(self.calendars_account(), CALENDARS),
            tasks: any(&["TaskList", "Task"]) && reads(self.tasks_account(), TASKS),
            contacts: any(&["AddressBook", "ContactCard"])
                && reads(self.contacts_account(), CONTACTS),
        }
    }
}

/// Runs `work` on each item on at most `workers` threads at once, returning
/// the results in the items' order.
fn bounded_parallel<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let workers = workers.clamp(1, items.len().max(1));
    if workers == 1 {
        return items.iter().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<R>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let r = work(item);
                    results.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(r);
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap_or_else(|e| e.into_inner())
        .into_iter()
        .map(|r| r.expect("every item was worked on"))
        .collect()
}

/// Whether a call uses an earlier call's result by back-reference (an
/// argument named `#ids`, RFC 8620 §3.7), which only works within one
/// request. Creation ids (`"#m"` as a value, §5.3) are not this: they
/// cross requests in `createdIds`.
fn uses_result_references(args: &Value) -> bool {
    fn refers(v: &Value) -> bool {
        match v {
            Value::Array(a) => a.iter().any(refers),
            Value::Object(m) => m
                .iter()
                .any(|(k, v)| (k.starts_with('#') && v.get("resultOf").is_some()) || refers(v)),
            _ => false,
        }
    }
    refers(args)
}

/// What a /query is paged by, and a /get narrowed by, which a JMAP
/// Essential server may refuse (draft-ietf-jmap-essential §3.2.1).
const QUERY_PAGING: [&str; 5] = [
    "position",
    "anchor",
    "anchorOffset",
    "limit",
    "calculateTotal",
];

/// Whether `answer` refuses (`invalidArguments`) what JMAP Essential's
/// simplest profiles refuse: a /query's paging, a /get's `properties`.
fn bare_refusal(name: &str, args: &Value, answer: &Answer) -> bool {
    let refused = answer
        .error
        .as_ref()
        .is_some_and(|e| e.is("invalidArguments"));
    refused
        && ((name.ends_with("/query") && QUERY_PAGING.iter().any(|k| args.get(*k).is_some()))
            || (narrowed_get(name) && args.get("properties").is_some()))
}
/// A /get whose `properties` only narrow what it gives: not Blob/get's,
/// which say how the data comes (RFC 9404 §4.2).
fn narrowed_get(name: &str) -> bool {
    name.ends_with("/get") && name != "Blob/get"
}
/// A call's arguments without what `bare_refusal` names.
fn bare_arguments(name: &str, args: &Value) -> Value {
    let mut args = args.clone();
    if let Some(fields) = args.as_object_mut() {
        if name.ends_with("/query") {
            for k in QUERY_PAGING {
                fields.remove(k);
            }
        } else if narrowed_get(name) {
            fields.remove("properties");
        }
    }
    args
}
/// The page `args` asked of a /query (RFC 8620 §5.5: `anchor` and
/// `anchorOffset`, else `position`, a negative one from the end; `limit`)
/// cut from the whole list in `answer`, with its `position` and `total`;
/// an anchor not in it is `anchorNotFound`, as the server would say.
fn page_here(name: &str, args: &Value, answer: &mut Answer) {
    let Some((_, v)) = answer.responses.iter_mut().find(|(n, _)| n == name) else {
        return;
    };
    let ids = std::mem::take(v["ids"].as_array_mut().unwrap_or(&mut Vec::new()));
    let total = ids.len();
    let start = match args["anchor"].as_str() {
        Some(anchor) => {
            let Some(at) = ids.iter().position(|i| i.as_str() == Some(anchor)) else {
                answer.responses.clear();
                answer.error = Some(MethodError::from_response(
                    name.to_owned(),
                    &json!({ "type": "anchorNotFound" }),
                ));
                return;
            };
            let offset = args["anchorOffset"].as_i64().unwrap_or(0);
            (at as i64).saturating_add(offset).max(0) as usize
        }
        None => match args["position"].as_i64().unwrap_or(0) {
            p if p < 0 => total.saturating_sub(p.unsigned_abs() as usize),
            p => p as usize,
        },
    };
    let limit = args["limit"]
        .as_u64()
        .map_or(usize::MAX, |l| usize::try_from(l).unwrap_or(usize::MAX));
    let page: Vec<Value> = ids.into_iter().skip(start).take(limit).collect();
    v["ids"] = Value::Array(page);
    v["position"] = json!(start.min(total));
    v["total"] = json!(total);
}

/// The most a result reference's path is followed through (`*` over
/// arrays included), so a server's answer can't make it run long.
const MAX_REFERENCE_RESULTS: usize = 100_000;

/// `args` with each result reference (`"#name": { resultOf, name, path }`,
/// RFC 8620 §3.7) replaced by what it names in `earlier` (the answers of
/// the calls before, `c0`, `c1`… in order); `None` where one can't be
/// followed.
fn resolve_references(args: &Value, earlier: &[Answer]) -> Option<Value> {
    fn walk(v: &Value, earlier: &[Answer]) -> Option<Value> {
        match v {
            Value::Array(a) => a
                .iter()
                .map(|x| walk(x, earlier))
                .collect::<Option<Vec<_>>>()
                .map(Value::Array),
            Value::Object(m) => {
                let mut out = Map::new();
                for (k, x) in m {
                    match k.strip_prefix('#').filter(|_| x.get("resultOf").is_some()) {
                        Some(key) => {
                            let i: usize =
                                x["resultOf"].as_str()?.strip_prefix('c')?.parse().ok()?;
                            let answer = earlier.get(i)?;
                            let name = x["name"].as_str()?;
                            if answer.error.is_some() {
                                return None;
                            }
                            let (_, response) = answer.responses.iter().find(|(n, _)| n == name)?;
                            let found = follow_pointer(response, x["path"].as_str()?)?;
                            out.insert(key.to_owned(), found);
                        }
                        None => {
                            out.insert(k.clone(), walk(x, earlier)?);
                        }
                    }
                }
                Some(Value::Object(out))
            }
            other => Some(other.clone()),
        }
    }
    walk(args, earlier)
}
/// A JSON Pointer (RFC 6901) into `v`, with RFC 8620 §3.7's `*`: over an
/// array, the rest of the path from each item, arrays among the results
/// flattened.
fn follow_pointer(v: &Value, path: &str) -> Option<Value> {
    fn follow(v: &Value, parts: &[String], budget: &mut usize) -> Option<Value> {
        let Some((first, rest)) = parts.split_first() else {
            return Some(v.clone());
        };
        *budget = budget.checked_sub(1)?;
        match v {
            Value::Array(items) if first == "*" => {
                let mut out = Vec::new();
                for item in items {
                    match follow(item, rest, budget)? {
                        Value::Array(more) => out.extend(more),
                        one => out.push(one),
                    }
                    if out.len() > MAX_REFERENCE_RESULTS {
                        return None;
                    }
                }
                Some(Value::Array(out))
            }
            Value::Array(items) => follow(items.get(first.parse::<usize>().ok()?)?, rest, budget),
            Value::Object(m) => follow(m.get(first)?, rest, budget),
            _ => None,
        }
    }
    let parts: Vec<String> = path
        .strip_prefix('/')
        .filter(|p| !p.is_empty())
        .map(|p| {
            p.split('/')
                .map(|k| k.replace("~1", "/").replace("~0", "~"))
                .collect()
        })
        .unwrap_or_default();
    let mut budget = MAX_REFERENCE_RESULTS;
    follow(v, &parts, &mut budget)
}

/// A REST call's address (draft-ietf-jmap-rest §1.3): `template` with its
/// variables, `<name>` or `{name}`, filled: `methodCall` the method,
/// `using` the capabilities, any other an argument of the call (a string,
/// number or boolean, or an array of them, comma-separated), each
/// percent-encoded; one the call hasn't, empty.
fn rest_address(template: &str, method: &str, using: &Value, args: &Value) -> String {
    use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
    let scalar = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    };
    let value = |name: &str| -> String {
        let raw = match name {
            "methodCall" => method.to_owned(),
            "using" => using
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(scalar)
                .collect::<Vec<_>>()
                .join(","),
            other => match &args[other] {
                Value::Array(list) => list.iter().filter_map(scalar).collect::<Vec<_>>().join(","),
                v => scalar(v).unwrap_or_default(),
            },
        };
        // A method's `/` stays a path separator; everything else is data.
        raw.split('/')
            .map(|part| utf8_percent_encode(part, NON_ALPHANUMERIC).to_string())
            .collect::<Vec<_>>()
            .join(if name == "methodCall" { "/" } else { "%2F" })
    };
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(open) = rest.find(['<', '{']) {
        out.push_str(&rest[..open]);
        let close_char = if rest[open..].starts_with('<') {
            '>'
        } else {
            '}'
        };
        let Some(close) = rest[open..].find(close_char) else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &rest[open + 1..open + close];
        if name.is_empty() || name.len() > 64 || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
            out.push_str(&rest[open..=open + close]);
        } else {
            out.push_str(&value(name));
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// The most of a server's log lines kept with a response
/// (draft-ietf-jmap-portability-extensions §2).
const MAX_LOG_LINES: usize = 20;
/// The most severe of `logs` (LogLine objects), at most `MAX_LOG_LINES`,
/// each as `level: message`, clipped and without control characters.
fn log_lines(logs: &Value) -> Vec<String> {
    let rank = |level: &str| match level {
        "emergency" => 0,
        "alert" => 1,
        "critical" => 2,
        "error" => 3,
        "warning" => 4,
        "notice" => 5,
        "info" => 6,
        _ => 7,
    };
    let mut kept: Vec<(usize, String)> = logs
        .as_array()
        .into_iter()
        .flatten()
        .take(10_000)
        .filter_map(|l| {
            let level = l["level"].as_str().unwrap_or("info");
            let message: String = l["message"]
                .as_str()?
                .chars()
                .filter(|c| !c.is_control())
                .take(300)
                .collect();
            Some((rank(level), format!("{}: {message}", clip_word(level))))
        })
        .collect();
    kept.sort_by_key(|(rank, _)| *rank);
    kept.truncate(MAX_LOG_LINES);
    kept.into_iter().map(|(_, l)| l).collect()
}
/// A log level as shown: a short word.
fn clip_word(level: &str) -> String {
    level
        .chars()
        .filter(char::is_ascii_alphabetic)
        .take(16)
        .collect()
}

/// A counting limit on things in flight at once (RFC 8620 §2:
/// `maxConcurrentRequests`, `maxConcurrentUpload`); `take` waits for a
/// turn, given back when the turn is dropped.
struct Slots {
    free: Mutex<usize>,
    freed: std::sync::Condvar,
}
impl Slots {
    fn new(n: usize) -> Self {
        Self {
            free: Mutex::new(n.max(1)),
            freed: std::sync::Condvar::new(),
        }
    }
    fn take(&self) -> Turn<'_> {
        let mut free = self.free.lock().unwrap_or_else(|e| e.into_inner());
        while *free == 0 {
            free = self.freed.wait(free).unwrap_or_else(|e| e.into_inner());
        }
        *free -= 1;
        Turn(self)
    }
}
struct Turn<'a>(&'a Slots);
impl Drop for Turn<'_> {
    fn drop(&mut self) {
        *self.0.free.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.0.freed.notify_one();
    }
}

/// What of a message matched a search (RFC 8621 §5.1): its subject and
/// preview, where the server gives them (`null` where the field didn't
/// match, or for the preview, where it can't say).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchSnippet {
    pub subject: Option<Marked>,
    pub preview: Option<Marked>,
}

/// A search snippet's text with its matches (RFC 8621 §5.1: HTML whose only
/// tags are `<mark>`, the rest escaped).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marked {
    /// The plain text, entities read.
    pub text: String,
    /// Where the matches are in `text`, as byte ranges.
    pub marks: Vec<std::ops::Range<usize>>,
}
/// The most of a search snippet's text kept, in bytes (RFC 8621 §5.1's
/// previews are at most 255 characters; a subject may be longer), and the
/// most matches marked in it.
const MAX_MARKED_TEXT: usize = 4096;
const MAX_MARKS: usize = 64;
impl Marked {
    pub fn parse(html: &str) -> Self {
        let mut text = String::with_capacity(html.len().min(MAX_MARKED_TEXT));
        let mut marks = Vec::new();
        let mut open: Option<usize> = None;
        let mut rest = html;
        while !rest.is_empty() && text.len() < MAX_MARKED_TEXT && marks.len() < MAX_MARKS {
            if let Some(after) = rest.strip_prefix("<mark>") {
                open.get_or_insert(text.len());
                rest = after;
            } else if let Some(after) = rest.strip_prefix("</mark>") {
                if let Some(start) = open.take()
                    && start < text.len()
                {
                    marks.push(start..text.len());
                }
                rest = after;
            } else if rest.starts_with('&')
                && let Some((c, len)) = [
                    ("&lt;", '<'),
                    ("&gt;", '>'),
                    ("&quot;", '"'),
                    ("&#39;", '\''),
                    ("&apos;", '\''),
                    ("&amp;", '&'),
                ]
                .iter()
                .find(|(e, _)| rest.starts_with(e))
                .map(|(e, c)| (*c, e.len()))
            {
                text.push(c);
                rest = &rest[len..];
            } else {
                let c = rest.chars().next().unwrap_or_default();
                text.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
        if let Some(start) = open
            && start < text.len()
        {
            marks.push(start..text.len());
        }
        Self { text, marks }
    }
}

/// A read receipt as MDN/send writes it (RFC 9007 §2, RFC 8098 §3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub subject: String,
    pub text: String,
    /// `displayed`, `deleted`, `dispatched` or `processed`.
    pub disposition: String,
    /// Sent without the user being asked (`automatic-action`).
    pub automatic: bool,
    pub include_original: bool,
    /// `reportingUA`: the program writing it (`Picacho/1.0`); empty: the
    /// server's.
    pub reporting_ua: String,
    /// `finalRecipient` (`rfc822; a@example.com`); empty: the server's.
    pub final_recipient: String,
    /// `originalRecipient`: as the receiving server noted it.
    pub original_recipient: String,
    /// Other report fields, by name.
    pub extension: HashMap<String, String>,
}
impl Receipt {
    /// A manual "displayed" receipt with this subject and text.
    pub fn displayed(subject: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            subject: subject.into(),
            text: text.into(),
            disposition: "displayed".into(),
            automatic: false,
            include_original: false,
            reporting_ua: crate::sync::USER_AGENT.into(),
            final_recipient: String::new(),
            original_recipient: String::new(),
            extension: HashMap::new(),
        }
    }
}

/// How a message is submitted, beyond its envelope.
#[derive(Clone, Debug, Default)]
pub struct SendOptions {
    /// Every server on the way must use TLS (REQUIRETLS): refused where
    /// the server can't ask for it.
    pub require_tls: bool,
    /// Ask for delivery reports (DSN), identified by this envelope id,
    /// where the server can.
    pub receipts: Option<String>,
    /// Held at the server and sent then (FUTURERELEASE `HOLDUNTIL`), a
    /// Unix time.
    pub hold_until: Option<i64>,
    /// No copy is kept: the message is removed once sent (RFC 8621 §7.5:
    /// `onSuccessDestroyEmail`), rather than filed in Sent (redirects, and
    /// Bcc copies sent apart).
    pub keep_no_copy: bool,
    /// Made on the server from its parts (RFC 8621 §4.6) where it can be
    /// exactly, rather than uploaded and imported as it is: for messages
    /// Picacho wrote, not ones whose bytes must stay (redirects).
    pub from_parts: bool,
    /// A delivery time limit (DELIVERBY, RFC 2852), sent as the envelope's
    /// BY parameter (RFC 8621 §7) where the server offers it.
    pub deliver_by: Option<crate::sync::smtp::DeliverBy>,
    /// With delivery reports: which (NOTIFY, RFC 3461 §4.1) and how much
    /// of the message a failure returns (RET, §4.3); the server's defaults
    /// where `None`.
    pub notify: Option<String>,
    pub ret: Option<String>,
    /// With delivery reports, tracked where the server keeps tracking data
    /// (MTRK, RFC 3885).
    pub track: bool,
    /// MT-PRIORITY's level (RFC 6710 §3: -9 to 9); `None` or 0: normal.
    pub priority: Option<i8>,
    /// Since when each recipient's address is known to be theirs (RRVS,
    /// RFC 7293): (address, Unix time).
    pub valid_since: Vec<(String, i64)>,
}

pub(crate) use crate::sync::smtp::Tracking;

/// A submission the server took.
#[derive(Clone, Debug, Default)]
pub struct Submitted {
    /// Delivery reports were asked for.
    pub receipts: bool,
    /// The submission's id, to follow it (`submission_status`) or, while
    /// the server still holds it, cancel it (`cancel_submission`).
    pub id: String,
    /// Sent with tracking (MTRK, RFC 3885): what a tracking query needs.
    pub(crate) tracking: Option<Tracking>,
}

/// Where a submission is (RFC 8621 §7): whether it can still be taken
/// back, and what became of each recipient.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubmissionStatus {
    /// `pending` (held, and can be cancelled), `final` or `canceled`.
    pub undo: String,
    /// Each recipient's delivery: (address, `queued`/`yes`/`no`/`unknown`,
    /// the server's last SMTP reply).
    pub delivery: Vec<(String, String, String)>,
    /// The recipients whose read receipt says they displayed it (RFC 8621
    /// §7: `deliveryStatus`'s `displayed`, `yes`).
    pub displayed: Vec<String>,
}

/// A sending identity (RFC 8621 §6) as it can be changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdentityChange {
    pub name: Option<String>,
    /// (name, address) each; empty: none.
    pub reply_to: Option<Vec<(String, String)>>,
    pub bcc: Option<Vec<(String, String)>>,
    pub text_signature: Option<String>,
    pub html_signature: Option<String>,
}

/// Conversations changed and gone since a state, and the new state.
pub type ThreadChanges = (Vec<String>, Vec<String>, String);

/// A /queryChanges response's changes (RFC 8620 §5.6).
fn read_query_changes(v: &Value) -> QueryChanges {
    QueryChanges {
        removed: v["removed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str().map(str::to_owned))
            .collect(),
        added: v["added"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| Some((a["id"].as_str()?.to_owned(), a["index"].as_u64()? as usize)))
            .collect(),
        total: v["total"].as_u64().map(|n| n as usize),
        new_state: v["newQueryState"].as_str().unwrap_or_default().to_owned(),
    }
}

/// What changed in a query's results (Email/queryChanges).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryChanges {
    pub removed: Vec<String>,
    /// Added (or moved) ids, with their place in the results.
    pub added: Vec<(String, usize)>,
    pub total: Option<usize>,
    pub new_state: String,
}

/// The automatic reply while away (RFC 8621 §8.1).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VacationResponse {
    #[serde(default)]
    pub is_enabled: bool,
    /// UTC date-times (`2026-11-20T00:00:00Z`) it answers from and until.
    #[serde(default)]
    pub from_date: Option<String>,
    #[serde(default)]
    pub to_date: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub text_body: Option<String>,
    #[serde(default)]
    pub html_body: Option<String>,
}

fn import_args(blob: &str, mailboxes: &[&str], keywords: &[&str]) -> Value {
    let mailbox_ids: Map<String, Value> = mailboxes
        .iter()
        .map(|m| ((*m).to_owned(), Value::Bool(true)))
        .collect();
    let keywords: Map<String, Value> = keywords
        .iter()
        .map(|k| ((*k).to_owned(), Value::Bool(true)))
        .collect();
    json!({ "blobId": blob, "mailboxIds": mailbox_ids, "keywords": keywords })
}
/// The id of an imported message; one the server had already counts.
fn imported(v: &Value, key: &str) -> Result<String> {
    if let Some(e) = v["notCreated"].get(key) {
        if e["type"] == "alreadyExists"
            && let Some(id) = e["existingId"].as_str()
        {
            return Ok(id.to_owned());
        }
        bail!(t!(
            "sync-jmap-the-server-didnt-take-the-message",
            error = set_error(e)
        ));
    }
    Ok(v["created"][key]["id"]
        .as_str()
        .with_context(|| t!("sync-jmap-the-server-didnt-say-where-the"))?
        .to_owned())
}
/// Whether a Sieve write over `shown` (the scripts as shown) undoes
/// nothing made since (`now`): the same script is active, and the script
/// `name` it writes, if any, is the same one with the same text.
fn sieve_unchanged(shown: &[SieveScript], now: &[SieveScript], name: Option<&str>) -> bool {
    let active = |l: &[SieveScript]| l.iter().find(|x| x.is_active).map(|x| x.id.clone());
    let named = |l: &[SieveScript], n: &str| {
        l.iter()
            .find(|x| x.name.as_deref() == Some(n))
            .map(|x| (x.id.clone(), x.blob_id.clone()))
    };
    active(shown) == active(now) && name.is_none_or(|n| named(shown, n) == named(now, n))
}
/// A refused identity write's look at what changed since: the identity
/// `id` itself changed (or the server can't say) is a conflict.
fn identity_recheck(since: &ChangedSince, id: &str) -> Recheck {
    if since.touched([&id.to_owned()]).is_empty() {
        Recheck::Again
    } else {
        Recheck::Conflict
    }
}
/// A SetError's type and description.
fn set_error(e: &Value) -> String {
    let kind = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"));
    match e["description"].as_str() {
        Some(d) if !d.is_empty() => format!("{d} ({kind})"),
        _ => kind.to_owned(),
    }
}

/// What the server answered one method call (RFC 8620 §3.4): the
/// responses carrying its call id, or the method's error.
#[derive(Debug)]
pub struct Answer {
    method: String,
    /// Its own response, and any it implied with the same call id (the
    /// Email/set of an `onSuccessUpdateEmail`, RFC 8621 §7.5).
    responses: Vec<(String, Value)>,
    error: Option<MethodError>,
}
impl Answer {
    /// The call's own response arguments, or its error.
    pub fn value(&self) -> Result<&Value> {
        if let Some(e) = &self.error {
            return Err(e.to_error());
        }
        self.responses
            .iter()
            .find(|(n, _)| *n == self.method)
            .or(self.responses.first())
            .map(|(_, v)| v)
            .with_context(|| {
                t!(
                    "sync-jmap-the-jmap-server-didnt-answer-2",
                    method = self.method
                )
            })
    }
    pub fn into_value(self) -> Result<Value> {
        self.value().cloned()
    }
}
/// Each call's answer, in the calls' order, from a reply's method responses:
/// matched by call id (RFC 8620 §3.4), as a server may answer in another
/// order or add implied responses with the same id.
fn answers(calls: &[(&str, Value)], responses: Vec<Value>) -> Vec<Answer> {
    let mut out: Vec<Answer> = calls
        .iter()
        .map(|(name, _)| Answer {
            method: (*name).to_owned(),
            responses: Vec::new(),
            error: None,
        })
        .collect();
    // Each response's arguments moved into its answer, not copied.
    let lone = calls.len() == 1;
    for mut r in responses {
        // A REST call's response names no call (draft-ietf-jmap-rest §2).
        let Some(i) = r[2]
            .as_str()
            .map(|id| if lone && id.is_empty() { "c0" } else { id })
            .and_then(|id| id.strip_prefix('c'))
            .and_then(|i| i.parse::<usize>().ok())
            .filter(|i| {
                r[2].as_str() == Some(format!("c{i}").as_str())
                    || (lone && r[2].as_str() == Some(""))
            })
        else {
            continue;
        };
        let Some(answer) = out.get_mut(i) else {
            continue;
        };
        let name = r[0].as_str().unwrap_or_default();
        if name == "error" {
            if answer.error.is_none() {
                answer.error = Some(MethodError::from_response(answer.method.clone(), &r[1]));
            }
        } else {
            let name = name.to_owned();
            answer.responses.push((name, r[1].take()));
        }
    }
    out
}

/// Whether a call reads or writes `shareWith` (RFC 9670 §3): asked for in
/// its `properties`, or set by a patch.
fn names_share_with(args: &Value) -> bool {
    let asked = args["properties"]
        .as_array()
        .is_some_and(|p| p.iter().any(|p| p == "shareWith"));
    let set = args["update"].as_object().is_some_and(|u| {
        u.values().any(|patch| {
            patch
                .as_object()
                .is_some_and(|p| p.keys().any(|k| k.starts_with("shareWith")))
        })
    });
    asked || set
}
/// Whether a method changes an account (RFC 8620 §5.3–5.5 and the methods
/// built on them): what a read-only account refuses.
fn writes(method: &str) -> bool {
    let verb = method.rsplit('/').next().unwrap_or_default();
    matches!(verb, "set" | "copy" | "import" | "upload" | "send")
}
/// A change asked of an account the sign-in may only read (RFC 8620 §2:
/// `isReadOnly`).
#[derive(Debug)]
pub struct ReadOnly {
    pub method: String,
}
impl std::fmt::Display for ReadOnly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!(
            "sync-jmap-this-account-is-shared-with-you",
            method = self.method
        ))
    }
}
impl std::error::Error for ReadOnly {}

/// RFC 8620 §5.2: the server can't say what changed since a state (it is
/// too old, or the server keeps no such history). Everything is read
/// again rather than reported as a failure.
#[derive(Debug)]
pub struct CannotCalculateChanges {
    /// The method that couldn't (`Email/changes`…).
    pub method: String,
}
impl std::fmt::Display for CannotCalculateChanges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!(
            "sync-jmap-the-jmap-server-cant-say-what",
            method = self.method
        ))
    }
}
impl std::error::Error for CannotCalculateChanges {}

/// Whether a /changes or /queryChanges call failed in a way a full read
/// recovers from: `cannotCalculateChanges` (RFC 8620 §5.2, §5.6), more
/// changes than asked for (`tooManyChanges`, §5.6), or a server without
/// the method at all (`unknownMethod`, §3.6.2). Other refusals are errors.
pub fn must_resync(e: &anyhow::Error) -> bool {
    e.downcast_ref::<CannotCalculateChanges>().is_some()
        || e.downcast_ref::<MethodError>()
            .is_some_and(|m| m.is("tooManyChanges") || m.is("unknownMethod"))
}

/// Whether a /query was refused for an anchor its results no longer hold
/// (RFC 8620 §5.5: `anchorNotFound`).
fn anchor_lost(e: &anyhow::Error) -> bool {
    e.downcast_ref::<MethodError>()
        .is_some_and(|m| m.is("anchorNotFound"))
}

/// A method the server refused (RFC 8620 §3.6.2).
#[derive(Clone, Debug)]
pub struct MethodError {
    /// The method refused (`Email/query`…); empty when unknown.
    pub method: String,
    pub kind: String,
    pub description: String,
    /// The arguments it objected to, where the server says (Cyrus, and so
    /// Fastmail, lists them: `properties[3]`).
    pub arguments: Vec<String>,
}
impl MethodError {
    fn from_response(method: String, args: &Value) -> Self {
        Self {
            method,
            kind: args["type"].as_str().unwrap_or("serverFail").to_owned(),
            description: args["description"].as_str().unwrap_or_default().to_owned(),
            arguments: args["arguments"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a.as_str().map(str::to_owned))
                .collect(),
        }
    }
    /// Whether it is the error `kind`; servers differ in its case.
    pub fn is(&self, kind: &str) -> bool {
        self.kind.eq_ignore_ascii_case(kind)
    }
    /// As an error: `cannotCalculateChanges` is its own kind of error
    /// (`CannotCalculateChanges`), which callers answer with a full read.
    fn to_error(&self) -> anyhow::Error {
        if self.is("cannotCalculateChanges") {
            anyhow::Error::new(CannotCalculateChanges {
                method: self.method.clone(),
            })
        } else {
            anyhow::Error::new(self.clone())
        }
    }
}
impl std::fmt::Display for MethodError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.method.is_empty() {
            f.write_str(t!("sync-jmap-the-jmap-server-refused-the-request"))?;
        } else {
            f.write_str(&t!(
                "sync-jmap-the-jmap-server-refused-method",
                method = self.method
            ))?;
        }
        if !self.description.is_empty() {
            write!(f, ": {}", self.description)?;
        }
        write!(f, " ({}", self.kind)?;
        if !self.arguments.is_empty() {
            write!(f, ": {}", self.arguments.join(", "))?;
        }
        f.write_str(")")
    }
}
impl std::error::Error for MethodError {}

#[cfg(test)]
mod dpop_tests;
#[cfg(test)]
mod h2_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Events are read as they come; a stream that never ends one is cut
    /// off instead of growing in memory.
    #[test]
    fn event_streams_are_read_and_bounded() {
        let stop = std::sync::atomic::AtomicBool::new(false);
        let change = r#"{"@type":"StateChange","changed":{"A1":{"Email":"s2"}}}"#;
        let stream =
            format!(": ping\r\n\r\nevent: state\r\ndata: {change}\r\n\r\ndata: {change}\n\n");
        // Mail followed in A1, as `Session::heard` says for `Push::MAIL`.
        let mail_in_a1 = |d: &str| Heard {
            mail: state_change_for(d, "A1", &Push::MAIL),
            ..Default::default()
        };
        let mut heard = 0;
        read_events(
            stream.as_bytes(),
            &stop,
            &mail_in_a1,
            &Default::default(),
            &mut |_| {
                heard += 1;
                Ok(true)
            },
        )
        .unwrap();
        assert_eq!(heard, 2);
        // closeafter=state: the first change ends it.
        let mut heard = 0;
        read_events(
            stream.as_bytes(),
            &stop,
            &mail_in_a1,
            &Default::default(),
            &mut |_| {
                heard += 1;
                Ok(false)
            },
        )
        .unwrap();
        assert_eq!(heard, 1);
        let endless = "data: x\n".repeat(600_000);
        assert!(
            read_events(
                endless.as_bytes(),
                &stop,
                &mail_in_a1,
                &Default::default(),
                &mut |_| Ok(true)
            )
            .is_err()
        );
        let long_line = format!("data: {}", "x".repeat(2 << 20));
        assert!(
            read_events(
                long_line.as_bytes(),
                &stop,
                &mail_in_a1,
                &Default::default(),
                &mut |_| Ok(true)
            )
            .is_err()
        );
    }

    /// Work runs on no more threads than asked, and results keep the
    /// items' order.
    #[test]
    fn bounded_parallel_keeps_order_and_bound() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let running = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        let items: Vec<usize> = (0..40).collect();
        let out = bounded_parallel(&items, 3, |n| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(2));
            running.fetch_sub(1, Ordering::SeqCst);
            n * 2
        });
        assert_eq!(out, items.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert!(most.load(Ordering::SeqCst) <= 3);
        assert!(bounded_parallel(&[] as &[usize], 4, |n| *n).is_empty());
    }

    /// Responses are matched to calls by call id, not by order or name; an
    /// error answers its own call alone, and cannotCalculateChanges is its
    /// own error, which asks for a full read (RFC 8620 §3.4, §5.2).
    #[test]
    fn answers_match_calls_by_id_and_keep_each_result() {
        let calls = [
            ("Email/import", json!({})),
            ("EmailSubmission/set", json!({})),
            ("Email/changes", json!({})),
        ];
        let responses = [
            json!(["error", { "type": "cannotCalculateChanges" }, "c2"]),
            json!(["EmailSubmission/set", { "created": { "s": { "id": "S1" } } }, "c1"]),
            json!(["Email/set", { "updated": { "M1": null } }, "c1"]),
            json!(["Email/import", { "created": { "m": { "id": "M1" } } }, "c0"]),
            json!(["Email/get", { "list": [] }, "c9"]),
            json!(["Email/get", { "list": [] }, "c01"]),
        ];
        let out = answers(&calls, responses.to_vec());
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].value().unwrap()["created"]["m"]["id"], "M1");
        assert_eq!(out[1].value().unwrap()["created"]["s"]["id"], "S1");
        let e = out[2].value().unwrap_err();
        assert!(
            e.downcast_ref::<CannotCalculateChanges>().is_some(),
            "{e:#}"
        );
        assert!(must_resync(&e));
        // Other refusals stay MethodErrors, naming their method.
        let out = answers(
            &calls[..1],
            vec![json!(["error", { "type": "invalidArguments" }, "c0"])],
        );
        let e = out[0].value().unwrap_err();
        assert!(!must_resync(&e));
        assert!(e.to_string().contains("refused Email/import"), "{e}");
        // A call the server didn't answer.
        let out = answers(&calls[..1], Vec::new());
        assert!(out[0].value().is_err());
    }

    /// RFC 6570 templates as servers write them, with each operator, and
    /// values encoded as the operator asks (RFC 8620 §2).
    #[test]
    fn uri_templates_expand_every_operator() {
        let vars = [
            ("accountId", "u 1"),
            ("blobId", "B/2"),
            ("name", "a b.eml"),
            ("type", "text/plain"),
        ];
        assert_eq!(
            expand_template(
                "https://x/d/{accountId}/{blobId}/{name}?accept={type}",
                &vars
            ),
            "https://x/d/u%201/B%2F2/a%20b.eml?accept=text%2Fplain"
        );
        assert_eq!(
            expand_template("https://x/d{/accountId,blobId}{?name,type}", &vars),
            "https://x/d/u%201/B%2F2?name=a%20b.eml&type=text%2Fplain"
        );
        assert_eq!(
            expand_template("https://x/d?x=1{&type}", &vars),
            "https://x/d?x=1&type=text%2Fplain"
        );
        assert_eq!(
            expand_template("https://x/{+type}{#blobId}", &vars),
            "https://x/text/plain#B/2"
        );
        assert_eq!(
            expand_template("https://x/f{.name}{;accountId:1}", &vars),
            "https://x/f.a%20b.eml;accountId=u"
        );
        // Unknown variables drop out; text without braces is kept.
        assert_eq!(
            expand_template("https://x/{missing}{?missing}/y", &vars),
            "https://x//y"
        );
        assert_eq!(
            expand_template(
                "https://x/es?types={types}&closeafter={closeafter}&ping={ping}",
                &[
                    ("types", "Email,Mailbox"),
                    ("closeafter", "no"),
                    ("ping", "30")
                ]
            ),
            "https://x/es?types=Email%2CMailbox&closeafter=no&ping=30"
        );
    }

    /// A stream that goes silent is given up on after the silence allowed,
    /// rather than waited on for good, and `stop` ends it at once.
    #[test]
    fn silent_event_streams_end() {
        use std::io::Read as _;
        struct Silent;
        impl std::io::Read for Silent {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                std::thread::sleep(Duration::from_secs(60));
                Ok(0)
            }
        }
        let stop = std::sync::atomic::AtomicBool::new(false);
        let started = std::time::Instant::now();
        let mut reader = Watched::new(Silent, &stop, Duration::from_millis(1500));
        let e = reader.read(&mut [0; 16]).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(5));
        stop.store(true, std::sync::atomic::Ordering::Release);
        let mut reader = Watched::new(Silent, &stop, Duration::from_secs(600));
        assert_eq!(reader.read(&mut [0; 16]).unwrap(), 0);
        // What arrives is read through.
        let stop = std::sync::atomic::AtomicBool::new(false);
        let mut reader = Watched::new(&b"data: x\n\n"[..], &stop, Duration::from_secs(5));
        let mut all = String::new();
        reader.read_to_string(&mut all).unwrap();
        assert_eq!(all, "data: x\n\n");
    }

    /// Sign-in follows a redirect within the entered host's registrable
    /// domain only, over https, and an IP address only to itself.
    #[test]
    fn session_redirects_stay_within_the_domain() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        let ok = |a: &str, b: &str| session_redirect_allowed(&u(a), &u(b)).is_ok();
        let from = "https://fastmail.com/.well-known/jmap";
        assert!(ok(from, "https://api.fastmail.com/jmap/session"));
        assert!(ok(
            "https://www.example.co.uk/.well-known/jmap",
            "https://jmap.example.co.uk/s"
        ));
        assert!(!ok(from, "https://evil.example/jmap/session"));
        // Private suffixes count: one tenant isn't another.
        assert!(!ok(
            "https://x.github.io/.well-known/jmap",
            "https://y.github.io/s"
        ));
        assert!(ok(
            "https://x.github.io/.well-known/jmap",
            "https://x.github.io/s"
        ));
        assert!(!ok("https://a.co.uk/.well-known/jmap", "https://b.co.uk/s"));
        // IP addresses only to themselves.
        assert!(ok(
            "https://192.0.2.1/.well-known/jmap",
            "https://192.0.2.1:8443/s"
        ));
        assert!(!ok(
            "https://192.0.2.1/.well-known/jmap",
            "https://192.0.2.2/s"
        ));
        // Never down to http.
        let e = session_redirect_allowed(&u(from), &u("http://api.fastmail.com/s")).unwrap_err();
        assert!(e.to_string().contains("https"), "{e}");
        let e = session_redirect_allowed(&u(from), &u("https://evil.example/s")).unwrap_err();
        assert!(e.to_string().contains("evil.example"), "{e}");
    }

    #[test]
    fn writing_methods_are_known() {
        for m in [
            "Email/set",
            "Email/copy",
            "Email/import",
            "Blob/upload",
            "MDN/send",
            "Mailbox/set",
        ] {
            assert!(writes(m), "{m}");
        }
        for m in [
            "Email/get",
            "Email/query",
            "Email/changes",
            "Blob/get",
            "Email/parse",
        ] {
            assert!(!writes(m), "{m}");
        }
    }

    /// No more turns are out at once than the limit; a dropped turn frees
    /// its slot for a waiting one.
    #[test]
    fn slots_bound_what_runs_at_once() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let slots = Slots::new(2);
        let running = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let _turn = slots.take();
                    let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(5));
                    running.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        assert!(most.load(Ordering::SeqCst) <= 2);
        assert_eq!(*slots.free.lock().unwrap(), 2);
    }

    /// Result references keep calls in one request; creation ids don't.
    #[test]
    fn result_references_are_told_from_creation_ids() {
        assert!(uses_result_references(
            &json!({ "#ids": { "resultOf": "c0", "name": "Email/query", "path": "/ids" } })
        ));
        assert!(!uses_result_references(
            &json!({ "create": { "s": { "emailId": "#m" } } })
        ));
        assert!(!uses_result_references(
            &json!({ "onSuccessUpdateEmail": { "#s": { "keywords/$draft": null } } })
        ));
    }

    /// Snippets keep where their matches are, and read their entities.
    #[test]
    fn search_snippets_keep_their_marks() {
        let m = Marked::parse("…the <mark>fixture</mark> &amp; <mark>more</mark> &lt;3");
        assert_eq!(m.text, "…the fixture & more <3");
        let found: Vec<&str> = m.marks.iter().map(|r| &m.text[r.clone()]).collect();
        assert_eq!(found, ["fixture", "more"]);
        let unclosed = Marked::parse("a <mark>b");
        assert_eq!(unclosed.marks, vec![2..3]);
        assert!(Marked::parse("<mark></mark>x").marks.is_empty());
        // However much a server sends, what's kept is bounded.
        let flood = Marked::parse(&"<mark>a</mark> ".repeat(10_000));
        assert!(flood.marks.len() <= MAX_MARKS && flood.text.len() <= MAX_MARKED_TEXT + 4);
        let long = Marked::parse(&"é".repeat(10_000));
        assert!(long.text.len() <= MAX_MARKED_TEXT + 4);
    }

    /// The mail account's limits (RFC 8621 §1.3.1), with the RFC's floor
    /// for names and none where the server doesn't say.
    #[test]
    fn mail_limits_are_read() {
        let l = MailLimits::read(&json!({
            "maxMailboxesPerEmail": 1, "maxMailboxDepth": 3, "maxSizeMailboxName": 10,
            "maxSizeAttachmentsPerEmail": 1000, "mayCreateTopLevelMailbox": false,
        }));
        assert_eq!(l.max_mailboxes_per_email, Some(1));
        assert_eq!(l.max_mailbox_depth, Some(3));
        assert_eq!(l.max_size_mailbox_name, 100);
        assert_eq!(l.max_size_attachments_per_email, 1000);
        assert!(!l.may_create_top_level_mailbox);
        let none = MailLimits::read(&json!({ "maxMailboxesPerEmail": null }));
        assert_eq!(none.max_mailboxes_per_email, None);
        assert!(none.may_create_top_level_mailbox);
        assert_eq!(none.max_size_attachments_per_email, usize::MAX);
    }

    /// RFC 9404 §4.2: digests are the base64 of the hash.
    #[test]
    fn blob_digests_are_base64_hashes() {
        assert_eq!(
            blob_digest("sha-256", b"abc"),
            "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
        );
        assert_eq!(blob_digest("sha", b"abc"), "qZk+NkcGgWq6PiVxeFDCbJzQ2J0=");
    }

    /// RFC 8887 §4.3.5: a StateChange's pushState is kept to resume from.
    #[test]
    fn push_states_are_read() {
        assert_eq!(
            push_state_of(r#"{"@type":"StateChange","changed":{},"pushState":"p7"}"#).as_deref(),
            Some("p7")
        );
        assert_eq!(
            push_state_of(r#"{"@type":"StateChange","changed":{}}"#),
            None
        );
        assert_eq!(
            push_state_of(r#"{"@type":"Response","pushState":"x"}"#),
            None
        );
    }

    /// The account a session reads: the shared one chosen, else the
    /// sign-in's mail account, else (no mail) its calendars', contacts' or
    /// tasks' account.
    #[test]
    fn sessions_read_mail_or_what_else_there_is() {
        let mail = json!({
            "capabilities": { CORE: {}, MAIL: {}, CALENDARS: {} },
            "accounts": { "u1": { "accountCapabilities": { MAIL: {} } },
                          "u2": { "accountCapabilities": { MAIL: {} } } },
            "primaryAccounts": { MAIL: "u1", CALENDARS: "u1" },
        });
        assert_eq!(session_account(&mail, "").unwrap(), ("u1".into(), true));
        assert_eq!(session_account(&mail, "u2").unwrap(), ("u2".into(), true));
        assert!(session_account(&mail, "u9").is_err());
        let calendars = json!({
            "capabilities": { CORE: {}, CALENDARS: {}, CONTACTS: {} },
            "primaryAccounts": { CONTACTS: "c1", CALENDARS: "c2" },
        });
        assert_eq!(
            session_account(&calendars, "").unwrap(),
            ("c2".into(), false)
        );
        assert!(session_account(&calendars, "c2").is_err(), "no shared mail");
        // A primary account for a capability the server doesn't list.
        let stray = json!({ "capabilities": { CORE: {} }, "primaryAccounts": { CALENDARS: "c1" } });
        assert!(session_account(&stray, "").is_err());
        // Mail on the server, none for this sign-in, contacts kept.
        let no_mailbox = json!({
            "capabilities": { CORE: {}, MAIL: {}, CONTACTS: {} },
            "primaryAccounts": { CONTACTS: "k1" },
        });
        assert_eq!(
            session_account(&no_mailbox, "").unwrap(),
            ("k1".into(), false)
        );
    }

    /// A WebSocket on the session's own server (host and port) is known
    /// to speak what the session came over; another server isn't.
    #[test]
    fn websockets_on_the_sessions_server_are_told_apart() {
        let at = "https://jmap.example.com/.well-known/jmap";
        assert!(same_origin("wss://jmap.example.com/ws", at));
        assert!(same_origin("wss://jmap.example.com:443/ws", at));
        assert!(!same_origin("wss://jmap.example.com:8443/ws", at));
        assert!(!same_origin("wss://push.example.com/ws", at));
        assert!(!same_origin("", at));
    }

    /// RFC 8887 §4.3: a request's Response is its reply; a RequestError
    /// naming it is the server's problem; messages about other things, or
    /// other requests, aren't its answer. (A RequestError naming no
    /// request ends the connection in `link.rs`.)
    #[test]
    fn websocket_answers_are_matched_to_their_request() {
        let v = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        let response =
            v(r#"{"@type":"Response","requestId":"r1","methodResponses":[],"sessionState":"s"}"#);
        assert_eq!(
            socket_answer(response.clone(), "r1").unwrap().unwrap(),
            response
        );
        assert!(socket_answer(response, "r2").is_none());
        assert!(socket_answer(v(r#"{"@type":"StateChange","changed":{}}"#), "r1").is_none());
        let refused = socket_answer(
            v(r#"{"@type":"RequestError","requestId":"r1","status":400,"type":"urn:ietf:params:jmap:error:notRequest","detail":"Not a request"}"#),
            "r1",
        )
        .unwrap()
        .unwrap_err();
        assert!(
            format!("{refused:#}").contains("Not a request"),
            "{refused:#}"
        );
        let busy = socket_answer(
            v(r#"{"@type":"RequestError","requestId":"r1","status":429,"type":"urn:ietf:params:jmap:error:limit"}"#),
            "r1",
        )
        .unwrap()
        .unwrap_err();
        assert!(busy.to_string().starts_with("[THROTTLED]"), "{busy}");
        let signed_out = socket_answer(
            v(r#"{"@type":"RequestError","requestId":"r1","status":401}"#),
            "r1",
        )
        .unwrap()
        .unwrap_err();
        assert!(signed_out.downcast_ref::<AccessFailure>().is_some());
    }

    /// RFC 8620 §3.7, followed here for a server taking one call a
    /// request: a reference takes its value from the earlier answer it
    /// names, `*` over arrays; one that can't be followed fails its call.
    #[test]
    fn result_references_are_followed_here() {
        let earlier = answers(
            &[("Email/query", json!({})), ("Email/get", json!({}))],
            vec![
                json!(["Email/query", { "ids": ["a", "b"] }, "c0"]),
                json!(["Email/get", { "list": [{ "threadId": "T1" }, { "threadId": "T2" }] }, "c1"]),
            ],
        );
        let args = json!({
            "accountId": "u1",
            "#ids": { "resultOf": "c1", "name": "Email/get", "path": "/list/*/threadId" },
            "nested": [{ "#x": { "resultOf": "c0", "name": "Email/query", "path": "/ids/1" } }],
        });
        let resolved = resolve_references(&args, &earlier).unwrap();
        assert_eq!(resolved["ids"], json!(["T1", "T2"]));
        assert_eq!(resolved["nested"][0]["x"], "b");
        assert_eq!(resolved["accountId"], "u1");
        for bad in [
            json!({ "#ids": { "resultOf": "c9", "name": "Email/get", "path": "/list" } }),
            json!({ "#ids": { "resultOf": "c0", "name": "Email/get", "path": "/ids" } }),
            json!({ "#ids": { "resultOf": "c0", "name": "Email/query", "path": "/nothing" } }),
        ] {
            assert!(resolve_references(&bad, &earlier).is_none(), "{bad}");
        }
        assert_eq!(
            follow_pointer(&json!({ "a/b": { "~": 1 } }), "/a~1b/~0"),
            Some(json!(1))
        );
    }

    /// JMAP Essential's simplest profiles: what they refuse is told
    /// apart, and the page asked for is cut here from the whole list.
    #[test]
    fn pages_are_cut_here_where_the_server_cant() {
        let refused = |kind: &str| Answer {
            method: "Email/query".into(),
            responses: Vec::new(),
            error: Some(MethodError::from_response(
                "Email/query".into(),
                &json!({ "type": kind }),
            )),
        };
        let paged = json!({ "accountId": "u1", "limit": 2 });
        assert!(bare_refusal(
            "Email/query",
            &paged,
            &refused("invalidArguments")
        ));
        assert!(!bare_refusal(
            "Email/query",
            &paged,
            &refused("unsupportedFilter")
        ));
        assert!(!bare_refusal(
            "Email/query",
            &json!({}),
            &refused("invalidArguments")
        ));
        assert!(bare_refusal(
            "Email/get",
            &json!({ "properties": [] }),
            &refused("invalidArguments")
        ));
        assert!(!bare_refusal(
            "Blob/get",
            &json!({ "properties": [] }),
            &refused("invalidArguments")
        ));
        assert_eq!(
            bare_arguments(
                "Email/query",
                &json!({ "filter": 1, "position": 3, "anchor": "x" })
            ),
            json!({ "filter": 1 })
        );
        let page = |args: Value| {
            let mut a = answers(
                &[("Email/query", json!({}))],
                vec![json!(["Email/query", { "ids": ["a", "b", "c", "d", "e"] }, "c0"])],
            )
            .remove(0);
            page_here("Email/query", &args, &mut a);
            a
        };
        let v = page(json!({ "position": 1, "limit": 2 }));
        assert_eq!(v.value().unwrap()["ids"], json!(["b", "c"]));
        assert_eq!(v.value().unwrap()["total"], 5);
        let v = page(json!({ "anchor": "c", "anchorOffset": 1, "limit": 10 }));
        assert_eq!(v.value().unwrap()["ids"], json!(["d", "e"]));
        assert_eq!(v.value().unwrap()["position"], 3);
        let v = page(json!({ "position": -2 }));
        assert_eq!(v.value().unwrap()["ids"], json!(["d", "e"]));
        let lost = page(json!({ "anchor": "z" }));
        assert!(anchor_lost(&lost.value().unwrap_err()));
    }

    /// draft-ietf-jmap-rest: the call's address from the template, each
    /// value percent-encoded; its answer names no call.
    #[test]
    fn rest_calls_fill_their_address() {
        let url = rest_address(
            "https://jmap.example/api/<methodCall>?using=<using>&accountId={accountId}&ids=<ids>&odd=<filter>",
            "ContactCard/get",
            &json!(["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:contacts"]),
            &json!({ "accountId": "u 1&x", "ids": ["a", 2, true], "filter": { "x": 1 } }),
        );
        assert_eq!(
            url,
            "https://jmap.example/api/ContactCard/get?using=urn%3Aietf%3Aparams%3Ajmap%3Acore%2Curn%3Aietf%3Aparams%3Ajmap%3Acontacts&accountId=u%201%26x&ids=a%2C2%2Ctrue&odd="
        );
        let got = answers(
            &[("Core/echo", json!({}))],
            vec![json!(["Core/echo", { "hi": 1 }, ""])],
        );
        assert_eq!(got[0].value().unwrap()["hi"], 1);
    }

    /// The debug capability's log lines: the most severe kept, bounded.
    #[test]
    fn server_log_lines_are_bounded() {
        let mut logs: Vec<Value> = (0..100)
            .map(|i| json!({ "level": "info", "message": format!("line {i}") }))
            .collect();
        logs.push(json!({ "level": "error", "message": format!("bad\u{7}{}", "x".repeat(1000)) }));
        let kept = log_lines(&Value::Array(logs));
        assert_eq!(kept.len(), MAX_LOG_LINES);
        assert!(
            kept[0].starts_with("error: bad") && kept[0].len() < 320,
            "{}",
            kept[0]
        );
        assert!(!kept[0].contains('\u{7}'));
    }

    /// RFC 8620 §5.5: only `anchorNotFound` sends a page back to its
    /// position.
    #[test]
    fn lost_anchors_are_told_apart() {
        let error = |kind: &str| {
            MethodError::from_response("Email/query".into(), &json!({ "type": kind })).to_error()
        };
        assert!(anchor_lost(&error("anchorNotFound")));
        assert!(!anchor_lost(&error("invalidArguments")));
    }

    #[test]
    fn session_urls() {
        assert_eq!(
            session_url("api.fastmail.com", 443),
            "https://api.fastmail.com/.well-known/jmap"
        );
        assert_eq!(
            session_url("mail.example.com", 8443),
            "https://mail.example.com:8443/.well-known/jmap"
        );
    }

    #[test]
    fn identities_cover_their_addresses() {
        let one = Identity {
            id: "1".into(),
            email: "Ana@Example.com".into(),
            ..Default::default()
        };
        assert!(one.covers("ana@example.com"));
        assert!(!one.covers("bo@example.com"));
        let domain = Identity {
            email: "*@example.com".into(),
            ..one
        };
        assert!(domain.covers("bo@EXAMPLE.com"));
        assert!(!domain.covers("bo@example.org"));
    }

    #[test]
    fn refusals_name_the_method_and_arguments() {
        let e = MethodError::from_response(
            "Email/get".into(),
            &json!({ "type": "invalidArguments", "arguments": ["properties[19]"] }),
        );
        assert_eq!(
            e.to_string(),
            "The JMAP server refused Email/get (invalidArguments: properties[19])"
        );
        assert!(e.is("InvalidArguments"));
        let e = MethodError::from_response(
            String::new(),
            &json!({ "type": "forbidden", "description": "No" }),
        );
        assert_eq!(
            e.to_string(),
            "The JMAP server refused the request: No (forbidden)"
        );
    }

    #[test]
    fn state_changes_name_the_account() {
        let data = r#"{"@type":"StateChange","changed":{"u1":{"Email":"s2"}}}"#;
        let mail = Push::MAIL;
        assert!(state_change_for(data, "u1", &mail));
        assert!(!state_change_for(data, "u2", &mail));
        let calendar = r#"{"changed":{"u1":{"CalendarEvent":"x"}}}"#;
        assert!(!state_change_for(calendar, "u1", &mail));
        let events = Push {
            types: vec!["CalendarEvent".into()],
            close_after_state: true,
            pim: false,
        };
        assert!(state_change_for(calendar, "u1", &events));
        assert!(!state_change_for(data, "u1", &events));
        let all = Push {
            types: vec!["*".into()],
            close_after_state: false,
            pim: false,
        };
        assert!(state_change_for(calendar, "u1", &all));
        assert!(!state_change_for("not json", "u1", &mail));
    }

    #[test]
    fn emails_read_their_listing() {
        let e: Email = serde_json::from_value(json!({
            "id": "M1",
            "mailboxIds": { "inbox": true },
            "keywords": { "$Seen": true, "work": true },
            "receivedAt": "2026-10-24T10:00:00Z",
            "from": [{ "name": "Ana", "email": "ana@example.com" }],
            "header:List-Unsubscribe:asURLs": ["mailto:u@x", "https://x/u"],
        }))
        .unwrap();
        assert!(e.has_keyword("$seen"));
        assert!(e.in_mailbox("inbox"));
        assert_eq!(e.time(), 1_792_836_000);
        assert_eq!(addresses(&e.from), "Ana <ana@example.com>");
        assert_eq!(e.unsubscribe(), "<mailto:u@x>, <https://x/u>");
        assert_eq!(utc_date(1_792_836_000), "2026-10-24T10:00:00Z");
    }

    /// The principals capability goes with a mailbox call only where it's
    /// about the mailbox's sharing.
    #[test]
    fn mailbox_calls_name_sharing_only_where_they_share() {
        assert!(names_share_with(
            &json!({ "ids": ["w"], "properties": ["id", "shareWith"] })
        ));
        assert!(names_share_with(
            &json!({ "update": { "w": { "shareWith/P1": null } } })
        ));
        assert!(names_share_with(
            &json!({ "update": { "w": { "shareWith": {} } } })
        ));
        assert!(!names_share_with(
            &json!({ "ids": null, "properties": ["id", "name"] })
        ));
        assert!(!names_share_with(
            &json!({ "update": { "w": { "name": "shareWith" } } })
        ));
    }
}
