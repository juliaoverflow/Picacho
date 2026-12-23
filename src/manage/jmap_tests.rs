// A JMAP server over loopback TLS, small but by the RFCs, exercises the
// production backend without a real account.
use super::protocol_tests::{backend, tls_fixture};
use super::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const MESSAGE: &[u8] = b"From: Sophie Chen <sophie@example.com>\r\nTo: qa@example.com\r\nSubject: Over JMAP\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <jmap-1@example.com>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nHello from the local JMAP fixture.\r\n";

#[derive(Clone)]
struct Message {
    id: String,
    blob: String,
    mailboxes: Vec<String>,
    keywords: Vec<String>,
    subject: String,
    received: String,
}

#[derive(Default)]
struct Server {
    port: u16,
    emails: Vec<Message>,
    blobs: HashMap<String, Vec<u8>>,
    state: u64,
    /// (state, id, destroyed) for each change.
    log: Vec<(u64, String, bool)>,
    /// Method names called, in order.
    calls: Vec<String>,
    /// Envelopes of submitted messages: (identity, from, recipients).
    sent: Vec<(String, String, Vec<String>)>,
    next: u64,
    /// Sieve scripts: (id, name, blob id, active).
    scripts: Vec<(String, String, String, bool)>,
    /// A method refused as Cyrus does, naming an argument.
    refuse: Option<&'static str>,
    /// Newer features: submission extensions (DSN, REQUIRETLS,
    /// FUTURERELEASE), an away reply in place of Sieve, a shared account
    /// (`u2`), search snippets.
    modern: bool,
    /// Each submission's whole envelope.
    envelopes: Vec<Value>,
    /// The away reply (VacationResponse's singleton).
    vacation: Value,
    /// The session state responses name; changing it makes the client
    /// read the session again.
    session_state: String,
    /// How many times the session resource was read.
    session_reads: usize,
    /// Email/query states and Email/queryChanges: each query's results by
    /// the state it was answered in.
    query_changes: bool,
    queries: HashMap<String, Vec<String>>,
    /// Calendar events and contact cards (JSON objects by id), and
    /// submissions' undo states.
    events: Vec<Value>,
    cards: Vec<Value>,
    undo: HashMap<String, String>,
    /// Calendars' and contacts' states (`CalendarEvent/changes`,
    /// `ContactCard/changes`): each change with its state, (kind, id,
    /// destroyed), kind `e` or `k`. Off: those methods are unknown.
    dav_changes: bool,
    dav_state: u64,
    dav_log: Vec<(u64, char, String, bool)>,
    /// The most results one /query returns, as a server's own limit.
    query_limit: usize,
    /// Blob ids downloaded, in order.
    downloads: Vec<String>,
    /// The session's maxObjectsInGet and maxObjectsInSet, where set (0:
    /// 100); calls naming more are refused with `requestTooLarge`.
    max_objects: usize,
    /// Where /.well-known/jmap redirects (a 307), if anywhere; the session
    /// is then at /jmap/session.
    session_redirect: Option<String>,
    /// Where the session says downloads are, if not this server's name
    /// (another domain, as Fastmail's are).
    download_base: Option<String>,
    /// Where downloads redirect, by blob id: the address a 302 names.
    blob_redirects: HashMap<String, String>,
    /// The Authorization header each /cdn/ request came with.
    cdn_auth: Vec<String>,
    /// Paths requested, in order.
    paths: Vec<String>,
    /// Mailboxes as `Mailbox/set` left them, where it was used (else the
    /// fixed `mailboxes()`).
    boxes: Option<Vec<Value>>,
    /// Identities added after `id1`; the Identity state is `i<count>`.
    extra_identities: Vec<Value>,
    /// ParticipantIdentity/get names one address (else unknownMethod).
    participant_identities: bool,
    /// Each CalendarEvent/set: (sendSchedulingMessages, the participants'
    /// scheduleAgents).
    scheduling: Vec<(bool, Vec<String>)>,
    /// The mail account's capability (RFC 8621 §1.3.1), where set.
    mail_caps: Option<Value>,
    /// Read receipts the server sent (MDN/send's MDN objects).
    mdns: Vec<Value>,
    /// The Sieve capability's maxSizeScript, where set (else 64 KiB).
    sieve_max_size: Option<usize>,
    /// Quota: the bytes used (else 2048) and the Quota state.
    quota_used: Option<u64>,
    quota_state: u64,
    /// Blob/get answers with a digest that doesn't match.
    bad_digest: bool,
    /// Calendar/set shareWith and Principal/set patches, as sent.
    shared_with: Vec<Value>,
    /// Calendars' and address books' `shareWith` as kept, by `kind/id`
    /// (missing: null, shared with no one).
    shares: HashMap<String, Value>,
    /// Principal/query is unknown: the directory is read whole.
    no_principal_query: bool,
    /// JMAP for Tasks, in the modern session: its task lists and tasks.
    tasks_on: bool,
    task_lists: Vec<Value>,
    tasks: Vec<Value>,
    /// The Task state and each change since: (state, id, destroyed).
    task_state: u64,
    task_log: Vec<(u64, String, bool)>,
    /// The account's mayCreateTaskList, where said.
    may_create_task_list: Option<bool>,
    /// TaskNotifications not yet destroyed.
    task_notifications: Vec<Value>,
    /// Push subscriptions (RFC 8620 §7.2), as created and updated.
    push: Vec<Value>,
    /// The server checks S/MIME signatures (RFC 9219) and signs pushes
    /// with a VAPID key (RFC 9749), in the modern session.
    smime_and_vapid: bool,
    /// Unreachable: connections are closed as soon as they're made.
    offline: bool,
    /// Another's account (`u4`, Bo's) sharing calendars, task lists and
    /// address books with the sign-in, in the modern session.
    shared_dav: Option<SharedDav>,
    /// /query anchors asked for (RFC 8620 §5.5), in order.
    anchors: Vec<String>,
    /// The session offers JMAP over WebSocket (RFC 8887) at `/ws`, which
    /// pushes there where `ws_push` says; requests over it, and over HTTP.
    websocket_api: bool,
    ws_push: bool,
    /// WebSockets opened, and the WebSocketPushEnable messages sent.
    ws_connections: usize,
    ws_push_enables: Vec<Value>,
    ws_requests: usize,
    http_requests: usize,
    /// A RequestError (RFC 8887 §4.3.4) for the next WebSocket request.
    ws_refuse: bool,
    /// The modern session without mail: calendars and contacts alone.
    no_mail: bool,
    /// /set calls are refused with `stateMismatch` where their `ifInState`
    /// isn't the type's state now (Email, Mailbox, Identity, SieveScript,
    /// VacationResponse).
    states_checked: bool,
    /// Each /set's `ifInState`, by method, as sent.
    if_in_state: Vec<(String, Value)>,
    /// Email/set creations refused as described wrongly (RFC 8621 §4.6),
    /// as a strict server would.
    refuse_parts: bool,
    /// The SieveScript and VacationResponse states, moved by each /set.
    sieve_state: u64,
    vacation_state: u64,
    /// Identities changed since the first read (by Identity/set or
    /// elsewhere), each moving the Identity state on, with what changed.
    identity_edits: Vec<(String, Value)>,
    /// Changes to the mailboxes after the first (`mailbox_state`).
    mailbox_moves: u64,
    /// Identities created or changed, in order, as Identity/changes
    /// reports them (`sync_identity_log`), and how many of
    /// `extra_identities` and `identity_edits` it holds.
    identity_log: Vec<String>,
    identity_logged: (usize, usize),
    /// Conversations of more than one message: thread id by message id
    /// (else each message is its own, `T<id>`).
    threads: HashMap<String, String>,
    /// Each Email/query's arguments, as sent.
    email_queries: Vec<Value>,
    /// The modern session says who owns the accounts shared with the
    /// sign-in (RFC 9670 §1.5.2): Bo (`P1`) owns `u2` and `u4`.
    owners_said: bool,
    /// The modern session has JMAP for Sieve Scripts beside its away
    /// reply (VacationResponse); with `sieve_no_dates`, without Sieve's
    /// `date` and `relational`.
    sieve_on: bool,
    sieve_no_dates: bool,
    /// The modern session's submissions also take MT-PRIORITY, SUBMITTER,
    /// MTRK, RRVS and CONPERM.
    more_extensions: bool,
    /// The modern session snoozes mail itself (the snooze extension), and
    /// each Email/set's `snoozed`, by message id.
    snooze_on: bool,
    snoozes: Vec<(String, Value)>,
    /// The modern session as a JMAP Essential server has it: one call a
    /// request, no download or upload address (draft-ietf-jmap-essential).
    essential: bool,
    /// /query refuses paging and /get `properties` with invalidArguments,
    /// as JMAP Essential's simplest profiles do.
    refuse_paging: bool,
    /// The modern session without `apiUrl`, its calls REST ones to
    /// `/rest/<methodCall>` (draft-ietf-jmap-rest), answered without call
    /// ids; the paths asked.
    rest: bool,
    rest_paths: Vec<String>,
    /// The modern session keeps files (draft-ietf-jmap-filenode): its
    /// nodes, a `documents` directory first.
    files_on: bool,
    nodes: Vec<Value>,
    /// CalendarPreferences' singleton, where the server has it (a second
    /// calendar, `c2`, then too); participant identities kept by
    /// ParticipantIdentity/set; calendar event notifications for /query.
    calendar_prefs: Option<Value>,
    identities_kept: Vec<Value>,
    event_notifications: Vec<Value>,
}

/// What `u4` shares, and what was written there.
#[derive(Default)]
struct SharedDav {
    calendars: Vec<Value>,
    events: Vec<Value>,
    task_lists: Vec<Value>,
    tasks: Vec<Value>,
    books: Vec<Value>,
    cards: Vec<Value>,
    /// Each /set there, as sent.
    sets: Vec<(String, Value)>,
    /// Its state: one counter for everything, moved by each /set.
    state: u64,
}

impl SharedDav {
    /// One method in `u4` (the fake keeps it simple: no paging, every
    /// /changes says nothing changed).
    fn method(&mut self, name: &str, args: &Value) -> Value {
        let state = format!("u4s{}", self.state);
        let (kind, op) = name.split_once('/').unwrap_or_default();
        let objects = match kind {
            "Calendar" => &mut self.calendars,
            "CalendarEvent" => &mut self.events,
            "TaskList" => &mut self.task_lists,
            "Task" => &mut self.tasks,
            "AddressBook" => &mut self.books,
            "ContactCard" => &mut self.cards,
            _ => return json!({ "type": "unknownMethod" }),
        };
        match op {
            "get" => {
                let list: Vec<&Value> = match args["ids"].as_array() {
                    Some(ids) => objects.iter().filter(|o| ids.contains(&o["id"])).collect(),
                    None => objects.iter().collect(),
                };
                json!({ "accountId": "u4", "list": list, "state": state, "notFound": [] })
            }
            "query" => {
                let ids: Vec<&Value> = objects.iter().map(|o| &o["id"]).collect();
                json!({ "accountId": "u4", "ids": ids, "total": ids.len(), "queryState": state })
            }
            "changes" => {
                json!({ "accountId": "u4", "oldState": args["sinceState"], "newState": state,
                "hasMoreChanges": false, "created": [], "updated": [], "destroyed": [] })
            }
            "set" => {
                self.sets.push((name.to_owned(), args.clone()));
                let mut created = serde_json::Map::new();
                for (cid, o) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("N{}", objects.len() + 1);
                    let mut o = o.clone();
                    o["id"] = json!(id);
                    objects.push(o);
                    created.insert(cid.clone(), json!({ "id": id }));
                }
                let mut updated = serde_json::Map::new();
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    if let Some(o) = objects.iter_mut().find(|o| o["id"] == id.as_str()) {
                        for (k, v) in patch.as_object().into_iter().flatten() {
                            o[k] = v.clone();
                        }
                        updated.insert(id.clone(), Value::Null);
                    }
                }
                let gone: Vec<Value> = args["destroy"].as_array().cloned().unwrap_or_default();
                objects.retain(|o| !gone.contains(&o["id"]));
                self.state += 1;
                json!({ "accountId": "u4", "oldState": state, "newState": format!("u4s{}", self.state),
                    "created": created, "updated": updated, "destroyed": gone,
                    "notCreated": {}, "notUpdated": {}, "notDestroyed": {} })
            }
            _ => json!({ "type": "unknownMethod" }),
        }
    }
}

/// Checks an Email/set creation as RFC 8621 §4.6 has it, as a strict
/// server does: the reason it would be refused, if any.
fn check_made_from_parts(e: &Value) -> Result<(), String> {
    let e = e.as_object().ok_or("not an object")?;
    for key in ["headers", "textBody", "htmlBody", "attachments"] {
        if e.contains_key(key) {
            return Err(format!("{key} with bodyStructure"));
        }
    }
    let mut names = Vec::new();
    for key in e.keys() {
        if let Some(rest) = key.strip_prefix("header:") {
            let name = rest.split(':').next().unwrap().to_ascii_lowercase();
            if name.starts_with("content-") {
                return Err(format!("{key} on the message"));
            }
            if names.contains(&name) {
                return Err(format!("{key} twice"));
            }
            names.push(name);
        }
    }
    fn part(p: &Value, values: &Value, above: &[String]) -> Result<(), String> {
        let p = p.as_object().ok_or("part not an object")?;
        if p.contains_key("headers") {
            return Err("headers on a part".into());
        }
        for key in p.keys() {
            if let Some(rest) = key.strip_prefix("header:") {
                let name = rest.split(':').next().unwrap().to_ascii_lowercase();
                if name == "content-transfer-encoding" || above.contains(&name) {
                    return Err(format!("{key} on a part"));
                }
            }
        }
        match (p.get("partId"), p.get("blobId")) {
            (Some(id), None) => {
                if p.contains_key("charset") || p.contains_key("size") {
                    return Err("charset or size with partId".into());
                }
                if values.get(id.as_str().unwrap_or_default()).is_none() {
                    return Err("partId without its value".into());
                }
            }
            (None, Some(_)) => {}
            (None, None) => {
                for sub in p["subParts"].as_array().ok_or("a part without content")? {
                    part(sub, values, above)?;
                }
            }
            _ => return Err("partId and blobId".into()),
        }
        Ok(())
    }
    part(
        e.get("bodyStructure").ok_or("no bodyStructure")?,
        &e["bodyValues"],
        &names,
    )
}

/// A message's source as a server writes it from its parts (RFC 8621
/// §4.6): its headers, then its parts, texts in UTF-8, blobs in base64.
fn made_from_parts(blobs: &HashMap<String, Vec<u8>>, e: &Value) -> Vec<u8> {
    fn headers(out: &mut String, o: &Value) {
        for (k, v) in o.as_object().unwrap() {
            let Some(rest) = k.strip_prefix("header:") else {
                continue;
            };
            let name = rest.split(':').next().unwrap();
            let values: Vec<&str> = match v.as_array() {
                Some(all) => all.iter().filter_map(Value::as_str).collect(),
                None => v.as_str().into_iter().collect(),
            };
            for value in values {
                out.push_str(&format!("{name}:{value}\r\n"));
            }
        }
    }
    fn part(
        out: &mut String,
        p: &Value,
        values: &Value,
        blobs: &HashMap<String, Vec<u8>>,
        n: &mut usize,
    ) {
        use base64::Engine as _;
        headers(out, p);
        let kind = p["type"].as_str().unwrap_or("text/plain");
        let mut disposition = String::new();
        if let Some(d) = p["disposition"].as_str() {
            disposition = format!("Content-Disposition: {d}");
            if let Some(name) = p["name"].as_str() {
                disposition.push_str(&format!("; filename=\"{name}\""));
            }
            disposition.push_str("\r\n");
        }
        if let Some(cid) = p["cid"].as_str() {
            disposition.push_str(&format!("Content-ID: <{cid}>\r\n"));
        }
        if let Some(subs) = p["subParts"].as_array() {
            *n += 1;
            let boundary = format!("part-{n}");
            out.push_str(&format!(
                "Content-Type: {kind}; boundary=\"{boundary}\"\r\n{disposition}\r\n"
            ));
            for sub in subs {
                out.push_str(&format!("--{boundary}\r\n"));
                part(out, sub, values, blobs, n);
                out.push_str("\r\n");
            }
            out.push_str(&format!("--{boundary}--\r\n"));
        } else if let Some(id) = p["partId"].as_str() {
            out.push_str(&format!(
                "Content-Type: {kind}; charset=utf-8\r\n{disposition}Content-Transfer-Encoding: 8bit\r\n\r\n"
            ));
            out.push_str(&values[id]["value"].as_str().unwrap().replace('\n', "\r\n"));
        } else {
            let blob = &blobs[p["blobId"].as_str().unwrap()];
            let charset = p["charset"]
                .as_str()
                .map(|c| format!("; charset={c}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "Content-Type: {kind}{charset}\r\n{disposition}Content-Transfer-Encoding: base64\r\n\r\n"
            ));
            out.push_str(&base64::engine::general_purpose::STANDARD.encode(blob));
            out.push_str("\r\n");
        }
    }
    let mut out = String::new();
    headers(&mut out, e);
    out.push_str("MIME-Version: 1.0\r\n");
    part(
        &mut out,
        &e["bodyStructure"],
        &e["bodyValues"],
        blobs,
        &mut 0,
    );
    out.into_bytes()
}

const AUTH: &str = "Basic cWFAZXhhbXBsZS5jb206Zml4dHVyZS1wYXNzd29yZA=="; // qa@example.com:fixture-password
/// An OAuth access token the server accepts too.
const TOKEN: &str = "Bearer fixture-token";

impl Server {
    fn state_name(&self) -> String {
        if self.session_state.is_empty() {
            "s1".into()
        } else {
            self.session_state.clone()
        }
    }
    /// The session resource with the newer features (`modern`).
    fn modern_session(&self, base: &str) -> Value {
        let account = json!({
            "urn:ietf:params:jmap:mail": {},
            "urn:ietf:params:jmap:submission": {
                "maxDelayedSend": 86400,
                "submissionExtensions": { "DSN": [], "REQUIRETLS": [], "FUTURERELEASE": ["86400"], "DELIVERBY": ["600"] },
            },
            "urn:ietf:params:jmap:vacationresponse": {},
            "urn:ietf:params:jmap:mdn": {},
            "urn:ietf:params:jmap:blob": { "maxSizeBlobSet": 1000, "supportedDigestAlgorithms": ["sha", "sha-256"] },
        });
        // RFC 9670 §1.5.1: the sign-in's own principal.
        let mut own = account.clone();
        own["urn:ietf:params:jmap:principals"] = json!({ "currentUserPrincipalId": "P0" });
        json!({
            "capabilities": {
                "urn:ietf:params:jmap:core": {
                    "maxObjectsInGet": self.object_limit(), "maxObjectsInSet": self.object_limit(),
                    "maxCallsInRequest": 2, "maxSizeRequest": 1_000_000,
                },
                "urn:ietf:params:jmap:mail": {},
                "urn:ietf:params:jmap:submission": {},
                "urn:ietf:params:jmap:vacationresponse": {},
                "urn:ietf:params:jmap:calendars": {},
                "urn:ietf:params:jmap:contacts": {},
                "urn:ietf:params:jmap:mdn": {},
                "urn:ietf:params:jmap:blob": {},
                "urn:ietf:params:jmap:principals": {},
            },
            "accounts": {
                "u1": { "name": "qa@example.com", "isPersonal": true, "accountCapabilities": own },
                "u2": { "name": "Team", "isPersonal": false, "accountCapabilities": account },
                "u3": { "name": "Archive", "isPersonal": false, "isReadOnly": true, "accountCapabilities": account },
            },
            "primaryAccounts": {
                "urn:ietf:params:jmap:mail": "u1",
                "urn:ietf:params:jmap:calendars": "u1",
                "urn:ietf:params:jmap:contacts": "u1",
                "urn:ietf:params:jmap:principals": "u1",
            },
            "username": "qa@example.com",
            "apiUrl": format!("{base}/api"),
            "downloadUrl": format!("{base}/download/{{accountId}}/{{blobId}}/{{name}}?type={{type}}"),
            "uploadUrl": format!("{base}/upload/{{accountId}}/"),
            "state": self.state_name(),
        })
    }
    /// The directory (RFC 9670 §2): Bo first, the sign-in itself (P0),
    /// Cy, a meeting room, and a group.
    fn principals() -> Vec<Value> {
        vec![
            json!({ "id": "P1", "type": "individual", "name": "Bo Lindqvist", "email": "bo@example.se",
                    "accounts": { "u2": {} } }),
            json!({ "id": "P0", "type": "individual", "name": "QA", "email": "qa@example.com", "accounts": {} }),
            json!({ "id": "P2", "type": "individual", "name": "Cy Twombly", "email": "cy@example.net", "accounts": {} }),
            json!({ "id": "R1", "type": "location", "name": "Cypress Room", "email": "cypress@example.com" }),
            json!({ "id": "G1", "type": "group", "name": "Cyclists", "email": "not an address" }),
        ]
    }
    /// Whether a /set patches `shareWith` (RFC 9670 §3).
    fn shares_something(args: &Value) -> bool {
        args["update"].as_object().is_some_and(|u| {
            u.values().any(|p| {
                p.as_object()
                    .is_some_and(|p| p.keys().any(|k| k.starts_with("shareWith")))
            })
        })
    }
    /// `m1` until Mailbox/set changes the mailboxes, then on from `m2`
    /// with each change (`mailbox_moves`).
    fn mailbox_state(&self) -> String {
        match &self.boxes {
            None => "m1".into(),
            Some(_) => format!("m{}", 2 + self.mailbox_moves),
        }
    }
    fn identity_state(&self) -> String {
        format!("i{}", self.identity_log.len())
    }
    /// Logs identities added or edited since the last call (by Identity/set
    /// or by a test, elsewhere).
    fn sync_identity_log(&mut self) {
        let (extras, edits) = self.identity_logged;
        for i in &self.extra_identities[extras..] {
            self.identity_log.push(i["id"].as_str().unwrap().to_owned());
        }
        for (id, _) in &self.identity_edits[edits..] {
            self.identity_log.push(id.clone());
        }
        self.identity_logged = (self.extra_identities.len(), self.identity_edits.len());
    }
    /// A data type's state now, as its /get gives it, for checking
    /// `ifInState` (`states_checked`).
    fn type_state(&self, method: &str) -> Option<String> {
        Some(match method.split('/').next()? {
            "Email" => self.state.to_string(),
            "Mailbox" => self.mailbox_state(),
            "Identity" => self.identity_state(),
            "SieveScript" => format!("v{}", self.sieve_state),
            "VacationResponse" => format!("vr{}", self.vacation_state),
            _ => return None,
        })
    }
    fn object_limit(&self) -> usize {
        if self.max_objects == 0 {
            100
        } else {
            self.max_objects
        }
    }
    /// RFC 8620 §5.1, §5.3: a call naming more objects than the session
    /// allows is refused.
    fn too_many_objects(&self, args: &Value) -> bool {
        let count = |v: &Value| match v {
            Value::Array(a) => a.len(),
            Value::Object(o) => o.len(),
            _ => 0,
        };
        ["ids", "create", "update", "destroy", "blobIds", "emailIds"]
            .iter()
            .any(|k| count(&args[*k]) > self.object_limit())
    }
    fn touch(&mut self, id: &str, destroyed: bool) {
        self.state += 1;
        self.log.push((self.state, id.to_owned(), destroyed));
    }
    fn mailboxes() -> Value {
        json!([
            { "id": "i", "name": "Inbox", "role": "inbox", "parentId": null },
            { "id": "s", "name": "Sent", "role": "sent", "parentId": null },
            { "id": "d", "name": "Drafts", "role": "drafts", "parentId": null },
            { "id": "t", "name": "Trash", "role": "trash", "parentId": null },
            { "id": "w", "name": "Work", "role": null, "parentId": null },
        ])
    }
    /// A header of a message's source, if it has one.
    fn header(blobs: &HashMap<String, Vec<u8>>, m: &Message, name: &str) -> Option<String> {
        use mailparse::MailHeaderMap;
        let raw = blobs.get(&m.blob)?;
        let (headers, _) = mailparse::parse_headers(raw).ok()?;
        headers.get_first_value(name)
    }
    fn ids_in(text: Option<String>) -> Value {
        match text {
            Some(t) => json!(
                t.split_whitespace()
                    .map(|i| i.trim_matches(['<', '>']))
                    .collect::<Vec<_>>()
            ),
            None => Value::Null,
        }
    }
    fn email_json(blobs: &HashMap<String, Vec<u8>>, m: &Message) -> Value {
        let mut v = Self::email_json_alone(m);
        // What its source says of the thread and automatic answers.
        v["inReplyTo"] = Self::ids_in(Self::header(blobs, m, "In-Reply-To"));
        v["references"] = Self::ids_in(Self::header(blobs, m, "References"));
        if let Some(auto) = Self::header(blobs, m, "Auto-Submitted") {
            v["header:Auto-Submitted:asText"] = json!(auto);
        }
        v
    }
    fn email_json_alone(m: &Message) -> Value {
        let keywords: serde_json::Map<String, Value> = m
            .keywords
            .iter()
            .map(|k| (k.clone(), json!(true)))
            .collect();
        let mailboxes: serde_json::Map<String, Value> = m
            .mailboxes
            .iter()
            .map(|k| (k.clone(), json!(true)))
            .collect();
        json!({
            "id": m.id, "blobId": m.blob, "threadId": format!("T{}", m.id),
            "mailboxIds": mailboxes, "keywords": keywords, "size": 300,
            "receivedAt": m.received, "subject": m.subject,
            "from": [{ "name": "Sophie Chen", "email": "sophie@example.com" }],
            "to": [{ "name": null, "email": "qa@example.com" }],
            "messageId": [format!("{}@example.com", m.id)],
            "preview": "Hello from the local JMAP fixture.",
            // A subject saying so stands for mail carrying a file.
            "hasAttachment": m.subject.starts_with("With attachment"),
            "header:List-Unsubscribe:asURLs": ["https://example.com/unsubscribe"],
            "header:List-Unsubscribe-Post:asText": "List-Unsubscribe=One-Click",
        })
    }
    fn matches(blobs: &HashMap<String, Vec<u8>>, m: &Message, f: &Value) -> bool {
        if f.is_null() {
            return true;
        }
        if let Some(op) = f["operator"].as_str() {
            let mut each = f["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| Self::matches(blobs, m, c));
            return match op {
                "AND" => each.all(|x| x),
                "OR" => each.any(|x| x),
                _ => !each.any(|x| x),
            };
        }
        let mut ok = true;
        if let Some(id) = f["inMailbox"].as_str() {
            ok &= m.mailboxes.iter().any(|b| b == id);
        }
        if let Some(ids) = f["inMailboxOtherThan"].as_array() {
            ok &= m.mailboxes.iter().any(|b| !ids.iter().any(|i| i == b));
        }
        if let Some(k) = f["hasKeyword"].as_str() {
            ok &= m.keywords.iter().any(|x| x == k);
        }
        if let Some(k) = f["notKeyword"].as_str() {
            ok &= !m.keywords.iter().any(|x| x == k);
        }
        if let Some(t) = f["text"].as_str() {
            ok &= m.subject.to_lowercase().contains(t);
        }
        // RFC 8621 §4.4.1: the header is there, containing the value.
        if let Some(h) = f["header"].as_array() {
            let name = h[0].as_str().unwrap();
            let found = Self::header(blobs, m, name);
            ok &= match h.get(1).and_then(Value::as_str) {
                Some(value) => found.is_some_and(|f| f.contains(value)),
                None => found.is_some(),
            };
        }
        ok
    }
    fn method(&mut self, name: &str, args: &Value, earlier: &[Value]) -> Vec<(String, Value)> {
        self.calls.push(name.to_owned());
        self.sync_identity_log();
        if args["accountId"] == "u4"
            && let Some(shared) = &mut self.shared_dav
        {
            let v = shared.method(name, args);
            let answer = if v.get("type").is_some() {
                "error"
            } else {
                name
            };
            return vec![(answer.into(), v)];
        }
        if self.refuse == Some(name) {
            return vec![(
                "error".into(),
                json!({ "type": "invalidArguments", "arguments": ["ids"] }),
            )];
        }
        if self.too_many_objects(args) {
            return vec![("error".into(), json!({ "type": "requestTooLarge" }))];
        }
        if self.refuse_paging
            && ((name.ends_with("/query")
                && ["position", "anchor", "limit", "calculateTotal"]
                    .iter()
                    .any(|k| args.get(*k).is_some()))
                || (name.ends_with("/get")
                    && name != "Blob/get"
                    && args.get("properties").is_some()))
        {
            return vec![("error".into(), json!({ "type": "invalidArguments" }))];
        }
        if name.ends_with("/set") && args.get("ifInState").is_some() {
            self.if_in_state
                .push((name.to_owned(), args["ifInState"].clone()));
            if self.states_checked
                && let Some(now) = self.type_state(name)
                && args["ifInState"] != now.as_str()
            {
                return vec![("error".into(), json!({ "type": "stateMismatch" }))];
            }
        }
        let ids_of = |args: &Value| -> Option<Vec<String>> {
            if let Some(r) = args.get("#ids") {
                let i: usize = r["resultOf"].as_str().unwrap()[1..].parse().unwrap();
                return Some(
                    earlier[i]["ids"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap().to_owned())
                        .collect(),
                );
            }
            args["ids"]
                .as_array()
                .map(|a| a.iter().map(|v| v.as_str().unwrap().to_owned()).collect())
        };
        let state = self.state.to_string();
        match name {
            "Mailbox/set" if !Self::shares_something(args) => {
                if self.boxes.is_some() {
                    self.mailbox_moves += 1;
                }
                let boxes = self
                    .boxes
                    .get_or_insert_with(|| Self::mailboxes().as_array().unwrap().clone());
                let mut out = json!({ "updated": {}, "created": {}, "destroyed": [] });
                for (key, props) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("box{}", boxes.len());
                    let mut m = props.clone();
                    m["id"] = json!(id);
                    boxes.push(m);
                    out["created"][key] = json!({ "id": id });
                }
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    let rights = boxes
                        .iter()
                        .find(|m| m["id"] == id.as_str())
                        .map(|m| m["myRights"].clone());
                    if rights.as_ref().is_some_and(|r| r["mayRename"] == false) {
                        out["notUpdated"][id] = json!({ "type": "forbidden" });
                        continue;
                    }
                    let m = boxes.iter_mut().find(|m| m["id"] == id.as_str()).unwrap();
                    for (k, v) in patch.as_object().unwrap() {
                        m[k] = v.clone();
                    }
                    out["updated"][id] = Value::Null;
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    let id = id.as_str().unwrap().to_owned();
                    let has = self.emails.iter().any(|e| e.mailboxes.contains(&id));
                    if has && args["onDestroyRemoveEmails"] != true {
                        out["notDestroyed"][&id] = json!({ "type": "mailboxHasEmail" });
                        continue;
                    }
                    // Its messages go where they are in no other mailbox.
                    self.emails.retain(|e| !(e.mailboxes == [id.clone()]));
                    for e in &mut self.emails {
                        e.mailboxes.retain(|m| *m != id);
                    }
                    self.boxes
                        .as_mut()
                        .unwrap()
                        .retain(|m| m["id"] != id.as_str());
                    out["destroyed"].as_array_mut().unwrap().push(json!(id));
                }
                vec![(name.into(), out)]
            }
            "Mailbox/query" => {
                let all = self
                    .boxes
                    .clone()
                    .unwrap_or_else(|| Self::mailboxes().as_array().unwrap().clone());
                let ids: Vec<&Value> = all
                    .iter()
                    .filter(|m| {
                        args["filter"]["isSubscribed"]
                            .as_bool()
                            .is_none_or(|on| m["isSubscribed"].as_bool().unwrap_or(true) == on)
                    })
                    .map(|m| &m["id"])
                    .collect();
                vec![(name.into(), json!({ "ids": ids, "queryState": "mq1" }))]
            }
            "Mailbox/get" => {
                let all = match &self.boxes {
                    Some(b) => Value::Array(b.clone()),
                    None => Self::mailboxes(),
                };
                let list = match ids_of(args) {
                    Some(ids) => all
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|m| ids.iter().any(|i| m["id"] == i.as_str()))
                        .cloned()
                        .collect(),
                    None => all,
                };
                let state = self.mailbox_state();
                // RFC 9670 §3: with the principals capability, who it's
                // shared with and the sign-in's right to share it.
                let sharing = args["properties"]
                    .as_array()
                    .is_some_and(|p| p.iter().any(|p| p == "shareWith"));
                let list: Vec<Value> = match list {
                    Value::Array(all) if sharing => all
                        .into_iter()
                        .map(|mut m| {
                            let key = format!("Mailbox/{}", m["id"].as_str().unwrap_or_default());
                            m["shareWith"] = self.shares.get(&key).cloned().unwrap_or(Value::Null);
                            m["myRights"] = json!({ "mayReadItems": true, "mayAddItems": true,
                                "mayRemoveItems": true, "maySetSeen": true, "maySetKeywords": true,
                                "mayCreateChild": true, "mayRename": true, "mayDelete": true,
                                "maySubmit": true, "mayShare": true });
                            m
                        })
                        .collect(),
                    Value::Array(all) => all,
                    other => vec![other],
                };
                vec![(name.into(), json!({ "list": list, "state": state }))]
            }
            // The mailboxes don't change here, unless Mailbox/set changed
            // them (then the state is too old: read them all).
            "Mailbox/changes" if args["sinceState"] == "m1" && self.boxes.is_none() => vec![(
                name.into(),
                json!({ "oldState": "m1", "newState": "m1", "hasMoreChanges": false,
                        "created": [], "updated": [], "destroyed": [] }),
            )],
            "Email/query" => {
                self.email_queries.push(args.clone());
                let mut found: Vec<&Message> = self
                    .emails
                    .iter()
                    .filter(|m| Self::matches(&self.blobs, m, &args["filter"]))
                    .collect();
                found.sort_by(|a, b| b.received.cmp(&a.received));
                // RFC 8621 §4.4.2: the first sort key decides, the rest
                // (newest first here) break ties, as the stable sort keeps.
                if let Some(first) = args["sort"][0].as_object()
                    && first["property"] != "receivedAt"
                {
                    let up = first["isAscending"].as_bool().unwrap_or(true);
                    let key = |m: &Message| match first["property"].as_str().unwrap() {
                        "subject" => m.subject.to_lowercase(),
                        "size" => format!("{:08}", m.subject.len()),
                        _ => m.id.clone(),
                    };
                    found.sort_by(|a, b| {
                        let o = key(a).cmp(&key(b));
                        if up { o } else { o.reverse() }
                    });
                }
                if args["collapseThreads"] == true {
                    let mut seen = HashSet::new();
                    let threads = &self.threads;
                    found.retain(|m| {
                        seen.insert(threads.get(&m.id).cloned().unwrap_or(format!("T{}", m.id)))
                    });
                }
                let total = found.len();
                let listed: Vec<&str> = found.iter().map(|m| m.id.as_str()).collect();
                let position = match Self::page_start(&mut self.anchors, &listed, args) {
                    Ok(p) => p,
                    Err(e) => return vec![("error".into(), e)],
                };
                let limit = args["limit"].as_u64().unwrap_or(100) as usize;
                let ids: Vec<&str> = found
                    .iter()
                    .skip(position)
                    .take(limit)
                    .map(|m| m.id.as_str())
                    .collect();
                let mut answer = json!({ "ids": ids, "total": total, "position": position });
                if self.query_changes {
                    let all: Vec<String> = found.iter().map(|m| m.id.clone()).collect();
                    let q = format!("q{}", self.state);
                    self.queries.insert(q.clone(), all);
                    answer["queryState"] = json!(q);
                }
                vec![(name.into(), answer)]
            }
            "Email/queryChanges" if self.query_changes => {
                let since = args["sinceQueryState"].as_str().unwrap_or_default();
                let Some(before) = self.queries.get(since).cloned() else {
                    return vec![("error".into(), json!({ "type": "cannotCalculateChanges" }))];
                };
                let mut now: Vec<&Message> = self
                    .emails
                    .iter()
                    .filter(|m| Self::matches(&self.blobs, m, &args["filter"]))
                    .collect();
                now.sort_by(|a, b| b.received.cmp(&a.received));
                let now: Vec<String> = now.iter().map(|m| m.id.clone()).collect();
                let removed: Vec<&String> = before.iter().filter(|id| !now.contains(id)).collect();
                let added: Vec<Value> = now
                    .iter()
                    .enumerate()
                    .filter(|(_, id)| !before.contains(id))
                    .map(|(i, id)| json!({ "id": id, "index": i }))
                    .collect();
                let q = format!("q{}", self.state);
                self.queries.insert(q.clone(), now.clone());
                vec![(
                    name.into(),
                    json!({ "oldQueryState": since, "newQueryState": q, "total": now.len(),
                            "removed": removed, "added": added }),
                )]
            }
            "Email/get" => {
                // Header forms a header may be asked for, as strict servers
                // (Fastmail's Cyrus) check them: RFC 8621 §4.1.2.
                for (i, p) in args["properties"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    let p = p.as_str().unwrap();
                    if let Some(rest) = p.strip_prefix("header:")
                        && let Some((header, form)) = rest.rsplit_once(':')
                        && !header_form_allowed(header, form)
                    {
                        return vec![(
                            "error".into(),
                            json!({ "type": "invalidArguments", "arguments": [format!("properties[{i}]")] }),
                        )];
                    }
                }
                let wanted = ids_of(args);
                let text_too = args["fetchTextBodyValues"] == true;
                let list: Vec<Value> = self
                    .emails
                    .iter()
                    .filter(|m| wanted.as_ref().is_none_or(|w| w.contains(&m.id)))
                    .map(|m| {
                        let mut e = Self::email_json(&self.blobs, m);
                        // Its text, and its attachment as a blob of its own.
                        if text_too {
                            e["textBody"] = json!([{ "partId": "1", "type": "text/plain" }]);
                            e["htmlBody"] = json!([]);
                            e["bodyValues"] = json!({ "1": { "value": format!("Text of {}", m.id) } });
                            e["attachments"] = if e["hasAttachment"] == true {
                                json!([{ "blobId": format!("{}-file", m.blob), "name": "invoice.pdf", "size": 14, "type": "application/pdf" }])
                            } else {
                                json!([])
                            };
                        }
                        e
                    })
                    .collect();
                vec![(
                    name.into(),
                    json!({ "list": list, "state": state, "notFound": [] }),
                )]
            }
            "Email/changes" => {
                let since: u64 = args["sinceState"].as_str().unwrap().parse().unwrap();
                let mut updated = Vec::new();
                let mut destroyed = Vec::new();
                for (s, id, gone) in &self.log {
                    if *s > since {
                        if *gone {
                            destroyed.push(id.clone());
                        } else {
                            updated.push(id.clone());
                        }
                    }
                }
                vec![(
                    name.into(),
                    json!({ "oldState": since.to_string(), "newState": state, "hasMoreChanges": false,
                            "created": [], "updated": updated, "destroyed": destroyed }),
                )]
            }
            "Email/set" => {
                let mut created = serde_json::Map::new();
                let mut not_created = serde_json::Map::new();
                for (key, e) in args["create"].as_object().into_iter().flatten() {
                    if self.refuse_parts {
                        not_created.insert(key.clone(), json!({ "type": "invalidProperties" }));
                        continue;
                    }
                    if let Err(problem) = check_made_from_parts(e) {
                        not_created.insert(
                            key.clone(),
                            json!({ "type": "invalidProperties", "description": problem }),
                        );
                        continue;
                    }
                    self.next += 1;
                    let id = format!("N{}", self.next);
                    let blob = format!("B{}", self.next);
                    let raw = made_from_parts(&self.blobs, e);
                    let subject = e["header:Subject:asRaw"]
                        .as_str()
                        .unwrap_or_default()
                        .trim()
                        .to_owned();
                    self.blobs.insert(blob.clone(), raw);
                    self.emails.push(Message {
                        id: id.clone(),
                        blob: blob.clone(),
                        mailboxes: e["mailboxIds"]
                            .as_object()
                            .unwrap()
                            .keys()
                            .cloned()
                            .collect(),
                        keywords: e["keywords"].as_object().unwrap().keys().cloned().collect(),
                        subject,
                        received: "2026-10-25T10:00:00Z".into(),
                    });
                    self.touch(&id, false);
                    created.insert(key.clone(), json!({ "id": id, "blobId": blob }));
                }
                let mut updated = serde_json::Map::new();
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    let m = self.emails.iter_mut().find(|m| &m.id == id).unwrap();
                    for (path, v) in patch.as_object().unwrap() {
                        if let Some(k) = path.strip_prefix("keywords/") {
                            m.keywords.retain(|x| x != k);
                            if v == &json!(true) {
                                m.keywords.push(k.to_owned());
                            }
                        } else if let Some(b) = path.strip_prefix("mailboxIds/") {
                            m.mailboxes.retain(|x| x != b);
                            if v == &json!(true) {
                                m.mailboxes.push(b.to_owned());
                            }
                        } else if path == "mailboxIds" {
                            m.mailboxes = v.as_object().unwrap().keys().cloned().collect();
                        } else if path == "snoozed" {
                            self.snoozes.push((id.clone(), v.clone()));
                        }
                    }
                    updated.insert(id.clone(), Value::Null);
                    self.touch(id, false);
                }
                let mut destroyed = Vec::new();
                for id in args["destroy"].as_array().into_iter().flatten() {
                    let id = id.as_str().unwrap().to_owned();
                    self.emails.retain(|m| m.id != id);
                    self.touch(&id, true);
                    destroyed.push(id);
                }
                vec![(
                    name.into(),
                    json!({ "created": created, "notCreated": not_created, "updated": updated,
                            "destroyed": destroyed, "oldState": state, "newState": self.state.to_string() }),
                )]
            }
            "Email/import" => {
                let mut created = serde_json::Map::new();
                for (key, e) in args["emails"].as_object().unwrap() {
                    self.next += 1;
                    let id = format!("N{}", self.next);
                    self.emails.push(Message {
                        id: id.clone(),
                        blob: e["blobId"].as_str().unwrap().to_owned(),
                        mailboxes: e["mailboxIds"]
                            .as_object()
                            .unwrap()
                            .keys()
                            .cloned()
                            .collect(),
                        keywords: e["keywords"].as_object().unwrap().keys().cloned().collect(),
                        subject: "Imported".into(),
                        received: e["receivedAt"]
                            .as_str()
                            .unwrap_or("2026-10-25T10:00:00Z")
                            .into(),
                    });
                    self.touch(&id, false);
                    created.insert(key.clone(), json!({ "id": id, "blobId": e["blobId"] }));
                }
                vec![(name.into(), json!({ "created": created }))]
            }
            "Identity/get" => {
                let all = vec![
                    json!({ "id": "id1", "name": "QA", "email": "qa@example.com",
                    "replyTo": [{ "name": "QA desk", "email": "desk@example.com" }],
                    "bcc": null, "textSignature": "-- \nQA", "htmlSignature": "<p>QA</p>" }),
                ];
                let mut all = all;
                all.extend(self.extra_identities.iter().cloned());
                for (id, patch) in &self.identity_edits {
                    if let Some(i) = all.iter_mut().find(|i| i["id"] == id.as_str()) {
                        for (k, v) in patch.as_object().into_iter().flatten() {
                            i[k] = v.clone();
                        }
                    }
                }
                let list: Vec<Value> = match ids_of(args) {
                    Some(ids) => all
                        .into_iter()
                        .filter(|i| ids.iter().any(|w| i["id"] == w.as_str()))
                        .collect(),
                    None => all,
                };
                vec![(
                    name.into(),
                    json!({ "list": list, "state": self.identity_state() }),
                )]
            }
            "Identity/changes" => {
                let since: usize = args["sinceState"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches('i')
                    .parse()
                    .unwrap_or(0);
                let changed = &self.identity_log[since.min(self.identity_log.len())..];
                let created: Vec<&String> = changed
                    .iter()
                    .filter(|id| self.extra_identities.iter().any(|i| i["id"] == id.as_str()))
                    .collect();
                let updated: Vec<&String> =
                    changed.iter().filter(|id| !created.contains(id)).collect();
                vec![(
                    name.into(),
                    json!({ "oldState": format!("i{since}"), "newState": self.identity_state(),
                    "hasMoreChanges": false, "created": created, "updated": updated, "destroyed": [] }),
                )]
            }
            "Identity/set" => {
                let mut out = json!({ "updated": {}, "created": {}, "destroyed": [] });
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    self.identity_edits.push((id.clone(), patch.clone()));
                    out["updated"][id] = Value::Null;
                }
                for (key, i) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("id{}", self.extra_identities.len() + 2);
                    let mut i = i.clone();
                    i["id"] = json!(id);
                    self.extra_identities.push(i);
                    out["created"][key] = json!({ "id": id });
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    out["destroyed"].as_array_mut().unwrap().push(id.clone());
                }
                self.sync_identity_log();
                out["newState"] = json!(self.identity_state());
                vec![(name.into(), out)]
            }
            "Calendar/get" => {
                let mut list = vec![json!(
                    { "id": "c1", "name": "Personal", "color": "#3366ff", "myRights": { "mayWriteAll": true },
                      "shareWith": self.shares.get("Calendar/c1").cloned().unwrap_or(Value::Null) }
                )];
                if self.calendar_prefs.is_some() {
                    list.push(
                        json!({ "id": "c2", "name": "Work", "myRights": { "mayWriteAll": true } }),
                    );
                }
                vec![(name.into(), json!({ "list": list, "state": "c" }))]
            }
            "CalendarPreferences/get" if self.calendar_prefs.is_some() => vec![(
                name.into(),
                json!({ "list": [self.calendar_prefs.clone().unwrap()], "state": "cp" }),
            )],
            "CalendarPreferences/set" if self.calendar_prefs.is_some() => {
                let prefs = self.calendar_prefs.as_mut().unwrap();
                for (k, v) in args["update"]["singleton"].as_object().unwrap() {
                    prefs[k] = v.clone();
                }
                vec![(name.into(), json!({ "updated": { "singleton": null } }))]
            }
            "ParticipantIdentity/get" if !self.identities_kept.is_empty() => {
                vec![(name.into(), json!({ "list": self.identities_kept.clone() }))]
            }
            "ParticipantIdentity/set" => {
                let mut out = json!({ "created": {}, "updated": {}, "destroyed": [] });
                for (key, p) in args["create"].as_object().into_iter().flatten() {
                    if p.get("sendTo").is_some() {
                        out["notCreated"][key] = json!({ "type": "invalidProperties" });
                        continue;
                    }
                    let id = format!("pi{}", self.identities_kept.len() + 1);
                    let mut p = p.clone();
                    p["id"] = json!(id);
                    self.identities_kept.push(p);
                    out["created"][key] = json!({ "id": id });
                }
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    let p = self
                        .identities_kept
                        .iter_mut()
                        .find(|p| p["id"] == id.as_str())
                        .unwrap();
                    for (k, v) in patch.as_object().unwrap() {
                        p[k] = v.clone();
                    }
                    out["updated"][id] = Value::Null;
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    self.identities_kept.retain(|p| p["id"] != *id);
                    out["destroyed"].as_array_mut().unwrap().push(id.clone());
                }
                vec![(name.into(), out)]
            }
            "CalendarEventNotification/query" if !self.event_notifications.is_empty() => {
                assert_eq!(args["sort"][0]["property"], "created");
                let mut all = self.event_notifications.clone();
                all.sort_by(|a, b| b["created"].as_str().cmp(&a["created"].as_str()));
                let ids: Vec<Value> = all
                    .iter()
                    .take(args["limit"].as_u64().unwrap() as usize)
                    .map(|n| n["id"].clone())
                    .collect();
                vec![(name.into(), json!({ "ids": ids, "queryState": "nq" }))]
            }
            "CalendarEventNotification/get" if !self.event_notifications.is_empty() => {
                let wanted = ids_of(args).unwrap();
                let list: Vec<Value> = wanted
                    .iter()
                    .filter_map(|id| {
                        self.event_notifications
                            .iter()
                            .find(|n| n["id"] == id.as_str())
                            .cloned()
                    })
                    .collect();
                vec![(name.into(), json!({ "list": list }))]
            }
            "CalendarEvent/query" => {
                let ids: Vec<&str> = self
                    .events
                    .iter()
                    .filter_map(|e| e["id"].as_str())
                    .collect();
                let total = ids.len();
                // Paged as asked, never more than the server's own limit.
                let from = match Self::page_start(&mut self.anchors, &ids, args) {
                    Ok(p) => p,
                    Err(e) => return vec![("error".into(), e)],
                };
                let mut limit = args["limit"].as_u64().map_or(usize::MAX, |l| l as usize);
                if self.query_limit > 0 {
                    limit = limit.min(self.query_limit);
                }
                let page: Vec<&str> = ids.into_iter().skip(from).take(limit).collect();
                vec![(name.into(), json!({ "ids": page, "total": total }))]
            }
            "CalendarEvent/changes" | "ContactCard/changes" if self.dav_changes => {
                let kind = if name.starts_with("Calendar") {
                    'e'
                } else {
                    'k'
                };
                let since: u64 = args["sinceState"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches(kind)
                    .parse()
                    .unwrap_or(0);
                let mut updated = Vec::new();
                let mut destroyed = Vec::new();
                for (state, k, id, gone) in &self.dav_log {
                    if *k == kind && *state > since {
                        if *gone {
                            destroyed.push(id.clone())
                        } else {
                            updated.push(id.clone())
                        }
                    }
                }
                vec![(
                    name.into(),
                    json!({ "created": [], "updated": updated, "destroyed": destroyed,
                    "newState": format!("{kind}{}", self.dav_state), "hasMoreChanges": false }),
                )]
            }
            "CalendarEvent/get" => {
                let wanted = ids_of(args).unwrap_or_default();
                let list: Vec<&Value> = self
                    .events
                    .iter()
                    .filter(|e| wanted.iter().any(|w| e["id"] == w.as_str()))
                    .collect();
                let state = if self.dav_changes {
                    format!("e{}", self.dav_state)
                } else {
                    "e".into()
                };
                vec![(name.into(), json!({ "list": list, "state": state }))]
            }
            "ContactCard/set" | "CalendarEvent/set"
                if args["ifInState"].is_string() && self.dav_changes =>
            {
                // RFC 8620 §5.3: refused unless the state is still that.
                let kind = if name.starts_with("Calendar") {
                    'e'
                } else {
                    'k'
                };
                if args["ifInState"] != format!("{kind}{}", self.dav_state).as_str() {
                    return vec![("error".into(), json!({ "type": "stateMismatch" }))];
                }
                let mut plain = args.clone();
                plain.as_object_mut().unwrap().remove("ifInState");
                self.dav_state += 1;
                self.method(name, &plain, earlier)
            }
            "ParticipantIdentity/get" if self.participant_identities => vec![(
                name.into(),
                json!({ "list": [{ "id": "pi1", "name": "QA", "sendTo": { "imip": "mailto:qa@example.com" } }] }),
            )],
            "CalendarEvent/set" => {
                // Who tells the participants: each /set's sendSchedulingMessages
                // and the participants' scheduleAgent, in order.
                let agents: Vec<String> = ["create", "update"]
                    .iter()
                    .flat_map(|k| args[*k].as_object().into_iter().flatten())
                    .flat_map(|(_, e)| e["participants"].as_object().into_iter().flatten())
                    .filter_map(|(_, p)| p["scheduleAgent"].as_str().map(str::to_owned))
                    .collect();
                self.scheduling
                    .push((args["sendSchedulingMessages"] == true, agents));
                let mut out = json!({});
                if let Some(create) = args["create"].as_object() {
                    for (key, props) in create {
                        let id = format!("E{}", self.events.len() + 1);
                        let mut e = props.clone();
                        e["id"] = json!(id);
                        self.events.push(e);
                        out["created"][key] = json!({ "id": id });
                    }
                }
                if let Some(update) = args["update"].as_object() {
                    for (id, patch) in update {
                        let e = self
                            .events
                            .iter_mut()
                            .find(|e| e["id"] == id.as_str())
                            .unwrap();
                        for (k, v) in patch.as_object().unwrap() {
                            e[k] = v.clone();
                        }
                    }
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    self.events.retain(|e| e["id"] != *id);
                }
                vec![(name.into(), out)]
            }
            "Calendar/set" | "AddressBook/set" | "TaskList/set" | "Mailbox/set"
                if Self::shares_something(args) =>
            {
                self.shared_with.push(args["update"].clone());
                let kind = name.split('/').next().unwrap();
                if kind == "Mailbox" {
                    self.boxes
                        .get_or_insert_with(|| Self::mailboxes().as_array().unwrap().clone());
                    self.mailbox_moves += 1;
                }
                let mut out = json!({});
                for (id, patch) in args["update"].as_object().unwrap() {
                    let kept = self
                        .shares
                        .entry(format!("{kind}/{id}"))
                        .or_insert(Value::Null);
                    for (path, v) in patch.as_object().unwrap() {
                        match path.strip_prefix("shareWith/") {
                            None => *kept = v.clone(),
                            // RFC 8620 §5.3: a patch inside a null
                            // shareWith is refused.
                            Some(_) if !kept.is_object() => {
                                out["notUpdated"][id] = json!({ "type": "invalidPatch" });
                            }
                            Some(who) => {
                                let who = who.replace("~1", "/").replace("~0", "~");
                                let map = kept.as_object_mut().unwrap();
                                if v.is_null() {
                                    map.remove(&who);
                                } else {
                                    map.insert(who, v.clone());
                                }
                            }
                        }
                    }
                    if out["notUpdated"].get(id).is_none() {
                        out["updated"][id] = Value::Null;
                    }
                }
                vec![(name.into(), out)]
            }
            "Principal/get" => {
                let all = Self::principals();
                let list: Vec<&Value> = match ids_of(args) {
                    Some(ids) => all
                        .iter()
                        .filter(|p| ids.iter().any(|i| p["id"] == i.as_str()))
                        .collect(),
                    None => all.iter().collect(),
                };
                vec![(name.into(), json!({ "list": list, "state": "p1" }))]
            }
            "Principal/query" if !self.no_principal_query => {
                let text = args["filter"]["text"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase();
                let limit = args["limit"].as_u64().map_or(usize::MAX, |l| l as usize);
                let ids: Vec<Value> = Self::principals()
                    .iter()
                    .filter(|p| {
                        ["name", "email"].iter().any(|k| {
                            p[*k]
                                .as_str()
                                .is_some_and(|v| v.to_lowercase().contains(&text))
                        })
                    })
                    .take(limit)
                    .map(|p| p["id"].clone())
                    .collect();
                vec![(
                    name.into(),
                    json!({ "ids": ids, "position": 0, "total": ids.len() }),
                )]
            }
            "TaskList/get" => {
                let list: Vec<Value> = self
                    .task_lists
                    .iter()
                    .map(|l| {
                        let mut l = l.clone();
                        let key = format!("TaskList/{}", l["id"].as_str().unwrap_or_default());
                        if let Some(with) = self.shares.get(&key) {
                            l["shareWith"] = with.clone();
                        }
                        l
                    })
                    .collect();
                vec![(name.into(), json!({ "list": list, "state": "tl" }))]
            }
            "TaskList/set" => {
                let mut out = json!({});
                for (key, props) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("L{}", self.task_lists.len() + 1);
                    let mut l = props.clone();
                    l["id"] = json!(id);
                    l["isSubscribed"] = json!(true);
                    self.task_lists.push(l);
                    out["created"][key] = json!({ "id": id });
                }
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    match self.task_lists.iter_mut().find(|l| l["id"] == *id) {
                        Some(l) => {
                            for (k, v) in patch.as_object().into_iter().flatten() {
                                l[k] = v.clone();
                            }
                            out["updated"][id] = Value::Null;
                        }
                        None => out["notUpdated"][id] = json!({ "type": "notFound" }),
                    }
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    // draft-ietf-jmap-tasks: refused with tasks in it unless
                    // they go with it (`onDestroyRemoveTasks`).
                    let has_tasks = self
                        .tasks
                        .iter()
                        .any(|t| id.as_str().is_some_and(|l| t["taskListIds"][l] == true));
                    if has_tasks && args["onDestroyRemoveTasks"] != true {
                        out["notDestroyed"][id.as_str().unwrap_or_default()] =
                            json!({ "type": "taskListHasTask" });
                        continue;
                    }
                    self.task_lists.retain(|l| l["id"] != *id);
                    self.tasks
                        .retain(|t| id.as_str().is_none_or(|l| t["taskListIds"][l] != true));
                    out["destroyed"] = json!([id]);
                }
                vec![(name.into(), out)]
            }
            "Task/query" => {
                // draft-ietf-jmap-tasks-07 §4.8.1: `inTaskList` and `progress`.
                let f = &args["filter"];
                let ids: Vec<&Value> = self
                    .tasks
                    .iter()
                    .filter(|t| {
                        f["inTaskList"]
                            .as_str()
                            .is_none_or(|l| t["taskListIds"][l] == true)
                    })
                    .filter(|t| {
                        let progress = t["progress"].as_str().unwrap_or("needs-action");
                        f["progress"]
                            .as_array()
                            .is_none_or(|p| p.iter().any(|x| x == progress))
                    })
                    .map(|t| &t["id"])
                    .collect();
                vec![(name.into(), json!({ "ids": ids, "total": ids.len() }))]
            }
            "Task/get" => {
                let wanted = ids_of(args).unwrap_or_default();
                let list: Vec<&Value> = self
                    .tasks
                    .iter()
                    .filter(|t| wanted.iter().any(|w| t["id"] == w.as_str()))
                    .collect();
                vec![(
                    name.into(),
                    json!({ "list": list, "state": format!("t{}", self.task_state) }),
                )]
            }
            "Task/changes" => {
                let since: u64 = args["sinceState"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches('t')
                    .parse()
                    .unwrap();
                let (mut updated, mut destroyed) = (Vec::new(), Vec::new());
                for (state, id, gone) in &self.task_log {
                    if *state > since {
                        if *gone {
                            destroyed.push(id.clone())
                        } else {
                            updated.push(id.clone())
                        }
                    }
                }
                vec![(
                    name.into(),
                    json!({ "oldState": args["sinceState"], "newState": format!("t{}", self.task_state),
                    "hasMoreChanges": false, "created": [], "updated": updated, "destroyed": destroyed }),
                )]
            }
            "TaskNotification/get" => vec![(
                name.into(),
                json!({ "list": self.task_notifications, "state": "n" }),
            )],
            "TaskNotification/set" => {
                let gone = args["destroy"].as_array().cloned().unwrap_or_default();
                self.task_notifications.retain(|n| !gone.contains(&n["id"]));
                vec![(name.into(), json!({ "destroyed": gone }))]
            }
            "Task/set"
                if args["ifInState"].is_string()
                    && args["ifInState"] != format!("t{}", self.task_state).as_str() =>
            {
                vec![("error".into(), json!({ "type": "stateMismatch" }))]
            }
            "Task/set" => {
                let mut out = json!({});
                for (key, props) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("T{}", self.tasks.len() + 10);
                    let mut t = props.clone();
                    t["id"] = json!(id);
                    self.tasks.push(t);
                    self.task_state += 1;
                    self.task_log.push((self.task_state, id.clone(), false));
                    out["created"][key] = json!({ "id": id });
                }
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    let at = self
                        .tasks
                        .iter()
                        .position(|t| t["id"] == id.as_str())
                        .unwrap();
                    let mut t = self.tasks[at].as_object().unwrap().clone();
                    let mut invalid_patch = false;
                    for (path, v) in patch.as_object().unwrap() {
                        // A patch path (`alerts/a1`) or a property; RFC 8620
                        // §5.3: every part before the last must be there.
                        let mut keys: Vec<String> = path
                            .split('/')
                            .map(|k| k.replace("~1", "/").replace("~0", "~"))
                            .collect();
                        let last = keys.pop().unwrap();
                        let mut obj = Some(&mut t);
                        for k in keys {
                            obj = obj
                                .and_then(|o| o.get_mut(&k))
                                .and_then(Value::as_object_mut);
                        }
                        match obj {
                            Some(obj) if v.is_null() => {
                                obj.remove(&last);
                            }
                            Some(obj) => {
                                obj.insert(last, v.clone());
                            }
                            None => invalid_patch = true,
                        }
                    }
                    if invalid_patch {
                        out["notUpdated"][id] = json!({ "type": "invalidPatch" });
                        continue;
                    }
                    // §4.6: a zone or a time-less task needs a due or start
                    // time; §5: an alert, the time it's relative to.
                    let has = |k: &str| t.get(k).is_some_and(Value::is_string);
                    let zoned = t.get("timeZone").is_some_and(Value::is_string)
                        || t.get("showWithoutTime") == Some(&json!(true));
                    let orphan_alert = t
                        .get("alerts")
                        .and_then(Value::as_object)
                        .into_iter()
                        .flatten()
                        .any(|(_, a)| {
                            a["trigger"]["@type"] == "OffsetTrigger"
                                && !has(if a["trigger"]["relativeTo"] == "end" {
                                    "due"
                                } else {
                                    "start"
                                })
                        });
                    if (zoned && !has("due") && !has("start")) || orphan_alert {
                        out["notUpdated"][id] = json!({ "type": "invalidProperties" });
                        continue;
                    }
                    self.tasks[at] = Value::Object(t);
                    self.task_state += 1;
                    self.task_log.push((self.task_state, id.clone(), false));
                    out["updated"][id] = Value::Null;
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    self.tasks.retain(|t| t["id"] != *id);
                    self.task_state += 1;
                    self.task_log
                        .push((self.task_state, id.as_str().unwrap().to_owned(), true));
                }
                vec![(name.into(), out)]
            }
            "AddressBook/get" => vec![(
                name.into(),
                json!({ "list": [{ "id": "b1", "name": "Contacts", "myRights": { "mayWrite": true },
                    "shareWith": self.shares.get("AddressBook/b1").cloned().unwrap_or(Value::Null) }], "state": "b" }),
            )],
            "ContactCard/get" => {
                let wanted = ids_of(args);
                let list: Vec<&Value> = self
                    .cards
                    .iter()
                    .filter(|c| {
                        wanted
                            .as_ref()
                            .is_none_or(|w| w.iter().any(|i| c["id"] == i.as_str()))
                    })
                    .collect();
                let state = if self.dav_changes {
                    format!("k{}", self.dav_state)
                } else {
                    "k".into()
                };
                vec![(name.into(), json!({ "list": list, "state": state }))]
            }
            "ContactCard/set" => {
                let mut out = json!({});
                if let Some(create) = args["create"].as_object() {
                    for (key, props) in create {
                        let id = format!("K{}", self.cards.len() + 1);
                        let mut c = props.clone();
                        c["id"] = json!(id);
                        self.cards.push(c);
                        out["created"][key] = json!({ "id": id });
                    }
                }
                if let Some(update) = args["update"].as_object() {
                    for (id, patch) in update {
                        let c = self
                            .cards
                            .iter_mut()
                            .find(|c| c["id"] == id.as_str())
                            .unwrap();
                        for (k, v) in patch.as_object().unwrap() {
                            c[k] = v.clone();
                        }
                    }
                }
                for id in args["destroy"].as_array().into_iter().flatten() {
                    self.cards.retain(|c| c["id"] != *id);
                }
                vec![(name.into(), out)]
            }
            "EmailSubmission/query" => {
                let ids: Vec<&String> = self
                    .undo
                    .iter()
                    .filter(|(_, u)| *u == "pending")
                    .map(|(k, _)| k)
                    .collect();
                vec![(name.into(), json!({ "ids": ids }))]
            }
            "EmailSubmission/get" => {
                let wanted = ids_of(args).unwrap_or_default();
                let list: Vec<Value> = wanted
                    .iter()
                    .filter_map(|id| {
                        let undo = self.undo.get(id)?;
                        Some(json!({ "id": id, "emailId": "M1", "undoStatus": undo,
                                     "sendAt": "2026-12-01T09:00:00Z",
                                     "deliveryStatus": {
                                         "bo@example.se": { "delivered": "queued", "smtpReply": "250 OK", "displayed": "unknown" },
                                         "cy@example.net": { "delivered": "yes", "smtpReply": "250 OK", "displayed": "yes" },
                                     } }))
                    })
                    .collect();
                vec![(name.into(), json!({ "list": list, "state": "sub" }))]
            }
            "EmailSubmission/set" if args.get("destroy").is_some() => {
                let mut out = json!({ "destroyed": [] });
                for id in args["destroy"].as_array().unwrap() {
                    let id = id.as_str().unwrap();
                    match self.undo.get(id).map(String::as_str) {
                        Some("pending") => out["notDestroyed"][id] = json!({ "type": "forbidden" }),
                        Some(_) => {
                            self.undo.remove(id);
                            out["destroyed"].as_array_mut().unwrap().push(json!(id));
                        }
                        None => out["notDestroyed"][id] = json!({ "type": "notFound" }),
                    }
                }
                vec![(name.into(), out)]
            }
            "EmailSubmission/set" if args.get("update").is_some() => {
                let mut out = json!({ "updated": {} });
                for (id, patch) in args["update"].as_object().unwrap() {
                    match self.undo.get_mut(id) {
                        Some(u) if u == "pending" => {
                            *u = patch["undoStatus"].as_str().unwrap().to_owned();
                            out["updated"][id] = Value::Null;
                        }
                        _ => out["notUpdated"][id] = json!({ "type": "cannotUnsend" }),
                    }
                }
                vec![(name.into(), out)]
            }
            "EmailSubmission/set" => {
                let s = &args["create"]["s"];
                let email_id = s["emailId"].as_str().unwrap();
                // A back-reference to the import before it.
                let email_id = if let Some(key) = email_id.strip_prefix('#') {
                    // RFC 8620 §5.3: a creation that failed can't be named.
                    let Some(made) = earlier
                        .iter()
                        .find_map(|v| v["created"][key]["id"].as_str())
                    else {
                        return vec![(
                            name.into(),
                            json!({ "notCreated": { "s": { "type": "invalidProperties" } } }),
                        )];
                    };
                    made.to_owned()
                } else {
                    email_id.to_owned()
                };
                self.envelopes.push(s["envelope"].clone());
                self.sent.push((
                    s["identityId"].as_str().unwrap().to_owned(),
                    s["envelope"]["mailFrom"]["email"]
                        .as_str()
                        .unwrap()
                        .to_owned(),
                    s["envelope"]["rcptTo"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|r| r["email"].as_str().unwrap().to_owned())
                        .collect(),
                ));
                let mut out = vec![(
                    name.to_owned(),
                    json!({ "created": { "s": { "id": "sub1" } } }),
                )];
                // onSuccessUpdateEmail and onSuccessDestroyEmail run as an
                // implicit Email/set.
                if let Some(patch) = args["onSuccessUpdateEmail"]["#s"].as_object() {
                    let update = json!({ "update": { email_id.clone(): patch } });
                    out.extend(self.method("Email/set", &update, earlier));
                }
                if args["onSuccessDestroyEmail"] == json!(["#s"]) {
                    let destroy = json!({ "destroy": [email_id] });
                    out.extend(self.method("Email/set", &destroy, earlier));
                }
                out
            }
            "Blob/get" => {
                let blob = ids_of(args).unwrap()[0].clone();
                let data = self.blobs.get(&blob).cloned().unwrap_or_default();
                let from = args["offset"].as_u64().unwrap_or(0) as usize;
                let len = args["length"].as_u64().map_or(usize::MAX, |l| l as usize);
                let part = &data[from.min(data.len())..from.saturating_add(len).min(data.len())];
                use base64::Engine as _;
                let mut item = json!({ "id": blob, "data:asBase64": base64::engine::general_purpose::STANDARD.encode(part) });
                if args["properties"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p == "digest:sha-256")
                {
                    use sha2::Digest as _;
                    let mut hash = sha2::Sha256::digest(part).to_vec();
                    if self.bad_digest {
                        hash[0] ^= 1;
                    }
                    item["digest:sha-256"] =
                        json!(base64::engine::general_purpose::STANDARD.encode(hash));
                }
                vec![(name.into(), json!({ "list": [item], "notFound": [] }))]
            }
            "Blob/upload" => {
                use base64::Engine as _;
                let mut created = serde_json::Map::new();
                for (key, b) in args["create"].as_object().into_iter().flatten() {
                    let data = base64::engine::general_purpose::STANDARD
                        .decode(b["data"][0]["data:asBase64"].as_str().unwrap())
                        .unwrap();
                    self.next += 1;
                    let blob = format!("B{}", self.next);
                    self.blobs.insert(blob.clone(), data);
                    created.insert(key.clone(), json!({ "id": blob }));
                }
                vec![(name.into(), json!({ "created": created }))]
            }
            "MDN/send" => {
                let mut sent = serde_json::Map::new();
                for (key, mdn) in args["send"].as_object().into_iter().flatten() {
                    self.mdns.push(mdn.clone());
                    sent.insert(
                        key.clone(),
                        json!({ "finalRecipient": "rfc822; qa@example.com" }),
                    );
                    // onSuccessUpdateEmail runs as an implicit Email/set.
                    if let Some(patch) = args["onSuccessUpdateEmail"][format!("#{key}")].as_object()
                        && let Some(id) = mdn["forEmailId"].as_str()
                    {
                        let update = json!({ "update": { id: patch } });
                        let _ = self.method("Email/set", &update, earlier);
                    }
                }
                vec![(name.into(), json!({ "sent": sent }))]
            }
            "Email/parse" => {
                let mut parsed = serde_json::Map::new();
                for blob in args["blobIds"].as_array().into_iter().flatten() {
                    let blob = blob.as_str().unwrap();
                    if !self.blobs.contains_key(blob) {
                        continue;
                    }
                    let mut e = json!({ "subject": "Attached", "from": [{ "email": "ana@example.org" }], "preview": "Short preview" });
                    if args["fetchTextBodyValues"] == true {
                        let most = args["maxBodyValueBytes"].as_u64().unwrap_or(u64::MAX) as usize;
                        let text = "The whole first paragraph of the attached message.";
                        e["textBody"] = json!([{ "partId": "1", "type": "text/plain" }]);
                        e["bodyValues"] = json!({ "1": { "value": &text[..text.len().min(most)], "isTruncated": text.len() > most } });
                    }
                    parsed.insert(blob.to_owned(), e);
                }
                vec![(
                    name.into(),
                    json!({ "parsed": parsed, "notParsable": [], "notFound": [] }),
                )]
            }
            "Email/copy" => {
                let mut created = serde_json::Map::new();
                for (key, c) in args["create"].as_object().into_iter().flatten() {
                    let Some(original) = self.emails.iter().find(|m| m.id == c["id"]).cloned()
                    else {
                        continue;
                    };
                    self.next += 1;
                    let id = format!("C{}", self.next);
                    self.emails.push(Message {
                        id: id.clone(),
                        mailboxes: c["mailboxIds"]
                            .as_object()
                            .unwrap()
                            .keys()
                            .cloned()
                            .collect(),
                        ..original
                    });
                    created.insert(key.clone(), json!({ "id": id }));
                }
                vec![(name.into(), json!({ "created": created }))]
            }
            "Blob/copy" => {
                let copied: serde_json::Map<String, Value> = args["blobIds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|b| b.as_str())
                    .map(|b| (b.to_owned(), json!(format!("copy-{b}"))))
                    .collect();
                vec![(name.into(), json!({ "copied": copied }))]
            }
            "CalendarEventNotification/set" => {
                let destroyed = args["destroy"].clone();
                vec![(name.into(), json!({ "destroyed": destroyed }))]
            }
            "SieveScript/get" => {
                let list: Vec<Value> = self
                    .scripts
                    .iter()
                    .map(|(id, name, blob, active)| {
                        json!({ "id": id, "name": name, "blobId": blob, "isActive": active })
                    })
                    .collect();
                vec![(
                    name.into(),
                    json!({ "list": list, "state": format!("v{}", self.sieve_state) }),
                )]
            }
            "SieveScript/validate" => {
                let text = String::from_utf8_lossy(&self.blobs[args["blobId"].as_str().unwrap()])
                    .into_owned();
                let error = if text.contains("require") {
                    Value::Null
                } else {
                    json!({ "type": "invalidSieve", "description": "no require" })
                };
                vec![(name.into(), json!({ "error": error }))]
            }
            "SieveScript/set" => {
                let mut created = serde_json::Map::new();
                for (key, s) in args["create"].as_object().into_iter().flatten() {
                    self.next += 1;
                    let id = format!("S{}", self.next);
                    self.scripts.push((
                        id.clone(),
                        s["name"].as_str().unwrap().to_owned(),
                        s["blobId"].as_str().unwrap().to_owned(),
                        false,
                    ));
                    created.insert(key.clone(), json!({ "id": id }));
                }
                for (id, s) in args["update"].as_object().into_iter().flatten() {
                    let script = self.scripts.iter_mut().find(|x| &x.0 == id).unwrap();
                    script.2 = s["blobId"].as_str().unwrap().to_owned();
                }
                if let Some(target) = args["onSuccessActivateScript"].as_str() {
                    let target = match target.strip_prefix('#') {
                        Some(key) => created[key]["id"].as_str().unwrap().to_owned(),
                        None => target.to_owned(),
                    };
                    for x in &mut self.scripts {
                        x.3 = x.0 == target;
                    }
                }
                if args["onSuccessDeactivateScript"] == json!(true) {
                    for x in &mut self.scripts {
                        x.3 = false;
                    }
                }
                let old = format!("v{}", self.sieve_state);
                self.sieve_state += 1;
                vec![(
                    name.into(),
                    json!({ "created": created, "updated": {}, "oldState": old,
                            "newState": format!("v{}", self.sieve_state) }),
                )]
            }
            // RFC 8620 §7.2.1: no accountId; url and keys never given back.
            "PushSubscription/get" => vec![(
                name.into(),
                json!({ "list": self.push.iter().map(|p| {
                    let mut p = p.clone();
                    p.as_object_mut().unwrap().remove("url");
                    p.as_object_mut().unwrap().remove("keys");
                    p
                }).collect::<Vec<_>>(), "notFound": [] }),
            )],
            "PushSubscription/set" => {
                let mut created = serde_json::Map::new();
                // A week from now, as servers shorten what's asked: a
                // fixed date would have expired by the time tests ran.
                let expires = (chrono::Utc::now() + chrono::Duration::days(7))
                    .format("%Y-%m-%dT%H:%M:%SZ")
                    .to_string();
                for (k, v) in args["create"].as_object().into_iter().flatten() {
                    let id = format!("P{}", self.push.len() + 1);
                    let mut made = v.clone();
                    made["id"] = json!(id);
                    made["verificationCode"] = Value::Null;
                    made["expires"] = json!(expires);
                    self.push.push(made);
                    created.insert(
                        k.clone(),
                        json!({ "id": id, "keys": null, "expires": expires }),
                    );
                }
                let mut updated = serde_json::Map::new();
                let mut not_updated = serde_json::Map::new();
                for (id, patch) in args["update"].as_object().into_iter().flatten() {
                    match self.push.iter_mut().find(|p| p["id"] == json!(id)) {
                        // §7.2.2: only the code pushed verifies it.
                        Some(_) if patch.get("verificationCode").is_some_and(|c| c != "code-1") => {
                            not_updated.insert(id.clone(), json!({ "type": "invalidProperties" }));
                        }
                        Some(p) => {
                            for (k, v) in patch.as_object().unwrap() {
                                p[k.as_str()] = v.clone();
                            }
                            updated.insert(id.clone(), Value::Null);
                        }
                        None => {
                            not_updated.insert(id.clone(), json!({ "type": "notFound" }));
                        }
                    }
                }
                let destroyed: Vec<Value> = args["destroy"].as_array().cloned().unwrap_or_default();
                self.push.retain(|p| !destroyed.contains(&p["id"]));
                vec![(
                    name.into(),
                    json!({ "created": created, "updated": updated, "notUpdated": not_updated, "destroyed": destroyed }),
                )]
            }
            "VacationResponse/get" => vec![(
                name.into(),
                json!({ "list": [ { "id": "singleton", "isEnabled": false } ],
                        "state": format!("vr{}", self.vacation_state) }),
            )]
            .into_iter()
            .map(|(n, mut v)| {
                if !self.vacation.is_null() {
                    v["list"][0] = self.vacation.clone();
                }
                (n, v)
            })
            .collect(),
            "VacationResponse/set" => {
                let mut reply = args["update"]["singleton"].clone();
                reply["id"] = json!("singleton");
                self.vacation = reply;
                self.vacation_state += 1;
                vec![(
                    name.into(),
                    json!({ "updated": { "singleton": null },
                            "newState": format!("vr{}", self.vacation_state) }),
                )]
            }
            "FileNode/get" => {
                let wanted = ids_of(args).unwrap();
                let list: Vec<Value> = self
                    .nodes
                    .iter()
                    .filter(|n| wanted.iter().any(|w| n["id"] == w.as_str()))
                    .map(|n| {
                        let mut n = n.clone();
                        if let Some(blob) = n["blobId"].as_str() {
                            n["size"] = json!(self.blobs.get(blob).map_or(0, Vec::len));
                        }
                        n
                    })
                    .collect();
                vec![(name.into(), json!({ "list": list }))]
            }
            "FileNode/query" => {
                let role = args["filter"]["role"].as_str();
                let kind = args["filter"]["nodeType"].as_str();
                let ids: Vec<&Value> = self
                    .nodes
                    .iter()
                    .rev()
                    .filter(|n| role.is_none_or(|r| n["role"] == r))
                    .filter(|n| kind.is_none_or(|k| n["@type"] == k))
                    .map(|n| &n["id"])
                    .collect();
                vec![(name.into(), json!({ "ids": ids, "queryState": "f1" }))]
            }
            "FileNode/set" => {
                let mut out = json!({ "created": {}, "notCreated": {} });
                for (key, props) in args["create"].as_object().into_iter().flatten() {
                    let mut node = props.clone();
                    let mut wanted = node["name"].as_str().unwrap().to_owned();
                    assert!(!wanted.contains(':') && !wanted.contains('/'));
                    let taken = |nodes: &[Value], n: &str| {
                        nodes
                            .iter()
                            .find(|x| x["parentId"] == node["parentId"] && x["name"] == n)
                            .map(|x| x["id"].clone())
                    };
                    if let Some(existing) = taken(&self.nodes, &wanted) {
                        if args["onExists"] != "rename" {
                            out["notCreated"][key] =
                                json!({ "type": "alreadyExists", "existingId": existing });
                            continue;
                        }
                        wanted = format!("{wanted} (2)");
                    }
                    let id = format!("n{}", self.nodes.len() + 1);
                    node["id"] = json!(id);
                    node["name"] = json!(wanted);
                    self.nodes.push(node);
                    out["created"][key] = json!({ "id": id, "name": wanted });
                }
                vec![(name.into(), out)]
            }
            "SearchSnippet/get" => {
                let list: Vec<Value> = args["emailIds"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|id| {
                        // A subject naming the word searched has it marked.
                        let subject = self
                            .emails
                            .iter()
                            .find(|m| m.id == *id)
                            .filter(|m| m.subject.contains("JMAP"))
                            .map(|m| m.subject.replace("JMAP", "<mark>JMAP</mark>"));
                        json!({ "emailId": id, "subject": subject,
                                      "preview": "…the <mark>fixture</mark> &amp; more" })
                    })
                    .collect();
                vec![(name.into(), json!({ "list": list }))]
            }
            "Quota/get" => vec![(
                name.into(),
                json!({ "list": [{ "id": "q", "resourceType": "octets", "scope": "account",
                                   "used": self.quota_used.unwrap_or(2048), "hardLimit": 1048576 }],
                        "state": format!("qs{}", self.quota_state) }),
            )],
            "Quota/changes" => {
                let since: u64 = args["sinceState"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches("qs")
                    .parse()
                    .unwrap();
                let updated: Vec<&str> = if since < self.quota_state {
                    vec!["q"]
                } else {
                    vec![]
                };
                vec![(
                    name.into(),
                    json!({ "oldState": args["sinceState"], "newState": format!("qs{}", self.quota_state),
                    "hasMoreChanges": false, "created": [], "updated": updated, "destroyed": [] }),
                )]
            }
            // RFC 8620 §4.1: the arguments, as sent.
            "Core/echo" => vec![(name.into(), args.clone())],
            _ => vec![("error".into(), json!({ "type": "unknownMethod" }))],
        }
    }
    /// RFC 8887 §4.1: the WebSocket, for requests only, where it's on.
    fn offer_websocket(&self, session: &mut Value, base: &str) {
        if self.websocket_api {
            session["capabilities"]["urn:ietf:params:jmap:websocket"] = json!({
                "url": format!("{}/ws", base.replace("https://", "wss://")),
                "supportsPush": self.ws_push,
            });
        }
    }
    /// The answer to one message over the WebSocket (RFC 8887 §4.3): a
    /// request's Response, or a RequestError where `ws_refuse` says; to
    /// WebSocketPushEnable, a StateChange at once, as for a `pushState`
    /// the server has moved past; to WebSocketPushDisable, nothing.
    fn over_websocket(&mut self, text: &str) -> Option<Value> {
        let request: Value = serde_json::from_str(text).unwrap();
        match request["@type"].as_str() {
            Some("WebSocketPushEnable") => {
                self.ws_push_enables.push(request);
                return Some(json!({ "@type": "StateChange", "pushState": "p1",
                    "changed": { "u1": { "Email": self.state_name() } } }));
            }
            Some("WebSocketPushDisable") => return None,
            _ => assert_eq!(request["@type"], "Request"),
        }
        self.ws_requests += 1;
        if std::mem::take(&mut self.ws_refuse) {
            return Some(json!({ "@type": "RequestError", "requestId": request["id"],
                "type": "urn:ietf:params:jmap:error:limit", "status": 400, "limit": "maxSizeRequest",
                "detail": "Too large for the WebSocket" }));
        }
        let mut reply = self.api(&request);
        reply["@type"] = json!("Response");
        reply["requestId"] = request["id"].clone();
        Some(reply)
    }
    /// Where a /query's page starts in `ids` (RFC 8620 §5.5): past its
    /// anchor by `anchorOffset`, else at `position`; an anchor not among
    /// them is the error `anchorNotFound`.
    fn page_start(anchors: &mut Vec<String>, ids: &[&str], args: &Value) -> Result<usize, Value> {
        let Some(anchor) = args["anchor"].as_str() else {
            return Ok(args["position"].as_u64().unwrap_or(0) as usize);
        };
        anchors.push(anchor.to_owned());
        let at = ids
            .iter()
            .position(|id| *id == anchor)
            .ok_or_else(|| json!({ "type": "anchorNotFound" }))?;
        let offset = args["anchorOffset"].as_i64().unwrap_or(0);
        Ok((at as i64 + offset).max(0) as usize)
    }
    /// The reply to an API request (RFC 8620 §3.4), however it came.
    fn api(&mut self, request: &Value) -> Value {
        let mut responses = Vec::new();
        // RFC 8620 §3.3: creation ids from earlier requests resolve as
        // if made in this one.
        let mut earlier: Vec<Value> = request["createdIds"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, id)| json!({ "created": { k.clone(): { "id": id } } }))
            .collect();
        let carried = earlier.len();
        if self.essential || self.rest {
            let calls = request["methodCalls"].as_array().unwrap();
            assert_eq!(calls.len(), 1, "one call a request");
            assert!(
                !calls[0][1].to_string().contains("\"resultOf\""),
                "no back-references: {}",
                calls[0][1]
            );
        }
        for call in request["methodCalls"].as_array().unwrap() {
            let (name, args, id) = (call[0].as_str().unwrap(), &call[1], &call[2]);
            if name.starts_with("Task/")
                || name.starts_with("TaskList/")
                || name.starts_with("TaskNotification/")
            {
                assert!(
                    request["using"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|u| u == "urn:ietf:params:jmap:tasks"),
                    "{name} is asked using JMAP for Tasks"
                );
            }
            // RFC 9219: the S/MIME verdict is asked using its capability.
            if self.smime_and_vapid && name.starts_with("Email/") {
                assert!(
                    request["using"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|u| u == "urn:ietf:params:jmap:smimeverify"),
                    "{name} is asked using smimeverify"
                );
            }
            // RFC 8620 §7.2.1: push subscriptions belong to no account.
            if name.starts_with("PushSubscription/") || name == "Core/echo" {
                assert!(args.get("accountId").is_none(), "{name} names no account");
            } else {
                assert!(
                    args["accountId"] == "u1"
                        || (self.modern
                            && (args["accountId"] == "u2" || args["accountId"] == "u3"))
                        || (self.shared_dav.is_some() && args["accountId"] == "u4"),
                    "{name} names the account"
                );
            }
            for (n, v) in self.method(name, args, &earlier) {
                responses.push(json!([n, v, id]));
                if n == name {
                    earlier.push(v);
                }
            }
        }
        let mut reply = json!({ "methodResponses": responses, "sessionState": self.state_name() });
        if request.get("createdIds").is_some() {
            let mut ids = request["createdIds"].clone();
            for v in &earlier[carried..] {
                for (k, c) in v["created"].as_object().into_iter().flatten() {
                    ids[k] = c["id"].clone();
                }
            }
            reply["createdIds"] = ids;
        }
        reply
    }
    fn respond(&mut self, method: &str, path: &str, auth: &str, body: &[u8]) -> (u16, Vec<u8>) {
        self.paths.push(path.to_owned());
        // A CDN's presigned address: no sign-in wanted, nor kept.
        if let Some(blob) = path.strip_prefix("/cdn/") {
            self.cdn_auth.push(auth.to_owned());
            return match self.blobs.get(blob) {
                Some(b) => (200, b.clone()),
                None => (404, Vec::new()),
            };
        }
        if auth != AUTH && auth != TOKEN {
            return (401, b"{}".to_vec());
        }
        let base = format!("https://localhost:{}", self.port);
        if method == "GET"
            && path == "/.well-known/jmap"
            && let Some(to) = &self.session_redirect
        {
            // A 3xx's body is the Location it names (see `serve`).
            return (307, to.clone().into_bytes());
        }
        if method == "GET" && (path == "/.well-known/jmap" || path == "/jmap/session") {
            self.session_reads += 1;
            if self.modern {
                let mut session = self.modern_session(&base);
                if self.smime_and_vapid {
                    session["capabilities"]["urn:ietf:params:jmap:smimeverify"] = json!({});
                    session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:smimeverify"] =
                        json!({});
                    session["capabilities"]["urn:ietf:params:jmap:webpush-vapid"] = json!({
                        "applicationServerKey": "BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8"
                    });
                }
                if self.files_on {
                    session["capabilities"]["urn:ietf:params:jmap:filenode"] = json!({});
                    session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:filenode"] = json!({
                        "maxSizeFileNodeName": 255, "forbiddenNameChars": ":",
                        "mayCreateTopLevelFileNode": false,
                        "webUrlTemplate": "https://files.example/view/{id}",
                    });
                }
                if self.essential {
                    session["capabilities"]["urn:ietf:params:jmap:core"]["maxCallsInRequest"] =
                        json!(1);
                    session["downloadUrl"] = json!("");
                    session["uploadUrl"] = json!("");
                }
                if self.rest {
                    session.as_object_mut().unwrap().remove("apiUrl");
                    session["capabilities"]["urn:ietf:params:jmap:rest"] = json!({});
                    session["apiUrlRest"] =
                        json!(format!("{base}/rest/<methodCall>?accountId=<accountId>"));
                }
                if self.snooze_on {
                    session["capabilities"]["urn:ietf:params:jmap:mail:snooze"] = json!({});
                    session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:mail:snooze"] =
                        json!({});
                }
                if self.more_extensions {
                    let more = &mut session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:submission"]
                        ["submissionExtensions"];
                    more["MT-PRIORITY"] = json!(["MIXER"]);
                    for name in ["SUBMITTER", "MTRK", "RRVS", "CONPERM"] {
                        more[name] = json!([]);
                    }
                }
                if self.sieve_on {
                    session["capabilities"]["urn:ietf:params:jmap:sieve"] = json!({});
                    session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:sieve"] = json!({
                        "sieveExtensions": if self.sieve_no_dates {
                            json!(["fileinto", "vacation", "imap4flags", "include"])
                        } else {
                            json!(["fileinto", "vacation", "imap4flags", "include", "date", "relational"])
                        },
                        "maxSizeScript": 65536, "maxNumberScripts": 5 });
                }
                if self.shared_dav.is_some() {
                    session["accounts"]["u4"] = json!({ "name": "Bo", "isPersonal": false, "accountCapabilities": {
                        "urn:ietf:params:jmap:calendars": {}, "urn:ietf:params:jmap:tasks": {}, "urn:ietf:params:jmap:contacts": {} } });
                }
                if self.owners_said {
                    for account in ["u2", "u4"] {
                        if session["accounts"].get(account).is_some() {
                            session["accounts"][account]["accountCapabilities"]["urn:ietf:params:jmap:principals:owner"] =
                                json!({ "accountIdForPrincipal": "u1", "principalId": "P1" });
                        }
                    }
                }
                if self.tasks_on {
                    session["capabilities"]["urn:ietf:params:jmap:tasks"] = json!({});
                    session["primaryAccounts"]["urn:ietf:params:jmap:tasks"] = json!("u1");
                    if let Some(may) = self.may_create_task_list {
                        session["accounts"]["u1"]["accountCapabilities"]["urn:ietf:params:jmap:tasks"] =
                            json!({ "mayCreateTaskList": may });
                    }
                }
                if self.no_mail {
                    for cap in [
                        "urn:ietf:params:jmap:mail",
                        "urn:ietf:params:jmap:submission",
                        "urn:ietf:params:jmap:vacationresponse",
                        "urn:ietf:params:jmap:mdn",
                    ] {
                        session["capabilities"].as_object_mut().unwrap().remove(cap);
                        session["accounts"]["u1"]["accountCapabilities"]
                            .as_object_mut()
                            .unwrap()
                            .remove(cap);
                    }
                    session["primaryAccounts"]
                        .as_object_mut()
                        .unwrap()
                        .remove("urn:ietf:params:jmap:mail");
                    let accounts = session["accounts"].as_object_mut().unwrap();
                    accounts.remove("u2");
                    accounts.remove("u3");
                }
                self.offer_websocket(&mut session, &base);
                return (200, session.to_string().into_bytes());
            }
            let mut session = json!({
                    "capabilities": {
                        "urn:ietf:params:jmap:core": { "maxObjectsInGet": 100, "maxObjectsInSet": 100 },
                        "urn:ietf:params:jmap:mail": {},
                        "urn:ietf:params:jmap:submission": {},
                        "urn:ietf:params:jmap:quota": {},
                        "urn:ietf:params:jmap:sieve": {},
                    },
                    "accounts": { "u1": { "name": "qa@example.com", "accountCapabilities": {
                        "urn:ietf:params:jmap:mail": self.mail_caps.clone().unwrap_or(json!({})), "urn:ietf:params:jmap:submission": {},
                        "urn:ietf:params:jmap:sieve": {
                            "sieveExtensions": ["fileinto", "vacation", "imap4flags", "include"],
                            "maxSizeScript": self.sieve_max_size.unwrap_or(65536), "maxNumberScripts": 5 } } } },
                    "primaryAccounts": { "urn:ietf:params:jmap:mail": "u1" },
                    "username": "qa@example.com",
                    "apiUrl": format!("{base}/api"),
                    "downloadUrl": format!("{}/download/{{accountId}}/{{blobId}}/{{name}}?type={{type}}",
                        self.download_base.as_deref().unwrap_or(&base)),
                    "uploadUrl": format!("{base}/upload/{{accountId}}/"),
                    "state": self.state_name(),
            });
            self.offer_websocket(&mut session, &base);
            return (200, session.to_string().into_bytes());
        }
        if method == "POST" && path == "/api" {
            assert!(!self.rest, "REST calls only");
            let request: Value = serde_json::from_slice(body).unwrap();
            self.http_requests += 1;
            return (200, self.api(&request).to_string().into_bytes());
        }
        if method == "POST"
            && self.rest
            && let Some(call) = path.strip_prefix("/rest/")
        {
            self.rest_paths.push(path.to_owned());
            let request: Value = serde_json::from_slice(body).unwrap();
            let named = call.split('?').next().unwrap().replace("%2F", "/");
            assert_eq!(request["methodCalls"][0][0], named.as_str());
            let mut reply = self.api(&request);
            for r in reply["methodResponses"].as_array_mut().unwrap() {
                r[2] = json!("");
            }
            return (200, reply.to_string().into_bytes());
        }
        if method == "POST" && (path.starts_with("/upload/u1/") || path.starts_with("/upload/u2/"))
        {
            self.next += 1;
            let blob = format!("B{}", self.next);
            self.blobs.insert(blob.clone(), body.to_vec());
            return (
                201,
                json!({ "accountId": "u1", "blobId": blob, "type": "message/rfc822", "size": body.len() })
                    .to_string()
                    .into_bytes(),
            );
        }
        if method == "GET"
            && let Some(rest) = path.strip_prefix("/download/u1/")
        {
            let blob = rest.split('/').next().unwrap();
            self.downloads.push(blob.to_owned());
            if let Some(to) = self.blob_redirects.get(blob) {
                return (302, to.clone().into_bytes());
            }
            return match self.blobs.get(blob) {
                Some(b) => (200, b.clone()),
                None => (404, Vec::new()),
            };
        }
        (404, Vec::new())
    }
}

/// Whether RFC 8621 (§4.1.2) lets a header be asked for in a form. Headers
/// RFC 5322 and RFC 2369 define take only their own forms; other headers
/// take any form.
fn header_form_allowed(header: &str, form: &str) -> bool {
    let h = header.to_ascii_lowercase();
    let form = form.trim_end_matches(":all");
    let addresses = [
        "from",
        "sender",
        "reply-to",
        "to",
        "cc",
        "bcc",
        "resent-from",
        "resent-sender",
        "resent-reply-to",
        "resent-to",
        "resent-cc",
        "resent-bcc",
    ];
    let urls = [
        "list-help",
        "list-unsubscribe",
        "list-subscribe",
        "list-post",
        "list-owner",
        "list-archive",
    ];
    let ids = [
        "message-id",
        "in-reply-to",
        "references",
        "resent-message-id",
    ];
    let dates = ["date", "resent-date"];
    let text = ["subject", "comments", "keywords", "list-id"];
    let known = |list: &[&str]| list.contains(&h.as_str());
    let defined = known(&addresses) || known(&urls) || known(&ids) || known(&dates) || known(&text);
    match form {
        "asRaw" => true,
        "asText" => !defined || known(&text),
        "asAddresses" | "asGroupedAddresses" => !defined || known(&addresses),
        "asMessageIds" => !defined || known(&ids),
        "asDate" => !defined || known(&dates),
        "asURLs" => !defined || known(&urls),
        // A header name with a colon in it, or no form: the raw value.
        _ => true,
    }
}

fn serve(
    listener: std::net::TcpListener,
    tls: native_tls::TlsAcceptor,
    server: Arc<Mutex<Server>>,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Relaxed) {
        let socket = match listener.accept() {
            Ok((s, _)) => s,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                crate::sys::thread::sleep(Duration::from_millis(5));
                continue;
            }
            Err(e) => panic!("{e}"),
        };
        if server.lock().unwrap().offline {
            let _ = socket.shutdown(std::net::Shutdown::Both);
            continue;
        }
        socket.set_nonblocking(false).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let Ok(stream) = tls.accept(socket) else {
            continue;
        };
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        if reader.read_line(&mut line).is_err() || line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let (method, path) = (
            parts.next().unwrap_or_default().to_owned(),
            parts.next().unwrap_or_default().to_owned(),
        );
        let (mut length, mut auth) = (0usize, String::new());
        let mut ws_key = None;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            let header = header.trim_end();
            if header.is_empty() {
                break;
            }
            let (key, value) = header.split_once(':').unwrap();
            match key.to_ascii_lowercase().as_str() {
                "content-length" => length = value.trim().parse().unwrap(),
                "authorization" => auth = value.trim().to_owned(),
                "sec-websocket-key" => ws_key = Some(value.trim().to_owned()),
                _ => {}
            }
        }
        if let Some(key) = ws_key
            && method == "GET"
            && path == "/ws"
        {
            if server.lock().unwrap().websocket_api && (auth == AUTH || auth == TOKEN) {
                let server = server.clone();
                // Kept open for more requests: served on a thread of its own.
                crate::sys::thread::spawn(move || serve_websocket(reader, &key, &server));
            } else {
                let _ = write!(
                    reader.get_mut(),
                    "HTTP/1.1 401 X\r\nContent-Length: 0\r\n\r\n"
                );
            }
            continue;
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let (status, reply) = server.lock().unwrap().respond(&method, &path, &auth, &body);
        let stream = reader.get_mut();
        // A redirect's reply is where it goes.
        let (location, reply) = if (300..400).contains(&status) {
            (
                format!("Location: {}\r\n", String::from_utf8_lossy(&reply)),
                Vec::new(),
            )
        } else {
            (String::new(), reply)
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {status} X\r\n{location}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            reply.len()
        );
        let _ = stream.write_all(&reply);
        let _ = stream.flush();
        let _ = stream.shutdown();
    }
}

/// One WebSocket's requests (RFC 8887), after its handshake, until the
/// client closes it or is quiet for the socket's read timeout.
fn serve_websocket(
    mut reader: BufReader<native_tls::TlsStream<std::net::TcpStream>>,
    key: &str,
    server: &Arc<Mutex<Server>>,
) {
    server.lock().unwrap().ws_connections += 1;
    let accept = crate::sync::websocket::accept_for(key);
    let _ = write!(
        reader.get_mut(),
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\nSec-WebSocket-Protocol: jmap\r\n\r\n"
    );
    loop {
        let mut head = [0u8; 2];
        if reader.read_exact(&mut head).is_err() {
            return;
        }
        let len = match head[1] & 0x7f {
            126 => {
                let mut n = [0u8; 2];
                reader.read_exact(&mut n).unwrap();
                u16::from_be_bytes(n) as usize
            }
            127 => {
                let mut n = [0u8; 8];
                reader.read_exact(&mut n).unwrap();
                u64::from_be_bytes(n) as usize
            }
            n => n as usize,
        };
        let mut mask = [0u8; 4];
        reader.read_exact(&mut mask).unwrap();
        let mut payload = vec![0u8; len];
        reader.read_exact(&mut payload).unwrap();
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= mask[i % 4];
        }
        let reply = match head[0] & 0x0f {
            0x1 => {
                let text = String::from_utf8(payload).unwrap();
                match server.lock().unwrap().over_websocket(&text) {
                    Some(reply) => reply.to_string(),
                    None => continue,
                }
            }
            0x9 => {
                let _ = reader.get_mut().write_all(&[0x8A, 0]);
                continue;
            }
            _ => return,
        };
        let mut frame = vec![0x81];
        if reply.len() < 126 {
            frame.push(reply.len() as u8);
        } else if reply.len() <= u16::MAX as usize {
            frame.push(126);
            frame.extend_from_slice(&(reply.len() as u16).to_be_bytes());
        } else {
            frame.push(127);
            frame.extend_from_slice(&(reply.len() as u64).to_be_bytes());
        }
        frame.extend_from_slice(reply.as_bytes());
        if reader.get_mut().write_all(&frame).is_err() {
            return;
        }
        let _ = reader.get_mut().flush();
    }
}

#[test]
fn jmap_sync_read_change_send_and_folders() -> Result<()> {
    let (cert, tls) = tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(Server {
        port,
        state: 1,
        ..Default::default()
    }));
    {
        let mut s = server.lock().unwrap();
        s.blobs.insert("B-M1".into(), MESSAGE.to_vec());
        s.emails.push(Message {
            id: "M1".into(),
            blob: "B-M1".into(),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: "Over JMAP".into(),
            received: "2026-10-24T10:00:00Z".into(),
        });
        s.emails.push(Message {
            id: "M2".into(),
            blob: "B-M1".into(),
            mailboxes: vec!["w".into()],
            keywords: vec!["$seen".into(), "$flagged".into(), "later".into()],
            subject: "Filed away".into(),
            received: "2026-10-23T10:00:00Z".into(),
        });
    }
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (server, stop) = (server.clone(), stop.clone());
        crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
    };
    let result = (|| -> Result<()> {
        let (b, mut a, path) = backend(&cert)?;
        let _cleanup = Cleanup(path);
        a.provider = Provider::Jmap;
        a.incoming_port = port;
        b.check_jmap(&a, &b.test_secret.clone().unwrap())?;

        // The inbox lists, with what the listing says.
        let inbox = b.sync(&a, Folder::Inbox, 50)?;
        assert_eq!(inbox.len(), 1);
        let m = &inbox[0];
        assert_eq!(m.id, format!("{}:jmap:M1", a.id));
        assert_eq!(
            (m.sender.as_str(), m.subject.as_str()),
            ("Sophie Chen", "Over JMAP")
        );
        assert!(m.unread && !m.starred);
        assert_eq!(m.message_id, "<M1@example.com>");
        // Subscription details, asked for in the forms RFC 8621 allows.
        assert_eq!(m.list_unsubscribe, "<https://example.com/unsubscribe>");
        assert!(m.one_click);
        // The account's own folders are kept.
        assert_eq!(b.store.folders(&a.id)[0].name, "Work");
        // Starred is a query: M2, with its label.
        let starred = b.sync(&a, Folder::Starred, 50)?;
        assert_eq!(starred.len(), 1);
        assert_eq!(starred[0].folder, Folder::Other);
        assert_eq!(starred[0].remote_folder, "Work");
        assert_eq!(starred[0].labels(), ["later"]);

        // Opening downloads the source.
        let read = b.read(&a, m)?;
        assert!(read.body.as_deref().unwrap().contains("local JMAP fixture"));
        assert_eq!(b.store.raw(&m.id)?.as_deref(), Some(MESSAGE));

        // Changes reach the server.
        b.change_many(&a, std::slice::from_ref(m), Change::Read(true))?;
        b.change_many(
            &a,
            std::slice::from_ref(m),
            Change::Label("Later".into(), true),
        )?;
        {
            let s = server.lock().unwrap();
            let kw = &s.emails.iter().find(|e| e.id == "M1").unwrap().keywords;
            assert!(kw.contains(&"$seen".to_owned()) && kw.contains(&"later".to_owned()));
        }
        // Nothing changed since: one Email/changes, no listing.
        let before = server.lock().unwrap().calls.len();
        b.sync(&a, Folder::Starred, 50)?;
        let calls = server.lock().unwrap().calls[before..].to_vec();
        assert!(
            calls.contains(&"Email/query".to_owned()),
            "M1 changed: {calls:?}"
        );
        let before = server.lock().unwrap().calls.len();
        b.sync(&a, Folder::Starred, 50)?;
        assert_eq!(server.lock().unwrap().calls[before..], ["Email/changes"]);
        // Reading the folders again asks only what changed.
        let before = server.lock().unwrap().calls.len();
        b.with_jmap(&a, |s| s.reload_mailboxes())?;
        assert_eq!(server.lock().unwrap().calls[before..], ["Mailbox/changes"]);
        assert_eq!(b.with_jmap(&a, |s| s.mailboxes())?.len(), 5);

        // Moving keeps the row, in its new place.
        b.change_many(&a, std::slice::from_ref(m), Change::Move(Folder::Trash))?;
        assert_eq!(
            server
                .lock()
                .unwrap()
                .emails
                .iter()
                .find(|e| e.id == "M1")
                .unwrap()
                .mailboxes,
            ["t"]
        );
        assert_eq!(b.store.message(&m.id)?.unwrap().folder, Folder::Trash);
        assert!(b.sync(&a, Folder::Inbox, 50)?.is_empty());

        // Server search.
        let found = b.search_server(&a, &Folder::Archive.into(), "filed", 10);
        assert!(found.is_err(), "no Archive folder here");
        let found = b.search_server(&a, &Mailbox::Remote("Work".into()), "filed", 10)?;
        assert_eq!(found.total, 1);

        // Sending: added to Drafts, submitted, then filed in Sent.
        let draft = Draft {
            id: "d1".into(),
            account: a.id.clone(),
            to: "ana@example.org".into(),
            subject: "Hi".into(),
            body: "Hello".into(),
            ..Default::default()
        };
        b.send(&a, &draft)?;
        {
            let s = server.lock().unwrap();
            assert_eq!(
                s.sent,
                [(
                    "id1".to_owned(),
                    "qa@example.com".to_owned(),
                    vec!["ana@example.org".to_owned()]
                )]
            );
            // Made from its parts (RFC 8621 §4.6), not uploaded whole.
            let copy = s.emails.iter().find(|e| e.subject == "Hi").unwrap();
            assert_eq!(copy.mailboxes, ["s"]);
            assert!(!copy.keywords.contains(&"$draft".to_owned()));
            assert!(!s.calls.contains(&"Email/import".to_owned()));
            let source = String::from_utf8_lossy(&s.blobs[&copy.blob]).into_owned();
            assert!(source.contains("To: ana@example.org\r\n"), "{source}");
            assert!(source.contains("Hello"), "{source}");
        }

        // Quota, and deleting for good.
        let q = b.quota(&a)?.unwrap();
        assert_eq!((q.used_kib, q.limit_kib), (2, 1024));
        let trashed = b.store.message(&m.id)?.unwrap();
        b.delete_forever(&a, &[trashed])?;
        assert!(server.lock().unwrap().emails.iter().all(|e| e.id != "M1"));
        assert!(b.store.message(&m.id)?.is_none());
        Ok(())
    })();
    stop.store(true, Ordering::Relaxed);
    thread.join().unwrap();
    result
}

#[test]
fn jmap_refused_sign_in_is_an_access_failure() -> Result<()> {
    let (cert, tls) = tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(Server {
        port,
        ..Default::default()
    }));
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (server, stop) = (server.clone(), stop.clone());
        crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
    };
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let wrong = Secret {
        password: "wrong".into(),
        ..Default::default()
    };
    let error = b.check_jmap(&a, &wrong).unwrap_err();
    stop.store(true, Ordering::Relaxed);
    thread.join().unwrap();
    assert!(error.downcast_ref::<AccessFailure>().is_some(), "{error:#}");
    Ok(())
}

/// The fixture's certificate, its port, its state and its running thread.
type Started = (Vec<u8>, u16, Arc<Mutex<Server>>, Running);
/// Starts the fixture server.
fn start(server: Server) -> Result<Started> {
    let (cert, tls) = tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(Server { port, ..server }));
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (server, stop) = (server.clone(), stop.clone());
        crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
    };
    Ok((cert, port, server, Running(stop, Some(thread))))
}
struct Running(Arc<AtomicBool>, Option<crate::sys::thread::JoinHandle<()>>);
impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        if let Some(t) = self.1.take() {
            let _ = t.join();
        }
    }
}

#[test]
fn jmap_sieve_filters_and_vacation() -> Result<()> {
    let mut fixture = Server::default();
    fixture
        .blobs
        .insert("B-vendor".into(), b"require \"fileinto\";\r\n".to_vec());
    fixture
        .scripts
        .push(("V".into(), "vendor".into(), "B-vendor".into(), true));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;

    // Another app's script runs; Picacho's would include it.
    let state = b.filters(&a)?;
    assert_eq!(state.other_active.as_deref(), Some("vendor"));
    assert_eq!(state.filters.include.as_deref(), Some("vendor"));
    assert!(state.has("vacation") && !state.active);

    let mut filters = state.filters.clone();
    filters.rules.push(crate::sync::sieve::Rule {
        field: crate::sync::sieve::Field::From,
        value: "news@shop.example".into(),
        act: crate::sync::sieve::Act::Folder("Work".into()),
        stop: true,
        ..Default::default()
    });
    let saved = b.save_filters(&a, &filters)?;
    assert!(saved.active && saved.filters.mailbox_ids["Work"] == "w");
    {
        let s = server.lock().unwrap();
        let ours = s.scripts.iter().find(|x| x.1 == "picacho").unwrap();
        assert!(ours.3, "Picacho's script is the active one");
        let text = String::from_utf8_lossy(&s.blobs[&ours.2]).into_owned();
        assert!(text.contains("fileinto \"Work\";"), "{text}");
        assert!(text.contains("include :personal :optional \"vendor\";"));
    }
    // Read back as saved, with the folder's id (RFC 9042).
    let again = b.filters(&a)?;
    assert!(again.active);
    assert_eq!(again.filters, saved.filters);

    // Saved again: the same script is replaced, not a second one made,
    // and its text uploaded once for both validating and saving (RFC 9661).
    let blobs_before = server.lock().unwrap().blobs.len();
    b.save_filters(&a, &filters)?;
    assert_eq!(server.lock().unwrap().scripts.len(), 2);
    assert_eq!(server.lock().unwrap().blobs.len(), blobs_before + 1);

    // No rules: back to the script it included.
    let mut none = filters.clone();
    none.rules.clear();
    let off = b.save_filters(&a, &none)?;
    assert!(!off.active);
    let s = server.lock().unwrap();
    assert!(s.scripts.iter().find(|x| x.1 == "vendor").unwrap().3);
    Ok(())
}

/// A script written by hand: the other app's text to start from, checked
/// and saved as written, read back as written, and refused here (with its
/// line) when it requires what the server lacks.
#[test]
fn jmap_sieve_script_written_by_hand() -> Result<()> {
    let mut fixture = Server::default();
    fixture.blobs.insert(
        "B-vendor".into(),
        b"require \"fileinto\";\r\nkeep;\r\n".to_vec(),
    );
    fixture
        .scripts
        .push(("V".into(), "vendor".into(), "B-vendor".into(), true));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;

    let state = b.filters(&a)?;
    assert!(state.scripted);
    assert_eq!(
        state.other_text.as_deref(),
        Some("require \"fileinto\";\r\nkeep;\r\n")
    );

    let text = "require [\"fileinto\", \"imap4flags\"];\n# Bills\nif header :contains \"subject\" \"invoice\" {\n  addflag \"$bill\";\n  fileinto \"Bills\";\n}\n";
    let filters = crate::sync::sieve::Filters {
        raw: Some(text.into()),
        ..Default::default()
    };
    let checked = b.check_filters(&a, &filters)?;
    assert!(checked.by_server);
    let saved = b.save_filters(&a, &filters)?;
    assert!(saved.active && saved.scripted);
    {
        let s = server.lock().unwrap();
        let ours = s.scripts.iter().find(|x| x.1 == "picacho").unwrap();
        assert!(ours.3, "Picacho's script is the active one");
        let uploaded = String::from_utf8_lossy(&s.blobs[&ours.2]).into_owned();
        // As written, its lines where they were (the server's errors name
        // the editor's lines), CRLF.
        assert!(
            uploaded.starts_with("require [\"fileinto\", \"imap4flags\"];\r\n# Bills\r\n"),
            "{uploaded}"
        );
        assert!(!uploaded.contains("Picacho filters: "), "no JSON line");
    }
    let again = b.filters(&a)?;
    assert_eq!(again.filters.raw.as_deref(), Some(text));
    assert!(again.filters.rules.is_empty() && again.filters.include.is_none());

    // `variables` isn't among the server's extensions: refused before
    // anything is uploaded, naming the line.
    let blobs = server.lock().unwrap().blobs.len();
    let bad = crate::sync::sieve::Filters {
        raw: Some("# mine\nrequire \"variables\";\n".into()),
        ..Default::default()
    };
    let error = format!("{:#}", b.save_filters(&a, &bad).unwrap_err());
    assert!(
        error.starts_with("Line 2: ") && error.contains("variables"),
        "{error}"
    );
    assert!(b.check_filters(&a, &bad).is_err());
    assert_eq!(server.lock().unwrap().blobs.len(), blobs);

    // Nothing but comments: Picacho's script is turned off.
    let none = crate::sync::sieve::Filters {
        raw: Some("# nothing yet\n".into()),
        ..Default::default()
    };
    assert!(!b.save_filters(&a, &none)?.active);
    Ok(())
}

#[test]
fn jmap_refusals_say_which_method() -> Result<()> {
    let (cert, port, _server, _running) = start(Server {
        refuse: Some("Quota/get"),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let error = format!("{:#}", b.quota(&a).unwrap_err());
    assert!(
        error.contains("refused Quota/get (invalidArguments: ids)"),
        "{error}"
    );
    Ok(())
}

#[test]
fn jmap_browser_sign_in_uses_the_access_token() -> Result<()> {
    let (cert, port, _server, _running) = start(Server::default())?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    a.oauth = true;
    let token = Secret {
        access_token: "fixture-token".into(),
        expires_at: chrono::Utc::now().timestamp() + 3600,
        ..Default::default()
    };
    b.check_jmap(&a, &token)?;
    assert_eq!(b.jmap_username(&a, &token)?, "qa@example.com");
    // The password isn't tried in its place.
    let expired = Secret {
        password: "fixture-password".into(),
        access_token: "old".into(),
        ..Default::default()
    };
    let error = b.check_jmap(&a, &expired).unwrap_err();
    assert!(error.downcast_ref::<AccessFailure>().is_some(), "{error:#}");
    Ok(())
}

struct Cleanup(std::path::PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = crate::sys::fs::remove_dir_all(&self.0);
    }
}

/// Sending with encryption required, delivery reports asked for and a
/// message held for later: the envelope carries REQUIRETLS, RET/ENVID and
/// NOTIFY, and HOLDUNTIL, as the server offers them.
#[test]
fn jmap_submission_extensions_reach_the_envelope() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    a.require_tls = true;
    a.delivery_receipts = true;
    let d = Draft {
        id: "dsn-draft".into(),
        account: a.id.clone(),
        to: "recipient@example.com".into(),
        subject: "Encrypted all the way".into(),
        body: "Hello.".into(),
        ..Default::default()
    };
    b.store.save_draft(&d)?;
    let notes = b.send_noting(&a, &d)?;
    assert!(
        !notes.iter().any(|n| n.contains("delivery receipts")),
        "{notes:?}"
    );
    let envelope = server.lock().unwrap().envelopes[0].clone();
    let from = &envelope["mailFrom"]["parameters"];
    assert!(
        from.as_object().unwrap().contains_key("REQUIRETLS"),
        "{envelope}"
    );
    assert_eq!(from["RET"], "HDRS");
    assert_eq!(from["ENVID"], "dsn-draft");
    assert_eq!(
        envelope["rcptTo"][0]["parameters"]["NOTIFY"],
        "SUCCESS,FAILURE,DELAY"
    );

    // Held at the server for later, within what it allows.
    let options = crate::sync::jmap::SendOptions {
        hold_until: Some(chrono::Utc::now().timestamp() + 3600),
        ..Default::default()
    };
    b.send_jmap(
        &a,
        "qa@example.com",
        &["recipient@example.com".into()],
        MESSAGE,
        &options,
    )?;
    let envelope = server.lock().unwrap().envelopes[1].clone();
    let until = envelope["mailFrom"]["parameters"]["HOLDUNTIL"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(until.ends_with('Z') && until.len() == 20, "{until}");
    // Too far ahead for it: refused before anything is sent.
    let too_far = crate::sync::jmap::SendOptions {
        hold_until: Some(chrono::Utc::now().timestamp() + 3 * 86400),
        ..Default::default()
    };
    assert!(
        b.send_jmap(
            &a,
            "qa@example.com",
            &["r@example.com".into()],
            MESSAGE,
            &too_far
        )
        .is_err()
    );

    // A scheduled draft handed to the server, which holds it.
    a.require_tls = false;
    a.delivery_receipts = false;
    a.server_send_later = true;
    let later = Draft {
        id: "later".into(),
        account: a.id.clone(),
        to: "recipient@example.com".into(),
        subject: "Later".into(),
        body: "Hello.".into(),
        send_at: Some(chrono::Utc::now().timestamp() + 7200),
        ..Default::default()
    };
    b.store.save_draft(&later)?;
    assert!(b.hand_to_server(&a, "later")?);
    assert!(b.store.draft("later")?.is_none());
    let envelope = server.lock().unwrap().envelopes.last().unwrap().clone();
    assert!(
        envelope["mailFrom"]["parameters"]["HOLDUNTIL"].is_string(),
        "{envelope}"
    );
    // Too far ahead for it: stays scheduled here.
    let far = Draft {
        id: "far".into(),
        send_at: Some(chrono::Utc::now().timestamp() + 5 * 86400),
        ..later
    };
    b.store.save_draft(&far)?;
    assert!(!b.hand_to_server(&a, "far")?);
    assert!(b.store.draft("far")?.is_some());
    Ok(())
}

/// The rest of what SMTP's envelope carries goes in JMAP's too, where the
/// server offers it: ORCPT, MT-PRIORITY, SUBMITTER, MTRK (with its own
/// envelope id, kept for tracking), RRVS, CONPERM, and HOLDFOR for a
/// message due in a moment.
#[test]
fn jmap_envelopes_carry_smtps_other_parameters() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        more_extensions: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    a.delivery_receipts = true;
    a.dsn.delay = false;
    let d = Draft {
        id: "tracked".into(),
        account: a.id.clone(),
        to: "recipient@example.com".into(),
        subject: "Urgent".into(),
        body: "Hello.".into(),
        priority: crate::manage::model::Priority::High,
        ..Default::default()
    };
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    let envelope = server.lock().unwrap().envelopes[0].clone();
    let from = &envelope["mailFrom"]["parameters"];
    assert_eq!(from["MT-PRIORITY"], "4", "{envelope}");
    assert_eq!(from["SUBMITTER"], "qa@example.com");
    assert!(from["MTRK"].as_str().is_some_and(|m| m.len() == 28));
    // Tracked: a unique envelope id at the sender's domain (RFC 3885 §3.2).
    assert_eq!(from["ENVID"], "tracked@example.com");
    let rcpt = &envelope["rcptTo"][0]["parameters"];
    assert_eq!(rcpt["NOTIFY"], "SUCCESS,FAILURE");
    assert_eq!(rcpt["ORCPT"], "rfc822;recipient@example.com");
    assert!(
        !b.store
            .preference(&format!("mtrk:{}", a.id))
            .unwrap_or_default()
            .is_empty()
    );

    // RRVS for a recipient heard from before, CONPERM for a message whose
    // part says what may be converted, HOLDFOR for one due in a moment.
    let raw = b"From: qa@example.com\r\nTo: r@example.com\r\nSubject: Fax\r\nMIME-Version: 1.0\r\nContent-Type: text/plain\r\nContent-Convert: none\r\n\r\nHi.\r\n";
    let options = crate::sync::jmap::SendOptions {
        hold_until: Some(chrono::Utc::now().timestamp() + 60),
        valid_since: vec![("R@example.com".into(), 1_700_000_000)],
        ..Default::default()
    };
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        raw,
        &options,
    )?;
    let envelope = server.lock().unwrap().envelopes[1].clone();
    let from = &envelope["mailFrom"]["parameters"];
    assert!(
        from.as_object().unwrap().contains_key("CONPERM"),
        "{envelope}"
    );
    assert!(from.get("HOLDUNTIL").is_none());
    let held: u64 = from["HOLDFOR"].as_str().unwrap().parse()?;
    assert!((1..=60).contains(&held), "{held}");
    assert_eq!(
        envelope["rcptTo"][0]["parameters"]["RRVS"],
        "2023-11-14T22:13:20Z"
    );
    Ok(())
}

/// Where the server snoozes mail itself, a snooze is the server's: the
/// message goes to its `snoozed` mailbox with the time, and once the
/// server has brought it back it counts as woken.
#[test]
fn jmap_server_snoozes_mail_itself() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        snooze_on: true,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "e1".into(),
        blob: "B0".into(),
        mailboxes: vec!["i".into()],
        keywords: vec!["$seen".into()],
        subject: "Over JMAP".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let until = chrono::Utc::now().timestamp() + 3600;
    let folder = b.snooze(&a, &inbox, until)?;
    assert_eq!(folder, "Picacho/Snoozed");
    let snoozed_id = {
        let s = server.lock().unwrap();
        let boxes = s.boxes.clone().unwrap();
        let made = boxes.iter().find(|m| m["role"] == "snoozed").unwrap();
        assert_eq!(s.emails[0].mailboxes, [made["id"].as_str().unwrap()]);
        let (id, details) = &s.snoozes[0];
        assert_eq!(id, "e1");
        assert_eq!(details["moveToMailboxId"], "i");
        assert_eq!(details["setKeywords"]["$seen"], false);
        assert!(details["until"].as_str().unwrap().ends_with('Z'));
        made["id"].as_str().unwrap().to_owned()
    };
    let kept = b.snoozed(&a.id);
    assert!(kept[0].by_server && kept[0].ids == ["e1"]);
    // The server brings it back; here it's found woken.
    {
        let mut s = server.lock().unwrap();
        s.emails[0].mailboxes = vec!["i".into()];
        s.emails[0].keywords.clear();
        assert!(!s.emails[0].mailboxes.contains(&snoozed_id));
    }
    let woken = b.unsnooze(&a, &[kept[0].message_id.clone()])?;
    assert_eq!(woken.len(), 1);
    assert!(b.snoozed(&a.id).is_empty());
    Ok(())
}

/// A JMAP Essential server (one call a request, no download or upload
/// address) and a REST one (draft-ietf-jmap-rest, no `apiUrl`) are read:
/// results a call names are put in here, blobs read with Blob/get.
#[test]
fn jmap_essential_and_rest_servers_are_read() -> Result<()> {
    for (rest, refuse_paging) in [(false, false), (true, false), (false, true)] {
        let mut fixture = Server {
            modern: true,
            essential: !rest,
            rest,
            refuse_paging,
            ..Default::default()
        };
        fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
        fixture.emails.push(Message {
            id: "e1".into(),
            blob: "B0".into(),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: "Over JMAP".into(),
            received: "2026-10-24T10:00:00Z".into(),
        });
        let (cert, port, server, _running) = start(fixture)?;
        let (b, mut a, path) = backend(&cert)?;
        let _cleanup = Cleanup(path);
        a.provider = Provider::Jmap;
        a.incoming_port = port;
        b.store.save_account(&a)?;
        let inbox = b.sync(&a, Folder::Inbox, 50)?;
        assert_eq!(inbox.len(), 1, "rest: {rest}");
        let source = b.with_jmap(&a, |s| s.source("e1", 1 << 20))?;
        assert_eq!(source, MESSAGE, "rest: {rest}");
        let s = server.lock().unwrap();
        if rest {
            assert!(
                s.rest_paths
                    .iter()
                    .any(|p| p == "/rest/Email/query?accountId=u1"),
                "{:?}",
                s.rest_paths
            );
        } else {
            assert!(s.calls.contains(&"Blob/get".to_owned()));
            assert!(s.downloads.is_empty());
        }
    }
    Ok(())
}

/// Files kept on a JMAP server (draft-ietf-jmap-filenode) go in a Mail
/// Attachments directory inside the `documents` one, made once; a name
/// taken is the server's to change.
#[test]
fn jmap_files_are_kept_on_the_server() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        files_on: true,
        ..Default::default()
    };
    fixture.nodes.push(
        json!({ "@type": "Directory", "id": "n0", "name": "Documents",
                               "parentId": null, "role": "documents" }),
    );
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let keep = |name: &str| {
        b.with_jmap(&a, |s| {
            let bytes = b"%PDF-1.7 report".to_vec();
            let len = bytes.len() as u64;
            s.save_file(
                name,
                "application/pdf",
                Box::new(std::io::Cursor::new(bytes)),
                len,
            )
        })
    };
    let first = keep("Q3: report.pdf")?;
    assert_eq!(first.name, "Q3_ report.pdf");
    assert_eq!(
        first.web_url.as_deref(),
        Some("https://files.example/view/n3")
    );
    let again = keep("Q3: report.pdf")?;
    assert_eq!(again.name, "Q3_ report.pdf (2)");
    let s = server.lock().unwrap();
    let directories: Vec<&Value> = s
        .nodes
        .iter()
        .filter(|n| n["@type"] == "Directory" && n["name"] == "Mail Attachments")
        .collect();
    assert_eq!(directories.len(), 1);
    assert_eq!(directories[0]["parentId"], "n0");
    let file = s.nodes.iter().find(|n| n["id"] == "n3").unwrap();
    assert_eq!(file["mediaType"], "application/pdf");
    assert_eq!(
        s.blobs[file["blobId"].as_str().unwrap()],
        b"%PDF-1.7 report"
    );
    drop(s);
    // Listed to attach, files only, the newest first; one attached is a
    // copy among the draft's own files.
    let listed = b.jmap_server_files(&a)?;
    let names: Vec<&str> = listed.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Q3_ report.pdf (2)", "Q3_ report.pdf"]);
    assert_eq!(listed[0].size, 15);
    let path = b.attach_server_file(&a, "draft-1", &listed[1])?;
    assert_eq!(path.file_name().unwrap(), "Q3_ report.pdf");
    assert_eq!(
        crate::manage::sealed_files::read(&path)?,
        b"%PDF-1.7 report"
    );
    Ok(())
}

/// A JMAP calendar server's defaults (CalendarPreferences) say where new
/// events go until one is chosen here, and a choice here is told to it;
/// its participant identities are added (as `calendarAddress`, the
/// current draft's), renamed, made the default and removed; its event
/// notifications are asked for newest first (CalendarEventNotification/
/// query).
#[test]
fn jmap_calendar_defaults_identities_and_notices() -> Result<()> {
    let fixture = Server {
        modern: true,
        calendar_prefs: Some(json!({ "id": "singleton", "defaultCalendarId": "c2",
                                     "defaultParticipantIdentityId": "pi1" })),
        identities_kept: vec![
            json!({ "id": "pi1", "name": "QA", "calendarAddress": "mailto:qa@example.com" }),
        ],
        event_notifications: vec![
            json!({ "id": "en1", "created": "2026-12-01T09:00:00Z", "type": "created",
                    "changedBy": { "name": "Bo" }, "event": { "title": "Standup" } }),
            json!({ "id": "en2", "created": "2026-12-02T09:00:00Z", "type": "destroyed",
                    "changedBy": { "name": "Cy" }, "event": { "title": "Lunch" } }),
        ],
        ..Default::default()
    };
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    // The server's default, none chosen here.
    assert_eq!(b.default_calendar().unwrap().href, "jmap:c2");
    let notices = b.calendar_notices();
    assert_eq!(notices, ["Cy removed Lunch.", "Bo added Standup."]);
    assert!(
        server
            .lock()
            .unwrap()
            .calls
            .contains(&"CalendarEventNotification/query".to_owned())
    );
    let people = b.participant_identities("");
    assert_eq!(people.len(), 1);
    assert!(people[0].is_default && people[0].address == "qa@example.com");
    // Added, named, made the default, removed.
    b.change_participant_identities("", |s| {
        crate::sync::jscal::create_participant_identity(s, "Desk", "mailto:desk@example.com")
            .map(drop)
    })?;
    let added = server.lock().unwrap().identities_kept[1].clone();
    assert_eq!(added["calendarAddress"], "mailto:desk@example.com");
    b.change_participant_identities("", |s| {
        crate::sync::jscal::rename_participant_identity(s, "pi2", "Front desk")
    })?;
    b.change_participant_identities("", |s| {
        crate::sync::jscal::set_calendar_default(s, None, Some("pi2"))
    })?;
    let people = b.participant_identities("");
    let desk = people.iter().find(|p| p.id == "pi2").unwrap();
    assert!(desk.is_default && desk.name == "Front desk", "{people:?}");
    assert_eq!(people[0].id, "pi2", "the default first");
    b.change_participant_identities("", |s| {
        crate::sync::jscal::destroy_participant_identity(s, "pi1")
    })?;
    assert_eq!(b.participant_identities("").len(), 1);
    assert!(
        b.change_participant_identities("", |s| {
            crate::sync::jscal::create_participant_identity(s, "", "not an address").map(drop)
        })
        .is_err()
    );
    // Chosen here: told to the server too.
    b.set_default_calendar("jmap:c1")?;
    b.share_default_calendar("jmap:c1")?;
    assert_eq!(
        server.lock().unwrap().calendar_prefs.as_ref().unwrap()["defaultCalendarId"],
        "c1"
    );
    assert_eq!(b.default_calendar().unwrap().href, "jmap:c1");
    Ok(())
}

/// Encryption required where the JMAP server can't ask for it: refused,
/// as SMTP refuses it, rather than sent without.
#[test]
fn jmap_without_requiretls_refuses_to_send_when_it_is_required() -> Result<()> {
    let (cert, port, server, _running) = start(Server::default())?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    a.require_tls = true;
    let d = Draft {
        id: "plain".into(),
        account: a.id.clone(),
        to: "recipient@example.com".into(),
        subject: "Must be encrypted".into(),
        body: "Hello.".into(),
        ..Default::default()
    };
    b.store.save_draft(&d)?;
    let error = format!("{:#}", b.send(&a, &d).unwrap_err());
    assert!(error.contains("REQUIRETLS"), "{error}");
    assert!(server.lock().unwrap().sent.is_empty());
    Ok(())
}

/// A server with only JMAP's away reply: the filter settings offer it
/// alone, and saving writes VacationResponse.
#[test]
fn jmap_away_reply_without_sieve() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let state = b.filters(&a)?;
    assert!(state.vacation_only && state.has("vacation") && !state.active);
    let mut filters = state.filters.clone();
    filters.vacation = crate::sync::sieve::Vacation {
        on: true,
        subject: "Away".into(),
        body: "Back Monday.".into(),
        days: 7,
        from: Some("2026-12-01".into()),
        until: Some("2026-12-05".into()),
        ..Default::default()
    };
    let saved = b.save_filters(&a, &filters)?;
    assert!(saved.active && saved.vacation_only);
    let reply = server.lock().unwrap().vacation.clone();
    assert_eq!(reply["isEnabled"], true);
    assert_eq!(reply["fromDate"], "2026-12-01T00:00:00Z");
    assert_eq!(reply["toDate"], "2026-12-05T23:59:59Z");
    assert_eq!(reply["textBody"], "Back Monday.");
    // Read back as saved.
    assert_eq!(b.filters(&a)?.filters.vacation, filters.vacation);
    // Rules can't be kept here.
    filters.rules.push(crate::sync::sieve::Rule {
        field: crate::sync::sieve::Field::From,
        value: "x".into(),
        act: crate::sync::sieve::Act::Star,
        stop: false,
        ..Default::default()
    });
    assert!(b.save_filters(&a, &filters).is_err());
    // A formatted reply set by another app stays while its text does, and
    // follows the text once that changes (RFC 8621 §8.1 sends the HTML).
    server.lock().unwrap().vacation = json!({
        "id": "singleton", "isEnabled": true, "subject": "Away",
        "textBody": "Back Monday.", "htmlBody": "<p><b>Back</b> Monday.</p>",
    });
    let mut filters = b.filters(&a)?.filters;
    assert!(filters.vacation.html.is_some());
    b.save_filters(&a, &filters)?;
    assert_eq!(
        server.lock().unwrap().vacation["htmlBody"],
        "<p><b>Back</b> Monday.</p>"
    );
    filters.vacation.body = "Back <Tuesday>.\n\nAsk Bo.".into();
    b.save_filters(&a, &filters)?;
    assert_eq!(
        server.lock().unwrap().vacation["htmlBody"],
        "<p>Back &lt;Tuesday&gt;.</p><p>Ask Bo.</p>"
    );
    Ok(())
}

/// A JMAP server with Sieve that keeps an away reply of its own (another
/// app's VacationResponse) shows it beside Picacho's filters; taking it
/// into Picacho's turns the server's off once saved.
#[test]
fn jmap_server_away_reply_shows_beside_sieve() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    {
        let mut s = server.lock().unwrap();
        s.sieve_on = true;
        s.vacation = json!({ "id": "singleton", "isEnabled": true, "subject": "Out",
                             "textBody": "Away.", "toDate": "2026-12-24T23:59:59Z" });
    }
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let state = b.filters(&a)?;
    assert!(!state.vacation_only);
    let reply = state
        .server_reply
        .clone()
        .expect("the server's reply shows");
    assert_eq!(
        (reply.subject.as_str(), reply.until.as_deref()),
        ("Out", Some("2026-12-24"))
    );
    let mut filters = state.filters.clone();
    filters.vacation = reply;
    filters.server_reply_off = true;
    let saved = b.save_filters(&a, &filters)?;
    assert!(!saved.filters.server_reply_off);
    assert_eq!(server.lock().unwrap().vacation["isEnabled"], false);
    assert!(b.filters(&a)?.server_reply.is_none());
    Ok(())
}

/// Taken into Picacho's filters where Sieve can't tell dates, a dated away
/// reply stays the server's own (which keeps its dates), changed as edited;
/// the rules are saved all the same.
#[test]
fn jmap_dated_server_away_reply_stays_where_sieve_has_no_dates() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        sieve_on: true,
        sieve_no_dates: true,
        ..Default::default()
    })?;
    server.lock().unwrap().vacation = json!({ "id": "singleton", "isEnabled": true, "subject": "Out",
                                             "textBody": "Away.", "toDate": "2026-12-24T23:59:59Z" });
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let state = b.filters(&a)?;
    let mut filters = state.filters.clone();
    filters.vacation = state.server_reply.clone().unwrap();
    filters.vacation.body = "Away until the 24th.".into();
    filters.server_reply_off = true;
    filters.rules.push(crate::sync::sieve::Rule {
        field: crate::sync::sieve::Field::From,
        value: "shop@example.com".into(),
        act: crate::sync::sieve::Act::Star,
        stop: false,
        ..Default::default()
    });
    let saved = b.save_filters(&a, &filters)?;
    assert!(saved.active && !saved.filters.vacation.on);
    assert_eq!(saved.filters.rules.len(), 1);
    let reply = server.lock().unwrap().vacation.clone();
    assert_eq!(reply["isEnabled"], true);
    assert_eq!(reply["textBody"], "Away until the 24th.");
    assert_eq!(reply["toDate"], "2026-12-24T23:59:59Z");
    assert!(saved.server_reply.is_some());
    Ok(())
}

/// A mail account shared with the sign-in is found, added as an account of
/// its own that signs in as its owner, and read; the owner can't be
/// removed while it's there.
#[test]
fn jmap_shared_accounts_are_added_and_sign_in_as_their_owner() -> Result<()> {
    let (cert, port, _server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mut found = b.jmap_shared(&a)?;
    found.sort();
    // RFC 8620 §2: isPersonal and isReadOnly show in the names.
    assert_eq!(
        found,
        vec![
            ("u2".to_owned(), "Team (shared)".to_owned()),
            ("u3".to_owned(), "Archive (shared, read-only)".to_owned()),
        ]
    );
    let team = b.add_jmap_shared(&a, "u2", "Team")?;
    assert_eq!(team.jmap_account, "u2");
    assert_eq!(team.credentials_of, a.id);
    assert_eq!(team.label(), "Team");
    assert_eq!(b.jmap_shared(&a)?.len(), 1, "Team already added");
    // A read-only account's changes are refused before they're sent.
    let archive = b.add_jmap_shared(&a, "u3", "Archive")?;
    let error = b
        .with_jmap(&archive, |s| s.destroy(&["M1".to_owned()]))
        .unwrap_err();
    assert!(
        error
            .downcast_ref::<crate::sync::jmap::ReadOnly>()
            .is_some(),
        "{error:#}"
    );
    b.remove_account(&archive.id)?;
    b.sync(&team, Folder::Inbox, 50)?;
    let error = format!("{:#}", b.remove_account(&a.id).unwrap_err());
    assert!(error.contains("Team"), "{error}");
    b.remove_account(&team.id)?;
    b.remove_account(&a.id)?;
    Ok(())
}

/// A response naming another session state: the session is read again
/// before the next request. More calls than the server takes at once go
/// in several requests.
#[test]
fn jmap_session_changes_and_request_limits() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let ask = || b.with_jmap(&a, |s| s.identities().map(drop));
    ask()?;
    assert_eq!(server.lock().unwrap().session_reads, 1);
    server.lock().unwrap().session_state = "s2".into();
    ask()?;
    ask()?;
    assert_eq!(server.lock().unwrap().session_reads, 2, "read again once");
    // Three independent calls, two at a time.
    b.with_jmap(&a, |s| {
        let calls: Vec<(&str, Value)> = (0..3)
            .map(|_| ("Identity/get", json!({ "accountId": "u1" })))
            .collect();
        assert_eq!(s.call(&calls)?.len(), 3);
        Ok(())
    })?;
    Ok(())
}

/// Search results show the part of each message that matched.
#[test]
fn jmap_search_results_show_what_matched() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "e1".into(),
        blob: "B0".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Over JMAP".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, _server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let results = b.search_server(&a, &Folder::Inbox.into(), "jmap", 10)?;
    assert_eq!(results.mails.len(), 1);
    assert_eq!(results.mails[0].snippet, "…the fixture & more");
    // What matched is kept with the search, marked, for the row to show.
    let found = &results.snippets[&results.mails[0].id];
    let subject = found.subject.as_ref().expect("the subject matched");
    assert_eq!(subject.text, "Over JMAP");
    assert_eq!(subject.marks, vec![5..9]);
    let preview = found.preview.as_ref().unwrap();
    assert_eq!(&preview.text[preview.marks[0].clone()], "fixture");
    Ok(())
}

#[test]
fn jmap_shipping_mail_downloads_in_batches_for_the_summary() -> Result<()> {
    let (cert, tls) = tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(Server {
        port,
        state: 1,
        ..Default::default()
    }));
    {
        let mut s = server.lock().unwrap();
        for n in 1..=3 {
            let blob = format!("B-S{n}");
            let source = String::from_utf8_lossy(MESSAGE)
                .replace("local JMAP fixture", &format!("parcel {n}"));
            s.blobs.insert(blob.clone(), source.into_bytes());
            s.emails.push(Message {
                id: format!("S{n}"),
                blob,
                mailboxes: vec!["i".into()],
                keywords: vec![],
                subject: format!("Shipped {n}"),
                received: format!("2026-10-2{n}T10:00:00Z"),
            });
        }
    }
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (server, stop) = (server.clone(), stop.clone());
        crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
    };
    let result = (|| -> Result<()> {
        let (b, mut a, path) = backend(&cert)?;
        let _cleanup = Cleanup(path);
        a.provider = Provider::Jmap;
        a.incoming_port = port;
        b.check_jmap(&a, &b.test_secret.clone().unwrap())?;
        // Listed with the account's provider, as a signed-in account is.
        b.store.save_account(&a)?;
        let inbox = b.sync(&a, Folder::Inbox, 50)?;
        assert_eq!(inbox.len(), 3);
        let wanted: Vec<(String, String)> =
            inbox.iter().map(|m| (a.id.clone(), m.id.clone())).collect();
        let before = server.lock().unwrap().calls.len();
        let got = b.download_for_parcels(&wanted, &AtomicBool::new(false))?;
        assert_eq!(got, 3);
        // One request finds every source.
        let calls = server.lock().unwrap().calls[before..].to_vec();
        assert_eq!(calls, ["Email/get"]);
        for m in &inbox {
            let n = m.subject.trim_start_matches("Shipped ");
            let raw = b.store.raw(&m.id)?.expect("downloaded");
            assert!(String::from_utf8_lossy(&raw).contains(&format!("parcel {n}")));
        }
        Ok(())
    })();
    stop.store(true, Ordering::Relaxed);
    thread.join().unwrap();
    result
}

/// A mailbox's listing that changed is brought up to date from what
/// changed in it (Email/queryChanges): new mail read, removed mail asked
/// about, without listing the mailbox again.
#[test]
fn jmap_listing_changes_come_from_query_changes() -> Result<()> {
    let mut fixture = Server {
        query_changes: true,
        state: 1,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    let message = |id: &str, mailbox: &str, received: &str| Message {
        id: id.into(),
        blob: "B0".into(),
        mailboxes: vec![mailbox.into()],
        keywords: vec![],
        subject: format!("Message {id}"),
        received: received.into(),
    };
    fixture
        .emails
        .push(message("e1", "i", "2026-10-24T10:00:00Z"));
    fixture
        .emails
        .push(message("e2", "i", "2026-10-25T10:00:00Z"));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    assert_eq!(b.sync(&a, Folder::Inbox, 50)?.len(), 2);
    // A new message arrives; another moves to Trash.
    {
        let mut s = server.lock().unwrap();
        s.emails.push(message("e3", "i", "2026-10-26T10:00:00Z"));
        s.touch("e3", false);
        s.emails
            .iter_mut()
            .find(|m| m.id == "e1")
            .unwrap()
            .mailboxes = vec!["t".into()];
        s.touch("e1", false);
    }
    let before = server.lock().unwrap().calls.len();
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let calls = server.lock().unwrap().calls[before..].to_vec();
    assert!(
        calls.contains(&"Email/queryChanges".to_owned()),
        "{calls:?}"
    );
    assert!(
        !calls.contains(&"Email/query".to_owned()),
        "not listed again: {calls:?}"
    );
    let ids: Vec<String> = inbox
        .iter()
        .map(|m| m.id.rsplit(':').next().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["e3", "e2"]);
    // The moved message's row is in Trash now.
    let moved = b.store.message(&format!("{}:jmap:e1", a.id))?.unwrap();
    assert_eq!(moved.folder, Folder::Trash);
    Ok(())
}

/// Calendars and contacts kept by a JMAP server: read, added to, changed
/// and removed there, with the server told not to send invitations; and a
/// message held to send later is taken back.
#[test]
fn jmap_calendars_contacts_and_held_messages() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        ..Default::default()
    };
    fixture.events.push(json!({
        "@type": "Event", "id": "E0", "uid": "dentist@x", "title": "Dentist",
        "start": "2099-11-24T10:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
        "calendarIds": { "c1": true },
        "alerts": { "ten": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT10M" } } },
    }));
    fixture.cards.push(json!({
        "@type": "Card", "id": "K0", "uid": "bo", "name": { "full": "Bo Lindqvist" },
        "emails": { "work": { "@type": "EmailAddress", "address": "bo@example.se", "contexts": { "work": true } } },
    }));
    fixture.undo.insert("held1".into(), "pending".into());
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B0".into(),
        mailboxes: vec!["s".into()],
        keywords: vec!["$seen".into()],
        subject: "Held".into(),
        received: "2026-11-20T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    // Calendars.
    b.connect_jmap_calendar(&a)?;
    let cals = b.calendars();
    assert_eq!(cals.len(), 1);
    assert_eq!(
        (cals[0].href.as_str(), cals[0].color.as_str()),
        ("jmap:c1", "#3366ff")
    );
    let events = b.calendar_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.summary, "Dentist");
    assert_eq!(events[0].href, "jmap:E0");
    // Its reminder dismissed (RFC 8984 §4.5.2): `acknowledged` on its
    // alert, by the alert's key.
    let dentist = &events[0].event;
    assert_eq!(dentist.alarm_state(600).unwrap().uid, "ten");
    b.dismiss_reminder(&crate::manage::backend::calendar::reminders::ReminderRef {
        uid: "dentist@x".into(),
        start: dentist.start,
        end: dentist.end,
        fires: dentist.start - 600,
        alarm: "ten".into(),
        ..Default::default()
    })?;
    {
        let s = server.lock().unwrap();
        let e = s.events.iter().find(|e| e["id"] == "E0").unwrap();
        assert!(e["alerts"]["ten"]["acknowledged"].is_string(), "{e}");
    }
    assert!(
        b.calendar_events()[0]
            .event
            .alarm_state(600)
            .unwrap()
            .acknowledged
            .is_some()
    );
    let mut lunch = crate::sync::ical::Event {
        summary: "Lunch".into(),
        start: 4_100_000_000,
        end: 4_100_003_600,
        utc: true,
        alarms: vec![600],
        ..Default::default()
    };
    lunch.attendees.push(crate::sync::ical::Attendee {
        email: "bo@example.se".into(),
        ..Default::default()
    });
    let saved = b.save_event(lunch, None)?;
    assert!(saved.href.starts_with("jmap:E"));
    {
        let s = server.lock().unwrap();
        let made = s.events.iter().find(|e| e["title"] == "Lunch").unwrap();
        assert_eq!(made["calendarIds"]["c1"], true);
        assert_eq!(made["participants"]["p0"]["scheduleAgent"], "client");
        // Picacho invites by mail: the server is told to send nothing.
        assert!(
            s.scheduling.iter().all(|(sends, _)| !sends),
            "{:?}",
            s.scheduling
        );
    }
    b.delete_event(&saved.event.uid)?;
    assert!(
        !server
            .lock()
            .unwrap()
            .events
            .iter()
            .any(|e| e["title"] == "Lunch")
    );
    // Contacts.
    assert_eq!(b.connect_jmap_contacts(&a)?, 1);
    let mut bo = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Bo Lindqvist")
        .unwrap();
    bo.phones.push("+46 8 123".into());
    b.save_contact(bo)?;
    {
        let s = server.lock().unwrap();
        let card = s.cards.iter().find(|c| c["id"] == "K0").unwrap();
        assert_eq!(
            card["emails"]["work"]["contexts"]["work"], true,
            "the label stays"
        );
        assert_eq!(card["phones"]["phones1"]["number"], "+46 8 123");
    }
    let cy = b.save_contact(crate::sync::carddav::Card {
        name: "Cy".into(),
        emails: vec!["cy@example.net".into()],
        ..Default::default()
    })?;
    assert_eq!(cy.href, "jmap:K2");
    b.delete_contact(&cy.uid)?;
    assert_eq!(server.lock().unwrap().cards.len(), 1);
    // Held to send later: listed, and taken back once.
    let held = b.held_submissions(&a)?;
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].id, "held1");
    assert!(b.cancel_held(&a, "held1")?);
    {
        // Back in Drafts, as a draft.
        let s = server.lock().unwrap();
        let m = s.emails.iter().find(|m| m.id == "M1").unwrap();
        assert_eq!(m.mailboxes, ["d"]);
        assert!(m.keywords.contains(&"$draft".to_owned()));
    }
    assert!(!b.cancel_held(&a, "held1")?, "already taken back");
    // Its record goes once taken back (RFC 8621 §7.5).
    assert!(!server.lock().unwrap().undo.contains_key("held1"));
    assert!(b.submission_status(&a, "held1")?.is_none());
    server
        .lock()
        .unwrap()
        .undo
        .insert("held3".into(), "final".into());
    let status = b.submission_status(&a, "held3")?.unwrap();
    assert_eq!(status.undo, "final");
    assert_eq!(status.delivery[0].1, "queued");
    // RFC 8621 §7: a read receipt's `displayed`.
    assert_eq!(status.displayed, ["cy@example.net"]);
    // A pending one's record stays.
    server
        .lock()
        .unwrap()
        .undo
        .insert("held2".into(), "pending".into());
    assert!(
        b.with_jmap(&a, |s| s.forget_submissions(&["held2".to_owned()]))
            .is_err()
    );
    // Sent without keeping a copy: the message is gone once sent.
    let before = server.lock().unwrap().emails.len();
    let options = crate::sync::jmap::SendOptions {
        keep_no_copy: true,
        ..Default::default()
    };
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        MESSAGE,
        &options,
    )?;
    assert_eq!(server.lock().unwrap().emails.len(), before);
    Ok(())
}

/// Tasks over JMAP (JMAP for Tasks): the open ones in the task lists are
/// read, and added, edited, done and deleted on the server; an account
/// without a task list gets one for a new task.
#[test]
fn jmap_tasks_read_and_written() -> Result<()> {
    let fixture = Server {
        modern: true,
        tasks_on: true,
        task_lists: vec![
            json!({ "id": "l0", "name": "Groceries", "isDefault": false, "isSubscribed": true, "myRights": { "mayWrite": true } }),
            json!({ "id": "l1", "name": "Work", "isDefault": true, "isSubscribed": true, "myRights": { "mayWrite": true } }),
            json!({ "id": "hid", "name": "Hidden", "isSubscribed": true, "isVisible": false, "myRights": { "mayWrite": true } }),
            json!({ "id": "un", "name": "Team", "isSubscribed": false, "myRights": { "mayWrite": false } }),
        ],
        tasks: vec![
            json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "title": "Taxes",
                    "due": "2099-11-30T17:00:00", "timeZone": "Europe/Berlin", "priority": 1,
                    "alerts": { "a1": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT1H", "relativeTo": "end" } } } }),
            json!({ "@type": "Task", "id": "T2", "uid": "old@x", "taskListIds": { "l1": true }, "title": "Old", "progress": "completed" }),
            json!({ "@type": "Task", "id": "T3", "uid": "hid@x", "taskListIds": { "hid": true }, "title": "Hidden" }),
            json!({ "@type": "Task", "id": "T4", "uid": "team@x", "taskListIds": { "un": true }, "title": "Team" }),
        ],
        ..Default::default()
    };
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    // Connecting reads the tasks too: only the open one in a list shown.
    b.connect_jmap_calendar(&a)?;
    let tasks = b.calendar_tasks();
    assert_eq!(tasks.len(), 1, "{tasks:?}");
    assert_eq!(
        (
            tasks[0].event.summary.as_str(),
            tasks[0].href.as_str(),
            tasks[0].calendar.as_str()
        ),
        ("Taxes", "jmap:T1", "jmap:l1")
    );
    assert!(tasks[0].event.task);
    // The default list first; hidden and unsubscribed lists aren't kept.
    let lists: Vec<String> = b.task_lists().into_iter().map(|l| l.href).collect();
    assert_eq!(lists, ["jmap:l1", "jmap:l0"]);
    assert_eq!(b.task_calendar().unwrap().href, "jmap:l1");
    assert_eq!(b.sync_tasks()?, 1);
    // Edited: only what Picacho edits changes.
    let due = tasks[0].event.start + 86_400;
    b.edit_task("taxes@x", "Taxes 2026", "Forms", due, false)?;
    {
        let s = server.lock().unwrap();
        let t = s.tasks.iter().find(|t| t["id"] == "T1").unwrap();
        assert_eq!(
            (&t["title"], &t["description"], &t["due"]),
            (
                &json!("Taxes 2026"),
                &json!("Forms"),
                &json!("2099-12-01T17:00:00")
            )
        );
        assert_eq!(
            (&t["timeZone"], &t["priority"]),
            (&json!("Europe/Berlin"), &json!(1))
        );
    }
    // Its due date removed: the server takes it (§4.6, §5), without the
    // zone and the alert before the due time.
    b.edit_task("taxes@x", "Taxes 2026", "Forms", 0, false)?;
    {
        let s = server.lock().unwrap();
        let t = s.tasks.iter().find(|t| t["id"] == "T1").unwrap();
        assert!(t.get("due").is_none() && t.get("timeZone").is_none(), "{t}");
        assert_eq!(t["alerts"], json!({}));
    }
    // Added in the default list, then done, then deleted.
    let added = b.add_task("Call Bo", 0)?;
    assert_eq!(added.calendar, "jmap:l1");
    let id = added.href.strip_prefix("jmap:").unwrap().to_owned();
    {
        let s = server.lock().unwrap();
        let t = s.tasks.iter().find(|t| t["id"] == id.as_str()).unwrap();
        assert_eq!(
            (&t["@type"], &t["taskListIds"], &t["title"]),
            (&json!("Task"), &json!({ "l1": true }), &json!("Call Bo"))
        );
        assert!(t.get("due").is_none());
    }
    assert_eq!(b.calendar_tasks().len(), 2);
    b.complete_task(&added.event.uid, true)?;
    assert_eq!(
        server
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|t| t["id"] == id.as_str())
            .unwrap()["progress"],
        "completed"
    );
    assert_eq!(b.calendar_tasks().len(), 1);
    b.delete_task("taxes@x")?;
    assert!(!server.lock().unwrap().tasks.iter().any(|t| t["id"] == "T1"));
    assert!(b.calendar_tasks().is_empty());
    assert_eq!(b.sync_tasks()?, 0);
    // Only a hidden list to write to: not used, and none made beside it.
    server
        .lock()
        .unwrap()
        .task_lists
        .retain(|l| l["id"] == "hid" || l["id"] == "un");
    b.sync_tasks()?;
    assert!(b.add_task("Water plants", 0).is_err());
    assert_eq!(server.lock().unwrap().task_lists.len(), 2);
    // No list to put it in: one is made.
    server.lock().unwrap().task_lists.clear();
    b.sync_tasks()?;
    assert!(b.task_calendar().is_none());
    let made = b.add_task("Water plants", 4_100_000_000)?;
    assert_eq!(made.calendar, "jmap:L1");
    assert_eq!(server.lock().unwrap().task_lists[0]["name"], "Tasks");
    Ok(())
}

/// A JMAP task moved to another of the account's lists moves there in
/// place, its subtasks with it; what was done lately on the server is in
/// the Completed history, and can be made to do again.
#[test]
fn jmap_tasks_move_in_place_and_completed_history() -> Result<()> {
    let recently = chrono::DateTime::from_timestamp(chrono::Utc::now().timestamp() - 3600, 0)
        .unwrap()
        .to_rfc3339();
    let long_ago =
        chrono::DateTime::from_timestamp(chrono::Utc::now().timestamp() - 200 * 86_400, 0)
            .unwrap()
            .to_rfc3339();
    let fixture = Server {
        modern: true,
        tasks_on: true,
        task_lists: vec![
            json!({ "id": "l0", "name": "Home", "isSubscribed": true, "myRights": { "mayWrite": true } }),
            json!({ "id": "l1", "name": "Work", "isDefault": true, "isSubscribed": true, "myRights": { "mayWrite": true } }),
        ],
        tasks: vec![
            json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "title": "Taxes", "priority": 2,
                    "alerts": { "a1": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2099-01-01T00:00:00Z" } } } }),
            json!({ "@type": "Task", "id": "T5", "uid": "forms@x", "taskListIds": { "l1": true }, "title": "Forms",
                    "relatedTo": { "taxes@x": { "@type": "Relation", "relation": { "parent": true } } } }),
            json!({ "@type": "Task", "id": "T2", "uid": "old@x", "taskListIds": { "l1": true }, "title": "Old", "progress": "completed", "updated": recently }),
            json!({ "@type": "Task", "id": "T6", "uid": "older@x", "taskListIds": { "l1": true }, "title": "Older", "progress": "completed", "updated": long_ago }),
        ],
        ..Default::default()
    };
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    assert_eq!(b.calendar_tasks().len(), 2);
    let draft = super::calendar::tasks::TaskDraft {
        summary: "Taxes".into(),
        priority: 2,
        list: "jmap:l0".into(),
        ..Default::default()
    };
    let moved = b.edit_task_draft("taxes@x", &draft)?;
    assert_eq!(
        (moved.href.as_str(), moved.calendar.as_str()),
        ("jmap:T1", "jmap:l0")
    );
    {
        let s = server.lock().unwrap();
        for id in ["T1", "T5"] {
            let t = s.tasks.iter().find(|t| t["id"] == id).unwrap();
            assert_eq!(t["taskListIds"], json!({ "l0": true }), "{id}");
        }
        // Nothing else of it changed: its alert stays.
        assert!(s.tasks.iter().find(|t| t["id"] == "T1").unwrap()["alerts"]["a1"].is_object());
    }
    assert!(b.calendar_tasks().iter().all(|t| t.calendar == "jmap:l0"));
    // Done lately on the server: in the history; long ago: not.
    assert_eq!(b.sync_completed_tasks()?, 1);
    let done = b.completed_tasks();
    assert_eq!(done[0].event.uid, "old@x");
    assert!(done[0].event.completed_at > 0);
    b.reopen_task("old@x")?;
    assert_eq!(
        server
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|t| t["id"] == "T2")
            .unwrap()["progress"],
        "needs-action"
    );
    assert!(b.calendar_tasks().iter().any(|t| t.event.uid == "old@x"));
    Ok(())
}

/// Tasks over JMAP once read follow changes (Task/changes); a repeating
/// task is done one occurrence at a time; task alerts are reminders; and
/// tasks others changed (TaskNotification) are told like calendars'.
#[test]
fn jmap_tasks_follow_changes_repeat_remind_and_notify() -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let utc = |t: i64| {
        chrono::DateTime::from_timestamp(t, 0)
            .unwrap()
            .format("%Y-%m-%dT%H:%M:%S")
            .to_string()
    };
    // A weekly task that began three weeks ago, at 09:00 UTC.
    let first = (now - 21 * 86_400) / 86_400 * 86_400 + 9 * 3600;
    let fixture = Server {
        modern: true,
        tasks_on: true,
        task_lists: vec![
            json!({ "id": "l1", "name": "Home", "isDefault": true, "myRights": { "mayWrite": true } }),
        ],
        tasks: vec![
            json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "title": "Taxes",
                    "due": utc(now + 1800), "timeZone": "Etc/UTC",
                    "alerts": { "a1": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT1H", "relativeTo": "end" } } } }),
            json!({ "@type": "Task", "id": "T5", "uid": "bins@x", "taskListIds": { "l1": true }, "title": "Bins",
                    "start": utc(first), "due": utc(first + 3600), "timeZone": "Etc/UTC",
                    "recurrenceRule": { "@type": "RecurrenceRule", "frequency": "weekly" } }),
        ],
        task_notifications: vec![json!({ "id": "n1", "type": "updated", "taskId": "T1",
            "changedBy": { "name": "Bo", "email": "bo@example.se", "principalId": null },
            "task": { "@type": "Task", "title": "Taxes" }, "taskPatch": { "description": "Forms" } })],
        ..Default::default()
    };
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    // Told once, then gone from the server.
    assert!(
        b.calendar_notices()
            .iter()
            .any(|n| n == "Bo changed Taxes."),
        "{:?}",
        b.calendar_notices()
    );
    assert!(server.lock().unwrap().task_notifications.is_empty());
    let bins = |b: &Backend| {
        b.calendar_tasks()
            .into_iter()
            .find(|t| t.event.uid == "bins@x")
            .unwrap()
    };
    // The latest occurrence already due: three weeks on, or two.
    let shown = bins(&b).event.recurrence_id.unwrap();
    let latest_due = first + (now - first - 3600) / (7 * 86_400) * 7 * 86_400;
    assert_eq!(shown, latest_due);
    // The task alert an hour before it's due, half an hour ago: a reminder.
    let reminders = b.due_reminders(now);
    assert!(
        reminders.iter().any(|r| r.event.summary == "Taxes"),
        "{reminders:?}"
    );
    // Snoozed from its notification (RFC 9074 §7, draft-ietf-jmap-tasks
    // §5): the alert dismissed on the server, a snooze of it added.
    let taxes = reminders
        .iter()
        .find(|r| r.event.summary == "Taxes")
        .unwrap()
        .reminder
        .clone();
    b.snooze_reminder(&taxes, now + 600)?;
    {
        let s = server.lock().unwrap();
        let t = s.tasks.iter().find(|t| t["id"] == "T1").unwrap();
        let alerts = t["alerts"].as_object().unwrap();
        assert!(alerts["a1"]["acknowledged"].is_string(), "{alerts:?}");
        let snooze = alerts
            .values()
            .find(|a| a["relatedTo"]["a1"].is_object())
            .unwrap();
        assert_eq!(snooze["trigger"]["@type"], "AbsoluteTrigger");
    }
    // It goes off again then, not before.
    assert!(
        !b.due_reminders(now + 60)
            .iter()
            .any(|r| r.event.summary == "Taxes")
    );
    // Changed on the server: read by Task/changes, not all again.
    {
        let mut s = server.lock().unwrap();
        let t = s.tasks.iter_mut().find(|t| t["id"] == "T1").unwrap();
        t["title"] = json!("Taxes 2026");
        s.task_state += 1;
        let state = s.task_state;
        s.task_log.push((state, "T1".into(), false));
        s.calls.clear();
    }
    assert_eq!(b.sync_tasks()?, 2);
    {
        let s = server.lock().unwrap();
        assert!(
            s.calls.contains(&"Task/changes".to_owned()),
            "{:?}",
            s.calls
        );
        assert!(
            !s.calls.contains(&"Task/query".to_owned()),
            "only changes: {:?}",
            s.calls
        );
    }
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.summary == "Taxes 2026")
    );
    // The repeating one done: that occurrence alone, and the next listed.
    b.complete_task("bins@x", true)?;
    let key = utc(shown);
    {
        let s = server.lock().unwrap();
        let t = s.tasks.iter().find(|t| t["id"] == "T5").unwrap();
        assert_eq!(
            t["recurrenceOverrides"][&key]["progress"], "completed",
            "{t}"
        );
        assert!(t.get("progress").is_none(), "the series isn't done");
    }
    let next = bins(&b).event.recurrence_id.unwrap();
    assert_eq!(next, shown + 7 * 86_400);
    // Again: patched into the overrides now there.
    b.complete_task("bins@x", true)?;
    assert_eq!(bins(&b).event.recurrence_id, Some(next + 7 * 86_400));
    assert_eq!(
        server
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|t| t["id"] == "T5")
            .unwrap()["recurrenceOverrides"]
            .as_object()
            .unwrap()
            .len(),
        2
    );
    Ok(())
}

/// Task lists made, renamed and deleted (with their tasks) on a JMAP
/// server; its default list stays.
#[test]
fn jmap_task_lists_are_made_renamed_and_deleted() -> Result<()> {
    let fixture = Server {
        modern: true,
        tasks_on: true,
        task_lists: vec![
            json!({ "id": "l1", "name": "Work", "isDefault": true, "isSubscribed": true, "myRights": { "mayWrite": true } }),
        ],
        tasks: vec![
            json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "title": "Taxes" }),
        ],
        ..Default::default()
    };
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    assert!(!b.task_list_changeable("jmap:l1"), "the default stays");
    let sources = b.task_list_sources();
    assert_eq!(sources.len(), 1);
    let made = b.create_task_list(&sources[0], "Home")?;
    assert_eq!(made.href, "jmap:L2");
    assert!(b.task_list_changeable(&made.href));
    let draft = super::calendar::tasks::TaskDraft {
        summary: "Paint".into(),
        list: made.href.clone(),
        ..Default::default()
    };
    b.add_task_draft(&draft)?;
    b.rename_task_list(&made.href, "House")?;
    assert_eq!(
        server
            .lock()
            .unwrap()
            .task_lists
            .iter()
            .find(|l| l["id"] == "L2")
            .unwrap()["name"],
        "House"
    );
    // A repeat rule isn't taken here: JMAP's repeating tasks are made elsewhere.
    assert!(
        b.add_task_draft(&super::calendar::tasks::TaskDraft {
            repeat: Some("FREQ=DAILY".into()),
            ..draft.clone()
        })
        .is_err()
    );
    b.delete_task_list(&made.href)?;
    {
        let s = server.lock().unwrap();
        assert!(!s.task_lists.iter().any(|l| l["id"] == "L2"));
        assert!(!s.tasks.iter().any(|t| t["title"] == "Paint"));
    }
    assert!(!b.task_lists().iter().any(|l| l.href == made.href));
    assert!(!b.calendar_tasks().iter().any(|t| t.calendar == made.href));
    assert!(b.calendar_tasks().iter().any(|t| t.event.uid == "taxes@x"));
    Ok(())
}

/// An account that may not make task lists (`mayCreateTaskList`) isn't
/// asked to.
#[test]
fn jmap_task_lists_are_made_only_where_allowed() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        tasks_on: true,
        may_create_task_list: Some(false),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    let error = b.add_task("Taxes", 0).unwrap_err().to_string();
    assert!(error.contains("make task lists"), "{error}");
    assert!(
        !server
            .lock()
            .unwrap()
            .calls
            .contains(&"TaskList/set".to_owned())
    );
    Ok(())
}

/// A JMAP server without JMAP for Tasks has no tasks, and says so when
/// one is added.
#[test]
fn jmap_without_tasks_has_none() -> Result<()> {
    let (cert, port, _server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    assert_eq!(b.sync_tasks()?, 0);
    assert!(b.task_calendar().is_none());
    assert!(b.add_task("Taxes", 0).is_err());
    Ok(())
}

/// Calendars and contacts over JMAP read only what changed once read
/// (CalendarEvent/changes, ContactCard/changes), page through a query the
/// server cuts short, and don't overwrite a card changed elsewhere.
#[test]
fn jmap_calendars_and_contacts_sync_by_changes() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        dav_changes: true,
        query_limit: 2,
        ..Default::default()
    };
    for i in 0..5 {
        fixture.events.push(json!({
            "@type": "Event", "id": format!("E{i}"), "uid": format!("u{i}@x"), "title": format!("Event {i}"),
            "start": "2099-11-24T10:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
            "calendarIds": { "c1": true },
        }));
    }
    fixture.cards.push(json!({
        "@type": "Card", "id": "K0", "uid": "bo", "name": { "full": "Bo" }, "updated": "2026-11-01T00:00:00Z",
    }));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    // Every page of five, two at a time.
    assert_eq!(b.calendar_events().len(), 5);
    {
        let mut s = server.lock().unwrap();
        s.dav_state += 1;
        let state = s.dav_state;
        s.events.retain(|e| e["id"] != "E0");
        s.dav_log.push((state, 'e', "E0".into(), true));
        s.events[0]["title"] = json!("Renamed");
        s.dav_log.push((state, 'e', "E1".into(), false));
        s.calls.clear();
    }
    b.sync_calendar()?;
    let events = b.calendar_events();
    assert_eq!(events.len(), 4);
    assert!(events.iter().any(|e| e.event.summary == "Renamed"));
    {
        let s = server.lock().unwrap();
        assert!(
            s.calls.contains(&"CalendarEvent/changes".to_owned()),
            "{:?}",
            s.calls
        );
        assert!(
            !s.calls.contains(&"CalendarEvent/query".to_owned()),
            "only changes: {:?}",
            s.calls
        );
    }
    // Contacts: changes only, then a card changed elsewhere isn't overwritten.
    b.connect_jmap_contacts(&a)?;
    {
        let mut s = server.lock().unwrap();
        s.dav_state += 1;
        let state = s.dav_state;
        s.cards
            .push(json!({ "@type": "Card", "id": "K1", "uid": "cy", "name": { "full": "Cy" } }));
        s.dav_log.push((state, 'k', "K1".into(), false));
        s.calls.clear();
    }
    b.sync_contacts()?;
    assert!(b.contacts().iter().any(|c| c.name == "Cy"));
    assert!(
        server
            .lock()
            .unwrap()
            .calls
            .contains(&"ContactCard/changes".to_owned())
    );
    let mut bo = b.contacts().into_iter().find(|c| c.name == "Bo").unwrap();
    server.lock().unwrap().cards[0]["updated"] = json!("2026-11-02T00:00:00Z");
    bo.note = "Mine".into();
    let error = b.save_contact(bo).unwrap_err();
    assert!(
        error
            .downcast_ref::<crate::sync::jscal::Conflict>()
            .is_some(),
        "{error:#}"
    );
    {
        let s = server.lock().unwrap();
        let sets = s.calls.iter().filter(|c| *c == "ContactCard/set").count();
        assert_eq!(sets, 0, "not overwritten: {:?}", s.calls);
    }
    Ok(())
}

/// Contact photos the server keeps as blobs are downloaded once, several
/// at a time, and reused on later reads while the blob is the same.
#[test]
fn jmap_contact_photos_download_once_and_are_reused() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        dav_changes: true,
        ..Default::default()
    };
    for i in 0..6 {
        let blob = format!("P{i}");
        fixture
            .blobs
            .insert(blob.clone(), format!("photo {i}").into_bytes());
        fixture.cards.push(json!({
            "@type": "Card", "id": format!("K{i}"), "uid": format!("u{i}"), "name": { "full": format!("Person {i}") },
            "media": { "p": { "@type": "Media", "kind": "photo", "blobId": blob, "mediaType": "image/png" } },
        }));
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    assert_eq!(b.connect_jmap_contacts(&a)?, 6);
    {
        let mut downloads = server.lock().unwrap().downloads.clone();
        downloads.sort();
        assert_eq!(downloads, ["P0", "P1", "P2", "P3", "P4", "P5"]);
    }
    let three = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Person 3")
        .unwrap();
    assert_eq!(three.photo_bytes().as_deref(), Some(&b"photo 3"[..]));
    assert_eq!(three.photo_blob, "P3");
    // Read again: the photos are already here.
    {
        let mut s = server.lock().unwrap();
        s.downloads.clear();
        // One photo is replaced by a new blob, which is downloaded.
        s.blobs.insert("P9".into(), b"photo 9".to_vec());
        s.cards[1]["media"]["p"]["blobId"] = json!("P9");
        s.cards[3]["name"]["full"] = json!("Person 3b");
        s.dav_state += 1;
        let state = s.dav_state;
        s.dav_log.push((state, 'k', "K1".into(), false));
        s.dav_log.push((state, 'k', "K3".into(), false));
    }
    b.sync_contacts()?;
    assert_eq!(server.lock().unwrap().downloads, ["P9"]);
    let one = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Person 1")
        .unwrap();
    assert_eq!(one.photo_bytes().as_deref(), Some(&b"photo 9"[..]));
    // Changed, but its photo is the same blob: not downloaded again.
    let three = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Person 3b")
        .unwrap();
    assert_eq!(three.photo_bytes().as_deref(), Some(&b"photo 3"[..]));
    // A photo kept from before isn't an edit: saving leaves `media` alone.
    b.save_contact(three)?;
    assert_eq!(
        server.lock().unwrap().cards[3]["media"]["p"]["blobId"],
        "P3"
    );
    // A new photo goes up as a blob (RFC 9610 §2.2), not inlined.
    let mut changed = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Person 3b")
        .unwrap();
    changed.photo = "data:image/jpeg;base64,bmV3IHBob3Rv".into();
    b.save_contact(changed)?;
    let s = server.lock().unwrap();
    let media = &s.cards[3]["media"]["p"];
    assert!(media.get("uri").is_none(), "{media}");
    assert_eq!(media["mediaType"], "image/jpeg");
    let blob = media["blobId"].as_str().unwrap();
    assert_eq!(s.blobs[blob], b"new photo");
    Ok(())
}

/// A submission the server refuses as a whole (a method error, RFC 8620
/// §3.6.2) still lets the import before it be seen, so its copy is removed
/// rather than left behind in Drafts.
#[test]
fn jmap_refused_submission_leaves_no_orphaned_import() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        refuse: Some("EmailSubmission/set"),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let options = crate::sync::jmap::SendOptions::default();
    let error = b
        .send_jmap(
            &a,
            "qa@example.com",
            &["r@example.com".into()],
            MESSAGE,
            &options,
        )
        .unwrap_err();
    assert!(
        format!("{error:#}").contains("EmailSubmission/set"),
        "{error:#}"
    );
    let s = server.lock().unwrap();
    assert!(
        s.calls.contains(&"Email/import".to_owned()),
        "{:?}",
        s.calls
    );
    assert!(s.emails.is_empty(), "the imported copy is removed");
    Ok(())
}

/// A server without ContactCard/changes (`unknownMethod`) has its cards
/// read whole again, rather than failing the sync.
#[test]
fn jmap_contacts_without_changes_are_read_whole() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        ..Default::default()
    };
    fixture
        .cards
        .push(json!({ "@type": "Card", "id": "K0", "uid": "bo", "name": { "full": "Bo" } }));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    assert_eq!(b.connect_jmap_contacts(&a)?, 1);
    server
        .lock()
        .unwrap()
        .cards
        .push(json!({ "@type": "Card", "id": "K1", "uid": "cy", "name": { "full": "Cy" } }));
    assert_eq!(b.sync_contacts()?, 2);
    Ok(())
}

/// Copies, blob copies, held submissions and dismissed notices go in
/// pieces the server takes (RFC 8620 §5.1, §5.3: `maxObjectsInGet` and
/// `maxObjectsInSet`), however many there are.
#[test]
fn jmap_batches_respect_the_object_limits() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        max_objects: 2,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    for i in 0..5 {
        fixture.emails.push(Message {
            id: format!("M{i}"),
            blob: "B0".into(),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: format!("Message {i}"),
            received: "2026-10-24T10:00:00Z".into(),
        });
        fixture.undo.insert(format!("held{i}"), "pending".into());
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let ids: Vec<String> = (0..5).map(|i| format!("M{i}")).collect();
    let copied = b.with_jmap(&a, |s| s.copy_from("u2", &ids, "w", &[]))?;
    assert_eq!(copied.len(), 5);
    let blobs: Vec<String> = (0..5).map(|i| format!("B{i}")).collect();
    let copied = b.with_jmap(&a, |s| s.copy_blobs("u2", &blobs))?;
    assert_eq!(copied.len(), 5);
    assert_eq!(b.held_submissions(&a)?.len(), 5);
    let notices: Vec<crate::sync::jscal::Notice> = (0..5)
        .map(|i| crate::sync::jscal::Notice {
            id: format!("n{i}"),
            kind: "CalendarEventNotification".into(),
            text: String::new(),
        })
        .collect();
    b.with_jmap(&a, |s| crate::sync::jscal::dismiss_notices(s, &notices))?;
    let s = server.lock().unwrap();
    let count = |m: &str| s.calls.iter().filter(|c| *c == m).count();
    assert_eq!(count("Email/copy"), 3);
    assert_eq!(count("Blob/copy"), 3);
    assert_eq!(count("CalendarEventNotification/set"), 3);
    assert!(count("EmailSubmission/get") >= 3, "{:?}", s.calls);
    Ok(())
}

/// RFC 8620 §2.2: the well-known address's redirect within the server is
/// followed and remembered, so the next sign-in starts where it ended; one
/// to another host is refused, naming it.
#[test]
fn jmap_session_redirects_are_followed_and_kept() -> Result<()> {
    let (cert, port, server, _running) = start(Server::default())?;
    server.lock().unwrap().session_redirect =
        Some(format!("https://localhost:{port}/jmap/session"));
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.with_jmap(&a, |s| s.identities().map(drop))?;
    {
        let mut s = server.lock().unwrap();
        assert_eq!(s.paths[..2], ["/.well-known/jmap", "/jmap/session"]);
        s.paths.clear();
    }
    // Signed in again: straight to where the redirect went.
    b.jmap.lock().unwrap().clear();
    b.with_jmap(&a, |s| s.identities().map(drop))?;
    assert_eq!(server.lock().unwrap().paths[0], "/jmap/session");
    // Another host (an IP address isn't the name entered): refused.
    server.lock().unwrap().session_redirect =
        Some(format!("https://127.0.0.1:{port}/jmap/session"));
    let (b2, mut other, path2) = backend(&cert)?;
    let _cleanup2 = Cleanup(path2);
    other.provider = Provider::Jmap;
    other.incoming_port = port;
    let error = format!(
        "{:#}",
        b2.check_jmap(&other, &b2.test_secret.clone().unwrap())
            .unwrap_err()
    );
    assert!(
        error.contains("127.0.0.1") && error.contains("enter that as the server"),
        "{error}"
    );
    Ok(())
}

/// The session may put its endpoints on another domain than its own
/// (Fastmail's downloads are under `fastmailusercontent.com`): sign-in
/// takes them, and downloads go there with the credentials.
#[test]
fn jmap_session_endpoints_may_be_on_another_domain() -> Result<()> {
    let mut fixture = Server::default();
    fixture.blobs.insert("B-1".into(), MESSAGE.to_vec());
    let (cert, port, server, _running) = start(fixture)?;
    server.lock().unwrap().download_base = Some(format!("https://127.0.0.1:{port}"));
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let bytes = b.with_jmap(&a, |s| {
        s.download("B-1", "m.eml", "message/rfc822", 1 << 20)
    })?;
    assert_eq!(bytes, MESSAGE);
    assert_eq!(server.lock().unwrap().downloads, ["B-1"]);
    Ok(())
}

/// A download redirected to another host (a CDN's presigned address) is
/// followed without the account's credentials.
#[test]
fn jmap_blob_redirects_drop_credentials_off_the_origin() -> Result<()> {
    let mut fixture = Server::default();
    fixture.blobs.insert("B-cdn".into(), MESSAGE.to_vec());
    let (cert, port, server, _running) = start(fixture)?;
    server.lock().unwrap().blob_redirects.insert(
        "B-cdn".into(),
        format!("https://127.0.0.1:{port}/cdn/B-cdn"),
    );
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let bytes = b.with_jmap(&a, |s| {
        s.download("B-cdn", "m.eml", "message/rfc822", 1 << 20)
    })?;
    assert_eq!(bytes, MESSAGE);
    assert_eq!(
        server.lock().unwrap().cdn_auth,
        [""],
        "no Authorization off the origin"
    );
    // Back on the origin, the credentials go again.
    server.lock().unwrap().blob_redirects.insert(
        "B-cdn".into(),
        format!("https://localhost:{port}/download/u1/B-1/m.eml"),
    );
    server
        .lock()
        .unwrap()
        .blobs
        .insert("B-1".into(), b"one".to_vec());
    let bytes = b.with_jmap(&a, |s| {
        s.download("B-cdn", "m.eml", "message/rfc822", 1 << 20)
    })?;
    assert_eq!(bytes, b"one");
    Ok(())
}

/// More calls than the server takes in one request: a creation id made in
/// one request is named in the next, carried in `createdIds` (RFC 8620
/// §3.3).
#[test]
fn jmap_creation_ids_cross_requests() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let blob = b.with_jmap(&a, |s| s.upload(MESSAGE, "message/rfc822"))?;
    // The server takes two calls a time: the submission goes in a second
    // request, naming the import's `#m`.
    let answers = b.with_jmap(&a, |s| {
        s.call(&[
            ("Email/import", json!({ "accountId": "u1", "emails": { "m": {
                "blobId": blob, "mailboxIds": { "d": true }, "keywords": {} } } })),
            ("Identity/get", json!({ "accountId": "u1" })),
            ("EmailSubmission/set", json!({ "accountId": "u1", "create": { "s": {
                "identityId": "id1", "emailId": "#m",
                "envelope": { "mailFrom": { "email": "qa@example.com" }, "rcptTo": [{ "email": "r@example.com" }] } } } })),
        ])
    })?;
    assert_eq!(answers.len(), 3);
    assert_eq!(answers[2].value()?["created"]["s"]["id"], "sub1");
    assert_eq!(server.lock().unwrap().sent.len(), 1);
    Ok(())
}

/// A card is changed with `ifInState` (RFC 8620 §5.3): another card's change
/// in between moves the state, and the change is tried again since this card
/// is as it was; this card's own change in between is a conflict.
#[test]
fn jmap_card_changes_use_if_in_state() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        dav_changes: true,
        ..Default::default()
    };
    fixture.cards.push(json!({ "@type": "Card", "id": "K0", "uid": "bo", "name": { "full": "Bo" }, "updated": "1" }));
    fixture.cards.push(json!({ "@type": "Card", "id": "K1", "uid": "cy", "name": { "full": "Cy" }, "updated": "1" }));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_contacts(&a)?;
    // Saved as read: one ContactCard/set, with the state it was read in.
    let mut bo = b.contacts().into_iter().find(|c| c.name == "Bo").unwrap();
    bo.note = "One".into();
    let bo = b.save_contact(bo)?;
    assert_eq!(
        server.lock().unwrap().cards[0]["notes"]["n1"]["note"],
        "One"
    );
    // Another card changes on the server: the state moves, this card is
    // still as read, so the change goes through on the second try.
    {
        let mut s = server.lock().unwrap();
        s.dav_state += 1;
        s.calls.clear();
    }
    let mut again = bo.clone();
    again.note = "Two".into();
    b.save_contact(again)?;
    {
        let s = server.lock().unwrap();
        assert_eq!(s.cards[0]["notes"]["n1"]["note"], "Two");
        assert_eq!(
            s.calls.iter().filter(|c| *c == "ContactCard/set").count(),
            2,
            "{:?}",
            s.calls
        );
    }
    Ok(())
}

/// Mailboxes (RFC 8621 §2): rights, subscription and thread counts are
/// read; a folder is moved under another and subscribed to; a folder the
/// sign-in may not rename is refused before anything is sent; and a folder
/// with mail is deleted with it only when asked (`onDestroyRemoveEmails`).
#[test]
fn jmap_mailbox_rights_moves_and_removal() -> Result<()> {
    let mut fixture = Server {
        boxes: Some(vec![
            json!({ "id": "i", "name": "Inbox", "role": "inbox", "parentId": null, "totalThreads": 3, "unreadThreads": 1,
                "myRights": { "mayRename": false, "mayDelete": false, "mayCreateChild": true, "mayAddItems": true } }),
            json!({ "id": "w", "name": "Work", "parentId": null, "isSubscribed": true }),
            json!({ "id": "r", "name": "Reports", "parentId": null, "myRights": { "mayAddItems": false } }),
            json!({ "id": "p", "name": "Projects", "parentId": null, "isSubscribed": false }),
        ]),
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B0".into(),
        mailboxes: vec!["p".into()],
        keywords: vec![],
        subject: "Plans".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.with_jmap(&a, |s| {
        let boxes = s.reload_mailboxes()?;
        let inbox = boxes.iter().find(|m| m.id == "i").unwrap();
        assert_eq!((inbox.total_threads, inbox.unread_threads), (3, 1));
        assert!(!inbox.may_rename() && !inbox.may_delete() && inbox.may_create_child());
        assert_eq!(
            boxes.iter().find(|m| m.id == "p").unwrap().is_subscribed,
            Some(false)
        );
        // Refused here: the server isn't asked.
        let before = server.lock().unwrap().calls.len();
        assert!(s.rename_mailbox("i", "Post").is_err());
        assert!(s.move_mailbox("i", Some("w")).is_err());
        assert!(s.destroy_mailbox_with("i", true).is_err());
        assert_eq!(server.lock().unwrap().calls.len(), before);
        // A folder that takes no messages: refused here.
        let mut patch = serde_json::Map::new();
        patch.insert("M1".into(), json!({ "mailboxIds/r": true }));
        let e = s.update(patch).unwrap_err();
        assert!(e.to_string().contains("Reports"), "{e}");
        // With mail in it, unless its mail goes too: refused.
        assert!(s.destroy_mailbox_with("p", false).is_err());
        Ok(())
    })?;
    // Only JMAP servers move folders this way: refused before anything is
    // sent. (IMAP subscribes too: `extension_tests`.)
    let mut imap = a.clone();
    imap.provider = Provider::Imap;
    assert!(
        b.move_remote_folder(&imap, "Projects", Some("Work"))
            .is_err()
    );
    let mut pop = a.clone();
    pop.provider = Provider::Pop3;
    assert!(b.subscribe_remote_folder(&pop, "Projects", true).is_err());
    assert!(b.subscribed_remote_folders(&pop).is_err());
    // Moved under Work, its path changing with it, and subscribed to.
    let change = b.move_remote_folder(&a, "Projects", Some("Work"))?;
    assert_eq!(
        change.moved,
        [("Projects".to_owned(), "Work/Projects".to_owned())]
    );
    let moved = change
        .folders
        .iter()
        .find(|f| f.name == "Work/Projects")
        .expect("listed under its new path");
    assert_eq!((moved.depth, moved.subscribed), (1, Some(false)));
    // Saved as the account's folders.
    assert!(
        b.store
            .folders(&a.id)
            .iter()
            .any(|f| f.name == "Work/Projects")
    );
    // Already there, inside itself, or inside a folder that takes no
    // folders: nothing is sent.
    let before = server.lock().unwrap().calls.len();
    let again = b.move_remote_folder(&a, "Work/Projects", Some("Work"))?;
    assert!(again.moved.is_empty());
    assert!(
        b.move_remote_folder(&a, "Work", Some("Work/Projects"))
            .is_err(),
        "not inside itself"
    );
    assert!(
        b.move_remote_folder(&a, "Work/Projects", Some("Reports"))
            .is_err(),
        "Reports takes no folders"
    );
    assert!(
        b.move_remote_folder(&a, "Inbox", None).is_err(),
        "a standard folder isn't one of the account's own"
    );
    assert!(
        !server.lock().unwrap().calls[before..]
            .iter()
            .any(|c| c == "Mailbox/set"),
        "{:?}",
        server.lock().unwrap().calls
    );
    assert!(
        !b.subscribed_remote_folders(&a)?
            .contains(&"Work/Projects".to_owned())
    );
    let folders = b.subscribe_remote_folder(&a, "Work/Projects", true)?;
    assert_eq!(
        folders
            .iter()
            .find(|f| f.name == "Work/Projects")
            .and_then(|f| f.subscribed),
        Some(true)
    );
    // This fixture has no Mailbox/queryChanges: listed again.
    assert!(
        b.subscribed_remote_folders(&a)?
            .contains(&"Work/Projects".to_owned())
    );
    assert!(
        server
            .lock()
            .unwrap()
            .calls
            .contains(&"Mailbox/queryChanges".to_owned())
    );
    // Deleted with the mail only it held.
    let left = b.delete_remote_folder(&a, "Work/Projects")?;
    assert!(left.iter().all(|f| f.name != "Work/Projects"));
    assert!(server.lock().unwrap().emails.is_empty());
    Ok(())
}

/// Offline, folders made, renamed, moved, subscribed to and deleted,
/// mail deleted for good, filters saved and events saved show at once and
/// wait; the next connection sends them, in the order they were made,
/// before anything is read.
#[test]
fn jmap_work_done_offline_waits_for_the_connection() -> Result<()> {
    let mut fixture = Server {
        boxes: Some(vec![
            json!({ "id": "i", "name": "Inbox", "role": "inbox", "parentId": null }),
            json!({ "id": "t", "name": "Trash", "role": "trash", "parentId": null }),
            json!({ "id": "w", "name": "Work", "parentId": null, "isSubscribed": true }),
            json!({ "id": "p", "name": "Projects", "parentId": null, "isSubscribed": false }),
            json!({ "id": "o", "name": "Old", "parentId": null, "isSubscribed": true }),
        ]),
        modern: true,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B0".into(),
        mailboxes: vec!["t".into()],
        keywords: vec![],
        subject: "Thrown away".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let trash = b.sync(&a, Folder::Trash, 50)?;
    assert_eq!(trash.len(), 1);
    b.connect_jmap_calendar(&a)?;
    let filters = b.filters(&a)?.filters;

    server.lock().unwrap().offline = true;
    let calls = server.lock().unwrap().calls.len();
    // Folders: shown at once.
    let made = b.create_remote_folder(&a, Some("Work"), "Taxes")?;
    assert!(
        made.folders
            .iter()
            .any(|f| f.name == "Work/Taxes" && f.depth == 1)
    );
    let renamed = b.rename_remote_folder(&a, "Projects", "Plans")?;
    assert_eq!(renamed.moved, [("Projects".to_owned(), "Plans".to_owned())]);
    b.move_remote_folder(&a, "Plans", Some("Work"))?;
    let subscribed = b.subscribe_remote_folder(&a, "Work/Plans", true)?;
    assert_eq!(
        subscribed
            .iter()
            .find(|f| f.name == "Work/Plans")
            .and_then(|f| f.subscribed),
        Some(true)
    );
    let left = b.delete_remote_folder(&a, "Old")?;
    assert!(left.iter().all(|f| f.name != "Old"));
    // Deleting for good: gone from here at once.
    b.delete_forever(&a, &trash)?;
    assert!(b.store.message(&trash[0].id)?.is_none());
    // Filters (this server has an away reply alone): shown as they will be.
    let mut next = filters.clone();
    next.vacation.on = true;
    next.vacation.subject = "Away".into();
    next.vacation.body = "Back on Monday.".into();
    let saved = b.save_filters(&a, &next)?;
    assert!(saved.queued);
    let shown = b.filters(&a)?;
    assert!(shown.queued);
    assert_eq!(shown.filters, next);
    // An event: kept here, not on the server yet.
    let lunch = crate::sync::ical::Event {
        summary: "Lunch".into(),
        start: 4_100_000_000,
        end: 4_100_003_600,
        utc: true,
        ..Default::default()
    };
    let kept = b.save_event(lunch, None)?;
    assert!(kept.href.is_empty());
    assert!(
        b.calendar_events()
            .iter()
            .any(|e| e.event.summary == "Lunch")
    );
    assert_eq!(b.calendar_changes_waiting(), 1);
    assert_eq!(b.queued_messages(&a.id), 7);
    // Nothing reached the server.
    {
        let s = server.lock().unwrap();
        assert_eq!(s.calls.len(), calls);
        assert!(s.emails.iter().any(|e| e.id == "M1"));
        assert!(s.events.is_empty());
    }

    // Back online: the next sync sends them all first.
    server.lock().unwrap().offline = false;
    b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(b.queued_messages(&a.id), 0);
    assert!(
        b.offline_problems(&a.id).is_empty(),
        "{:?}",
        b.offline_problems(&a.id)
    );
    {
        let s = server.lock().unwrap();
        assert!(s.emails.iter().all(|e| e.id != "M1"), "deleted for good");
        let boxes = s.boxes.as_ref().unwrap();
        let named = |n: &str| boxes.iter().find(|m| m["name"] == n).cloned();
        assert_eq!(named("Taxes").unwrap()["parentId"], "w");
        let plans = named("Plans").expect("renamed");
        assert_eq!(plans["parentId"], "w");
        assert_eq!(plans["isSubscribed"], true);
        assert!(named("Projects").is_none() && named("Old").is_none());
        assert_eq!(s.vacation["subject"], "Away", "{}", s.vacation);
    }
    let folders: Vec<String> = b.store.folders(&a.id).into_iter().map(|f| f.name).collect();
    assert!(folders.contains(&"Work/Taxes".to_owned()), "{folders:?}");
    assert!(folders.contains(&"Work/Plans".to_owned()), "{folders:?}");
    // The calendar's go with its next sync, and the event takes its place
    // on the server.
    b.sync_calendar()?;
    assert_eq!(b.calendar_changes_waiting(), 0);
    assert_eq!(server.lock().unwrap().events.len(), 1);
    let events = b.calendar_events();
    let lunch: Vec<_> = events
        .iter()
        .filter(|e| e.event.summary == "Lunch")
        .collect();
    assert_eq!(lunch.len(), 1, "saved once");
    assert!(lunch[0].href.starts_with("jmap:"), "{:?}", lunch[0].href);
    Ok(())
}

/// Identities are read with their Reply-To, Bcc and signatures (RFC 8621
/// §6), and once read, only what changed is asked (Identity/changes).
#[test]
fn jmap_identities_read_their_defaults_and_changes() -> Result<()> {
    let (cert, port, server, _running) = start(Server::default())?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let list = b.jmap_identities(&a)?;
    assert_eq!(list.len(), 1);
    assert_eq!(
        crate::sync::jmap::addresses(&list[0].reply_to),
        "QA desk <desk@example.com>"
    );
    assert_eq!(list[0].text_signature, "-- \nQA");
    assert_eq!(list[0].html_signature, "<p>QA</p>");
    server
        .lock()
        .unwrap()
        .extra_identities
        .push(json!({ "id": "id2", "name": "Ops", "email": "ops@example.com" }));
    let before = server.lock().unwrap().calls.len();
    let list = b.jmap_identities(&a)?;
    assert_eq!(list.len(), 2);
    let calls = server.lock().unwrap().calls[before..].to_vec();
    assert_eq!(calls, ["Identity/changes", "Identity/get"]);
    // Nothing changed: no Identity/get at all.
    let before = server.lock().unwrap().calls.len();
    assert_eq!(b.jmap_identities(&a)?.len(), 2);
    assert_eq!(server.lock().unwrap().calls[before..], ["Identity/changes"]);
    Ok(())
}

/// Server scheduling for JMAP calendars is opt-in. Off (the default), the
/// server is told to send nothing and Picacho emails the guests, as before.
/// On, the server sends for events organized here and Picacho emails
/// nothing; never both for one change. Invitations from others are still
/// answered by mail, the server sending nothing.
#[test]
fn jmap_calendar_scheduling_uses_one_channel() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    let lunch = |uid: &str, organizer: &str| {
        let mut e = crate::sync::ical::Event {
            uid: uid.into(),
            summary: "Lunch".into(),
            start: 4_100_000_000,
            end: 4_100_003_600,
            utc: true,
            ..Default::default()
        };
        e.organizer = Some(crate::sync::ical::Attendee {
            email: organizer.into(),
            ..Default::default()
        });
        e.attendees.push(crate::sync::ical::Attendee {
            email: "bo@example.se".into(),
            ..Default::default()
        });
        e
    };
    let mails = |server: &Arc<Mutex<Server>>| server.lock().unwrap().sent.len();
    let last =
        |server: &Arc<Mutex<Server>>| server.lock().unwrap().scheduling.last().cloned().unwrap();

    // Off: byte-for-byte as before. The server sends nothing, participants
    // are client-scheduled, and Picacho emails the guest.
    b.save_event(lunch("off@x", "qa@example.com"), None)?;
    assert_eq!(
        last(&server),
        (false, vec!["client".to_owned(), "client".to_owned()])
    );
    let before = mails(&server);
    assert_eq!(b.send_invitations(&a, "off@x")?, 1);
    assert_eq!(mails(&server), before + 1, "invited by mail");
    b.delete_event("off@x")?;
    assert!(!last(&server).0);

    // A server that doesn't name the addresses it sends as: refused.
    let error = format!("{:#}", b.set_server_scheduling(true).unwrap_err());
    assert!(error.contains("keeps emailing"), "{error}");
    server.lock().unwrap().participant_identities = true;
    b.set_server_scheduling(true)?;

    // On, organized here: the server sends; Picacho emails nothing.
    let before = mails(&server);
    b.save_event(lunch("on@x", "qa@example.com"), None)?;
    assert_eq!(
        last(&server),
        (true, vec!["server".to_owned(), "server".to_owned()])
    );
    assert_eq!(b.send_invitations(&a, "on@x")?, 1);
    // Changed: the server again.
    let mut changed = b
        .calendar_events()
        .into_iter()
        .find(|s| s.event.uid == "on@x")
        .unwrap()
        .event;
    changed.summary = "Long lunch".into();
    b.save_event(changed, None)?;
    assert!(last(&server).0);
    // Cancelled: the server tells them.
    assert_eq!(b.cancel_invitations(&a, "on@x")?, 1);
    b.delete_event("on@x")?;
    assert!(last(&server).0);
    assert_eq!(mails(&server), before, "no mail while the server schedules");

    // Someone else's event (an invitation answered here): the server
    // sends nothing for it; the answer goes by mail.
    b.save_event(lunch("theirs@x", "ana@example.org"), None)?;
    assert_eq!(
        last(&server),
        (false, vec!["client".to_owned(), "client".to_owned()])
    );
    Ok(())
}

/// The mail account's limits (RFC 8621 §1.3.1) are said before anything is
/// sent: folder depth, top-level folders, name length, attachments' size
/// and how many folders a message may be in.
#[test]
fn jmap_mail_limits_are_honoured() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        mail_caps: Some(json!({
            "maxMailboxesPerEmail": 1, "maxMailboxDepth": 2, "maxSizeMailboxName": 100,
            "maxSizeAttachmentsPerEmail": 1000, "mayCreateTopLevelMailbox": false,
        })),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let big = format!(
        "From: qa@example.com\r\nTo: r@example.com\r\nSubject: Big\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n--b\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=x.bin\r\n\r\n{}\r\n--b--\r\n",
        "x".repeat(4000)
    );
    b.with_jmap(&a, |s| {
        s.reload_mailboxes()?;
        let before = server.lock().unwrap().calls.len();
        assert!(s.create_mailbox("Top", None).is_err(), "not at the top");
        assert!(
            s.create_mailbox(&"n".repeat(101), Some("w")).is_err(),
            "name too long"
        );
        assert!(
            s.import(MESSAGE, &["i", "w"], &[]).is_err(),
            "one folder per message"
        );
        let mut patch = serde_json::Map::new();
        patch.insert(
            "M1".into(),
            json!({ "mailboxIds": { "i": true, "w": true } }),
        );
        assert!(s.update(patch).is_err());
        let options = crate::sync::jmap::SendOptions::default();
        let e = s
            .send(
                "id1",
                "qa@example.com",
                &["r@example.com".into()],
                big.as_bytes(),
                Some("d"),
                Some("s"),
                &options,
            )
            .unwrap_err();
        assert!(e.to_string().contains("attachments"), "{e}");
        assert_eq!(
            server.lock().unwrap().calls.len(),
            before,
            "nothing was asked of the server"
        );
        // Within the limits: made.
        let id = s.create_mailbox("Inner", Some("w"))?;
        // Inner is 2 deep; one inside it would be 3.
        assert!(s.create_mailbox("Deeper", Some(&id)).is_err());
        Ok(())
    })?;
    Ok(())
}

/// Email/parse with bodyValues (RFC 8621 §4.9): the start of an attached
/// message's text, not only its preview.
#[test]
fn jmap_parsed_messages_read_their_text() -> Result<()> {
    let mut fixture = Server::default();
    fixture.blobs.insert("B-att".into(), MESSAGE.to_vec());
    let (cert, port, _server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let (e, text) = b
        .with_jmap(&a, |s| s.parse_blob_with_text("B-att", 4096))?
        .unwrap();
    assert_eq!(e.subject.as_deref(), Some("Attached"));
    assert_eq!(text, "The whole first paragraph of the attached message.");
    let (_, cut) = b
        .with_jmap(&a, |s| s.parse_blob_with_text("B-att", 9))?
        .unwrap();
    assert_eq!(cut, "The whole");
    let (plain, none) = b
        .with_jmap(&a, |s| s.parse_blob_with_text("B-att", 0))?
        .unwrap();
    assert_eq!(plain.preview.as_deref(), Some("Short preview"));
    assert!(none.is_empty());
    assert!(
        b.with_jmap(&a, |s| s.parse_blob_with_text("B-none", 0))?
            .is_none()
    );
    Ok(())
}

/// Read receipts over JMAP (RFC 9007): MDN/send carries the whole report
/// (reporting program, the Original-Recipient noted, the disposition).
#[test]
fn jmap_read_receipts_carry_every_field() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        ..Default::default()
    };
    let raw = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nOriginal-Recipient: rfc822;qa@example.com\r\nDisposition-Notification-To: ana@example.org\r\nSubject: Please confirm\r\nMessage-ID: <m1@example.com>\r\n\r\nHello\r\n";
    fixture.blobs.insert("B0".into(), raw.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B0".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Please confirm".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mut m = b.sync(&a, Folder::Inbox, 50)?.remove(0);
    m.set_receipt_to("ana@example.org");
    b.send_receipt(&a, &m)?;
    {
        let s = server.lock().unwrap();
        let mdn = &s.mdns[0];
        assert_eq!(mdn["forEmailId"], "M1");
        assert_eq!(mdn["disposition"]["type"], "displayed");
        assert_eq!(mdn["disposition"]["actionMode"], "manual-action");
        assert_eq!(mdn["originalRecipient"], "rfc822;qa@example.com");
        assert!(mdn["reportingUA"].as_str().unwrap().starts_with("Picacho/"));
        assert!(s.emails[0].keywords.contains(&"$mdnsent".to_owned()));
        assert!(s.sent.is_empty(), "the server wrote it, not a submission");
    }
    Ok(())
}

/// Sieve scripts over JMAP (RFC 9661): a script larger than the server
/// keeps is refused before it is uploaded.
#[test]
fn jmap_sieve_limits() -> Result<()> {
    let mut fixture = Server {
        sieve_max_size: Some(40),
        ..Default::default()
    };
    fixture
        .blobs
        .insert("B-v".into(), b"require \"fileinto\";".to_vec());
    fixture
        .scripts
        .push(("V".into(), "vendor".into(), "B-v".into(), true));
    fixture
        .scripts
        .push(("O".into(), "old".into(), "B-v".into(), false));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.with_jmap(&a, |s| {
        let before = server.lock().unwrap().blobs.len();
        let e = s.sieve_upload(&"x".repeat(41)).unwrap_err();
        assert!(e.to_string().contains("larger"), "{e}");
        assert_eq!(server.lock().unwrap().blobs.len(), before, "not uploaded");
        Ok(())
    })?;
    let s = server.lock().unwrap();
    assert_eq!(
        s.scripts.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(),
        ["vendor", "old"]
    );
    Ok(())
}

/// Storage is read once, then followed by Quota/changes (RFC 9425 §4.2):
/// unchanged, nothing more is asked; changed, only that quota.
#[test]
fn jmap_quota_follows_changes() -> Result<()> {
    let (cert, port, server, _running) = start(Server::default())?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    assert_eq!(b.quota(&a)?.unwrap().used_kib, 2);
    let before = server.lock().unwrap().calls.len();
    assert_eq!(b.quota(&a)?.unwrap().used_kib, 2);
    assert_eq!(server.lock().unwrap().calls[before..], ["Quota/changes"]);
    {
        let mut s = server.lock().unwrap();
        s.quota_used = Some(4096);
        s.quota_state += 1;
    }
    assert_eq!(b.quota(&a)?.unwrap().used_kib, 4);
    Ok(())
}

/// The Blob extension (RFC 9404): a range read is checked against the
/// digest the server gives; data larger than Blob/upload takes goes by the
/// ordinary upload.
#[test]
fn jmap_blob_digests_and_limits() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        ..Default::default()
    };
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B0".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Over JMAP".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.with_jmap(&a, |s| {
        let head = s.header_block("M1")?.unwrap();
        assert!(head.starts_with(b"From: Sophie Chen"));
        server.lock().unwrap().bad_digest = true;
        let e = s.header_block("M1").unwrap_err();
        assert!(e.to_string().contains("digest"), "{e}");
        // Over maxSizeBlobSet (1000 bytes here): uploaded, not inline.
        let before = server.lock().unwrap().calls.len();
        s.upload_inline(&[b'x'; 2000], "application/octet-stream")?;
        assert!(!server.lock().unwrap().calls[before..].contains(&"Blob/upload".to_owned()));
        Ok(())
    })?;
    Ok(())
}

/// Calendars and contacts over JMAP beyond events and cards: account
/// limits, sharing a calendar whole, and the directory of people (RFC
/// 9670).
#[test]
fn jmap_calendars_and_contacts_sharing_and_directory() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    use crate::sync::jscal;
    b.with_jmap(&a, |s| {
        let mut with = serde_json::Map::new();
        with.insert(
            "P1".into(),
            json!({ "mayReadItems": true, "mayWriteAll": false }),
        );
        jscal::share_with(s, "Calendar", "c1", &with)?;
        let people = jscal::principals(s, None, None)?;
        assert_eq!(
            (people[0].name.as_str(), people[0].email.as_str()),
            ("Bo Lindqvist", "bo@example.se")
        );
        assert_eq!(people[0].accounts, ["u2"]);
        Ok(())
    })?;
    let shared = server.lock().unwrap().shared_with.clone();
    assert_eq!(shared[0]["c1"]["shareWith"]["P1"]["mayReadItems"], true);
    let limits = jscal::collection_limits(
        &json!({ "maxCalendarsPerEvent": 1, "mayCreateCalendar": false }),
        "Calendar",
    );
    assert_eq!(
        limits,
        jscal::CollectionLimits {
            max_per_item: Some(1),
            may_create: false
        }
    );
    assert_eq!(
        jscal::collection_limits(&json!({}), "AddressBook"),
        jscal::CollectionLimits {
            max_per_item: None,
            may_create: true
        }
    );
    Ok(())
}

/// Settings' sharing over JMAP (RFC 9670 §3): a calendar and an address
/// book shared, their access changed and taken back one person at a time
/// (patches of `shareWith/<id>`, leaving others' as they are), people
/// found in the directory (never the sign-in itself, nor rooms), and the
/// directory searched for contacts, by Principal/query or, where the
/// server can't, read whole.
#[test]
fn jmap_sharing_and_directory_from_settings() -> Result<()> {
    use crate::sync::dav::Access;
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.connect_jmap_calendar(&a)?;
    assert!(b.shares_calendar("jmap:c1"));

    // Calendars: no one yet; Bo found by name, the room and the sign-in
    // (P0) never.
    assert!(b.calendar_shares("jmap:c1")?.is_empty());
    let found = b.find_calendar_people("jmap:c1", "bo")?;
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].href.as_str(), found[0].name.as_str()),
        ("P1", "Bo Lindqvist")
    );
    assert_eq!(found[0].addresses, ["bo@example.se"]);
    assert!(b.find_calendar_people("jmap:c1", "qa")?.is_empty());
    let cy: Vec<String> = b
        .find_calendar_people("jmap:c1", "CY")?
        .into_iter()
        .map(|p| p.href)
        .collect();
    assert_eq!(cy, ["P2", "G1"], "people and groups, not rooms");
    assert!(b.find_calendar_people("jmap:c1", "  ").is_err());

    // Shared with no one: the whole shareWith is sent; then one entry.
    b.share_calendar("jmap:c1", "P1", Some(Access::Read))?;
    b.share_calendar("jmap:c1", "P2", Some(Access::FreeBusy))?;
    {
        let s = server.lock().unwrap();
        assert!(s.shared_with[0]["c1"]["shareWith"]["P1"].is_object());
        assert!(s.shared_with[1]["c1"].get("shareWith/P2").is_some());
        let kept = &s.shares["Calendar/c1"];
        assert_eq!(kept["P1"]["mayReadItems"], true);
        assert_eq!(kept["P1"]["mayWriteAll"], false);
        assert_eq!(kept["P2"]["mayReadFreeBusy"], true);
        assert_eq!(kept["P2"]["mayReadItems"], false);
    }
    // A right Picacho doesn't show stays where they may write.
    server
        .lock()
        .unwrap()
        .shares
        .get_mut("Calendar/c1")
        .unwrap()["P1"]["mayShare"] = json!(true);
    b.share_calendar("jmap:c1", "P1", Some(Access::ReadWrite))?;
    let list = b.calendar_shares("jmap:c1")?;
    assert_eq!(
        list.iter()
            .map(|s| (s.name.as_str(), s.access))
            .collect::<Vec<_>>(),
        [
            ("Bo Lindqvist", Access::ReadWrite),
            ("Cy Twombly", Access::FreeBusy)
        ]
    );
    assert_eq!(list[1].addresses, ["cy@example.net"]);
    assert_eq!(
        server.lock().unwrap().shares["Calendar/c1"]["P1"]["mayShare"],
        true
    );
    // Given less, it goes.
    b.share_calendar("jmap:c1", "P1", Some(Access::Read))?;
    assert_eq!(
        server.lock().unwrap().shares["Calendar/c1"]["P1"]["mayShare"],
        false
    );
    b.share_calendar("jmap:c1", "P2", None)?;
    let list = b.calendar_shares("jmap:c1")?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].principal, "P1");
    // Not with oneself, nor anything but a JMAP calendar's id.
    assert!(
        b.share_calendar("jmap:c1", "P0", Some(Access::Read))
            .is_err()
    );
    assert!(b.calendar_shares("jmap:").is_err());
    assert!(
        b.share_calendar("jmap:c1", "bad\nid", Some(Access::Read))
            .is_err()
    );

    // Address books: read, or read and write; no free/busy.
    assert_eq!(b.connect_jmap_contacts(&a)?, 0);
    assert!(b.shares_address_books());
    let people = b.find_contacts_people("lindqvist")?;
    assert_eq!(people[0].href, "P1");
    b.share_address_book("jmap:b1", "P2", Some(Access::ReadWrite))?;
    assert!(
        b.share_address_book("jmap:b1", "P2", Some(Access::FreeBusy))
            .is_err()
    );
    {
        let s = server.lock().unwrap();
        assert_eq!(s.shares["AddressBook/b1"]["P2"]["mayWrite"], true);
        assert_eq!(s.shares["AddressBook/b1"]["P2"]["mayRead"], true);
    }
    let shared = b.address_book_shares("jmap:b1")?;
    assert_eq!(
        (shared[0].name.as_str(), shared[0].access),
        ("Cy Twombly", Access::ReadWrite)
    );
    b.share_address_book("jmap:b1", "P2", None)?;
    assert!(b.address_book_shares("jmap:b1")?.is_empty());

    // The directory, searched from Contacts: people with an address, kept
    // until contacts are read again.
    assert!(b.searches_server_contacts());
    assert_eq!(b.search_server_contacts("cy")?, 1);
    let cy = b
        .contacts()
        .into_iter()
        .find(|c| c.name == "Cy Twombly")
        .unwrap();
    assert_eq!(cy.href, "jmap-directory:P2");
    assert_eq!(cy.emails, ["cy@example.net"]);
    // Found again: not twice.
    assert_eq!(b.search_server_contacts("cy")?, 0);
    // Removed: only here, never from the server's address book.
    let before = server.lock().unwrap().calls.len();
    b.delete_contact(&cy.uid)?;
    assert!(
        !server.lock().unwrap().calls[before..]
            .iter()
            .any(|c| c == "ContactCard/set")
    );
    // A server that can't search its directory has it read whole.
    server.lock().unwrap().no_principal_query = true;
    assert_eq!(b.search_server_contacts("twombly")?, 1);
    assert!(
        server
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "Principal/query")
    );
    b.sync_contacts()?;
    assert!(
        !b.contacts()
            .iter()
            .any(|c| c.href.starts_with("jmap-directory:")),
        "let go when read again"
    );
    Ok(())
}

/// Encrypted with Bcc over JMAP (RFC 5322 §3.6.3, RFC 8621 §7.5): as over
/// SMTP, To gets a copy encrypted to them, and each Bcc recipient a copy of
/// their own, encrypted to them alone; each submission's copy is destroyed
/// once sent, none has a Bcc field, and Sent gets one copy, with its Bcc.
#[test]
fn encrypted_bcc_over_jmap_goes_to_each_alone() -> Result<()> {
    use super::smtp_tests::{keyring_for, opens};
    let (cert, port, server, _running) = start(Server::default())?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let (ring, keys) = keyring_for(&[
        "Ana <ana@example.com>",
        "Bo <bo@example.com>",
        "Di <di@example.com>",
    ])?;
    b.set_keyring(ring)?;
    let d = Draft {
        id: "jmap-bcc".into(),
        account: a.id.clone(),
        to: "Ana <ana@example.com>".into(),
        bcc: "bo@example.com, di@example.com".into(),
        subject: "Sealed".into(),
        body: "Only for some.".into(),
        encrypt: true,
        ..Draft::default()
    };
    b.store.save_draft(&d)?;
    b.send(&a, &d)?;
    let s = server.lock().unwrap();
    let rcpts: Vec<Vec<String>> = s.sent.iter().map(|(_, _, to)| to.clone()).collect();
    assert_eq!(
        rcpts,
        [
            vec!["ana@example.com".to_owned()],
            vec!["bo@example.com".into()],
            vec!["di@example.com".into()]
        ]
    );
    // The submitted copies are gone; one copy is left, in Sent.
    assert_eq!(
        s.emails.len(),
        1,
        "{:?}",
        s.emails.iter().map(|e| &e.mailboxes).collect::<Vec<_>>()
    );
    assert_eq!(s.emails[0].mailboxes, ["s"]);
    let filed = &s.blobs[&s.emails[0].blob];
    assert!(
        filed.starts_with(b"Bcc: "),
        "{}",
        String::from_utf8_lossy(&filed[..80])
    );
    // Each copy uploaded: only its recipient's key opens it, and it shows
    // no Bcc. Uploads are kept by blob id, in the order they were sent.
    let [ana, bo, di] = [&keys[0], &keys[1], &keys[2]];
    let copies: Vec<&Vec<u8>> = s
        .blobs
        .values()
        .filter(|raw| !raw.starts_with(b"Bcc: "))
        .collect();
    assert_eq!(copies.len(), 3);
    let opened = |key| copies.iter().filter(|raw| opens(raw, key)).count();
    assert_eq!((opened(ana), opened(bo), opened(di)), (1, 1, 1));
    for raw in &copies {
        let text = String::from_utf8_lossy(raw);
        // Encrypted copies show only their outer headers: To, no Bcc.
        let headers = text
            .split("\r\n\r\n")
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        assert!(
            !headers.starts_with("bcc:") && !headers.contains("\r\nbcc:"),
            "{headers}"
        );
        assert!(text.contains("To: Ana <ana@example.com>"), "{text}");
    }
    Ok(())
}

/// A delivery time limit reaches a JMAP submission's envelope as BY (RFC
/// 2852 §4 through RFC 8621 §7), at least the server's least by-time for
/// R mode, and not with a message held for later.
#[test]
fn jmap_submissions_carry_the_delivery_time_limit() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let by = |a: &Account| crate::sync::jmap::SendOptions {
        deliver_by: crate::sync::smtp::DeliverBy::of(a),
        ..Default::default()
    };
    a.deliver_within_hours = 4;
    a.deliver_late_notify = true;
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        MESSAGE,
        &by(&a),
    )?;
    a.deliver_within_hours = 0;
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        MESSAGE,
        &by(&a),
    )?;
    a.deliver_within_hours = 4;
    let held = crate::sync::jmap::SendOptions {
        hold_until: Some(chrono::Utc::now().timestamp() + 3600),
        ..by(&a)
    };
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        MESSAGE,
        &held,
    )?;
    let s = server.lock().unwrap();
    let params = |i: usize| s.envelopes[i]["mailFrom"]["parameters"].clone();
    assert_eq!(params(0)["BY"], json!("14400;N"));
    assert!(params(1).get("BY").is_none(), "{}", params(1));
    assert!(
        params(2).get("BY").is_none() && params(2).get("HOLDUNTIL").is_some(),
        "{}",
        params(2)
    );
    Ok(())
}

/// An attachment of a message not kept whole goes from the server to the
/// file it is saved or opened as, as it downloads, beyond the size a
/// download held in memory may have.
#[test]
fn jmap_attachments_download_straight_to_their_file() -> Result<()> {
    let mut fixture = Server::default();
    let data: Vec<u8> = (0..700_000u32).map(|i| (i * 31 % 251) as u8).collect();
    fixture.blobs.insert("B-file".into(), data.clone());
    let (cert, port, _server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path.clone());
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let mut m = Mail {
        id: format!("{}:jmap:m1", a.id),
        account: a.id.as_str().into(),
        ..Mail::default()
    };
    m.set_attachments(vec![Attachment {
        name: "data.bin".into(),
        size: data.len(),
        mime: "application/octet-stream".into(),
        part: 1,
        section: "B-file".into(),
        encoding: String::new(),
    }]);
    let file = path.join("data.bin");
    let written = b.attachment_to(&a, &m, 1, &file)?;
    assert_eq!(written.size, data.len() as u64);
    assert_eq!(crate::sys::fs::read(&file)?, data);
    // A missing blob leaves no half-written file behind.
    let mut gone = m.clone();
    gone.set_attachments(vec![Attachment {
        section: "B-gone".into(),
        ..m.attachments()[0].clone()
    }]);
    assert!(
        b.attachment_to(&a, &gone, 1, &path.join("gone.bin"))
            .is_err()
    );
    assert!(!path.join("gone.bin").exists());
    Ok(())
}

/// Follow-up reminders on a JMAP server: an automatic reply is told by its
/// Auto-Submitted header; a reply not downloaded is found by the server
/// (the mail naming the message in In-Reply-To or References) before
/// reminding; the list is kept in a note in a Picacho mailbox, which
/// another computer reads.
#[test]
fn jmap_follow_ups_find_replies_and_share_through_a_note() -> Result<()> {
    use crate::manage::backend::FollowUp;
    let mut fixture = Server {
        state: 1,
        ..Default::default()
    };
    let raw = |from: &str, subject: &str, id: &str, extra: &str| {
        format!("From: {from}\r\nTo: qa@example.com\r\nSubject: {subject}\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <{id}>\r\n{extra}MIME-Version: 1.0\r\nContent-Type: text/plain\r\n\r\nHi.\r\n").into_bytes()
    };
    fixture.blobs.insert(
        "B-S".into(),
        raw("QA <qa@example.com>", "Question", "sent@qa", ""),
    );
    fixture.blobs.insert(
        "B-R".into(),
        raw(
            "Sophie Chen <sophie@example.com>",
            "Re: Question",
            "r@sophie",
            "In-Reply-To: <sent@qa>\r\nReferences: <sent@qa>\r\n",
        ),
    );
    fixture.blobs.insert(
        "B-A".into(),
        raw(
            "Sophie Chen <sophie@example.com>",
            "Away",
            "a@sophie",
            "Auto-Submitted: auto-replied\r\n",
        ),
    );
    for (id, blob, mailbox, subject) in [
        ("S", "B-S", "s", "Question"),
        ("R", "B-R", "w", "Re: Question"),
        ("A", "B-A", "i", "Away"),
    ] {
        fixture.emails.push(Message {
            id: id.into(),
            blob: blob.into(),
            mailboxes: vec![mailbox.into()],
            keywords: vec![],
            subject: subject.into(),
            received: "2026-10-24T10:00:00Z".into(),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(
        inbox
            .iter()
            .map(|m| (m.subject.as_str(), m.automatic()))
            .collect::<Vec<_>>(),
        [("Away", true)]
    );
    let now = chrono::Utc::now().timestamp();
    let waiting = |id: &str, subject: &str, due: i64| FollowUp {
        message_id: id.into(),
        subject: subject.into(),
        to: "sophie@example.com".into(),
        // The fixture's mail is dated October 24, 2026.
        sent: 1_792_836_000 - 3600,
        due,
        ..Default::default()
    };
    b.note_follow_up(&a.id, waiting("<sent@qa>", "Question", now - 60))?;
    b.note_follow_up(&a.id, waiting("<later@qa>", "Later", now + 86400))?;
    let check = b.check_follow_ups_online(&a, true)?;
    assert!(check.due.is_empty(), "{check:?}");
    assert_eq!(check.replied.len(), 1);
    assert_eq!(check.replied[0].1, "Sophie Chen");
    {
        let s = server.lock().unwrap();
        let picacho = s
            .boxes
            .as_ref()
            .and_then(|b| b.iter().find(|m| m["name"] == "Picacho"))
            .map(|m| m["id"].as_str().unwrap().to_owned());
        let notes: Vec<_> = s
            .emails
            .iter()
            .filter(|e| Some(&e.mailboxes[0]) == picacho.as_ref())
            .collect();
        assert_eq!(notes.len(), 1, "one note, in a Picacho mailbox");
        assert!(notes[0].keywords.contains(&"$seen".to_owned()));
    }
    let (b2, mut a2, path2) = backend(&cert)?;
    let _cleanup2 = Cleanup(path2);
    a2.provider = Provider::Jmap;
    a2.incoming_port = port;
    b2.store.save_account(&a2)?;
    assert!(b2.sync_follow_ups(&a2, true)?);
    let ids: Vec<String> = b2
        .follow_ups(&a2.id)
        .into_iter()
        .map(|f| f.message_id)
        .collect();
    assert_eq!(ids, ["<later@qa>"]);
    Ok(())
}

/// Registering again (at start, and every few hours) makes again a push
/// subscription whose verification never came, for the endpoint already
/// given, and registers each account's token with the distributor.
#[test]
fn unverified_push_subscriptions_are_made_again() -> Result<()> {
    static REGISTERED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    struct Recorder;
    impl super::jmap_push::Distributor for Recorder {
        fn register(&self, instance: &str, _: Option<&str>) {
            REGISTERED.lock().unwrap().push(instance.to_owned());
        }
        fn unregister(&self, instance: &str) {
            REGISTERED.lock().unwrap().push(format!("-{instance}"));
        }
    }
    super::jmap_push::set_distributor(Box::new(Recorder));
    let (cert, port, server, _running) = start(Server {
        modern: true,
        smime_and_vapid: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let token = b.jmap_push_token(&a.id)?;
    b.jmap_push_endpoint(&token, "https://push.example/ep1")?;
    assert_eq!(server.lock().unwrap().push.len(), 1);
    // Just made: left to wait for its verification.
    b.jmap_push_register();
    assert_eq!(server.lock().unwrap().push.len(), 1);
    // The distributor is the process's: other tests' tokens are left out.
    let mine = || -> Vec<String> {
        REGISTERED
            .lock()
            .unwrap()
            .iter()
            .filter(|t| t.trim_start_matches('-') == token)
            .cloned()
            .collect()
    };
    assert_eq!(mine(), std::slice::from_ref(&token));
    // Made two hours ago and never verified: made again.
    let key = format!("jmap_push:{}", a.id);
    let mut kept: Value = serde_json::from_str(&b.store.preference(&key).unwrap())?;
    kept["made"] = json!(chrono::Utc::now().timestamp() - 7200);
    b.store.set_preference(&key, &kept.to_string())?;
    server.lock().unwrap().push[0]["note"] = json!("old");
    b.jmap_push_register();
    let now = server.lock().unwrap().push.clone();
    assert_eq!(now.len(), 1);
    assert_eq!(now[0]["url"], "https://push.example/ep1");
    assert!(now[0].get("note").is_none(), "a new subscription");
    let kept: Value = serde_json::from_str(&b.store.preference(&key).unwrap())?;
    assert!(kept["made"].as_i64().unwrap() > chrono::Utc::now().timestamp() - 60);
    assert_eq!(kept["token"], json!(token));
    assert_eq!(mine(), [token.clone(), token.clone()]);
    // A verified subscription made for mail's types alone (before
    // calendars, tasks and contacts were pushed) has its types updated,
    // once, and isn't made again.
    let mut kept: Value = serde_json::from_str(&b.store.preference(&key).unwrap())?;
    kept["verified"] = json!(true);
    kept.as_object_mut().unwrap().remove("types");
    b.store.set_preference(&key, &kept.to_string())?;
    let id = kept["id"].as_str().unwrap().to_owned();
    server.lock().unwrap().push[0]["types"] = json!(["Email", "Mailbox", "EmailDelivery"]);
    b.jmap_push_register();
    let now = server.lock().unwrap().push.clone();
    assert_eq!((now.len(), now[0]["id"].as_str()), (1, Some(id.as_str())));
    assert_eq!(
        now[0]["types"].as_array().map(Vec::len),
        Some(9),
        "{}",
        now[0]
    );
    assert!(
        now[0]["types"]
            .as_array()
            .unwrap()
            .contains(&json!("CalendarEvent"))
    );
    let kept: Value = serde_json::from_str(&b.store.preference(&key).unwrap())?;
    assert_eq!(kept["types"].as_array().map(Vec::len), Some(9));
    let calls = server.lock().unwrap().calls.len();
    b.jmap_push_register();
    let sets = server.lock().unwrap().calls[calls..]
        .iter()
        .filter(|c| *c == "PushSubscription/set")
        .count();
    assert_eq!(sets, 0, "updated once");
    Ok(())
}

/// JMAP push (RFC 8620 §7.2): an endpoint from the push distributor
/// subscribes the server, with this installation's Web Push keys; the
/// verification code pushed (encrypted, RFC 8291) is set on it; a change
/// pushed names the account to check; the server's VAPID key (RFC 9749)
/// and S/MIME verdicts (RFC 9219) are read from the session.
#[test]
fn jmap_push_subscriptions_are_made_verified_and_heard() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        smime_and_vapid: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let vapid = b.with_jmap(&a, |s| Ok(s.vapid_key().map(str::to_owned)))?;
    assert_eq!(
        vapid.as_deref(),
        Some(
            "BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8"
        )
    );
    let props = b.with_jmap(&a, |s| Ok(s.list_properties()))?;
    assert!(props.contains(&"smimeStatus") && props.contains(&"smimeErrors"));
    assert!(props.contains(&"smimeStatusAtDelivery") && props.contains(&"smimeVerifiedAt"));
    // Mail is asked about using smimeverify (checked by the fixture), and
    // searched by the server's verdict.
    assert!(b.with_jmap(&a, |s| Ok(s.smime_verify()))?);
    let conditions = crate::manage::search::Search::parse("is:verified").jmap_conditions(true);
    b.with_jmap(&a, |s| {
        s.query(
            &json!({ "operator": "AND", "conditions": conditions }),
            0,
            10,
            false,
        )
    })?;
    // The distributor knows the account by a random token, not its id.
    let token = b.jmap_push_token(&a.id)?;
    assert_ne!(token, a.id);
    assert_eq!(b.jmap_push_token(&a.id)?, token);
    assert!(
        b.jmap_push_endpoint(&a.id, "https://push.example/ep1")
            .is_err()
    );
    b.jmap_push_endpoint(&token, "https://push.example/ep1")?;
    let made = server.lock().unwrap().push.clone();
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["url"], "https://push.example/ep1");
    // Mail's types, and calendars', tasks' and contacts' (read again as
    // pushes say).
    assert_eq!(
        made[0]["types"],
        json!([
            "Email",
            "Mailbox",
            "EmailDelivery",
            "Calendar",
            "CalendarEvent",
            "TaskList",
            "Task",
            "AddressBook",
            "ContactCard"
        ])
    );
    let p256dh = made[0]["keys"]["p256dh"].as_str().unwrap().to_owned();
    let auth = made[0]["keys"]["auth"].as_str().unwrap().to_owned();
    // The server pushes the code, encrypted to the keys it was given.
    let verification = crate::sync::webpush::encrypt_for_test(
        &p256dh,
        &auth,
        br#"{"@type":"PushVerification","pushSubscriptionId":"P1","verificationCode":"code-1"}"#,
    )?;
    assert!(b.jmap_push_message(&token, &verification)?.is_none());
    assert_eq!(server.lock().unwrap().push[0]["verificationCode"], "code-1");
    // A change to the mail account: check it.
    let change = crate::sync::webpush::encrypt_for_test(
        &p256dh,
        &auth,
        br#"{"@type":"StateChange","changed":{"u1":{"Email":"s9"}}}"#,
    )?;
    assert_eq!(
        b.jmap_push_message(&token, &change)?.map(|a| a.id),
        Some(a.id.clone())
    );
    let other = crate::sync::webpush::encrypt_for_test(
        &p256dh,
        &auth,
        br#"{"@type":"StateChange","changed":{"u2":{"Email":"s9"}}}"#,
    )?;
    assert!(b.jmap_push_message(&token, &other)?.is_none());
    // A failed registration after the endpoint came is ignored.
    b.jmap_push_registration_failed(&token)?;
    assert_eq!(b.jmap_push_token(&a.id)?, token);
    // A new endpoint replaces this device's subscription.
    b.jmap_push_endpoint(&token, "https://push.example/ep2")?;
    let now = server.lock().unwrap().push.clone();
    assert_eq!(now.len(), 1);
    assert_eq!(now[0]["url"], "https://push.example/ep2");
    b.jmap_push_unregistered(&token)?;
    assert!(server.lock().unwrap().push.is_empty());
    // Dropped: a new token next time; one that failed before any endpoint
    // is given up too.
    let next = b.jmap_push_token(&a.id)?;
    assert_ne!(next, token);
    b.jmap_push_registration_failed(&next)?;
    assert_ne!(b.jmap_push_token(&a.id)?, next);
    Ok(())
}

/// On a desktop whose distributor's pushes reach Picacho (`unified_push`),
/// an account whose subscription the server verified holds no event
/// source: its watcher looks when a push comes (`jmap_push::ring`, also
/// one that came before it listened), and goes back to following the
/// event source once pushes no longer stand in for it. Changes that came
/// without pushes have the subscription made again, unverified.
#[test]
fn verified_desktop_pushes_stand_in_for_the_event_source() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        smime_and_vapid: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let b = Arc::new(b);
    let token = b.jmap_push_token(&a.id)?;
    b.jmap_push_endpoint(&token, "https://push.example/ep1")?;
    super::jmap_push::TEST_REPLACED
        .lock()
        .unwrap()
        .insert(a.id.clone());
    // Not until the server verified it through the distributor.
    assert!(!b.jmap_push_live(&a));
    let made = server.lock().unwrap().push.clone();
    let p256dh = made[0]["keys"]["p256dh"].as_str().unwrap().to_owned();
    let auth = made[0]["keys"]["auth"].as_str().unwrap().to_owned();
    let verify = |id: &str| {
        crate::sync::webpush::encrypt_for_test(
            &p256dh,
            &auth,
            format!(
                r#"{{"@type":"PushVerification","pushSubscriptionId":"{id}","verificationCode":"code-1"}}"#
            )
            .as_bytes(),
        )
    };
    assert!(b.jmap_push_message(&token, &verify("P1")?)?.is_none());
    assert!(b.jmap_push_live(&a));
    // Larger than any push service carries: refused before decrypting.
    assert!(
        b.jmap_push_message(&token, &vec![0; super::jmap_push::MOST_PUSH + 1])
            .is_err()
    );

    let changes = |server: &Arc<Mutex<Server>>| {
        server
            .lock()
            .unwrap()
            .calls
            .iter()
            .filter(|c| *c == "Email/changes")
            .count()
    };
    let wait_for = |want: usize| {
        let deadline = web_time::Instant::now() + Duration::from_secs(20);
        while changes(&server) < want {
            assert!(
                web_time::Instant::now() < deadline,
                "the watcher didn't look ({} of {want})",
                changes(&server)
            );
            crate::sys::thread::sleep(Duration::from_millis(20));
        }
    };
    // A push before the watcher listens isn't lost.
    super::jmap_push::ring(&a.id);
    let before = changes(&server);
    b.watch_inbox(&a, |_| {});
    // What changed while switching over, then the push that came first.
    wait_for(before + 2);
    crate::sys::thread::sleep(Duration::from_millis(300));
    let settled = changes(&server);
    assert_eq!(settled, before + 2, "nothing more without a push");
    assert!(
        !server
            .lock()
            .unwrap()
            .paths
            .iter()
            .any(|p| p.contains("event")),
        "no event source"
    );
    // A push: one look.
    super::jmap_push::ring(&a.id);
    wait_for(settled + 1);
    b.stop_watching(&a.id);

    // Changes no push announced: made again, and followed by the event
    // source until verified.
    b.jmap_push_distrust(&a);
    let now = server.lock().unwrap().push.clone();
    assert_eq!(now.len(), 1);
    assert!(now[0]["verificationCode"].is_null(), "a new subscription");
    assert_eq!(now[0]["url"], "https://push.example/ep1");
    assert!(!b.jmap_push_live(&a));
    let id = now[0]["id"].as_str().unwrap().to_owned();
    assert!(b.jmap_push_message(&token, &verify(&id)?)?.is_none());
    assert!(b.jmap_push_live(&a));
    // Nothing to stand in for once the distributor is gone.
    super::jmap_push::TEST_REPLACED
        .lock()
        .unwrap()
        .remove(&a.id);
    assert!(!b.jmap_push_live(&a));
    Ok(())
}

/// A relay on this computer for iOS's instant notifications: answers one
/// registration with an endpoint of its own, and hands back what it was
/// asked (`sync::push_relay`'s protocol).
fn push_relay() -> Result<(String, crate::sys::thread::JoinHandle<Value>)> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = format!("http://{}", listener.local_addr()?);
    let endpoint = format!("{address}/v1/push/sealed-registration");
    let served = crate::sys::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = v.trim().parse().unwrap();
            }
            if line == "\r\n" {
                break;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let answer = json!({ "endpoint": endpoint }).to_string();
        let mut stream = stream;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}",
            answer.len()
        )
        .unwrap();
        serde_json::from_slice(&body).unwrap()
    });
    Ok((address, served))
}

/// iOS's instant notifications: an account is registered with the push
/// relay (with the device's APNs token and the server's VAPID key) and its
/// server subscribed to the relay's endpoint, which is kept (registering
/// again asks the relay nothing); what the relay carries through APNs is
/// read by the Notification Service Extension: a verification is answered
/// quietly, a change to mail (or a push too large to carry it) has the
/// account checked.
#[test]
fn pushes_through_the_relay_are_registered_and_received() -> Result<()> {
    use crate::manage::apns_push::{self, Received};
    use crate::sync::push_relay::Kind;
    use base64::Engine as _;
    let (cert, port, server, _running) = start(Server {
        modern: true,
        smime_and_vapid: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let b = Arc::new(b);
    let device = "0f".repeat(32);
    // No token from iOS yet: nothing to register with.
    let token = b.jmap_push_token(&a.id)?;
    assert!(
        apns_push::register_now(
            &b,
            "http://127.0.0.1:9",
            "tech.pinal.picacho",
            &token,
            None,
            Kind::WebPush
        )
        .is_err()
    );
    assert!(apns_push::keep_device(&b.store, "not-hex", false).is_err());
    apns_push::keep_device(&b.store, &device.to_uppercase(), true)?;
    let vapid = b.with_jmap(&a, |s| Ok(s.vapid_key().map(str::to_owned)))?;
    let (relay, asked) = push_relay()?;
    apns_push::register_now(
        &b,
        &relay,
        "tech.pinal.picacho",
        &token,
        vapid.as_deref(),
        Kind::WebPush,
    )?;
    let asked = asked.join().unwrap();
    assert_eq!(asked["device_token"], device.as_str());
    assert_eq!(asked["topic"], "tech.pinal.picacho");
    assert_eq!(asked["sandbox"], true);
    assert_eq!(asked["instance"], token.as_str());
    assert_eq!(asked["vapid"], json!(vapid));
    assert_eq!(asked["kind"], "webpush");
    let made = server.lock().unwrap().push.clone();
    assert_eq!(made.len(), 1);
    let endpoint = format!("{relay}/v1/push/sealed-registration");
    assert_eq!(made[0]["url"], endpoint.as_str());
    // Kept: the relay (which answers once) isn't asked again.
    apns_push::register_now(
        &b,
        &relay,
        "tech.pinal.picacho",
        &token,
        vapid.as_deref(),
        Kind::WebPush,
    )?;
    assert_eq!(server.lock().unwrap().push.len(), 1);
    let p256dh = made[0]["keys"]["p256dh"].as_str().unwrap().to_owned();
    let auth = made[0]["keys"]["auth"].as_str().unwrap().to_owned();
    let carried = |message: &[u8]| -> Result<apns_push::Pushed> {
        let payload = json!({
            "aps": { "alert": { "loc-key": "PICACHO_PUSH_BODY" }, "mutable-content": 1 },
            "picacho": {
                "v": 1,
                "i": token,
                "b": base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(message),
            },
        });
        apns_push::read_payload(payload.to_string().as_bytes())
    };
    let said = Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = said.clone();
    let announce: crate::manage::background::Announce =
        Box::new(move |a| heard.lock().unwrap().push(format!("{a:?}")));
    let verification = crate::sync::webpush::encrypt_for_test(
        &p256dh,
        &auth,
        br#"{"@type":"PushVerification","pushSubscriptionId":"P1","verificationCode":"code-1"}"#,
    )?;
    let quiet = apns_push::receive(&b, &carried(&verification)?, &announce, Arc::default())?;
    assert_eq!(quiet, Received::Quiet);
    assert_eq!(server.lock().unwrap().push[0]["verificationCode"], "code-1");
    let change = crate::sync::webpush::encrypt_for_test(
        &p256dh,
        &auth,
        br#"{"@type":"StateChange","changed":{"u1":{"Email":"s10"}}}"#,
    )?;
    let checked = apns_push::receive(&b, &carried(&change)?, &announce, Arc::default())?;
    assert_eq!(checked, Received::Checked(true));
    // Too large for APNs to carry: the account is checked all the same.
    let truncated = json!({ "picacho": { "v": 1, "i": token, "x": 1 } });
    let pushed = apns_push::read_payload(truncated.to_string().as_bytes())?;
    assert_eq!(pushed.body, None);
    assert_eq!(
        apns_push::receive(&b, &pushed, &announce, Arc::default())?,
        Received::Checked(true)
    );
    // Cut short before it starts: not checked.
    let stopped = Arc::new(AtomicBool::new(true));
    assert_eq!(
        apns_push::receive(&b, &pushed, &announce, stopped)?,
        Received::Checked(false)
    );
    // Another device's message, or an account it doesn't know: refused.
    let forged = crate::sync::webpush::encrypt_for_test(
        "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
        "BTBZMqHH6r4Tts7J_aSIgg",
        br#"{"@type":"StateChange","changed":{"u1":{"Email":"s11"}}}"#,
    )?;
    assert!(apns_push::receive(&b, &carried(&forged)?, &announce, Arc::default()).is_err());
    let stranger = json!({ "picacho": { "v": 1, "i": "someone-else", "x": 1 } });
    let stranger = apns_push::read_payload(stranger.to_string().as_bytes())?;
    assert!(apns_push::receive(&b, &stranger, &announce, Arc::default()).is_err());
    // Turned off: every subscription goes.
    b.jmap_push_disable_all();
    assert!(server.lock().unwrap().push.is_empty());
    assert_ne!(b.jmap_push_token(&a.id)?, token);
    Ok(())
}

/// Attachments don't download ahead of time unless asked for: mail the
/// server lists with attachments has its text alone read (Email/get with
/// body values), the rest downloads whole, and none of its blobs is
/// fetched until it is opened.
#[test]
fn jmap_background_downloads_leave_attachments_until_opened() -> Result<()> {
    let (cert, tls) = tls_fixture()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let server = Arc::new(Mutex::new(Server {
        port,
        state: 1,
        ..Default::default()
    }));
    {
        let mut s = server.lock().unwrap();
        for (n, subject) in [(1, "With attachment: invoice"), (2, "Lunch")] {
            let blob = format!("B-A{n}");
            s.blobs.insert(blob.clone(), MESSAGE.to_vec());
            s.emails.push(Message {
                id: format!("A{n}"),
                blob,
                mailboxes: vec!["i".into()],
                keywords: vec![],
                subject: subject.into(),
                received: format!("2026-10-2{n}T10:00:00Z"),
            });
        }
    }
    let stop = Arc::new(AtomicBool::new(false));
    let thread = {
        let (server, stop) = (server.clone(), stop.clone());
        crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
    };
    let result = (|| -> Result<()> {
        let (b, mut a, path) = backend(&cert)?;
        let _cleanup = Cleanup(path);
        a.provider = Provider::Jmap;
        a.incoming_port = port;
        a.sync.offline_days = 0;
        b.check_jmap(&a, &b.test_secret.clone().unwrap())?;
        b.store.save_account(&a)?;
        let inbox = b.sync(&a, Folder::Inbox, 50)?;
        let invoice = inbox.iter().find(|m| m.has_attachments).unwrap().clone();
        let lunch = inbox.iter().find(|m| !m.has_attachments).unwrap().clone();
        assert_eq!(b.download_batch(&a, 10)?, 2);
        assert_eq!(b.download_batch(&a, 10)?, 0, "nothing is read again");
        let kept = b.store.message(&invoice.id)?.unwrap();
        assert!(kept.partial);
        assert_eq!(kept.body.as_deref(), Some("Text of A1"));
        assert_eq!(kept.attachments()[0].name, "invoice.pdf");
        assert!(b.store.raw(&invoice.id)?.is_none());
        assert!(b.store.raw(&lunch.id)?.is_some());
        assert_eq!(
            server.lock().unwrap().downloads,
            ["B-A2"],
            "only the one without"
        );
        // Opened, it downloads whole.
        let opened = b.read(&a, &kept)?;
        assert!(!opened.partial);
        assert!(b.store.raw(&invoice.id)?.is_some());
        Ok(())
    })();
    stop.store(true, Ordering::Relaxed);
    thread.join().unwrap();
    result
}

/// Archives by date go into folders made inside the archive mailbox, and
/// Undo brings them back from there; a cleanup rule asks the server for
/// old mail in Trash and deletes it.
#[test]
fn jmap_dated_archives_and_cleanup_rules() -> Result<()> {
    use super::retention::{Granularity, Policy, RetentionSettings};
    let mut fixture = Server {
        state: 1,
        ..Default::default()
    };
    let mut boxes = Server::mailboxes().as_array().unwrap().clone();
    boxes.push(json!({ "id": "a", "name": "Archive", "role": "archive", "parentId": null }));
    fixture.boxes = Some(boxes);
    fixture.blobs.insert("B0".into(), MESSAGE.to_vec());
    for (id, mailbox, received) in [
        ("M1", "i", "2026-10-24T10:00:00Z"),
        ("T1", "t", "2020-01-02T10:00:00Z"),
    ] {
        fixture.emails.push(Message {
            id: id.into(),
            blob: "B0".into(),
            mailboxes: vec![mailbox.into()],
            keywords: vec!["$seen".into()],
            subject: format!("Message {id}"),
            received: received.into(),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mut settings = RetentionSettings::default();
    settings.archive.granularity = Granularity::Monthly;
    settings.save(&b.store)?;

    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let m = inbox[0].clone();
    b.change_many(&a, std::slice::from_ref(&m), Change::Move(Folder::Archive))?;
    let segments = Granularity::Monthly.segments(m.date, 0);
    let want = format!("Archive/{}/{}", segments[0], segments[1]);
    let moved = b.store.message(&m.id)?.unwrap();
    assert_eq!(
        (moved.folder, moved.remote_folder.as_str()),
        (Folder::Other, want.as_str())
    );
    assert!(b.store.folders(&a.id).iter().any(|f| f.name == want));
    {
        let s = server.lock().unwrap();
        let boxes = s.boxes.as_ref().unwrap();
        let year = boxes
            .iter()
            .find(|x| x["name"] == segments[0].as_str())
            .unwrap();
        assert_eq!(year["parentId"], "a", "inside the archive mailbox");
        let month = boxes
            .iter()
            .find(|x| x["name"] == segments[1].as_str())
            .unwrap();
        assert_eq!(month["parentId"], year["id"]);
        let filed = s.emails.iter().find(|e| e.id == "M1").unwrap();
        assert_eq!(filed.mailboxes, [month["id"].as_str().unwrap()]);
    }
    // Archiving again files to the same folder: nothing new is made.
    let made = server.lock().unwrap().boxes.as_ref().unwrap().len();
    b.change_many(
        &a,
        std::slice::from_ref(&moved),
        Change::Move(Folder::Archive),
    )?;
    assert_eq!(server.lock().unwrap().boxes.as_ref().unwrap().len(), made);
    // Undo: back to the inbox from the dated folder.
    let back = b.undo_move(
        &a,
        &[super::Moved {
            before: m.clone(),
            change: Change::Move(Folder::Archive),
            pinned_here: false,
        }],
    )?;
    assert_eq!(back, 1);
    {
        let s = server.lock().unwrap();
        let filed = s.emails.iter().find(|e| e.id == "M1").unwrap();
        assert_eq!(filed.mailboxes, ["i"]);
    }

    // Trash's mail older than a year is asked of the server and deleted.
    let mut p = Policy::new(&a.id, Mailbox::Standard(Folder::Trash));
    p.older_than_days = Some(365);
    let applied = b.apply_policy(&a, &p, chrono::Utc::now().timestamp())?;
    assert_eq!(applied.removed, 1);
    assert!(!server.lock().unwrap().emails.iter().any(|e| e.id == "T1"));
    Ok(())
}

/// Redirect through JMAP: the message as it is, Resent- fields in front,
/// submitted with an envelope naming only the new recipients, and no copy
/// left behind (RFC 8621 §7.5's onSuccessDestroyEmail).
#[test]
fn jmap_redirect_sends_the_message_as_it_is_with_its_own_envelope() -> Result<()> {
    let raw = b"Return-Path: <ann@example.net>\r\nFrom: Ann <ann@example.net>\r\nTo: qa@example.com\r\nSubject: Plans\r\nMessage-ID: <plans@example.net>\r\n\r\nThe plans.\r\n";
    let mut server = Server::default();
    server.blobs.insert("B-plans".into(), raw.to_vec());
    server.emails.push(Message {
        id: "plans".into(),
        blob: "B-plans".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Plans".into(),
        received: "2026-11-29T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(server)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let id = format!("{}:jmap:plans", a.id);
    let m = parse_message(raw, &a, &id, Folder::Inbox, "", 0)?;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&id, raw)?;
    let before = server.lock().unwrap().emails.len();
    let sent = b.redirect(&a, &m, "Bo <bo@example.org>")?;
    assert!(!sent.attached);
    let server = server.lock().unwrap();
    assert_eq!(
        server
            .sent
            .last()
            .map(|(_, from, to)| (from.clone(), to.clone())),
        Some((
            "qa@example.com".to_owned(),
            vec!["bo@example.org".to_owned()]
        ))
    );
    // What was uploaded: the original after the Resent- fields, without
    // its delivery's Return-Path.
    let uploaded = server
        .blobs
        .values()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .find(|b| b.contains("Resent-To:"))
        .expect("the redirected message was uploaded");
    assert!(
        uploaded.starts_with("Resent-From: <qa@example.com>\r\n"),
        "{uploaded}"
    );
    assert!(uploaded.contains("Resent-To: <bo@example.org>\r\n"));
    assert!(uploaded.ends_with("From: Ann <ann@example.net>\r\nTo: qa@example.com\r\nSubject: Plans\r\nMessage-ID: <plans@example.net>\r\n\r\nThe plans.\r\n"));
    // The copy imported to submit it is gone again; the original is
    // marked forwarded.
    assert_eq!(server.emails.len(), before);
    let original = server.emails.iter().find(|m| m.id == "plans").unwrap();
    assert!(
        original.keywords.contains(&"$forwarded".to_owned()),
        "{:?}",
        original.keywords
    );
    Ok(())
}

/// Delete Attachment over JMAP: the copy without the attachment is
/// imported into every mailbox the original is in, with its keywords and
/// its arrival date, and only then does the original go to Trash, out of
/// all of them. The copy is listed here at once with its source.
#[test]
fn jmap_attachments_are_deleted_by_importing_a_copy_then_binning_the_original() -> Result<()> {
    const RAW: &[u8] = b"From: Ana <ana@example.org>\r\nTo: qa@example.com\r\nSubject: The plan\r\nDate: Sat, 24 Oct 2026 10:00:00 +0000\r\nMessage-ID: <plan@example.org>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nThe plan is attached.\r\n--b\r\nContent-Type: application/pdf; name=plan.pdf\r\nContent-Disposition: attachment; filename=plan.pdf\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQKJcfsj6IK\r\n--b--\r\n";
    let mut fixture = Server::default();
    fixture.blobs.insert("B-plan".into(), RAW.to_vec());
    fixture.emails.push(Message {
        id: "plan".into(),
        blob: "B-plan".into(),
        mailboxes: vec!["i".into(), "w".into()],
        keywords: vec!["$seen".into(), "$flagged".into()],
        subject: "The plan".into(),
        received: "2026-10-24T10:05:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path.clone());
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let old = format!("{}:jmap:plan", a.id);
    let mut m = parse_message(RAW, &a, &old, Folder::Inbox, "", 0)?;
    m.unread = false;
    m.starred = true;
    b.store.save_messages(std::slice::from_ref(&m))?;
    b.store.save_raw(&old, RAW)?;
    let done = b.delete_attachments(&a, &m, &[])?;
    assert_eq!(done.names, ["plan.pdf"]);
    let new = done.id.clone().expect("listed at once");
    let s = server.lock().unwrap();
    let import = s
        .calls
        .iter()
        .position(|c| c == "Email/import")
        .expect("imported");
    let moved = s.calls.iter().rposition(|c| c == "Email/set");
    assert!(Some(import) < moved, "{:?}", s.calls);
    let original = s.emails.iter().find(|e| e.id == "plan").expect("kept");
    assert_eq!(original.mailboxes, ["t"]);
    assert_eq!(s.blobs[&original.blob], RAW);
    let copy = s
        .emails
        .iter()
        .find(|e| new.ends_with(&format!(":jmap:{}", e.id)))
        .expect("the copy is on the server");
    let mut boxes = copy.mailboxes.clone();
    boxes.sort();
    assert_eq!(boxes, ["i", "w"]);
    let mut keywords = copy.keywords.clone();
    keywords.sort();
    assert_eq!(keywords, ["$flagged", "$seen"]);
    assert_eq!(copy.received, "2026-10-24T10:05:00Z");
    let uploaded = String::from_utf8(s.blobs[&copy.blob].clone())?;
    assert!(uploaded.contains("text/x-moz-deleted"));
    assert!(!uploaded.contains("JVBERi0x"));
    drop(s);
    assert_eq!(b.store.message(&old)?.unwrap().folder, Folder::Trash);
    let row = b.store.message(&new)?.expect("the copy's row");
    assert!(row.attachments().is_empty());
    assert!(row.starred && !row.unread);
    assert_eq!(b.store.raw(&new)?.as_deref(), Some(uploaded.as_bytes()));
    Ok(())
}

/// Archiving a mailbox to Local Folders lists it whole on the server
/// first: mail never listed here is archived too, older mail alone where
/// asked, and removed from the server once kept.
#[test]
fn jmap_mailboxes_archive_to_local_folders_whole() -> Result<()> {
    use super::local_folders::FolderPath;
    let mut fixture = Server {
        state: 1,
        ..Default::default()
    };
    for (i, date, received) in [
        (1, "Mon, 1 Jan 2024 10:00:00 +0000", "2024-01-01T10:00:00Z"),
        (2, "Thu, 1 Feb 2024 10:00:00 +0000", "2024-02-01T10:00:00Z"),
        (3, "Wed, 1 Jan 2025 10:00:00 +0000", "2025-01-01T10:00:00Z"),
    ] {
        let raw = format!(
            "From: Ann <ann@example.net>\r\nTo: qa@example.com\r\nSubject: Note {i}\r\nDate: {date}\r\nMessage-ID: <note-{i}@example.net>\r\n\r\nText {i}\r\n"
        );
        fixture.blobs.insert(format!("B{i}"), raw.into_bytes());
        fixture.emails.push(Message {
            id: format!("M{i}"),
            blob: format!("B{i}"),
            mailboxes: vec!["i".into()],
            keywords: vec!["$seen".into()],
            subject: format!("Note {i}"),
            received: received.into(),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = Mailbox::Standard(Folder::Inbox);
    assert!(
        b.store.summaries(&a.id, inbox.clone())?.is_empty(),
        "none listed here"
    );
    let folder = FolderPath::new(&["Kept"])?;
    let stop = AtomicBool::new(false);

    // Mail older than mid-2024, kept on the server too.
    let cutoff = chrono::DateTime::parse_from_rfc3339("2024-06-01T00:00:00Z")?.timestamp();
    let older = b.archive_to_local(&a, &inbox, &folder, Some(cutoff), false, &stop)?;
    assert_eq!((older.done, older.unlisted, older.offline), (2, 0, false));
    assert!(older.removed.is_empty());
    assert_eq!(server.lock().unwrap().emails.len(), 3);

    // All of it, removed once kept: the two already there aren't copied
    // again.
    let all = b.archive_to_local(&a, &inbox, &folder, None, true, &stop)?;
    assert_eq!((all.done, all.already, all.removed.len()), (1, 2, 3));
    assert!(server.lock().unwrap().emails.is_empty());
    let kept = b.local_messages(&folder)?;
    let mut subjects: Vec<&str> = kept.iter().map(|m| m.summary.subject.as_str()).collect();
    subjects.sort();
    assert_eq!(subjects, ["Note 1", "Note 2", "Note 3"]);
    assert!(
        b.local_source(&folder, &kept[0].unique)?
            .starts_with(b"From: Ann")
    );
    Ok(())
}

/// Calendars, task lists and address books another account shares with
/// the sign-in (`u4`, Bo's) are read alongside its own: ids from there are
/// `u4:<id>` (its `c1` isn't the sign-in's `c1`), states cover both
/// accounts, writes go to the account each thing is in, and a task moved
/// to a list there is made there and removed here.
#[test]
fn jmap_shared_accounts_read_and_written_alongside_own() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        tasks_on: true,
        dav_changes: true,
        task_lists: vec![
            json!({ "id": "l1", "name": "Mine", "isSubscribed": true, "myRights": { "mayWrite": true } }),
        ],
        tasks: vec![
            json!({ "@type": "Task", "id": "T1", "uid": "mine@x", "taskListIds": { "l1": true }, "title": "Mine",
                "links": { "k1": { "@type": "Link", "href": "https://example.com/spec" } }, "color": "teal" }),
        ],
        events: vec![
            json!({ "@type": "Event", "id": "E7", "uid": "mine-ev@x", "calendarIds": { "c1": true }, "title": "Lunch",
                "start": "2099-03-03T12:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
                "virtualLocations": { "v1": { "@type": "VirtualLocation", "uri": "https://meet.example/x" } } }),
        ],
        shared_dav: Some(SharedDav {
            calendars: vec![
                json!({ "id": "c1", "name": "Team", "isSubscribed": true, "myRights": { "mayReadItems": true, "mayWriteAll": true } }),
                json!({ "id": "c2", "name": "Muted", "isSubscribed": false, "myRights": { "mayReadItems": true } }),
            ],
            events: vec![
                json!({ "@type": "Event", "id": "E1", "uid": "standup@x", "calendarIds": { "c1": true }, "title": "Standup",
                "start": "2099-03-02T09:00:00", "timeZone": "Europe/Berlin", "duration": "PT15M" }),
            ],
            task_lists: vec![
                json!({ "id": "l1", "name": "Chores", "isSubscribed": true, "myRights": { "mayWrite": true } }),
            ],
            tasks: vec![
                json!({ "@type": "Task", "id": "T1", "uid": "chore@x", "taskListIds": { "l1": true }, "title": "Chore" }),
            ],
            books: vec![
                json!({ "id": "b1", "name": "Office", "isSubscribed": true, "myRights": { "mayWrite": false } }),
                json!({ "id": "b2", "name": "Old", "isSubscribed": false, "myRights": { "mayWrite": false } }),
            ],
            cards: vec![
                json!({ "@type": "Card", "id": "K1", "addressBookIds": { "b1": true }, "name": { "full": "Ana Shared" } }),
                json!({ "@type": "Card", "id": "K2", "addressBookIds": { "b2": true }, "name": { "full": "Not Shown" } }),
            ],
            ..Default::default()
        }),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    use crate::sync::jscal;
    b.with_jmap(&a, |s| {
        // Calendars: the sign-in's, then Bo's (named so); unsubscribed left out.
        let cals = jscal::calendars(s)?;
        let named: Vec<(&str, &str)> = cals
            .iter()
            .map(|c| (c.id.as_str(), c.name.as_str()))
            .collect();
        assert_eq!(named, [("c1", "Personal"), ("u4:c1", "Team (Bo)")]);
        let ids: Vec<String> = cals.iter().map(|c| c.id.clone()).collect();
        let (events, state) = jscal::events_in(s, &ids, 0, 4_102_444_800)?;
        let shared = events.iter().find(|e| e.id == "u4:E1").expect("Bo's event");
        assert_eq!(
            (shared.calendar.as_str(), shared.event.summary.as_str()),
            ("u4:c1", "Standup")
        );
        assert!(state.starts_with("picacho-states:"), "{state}");
        // Changes over both accounts; a state from before Bo shared means
        // reading everything again.
        let (_, _, next) = jscal::event_changes(s, &ids, &state)?.expect("changes");
        assert!(next.contains("u4s0"), "{next}");
        assert!(jscal::event_changes(s, &ids, "e0")?.is_none());
        assert!(jscal::event_changes(s, &["c1".to_owned()], &state)?.is_none());
        // Edited and added where they are, then removed.
        let mut edited = shared.event.clone();
        edited.summary = "Standup (moved)".into();
        let id = jscal::save_event_scheduled(
            s,
            Some("u4:E1"),
            "u4:c1",
            &edited,
            &[],
            None,
            jscal::Scheduling::ByPicacho,
        )?;
        assert_eq!(id, "u4:E1");
        let new = jscal::save_event_scheduled(
            s,
            None,
            "u4:c1",
            &edited,
            &[],
            None,
            jscal::Scheduling::ByPicacho,
        )?;
        assert!(new.starts_with("u4:N"), "{new}");
        jscal::delete_event_scheduled(s, &new, jscal::Scheduling::ByPicacho)?;
        // Ids from an account that doesn't share with the sign-in aren't sent anywhere.
        assert!(jscal::delete_event_scheduled(s, "u9:E1", jscal::Scheduling::ByPicacho).is_err());
        // A shared calendar keeps its name; its colour is the sign-in's own.
        jscal::update_calendar(s, "u4:c1", "Team (Bo)", "#00ff00")?;

        // Task lists and tasks.
        let lists = jscal::task_lists(s)?;
        let named: Vec<(&str, &str)> = lists
            .iter()
            .map(|l| (l.id.as_str(), l.name.as_str()))
            .collect();
        assert_eq!(named, [("l1", "Mine"), ("u4:l1", "Chores (Bo)")]);
        let (open, state) = jscal::open_tasks(s, &lists, 0)?;
        let mut seen: Vec<(&str, &str)> = open
            .iter()
            .map(|t| (t.id.as_str(), t.list.as_str()))
            .collect();
        seen.sort();
        assert_eq!(seen, [("T1", "l1"), ("u4:T1", "u4:l1")]);
        assert!(state.starts_with("picacho-states:"), "{state}");
        // An own event moved to Bo's calendar: made there with what
        // Picacho doesn't model (its virtual location), removed here.
        let lunch = events.iter().find(|e| e.id == "E7").expect("own event");
        let lunch_id = jscal::save_event_scheduled(
            s,
            Some("E7"),
            "u4:c1",
            &lunch.event,
            &[],
            None,
            jscal::Scheduling::ByPicacho,
        )?;
        assert!(lunch_id.starts_with("u4:N"), "{lunch_id}");
        // Moved to Bo's list: made there, removed from the sign-in's.
        let mine = open.iter().find(|t| t.id == "T1").unwrap();
        let moved = jscal::save_task(s, Some("T1"), "u4:l1", &mine.event, None)?;
        assert!(moved.starts_with("u4:N"), "{moved}");

        // Address books and cards: those of books unsubscribed from aren't read.
        let books = jscal::address_books(s)?;
        assert!(
            books
                .iter()
                .any(|b| b.id == "u4:b1" && b.name == "Office (Bo)" && !b.writable),
            "{books:?}"
        );
        assert!(!books.iter().any(|b| b.id == "u4:b2"));
        let (cards, book, state) = jscal::cards_in(s, &[])?;
        let hrefs: Vec<&str> = cards
            .iter()
            .map(|c| c.href.as_str())
            .filter(|h| h.starts_with("jmap:u4:"))
            .collect();
        assert_eq!(hrefs, ["jmap:u4:K1"]);
        assert!(
            !book.starts_with("jmap:u4:"),
            "new cards go to the sign-in's own: {book}"
        );
        assert!(state.starts_with("picacho-states:"), "{state}");
        Ok(())
    })?;
    let s = server.lock().unwrap();
    let shared = s.shared_dav.as_ref().unwrap();
    let sent: Vec<&str> = shared.sets.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(
        sent,
        [
            "CalendarEvent/set",
            "CalendarEvent/set",
            "CalendarEvent/set",
            "Calendar/set",
            "CalendarEvent/set",
            "Task/set"
        ]
    );
    // The colour alone, not the owner's name.
    assert_eq!(
        shared.sets[3].1["update"]["c1"],
        json!({ "color": "#00ff00" })
    );
    assert!(
        shared
            .events
            .iter()
            .any(|e| e["id"] == "E1" && e["title"] == "Standup (moved)")
    );
    // What Picacho doesn't model came along; where it was didn't.
    let moved = shared
        .tasks
        .iter()
        .find(|t| t["title"] == "Mine")
        .expect("moved task");
    assert_eq!(
        moved["links"]["k1"]["href"], "https://example.com/spec",
        "{moved}"
    );
    assert_eq!(moved["color"], "teal", "{moved}");
    assert_eq!(moved["taskListIds"], json!({ "l1": true }), "{moved}");
    assert_ne!(moved["id"], "T1");
    assert!(
        !s.tasks.iter().any(|t| t["id"] == "T1"),
        "removed from the sign-in's list"
    );
    let lunch = shared
        .events
        .iter()
        .find(|e| e["title"] == "Lunch")
        .expect("moved event");
    assert_eq!(
        lunch["virtualLocations"]["v1"]["uri"], "https://meet.example/x",
        "{lunch}"
    );
    assert_eq!(lunch["calendarIds"], json!({ "c1": true }));
    assert!(
        !s.events.iter().any(|e| e["id"] == "E7"),
        "removed from the sign-in's calendar"
    );
    Ok(())
}

/// Pushed changes to calendars, tasks and contacts, in the sign-in's
/// accounts and in Bo's shared one (`u4`), are told apart from mail's and
/// from accounts it doesn't read; once noted, the next refresh reads the
/// calendar of the source kept on the account again, and only that.
#[test]
fn jmap_pushes_refresh_calendars_tasks_and_contacts() -> Result<()> {
    use crate::sync::jmap::{Heard, Push};
    let (cert, port, server, _running) = start(Server {
        modern: true,
        tasks_on: true,
        dav_changes: true,
        shared_dav: Some(SharedDav::default()),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.with_jmap(&a, |s| {
        let change = |c: &str| format!(r#"{{"@type":"StateChange","changed":{c}}}"#);
        let own_events = change(r#"{"u1":{"CalendarEvent":"e2"}}"#);
        let shared_tasks = change(r#"{"u4":{"Task":"u4s1"}}"#);
        let shared_cards = change(r#"{"u4":{"ContactCard":"u4s1"},"u1":{"Email":"s9"}}"#);
        let stranger = change(r#"{"u9":{"CalendarEvent":"x"}}"#);
        let pim = Push::MAIL_AND_PIM;
        assert_eq!(
            s.heard(&own_events, &pim),
            Heard {
                calendars: true,
                ..Default::default()
            }
        );
        assert_eq!(
            s.heard(&shared_tasks, &pim),
            Heard {
                tasks: true,
                ..Default::default()
            }
        );
        assert_eq!(
            s.heard(&shared_cards, &pim),
            Heard {
                mail: true,
                contacts: true,
                ..Default::default()
            }
        );
        assert!(!s.heard(&stranger, &pim).any());
        // Mail's push alone hears nothing of the rest.
        assert!(!s.heard(&own_events, &Push::MAIL).any());
        assert!(s.heard(&shared_cards, &Push::MAIL).mail);
        Ok(())
    })?;
    // The account keeps the calendar: a push to it reads the calendar again.
    b.connect_jmap_calendar(&a)?;
    assert!(b.is_jmap_pim_source(&a.id));
    assert!(!b.is_jmap_pim_source("someone-else"));
    let before = server.lock().unwrap().calls.len();
    super::jmap_push::note_pim(
        &a.id,
        Heard {
            calendars: true,
            ..Default::default()
        },
    );
    super::jmap_push::note_pim(
        "someone-else",
        Heard {
            tasks: true,
            ..Default::default()
        },
    );
    let read = b.refresh_pushed_pim();
    assert!(read.calendars && !read.tasks && !read.contacts, "{read:?}");
    let calls = server.lock().unwrap().calls[before..].to_vec();
    assert!(
        calls.iter().any(|c| c.starts_with("CalendarEvent/")),
        "{calls:?}"
    );
    assert!(!calls.iter().any(|c| c.starts_with("Task/")), "{calls:?}");
    // Nothing noted since: nothing read.
    let before = server.lock().unwrap().calls.len();
    assert!(!b.refresh_pushed_pim().any());
    assert_eq!(server.lock().unwrap().calls.len(), before);
    Ok(())
}

/// Moving mail out of a JMAP account into another: a copy in each mailbox
/// it's in, keywords and dates kept, then each taken out of the mailbox it
/// was copied from (destroyed once in none).
#[test]
fn jmap_mail_moves_to_another_jmap_account() -> Result<()> {
    use super::mail_move::{MoveProgress, Pace};
    let (cert, tls) = tls_fixture()?;
    let mut started = Vec::new();
    for _ in 0..2 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let server = Arc::new(Mutex::new(Server {
            port,
            state: 1,
            ..Default::default()
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (server, stop, tls) = (server.clone(), stop.clone(), tls.clone());
            crate::sys::thread::spawn(move || serve(listener, tls, server, stop))
        };
        started.push((port, server, Running(stop, Some(thread))));
    }
    {
        let mut s = started[0].1.lock().unwrap();
        for (id, boxes, keywords, received) in [
            ("M1", vec!["i"], vec![], "2026-10-24T10:00:00Z"),
            (
                "M2",
                vec!["i", "w"],
                vec!["$seen", "$flagged"],
                "2026-10-23T10:00:00Z",
            ),
        ] {
            let raw = String::from_utf8(MESSAGE.to_vec())?
                .replace("<jmap-1@example.com>", &format!("<{id}@example.com>"));
            s.blobs.insert(format!("B-{id}"), raw.into_bytes());
            s.emails.push(Message {
                id: id.into(),
                blob: format!("B-{id}"),
                mailboxes: boxes.into_iter().map(str::to_owned).collect(),
                keywords: keywords.into_iter().map(str::to_owned).collect(),
                subject: id.into(),
                received: received.into(),
            });
        }
    }
    let (b, mut from, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    from.provider = Provider::Jmap;
    from.incoming_port = started[0].0;
    let mut to = from.clone();
    to.id = uuid::Uuid::new_v4().to_string();
    to.incoming_port = started[1].0;
    b.store.save_account(&from)?;
    b.store.save_account(&to)?;
    let folders: Vec<_> = b
        .mail_move_folders(&from)?
        .into_iter()
        .filter(|f| f.standard == Some(Folder::Inbox) || f.path == ["Work"])
        .collect();
    assert_eq!(folders.len(), 2, "{folders:?}");
    b.start_mail_move(&from, &to, folders, true, false)?;
    let quick = Pace {
        first: Duration::from_millis(10),
        longest: Duration::from_millis(40),
        tries: 3,
    };
    let done = b.run_mail_move(
        &from.id,
        &MoveProgress::default(),
        &AtomicBool::new(false),
        quick,
    )?;
    assert!(done.finished(), "{:?}", done.first_error());
    assert_eq!(done.copied(), 3);
    {
        let d = started[1].1.lock().unwrap();
        let in_box = |b: &str| d.emails.iter().filter(|e| e.mailboxes == [b]).count();
        assert_eq!((in_box("i"), in_box("w")), (2, 1));
        let flagged = d.emails.iter().find(|e| e.mailboxes == ["w"]).unwrap();
        assert!(flagged.keywords.contains(&"$flagged".to_owned()));
        assert_eq!(flagged.received, "2026-10-23T10:00:00Z");
    }
    assert!(started[0].1.lock().unwrap().emails.is_empty());
    Ok(())
}

/// RFC 8887: where the session offers a WebSocket, requests go over it
/// (none are POSTed), its RequestErrors read as HTTP's problems do, and
/// downloads stay on HTTP.
#[test]
fn jmap_requests_go_over_the_websocket() -> Result<()> {
    let mut fixture = Server {
        state: 1,
        websocket_api: true,
        ..Default::default()
    };
    fixture.blobs.insert("B-M1".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B-M1".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Over a WebSocket".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.check_jmap(&a, &b.test_secret.clone().unwrap())?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].subject, "Over a WebSocket");
    let read = b.read(&a, &inbox[0])?;
    assert!(read.body.as_deref().unwrap().contains("local JMAP fixture"));
    {
        let s = server.lock().unwrap();
        assert!(s.ws_requests >= 3, "{}", s.ws_requests);
        assert_eq!(s.http_requests, 0, "{:?}", s.paths);
        assert!(s.paths.iter().any(|p| p.starts_with("/download/")));
    }
    // A request the server refuses over the socket: its problem, said.
    server.lock().unwrap().ws_refuse = true;
    let refused = b
        .with_jmap(&a, |s| s.echo())
        .expect_err("the server refused it");
    assert!(
        format!("{refused:#}").contains("Too large for the WebSocket"),
        "{refused:#}"
    );
    // The socket is still used after.
    let before = server.lock().unwrap().ws_requests;
    b.with_jmap(&a, |s| s.echo())?;
    let s = server.lock().unwrap();
    assert_eq!(s.ws_requests, before + 1);
    assert_eq!(s.http_requests, 0);
    Ok(())
}

/// A server whose session has calendars and contacts and no mail signs
/// in all the same (checked with Core/echo, RFC 8620 §4), lists no mail,
/// and keeps the calendars; mail asked of it is refused here.
#[test]
fn jmap_accounts_without_mail_keep_calendars_and_contacts() -> Result<()> {
    let mut fixture = Server {
        modern: true,
        no_mail: true,
        ..Default::default()
    };
    fixture.events.push(json!({
        "@type": "Event", "id": "E0", "uid": "dentist@x", "title": "Dentist",
        "start": "2099-11-24T10:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
        "calendarIds": { "c1": true },
    }));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.check_jmap(&a, &b.test_secret.clone().unwrap())?;
    b.store.save_account(&a)?;
    assert!(b.sync(&a, Folder::Inbox, 50)?.is_empty());
    assert!(b.jmap_identities(&a)?.is_empty());
    {
        let s = server.lock().unwrap();
        assert!(s.calls.contains(&"Core/echo".to_owned()), "{:?}", s.calls);
        assert!(
            !s.calls
                .iter()
                .any(|c| c.starts_with("Mailbox/") || c.starts_with("Email/")),
            "{:?}",
            s.calls
        );
    }
    let refused = b
        .with_jmap(&a, |s| s.reload_mailboxes())
        .expect_err("no mail here");
    assert!(
        format!("{refused:#}").contains("has no mail"),
        "{refused:#}"
    );
    b.connect_jmap_calendar(&a)?;
    let events = b.calendar_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event.summary, "Dentist");
    Ok(())
}

/// RFC 8620 §5.5: a page starts just past the last one's final id
/// (`anchor`, `anchorOffset` 1), and at its position where the server no
/// longer has that id.
#[test]
fn jmap_pages_follow_their_anchor() -> Result<()> {
    let mut fixture = Server {
        state: 1,
        ..Default::default()
    };
    for (id, day) in [("M1", 24), ("M2", 23), ("M3", 22)] {
        fixture.emails.push(Message {
            id: id.into(),
            blob: "B".into(),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: id.into(),
            received: format!("2026-10-{day}T10:00:00Z"),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let inbox = json!({ "inMailbox": "i" });
    let after = b.with_jmap(&a, |s| s.query_ids_after(&inbox, Some("M1"), 0, 10))?;
    assert_eq!(after, ["M2", "M3"]);
    // A new message ahead doesn't shift the next page.
    server.lock().unwrap().emails.push(Message {
        id: "M0".into(),
        blob: "B".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "New".into(),
        received: "2026-10-25T10:00:00Z".into(),
    });
    let page = b.with_jmap(&a, |s| s.query_after(&inbox, Some("M2"), 2, 10, false))?;
    let ids: Vec<&str> = page.emails.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["M3"]);
    // An anchor gone: the position instead.
    let gone = b.with_jmap(&a, |s| s.query_ids_after(&inbox, Some("M9"), 1, 10))?;
    assert_eq!(gone, ["M1", "M2", "M3"]);
    assert_eq!(server.lock().unwrap().anchors, ["M1", "M2", "M9"]);
    Ok(())
}

/// A write refused for a change made elsewhere since it was read.
fn conflicted(e: &anyhow::Error) -> bool {
    e.downcast_ref::<crate::sync::jmap::states::StateConflict>()
        .is_some()
}

/// Mail writes are conditional on what was read (RFC 8620 §5.3:
/// `ifInState`): mail arriving or a flag set elsewhere meanwhile doesn't
/// stop a move, a message moved elsewhere since isn't moved again from
/// where it no longer is, a single flag still changes, and deleting for
/// good leaves a message restored elsewhere meanwhile where it went.
#[test]
fn jmap_mail_writes_are_conditional_on_what_was_read() -> Result<()> {
    let mut fixture = Server {
        states_checked: true,
        ..Default::default()
    };
    for id in ["M1", "M2", "M3"] {
        fixture.blobs.insert(format!("B{id}"), MESSAGE.to_vec());
        fixture.emails.push(Message {
            id: id.into(),
            blob: format!("B{id}"),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: format!("Mail {id}"),
            received: "2026-10-24T10:00:00Z".into(),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox = b.sync(&a, Folder::Inbox, 50)?;
    let row = |id: &str| {
        inbox
            .iter()
            .find(|m| m.id.ends_with(&format!(":jmap:{id}")))
            .unwrap()
            .clone()
    };
    let mailboxes = |id: &str| {
        server
            .lock()
            .unwrap()
            .emails
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.mailboxes.clone())
    };
    // Elsewhere meanwhile: M1 flagged, M2 filed in Work.
    {
        let mut s = server.lock().unwrap();
        let m1 = s.emails.iter_mut().find(|m| m.id == "M1").unwrap();
        m1.keywords.push("$flagged".into());
        s.touch("M1", false);
        s.emails
            .iter_mut()
            .find(|m| m.id == "M2")
            .unwrap()
            .mailboxes = vec!["w".into()];
        s.touch("M2", false);
    }
    b.change_many(&a, &[row("M1")], Change::Move(Folder::Trash))?;
    assert_eq!(mailboxes("M1").unwrap(), ["t"]);
    let e = b
        .change_many(&a, &[row("M2")], Change::Move(Folder::Trash))
        .unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    assert_eq!(mailboxes("M2").unwrap(), ["w"], "left where it went");
    // One keyword: whatever else changed, it holds.
    b.change_many(&a, &[row("M2")], Change::Read(true))?;
    assert!(
        server
            .lock()
            .unwrap()
            .emails
            .iter()
            .any(|m| m.id == "M2" && m.keywords.contains(&"$seen".to_owned()))
    );
    assert!(
        server
            .lock()
            .unwrap()
            .if_in_state
            .iter()
            .any(|(m, _)| m == "Email/set")
    );
    // Deleting for good: M3 in Trash, then restored elsewhere.
    b.change_many(&a, &[row("M3")], Change::Move(Folder::Trash))?;
    let trash = b.sync(&a, Folder::Trash, 50)?;
    let m3 = trash
        .iter()
        .find(|m| m.id.ends_with(":jmap:M3"))
        .unwrap()
        .clone();
    let m1 = trash
        .iter()
        .find(|m| m.id.ends_with(":jmap:M1"))
        .unwrap()
        .clone();
    {
        let mut s = server.lock().unwrap();
        s.emails
            .iter_mut()
            .find(|m| m.id == "M3")
            .unwrap()
            .mailboxes = vec!["i".into()];
        s.touch("M3", false);
    }
    b.delete_forever(&a, &[m1, m3])?;
    assert_eq!(mailboxes("M1"), None, "deleted");
    assert_eq!(mailboxes("M3").unwrap(), ["i"], "restored, so kept");
    Ok(())
}

/// Folder, identity, filter and away-reply writes are conditional on what
/// was read (`ifInState`): a folder renamed elsewhere meanwhile isn't
/// renamed over, one whose other properties changed is; an identity
/// edited elsewhere isn't overwritten, while edits made here follow one
/// another; filters or an away reply changed elsewhere since they were
/// shown aren't saved over.
#[test]
fn jmap_settings_writes_are_conditional_on_what_was_read() -> Result<()> {
    use crate::sync::jmap::IdentityChange;
    let (cert, port, server, _running) = start(Server {
        states_checked: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.sync(&a, Folder::Inbox, 50)?;
    let renamed_elsewhere = |name: &str, sort: u64| {
        let mut list = Server::mailboxes().as_array().unwrap().clone();
        let work = list.iter_mut().find(|m| m["id"] == "w").unwrap();
        work["name"] = json!(name);
        work["sortOrder"] = json!(sort);
        let mut s = server.lock().unwrap();
        s.boxes = Some(list);
        s.mailbox_moves += 1;
    };
    // Only its place in the list changed elsewhere: renamed all the same.
    renamed_elsewhere("Work", 5);
    b.rename_remote_folder(&a, "Work", "Projects")?;
    assert!(
        server
            .lock()
            .unwrap()
            .boxes
            .as_ref()
            .unwrap()
            .iter()
            .any(|m| m["name"] == "Projects")
    );
    // Renamed elsewhere meanwhile: not renamed over.
    b.sync(&a, Folder::Inbox, 50)?;
    renamed_elsewhere("Jobs", 5);
    let e = b.rename_remote_folder(&a, "Projects", "Plans").unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    assert!(
        server
            .lock()
            .unwrap()
            .boxes
            .as_ref()
            .unwrap()
            .iter()
            .any(|m| m["name"] == "Jobs")
    );

    // Identities: edits made here follow one another.
    b.jmap_identities(&a)?;
    let named = |name: &str| IdentityChange {
        name: Some(name.into()),
        ..Default::default()
    };
    b.update_jmap_identity(&a, "id1", &named("QA team"))?;
    b.update_jmap_identity(&a, "id1", &named("QA desk"))?;
    // Edited elsewhere since it was read: not overwritten.
    server
        .lock()
        .unwrap()
        .identity_edits
        .push(("id1".into(), json!({ "name": "Elsewhere" })));
    let e = b
        .update_jmap_identity(&a, "id1", &named("Mine"))
        .unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    // Another identity added elsewhere doesn't stop it.
    b.jmap_identities(&a)?;
    server
        .lock()
        .unwrap()
        .extra_identities
        .push(json!({ "id": "id9", "name": "Ops", "email": "ops@example.com" }));
    b.update_jmap_identity(&a, "id1", &named("Mine"))?;
    assert_eq!(b.jmap_identities(&a)?[0].name, "Mine");
    Ok(())
}

/// Filters and the away reply are saved only over what was shown: where
/// their state moved on, they're saved unless what they'd undo changed
/// elsewhere (Picacho's script, which script is active, the reply).
#[test]
fn jmap_filters_and_away_reply_are_saved_over_what_was_shown() -> Result<()> {
    let mut fixture = Server {
        states_checked: true,
        ..Default::default()
    };
    fixture
        .blobs
        .insert("B-vendor".into(), b"require \"fileinto\";".to_vec());
    fixture
        .scripts
        .push(("V".into(), "vendor".into(), "B-vendor".into(), true));
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let mut filters = b.filters(&a)?.filters;
    filters.rules.push(crate::sync::sieve::Rule {
        field: crate::sync::sieve::Field::From,
        value: "news@shop.example".into(),
        act: crate::sync::sieve::Act::Folder("Work".into()),
        stop: true,
        ..Default::default()
    });
    b.save_filters(&a, &filters)?;
    // Saved twice from here: each from the state the last one left.
    b.save_filters(&a, &filters)?;
    // The scripts' state moved on, but nothing this would undo changed
    // (another app's script edited, say): saved all the same.
    {
        let mut s = server.lock().unwrap();
        s.scripts.iter_mut().find(|x| x.0 == "V").unwrap().2 = "B-vendor2".into();
        s.sieve_state += 1;
    }
    b.save_filters(&a, &filters)?;
    // Picacho's script written elsewhere since: refused rather than
    // saved over.
    {
        let mut s = server.lock().unwrap();
        s.blobs
            .insert("B-other".into(), b"require \"fileinto\";".to_vec());
        s.scripts.iter_mut().find(|x| x.1 == "picacho").unwrap().2 = "B-other".into();
        s.sieve_state += 1;
    }
    let e = b.save_filters(&a, &filters).unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    // Shown again, it saves.
    b.filters(&a)?;
    b.save_filters(&a, &filters)?;
    // Another script turned on elsewhere: saving Picacho's, which would
    // turn it off, isn't done unasked.
    {
        let mut s = server.lock().unwrap();
        for x in &mut s.scripts {
            x.3 = x.0 == "V";
        }
        s.sieve_state += 1;
    }
    let e = b.save_filters(&a, &filters).unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    assert!(
        server
            .lock()
            .unwrap()
            .scripts
            .iter()
            .find(|x| x.0 == "V")
            .unwrap()
            .3
    );

    // The away reply alone (no Sieve): the same.
    let (cert, port, server, _running) = start(Server {
        states_checked: true,
        modern: true,
        ..Default::default()
    })?;
    a.incoming_port = port;
    let (b, _, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    let mut shown = b.filters(&a)?;
    assert!(shown.vacation_only);
    shown.filters.vacation.on = true;
    shown.filters.vacation.subject = "Away".into();
    shown.filters.vacation.body = "Back Monday.".into();
    b.save_filters(&a, &shown.filters)?;
    // Its state moved on, the reply as it was: saved.
    server.lock().unwrap().vacation_state += 1;
    shown.filters.vacation.body = "Back Tuesday.".into();
    b.save_filters(&a, &shown.filters)?;
    // The reply changed elsewhere: refused rather than saved over.
    {
        let mut s = server.lock().unwrap();
        s.vacation["subject"] = json!("Elsewhere");
        s.vacation_state += 1;
    }
    let e = b.save_filters(&a, &shown.filters).unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    assert_eq!(server.lock().unwrap().vacation["subject"], "Elsewhere");
    b.filters(&a)?;
    b.save_filters(&a, &shown.filters)?;
    assert_eq!(server.lock().unwrap().vacation["subject"], "Away");
    Ok(())
}

/// Messages Picacho writes are made from their parts (RFC 8621 §4.6);
/// where a strict server takes the parts amiss, the message goes up
/// whole and is imported, and is sent all the same.
#[test]
fn jmap_sent_mail_falls_back_to_import_when_parts_are_refused() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        refuse_parts: true,
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    let options = crate::sync::jmap::SendOptions {
        from_parts: true,
        ..Default::default()
    };
    b.send_jmap(
        &a,
        "qa@example.com",
        &["r@example.com".into()],
        MESSAGE,
        &options,
    )?;
    let s = server.lock().unwrap();
    let set = s.calls.iter().position(|c| c == "Email/set").unwrap();
    let import = s.calls.iter().position(|c| c == "Email/import").unwrap();
    assert!(set < import, "{:?}", s.calls);
    assert_eq!(s.sent.len(), 1, "sent once");
    Ok(())
}

/// A JMAP folder in the server's order by subject (Email/query `sort`,
/// RFC 8621 §4.4.2), ties newest first, where the account says it sorts
/// so; a search for a list of conversations finds each conversation's
/// newest match alone (`collapseThreads`).
#[test]
fn jmap_server_order_and_conversation_search() -> Result<()> {
    use crate::sync::transport::SortBy;
    let mut fixture = Server {
        mail_caps: Some(json!({ "emailQuerySortOptions": ["receivedAt", "subject", "size"] })),
        ..Default::default()
    };
    for (id, subject, at) in [
        ("M1", "beta", "2026-10-21T10:00:00Z"),
        ("M2", "Alpha", "2026-10-22T10:00:00Z"),
        ("M3", "beta", "2026-10-23T10:00:00Z"),
        ("M4", "gamma", "2026-10-24T10:00:00Z"),
    ] {
        fixture.blobs.insert(format!("B{id}"), MESSAGE.to_vec());
        fixture.emails.push(Message {
            id: id.into(),
            blob: format!("B{id}"),
            mailboxes: vec!["i".into()],
            keywords: vec![],
            subject: subject.into(),
            received: at.into(),
        });
    }
    // M1 and M3 are one conversation.
    fixture.threads.insert("M1".into(), "T13".into());
    fixture.threads.insert("M3".into(), "T13".into());
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let inbox: Mailbox = Folder::Inbox.into();
    let order = b
        .server_order(&a, &inbox, SortBy::Subject, false)?
        .expect("the server sorts by subject");
    let row = |id: &str| format!("{}:jmap:{id}", a.id);
    assert_eq!(order.ids, [row("M2"), row("M3"), row("M1"), row("M4")]);
    assert!(order.uids.is_empty() && order.complete);
    assert_eq!(order.prefix, format!("{}:jmap:", a.id));
    assert_eq!(order.remote, "Inbox");
    let asked = server
        .lock()
        .unwrap()
        .email_queries
        .last()
        .cloned()
        .unwrap();
    assert_eq!(
        asked["sort"],
        json!([
            { "property": "subject", "isAscending": true },
            { "property": "receivedAt", "isAscending": false },
        ])
    );
    let reversed = b.server_order(&a, &inbox, SortBy::Subject, true)?.unwrap();
    assert_eq!(reversed.ids[0], row("M4"));
    // Not among its sort options: ordered here.
    assert!(b.server_order(&a, &inbox, SortBy::Sender, false)?.is_none());
    // Conversations: the newest of M1 and M3 alone.
    let found = b.search_server_in(&a, &inbox, "a", 10, true)?;
    let ids: Vec<&str> = found.mails.iter().map(|m| m.id.as_str()).collect();
    assert!(ids.contains(&row("M3").as_str()), "{ids:?}");
    assert!(!ids.contains(&row("M1").as_str()), "{ids:?}");
    let asked = server
        .lock()
        .unwrap()
        .email_queries
        .last()
        .cloned()
        .unwrap();
    assert_eq!(asked["collapseThreads"], true);
    // Message by message otherwise.
    b.search_server(&a, &inbox, "a", 10)?;
    let asked = server
        .lock()
        .unwrap()
        .email_queries
        .last()
        .cloned()
        .unwrap();
    assert!(asked.get("collapseThreads").is_none());
    Ok(())
}

/// Who owns a shared account (RFC 9670 §1.5.2, `principals:owner`): its
/// owner's name from the directory names what's shared, read once.
#[test]
fn jmap_shared_accounts_are_named_by_their_owners() -> Result<()> {
    let (cert, port, server, _running) = start(Server {
        modern: true,
        owners_said: true,
        shared_dav: Some(SharedDav {
            calendars: vec![
                json!({ "id": "c1", "name": "Team", "isSubscribed": true, "myRights": { "mayReadItems": true } }),
            ],
            ..Default::default()
        }),
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let mut found = b.jmap_shared(&a)?;
    found.sort();
    assert_eq!(
        found,
        vec![
            ("u2".to_owned(), "Team (Bo Lindqvist, shared)".to_owned()),
            // No owner said: the account's own name.
            ("u3".to_owned(), "Archive (shared, read-only)".to_owned()),
        ]
    );
    b.with_jmap(&a, |s| {
        assert_eq!(s.owner_of("u4"), Some(("u1", "P1")));
        let cals = crate::sync::jscal::calendars(s)?;
        assert!(
            cals.iter()
                .any(|c| c.id == "u4:c1" && c.name == "Team (Bo Lindqvist)"),
            "{cals:?}"
        );
        Ok(())
    })?;
    let asked = server
        .lock()
        .unwrap()
        .calls
        .iter()
        .filter(|c| *c == "Principal/get")
        .count();
    assert_eq!(asked, 1, "the owners are read once");
    Ok(())
}

/// A JMAP folder shared from the folder sharing dialog (a mailbox's
/// `shareWith`, RFC 9670 §3), its rights as RFC 4314's letters (RFC 8621
/// §2), people found in the directory by name or address; and a task list
/// shared as a calendar is.
#[test]
fn jmap_folders_and_task_lists_are_shared() -> Result<()> {
    use crate::manage::backend::mailbox_acl::AclPreset;
    use crate::sync::dav::Access;
    let (cert, port, server, _running) = start(Server {
        modern: true,
        tasks_on: true,
        states_checked: true,
        task_lists: vec![
            json!({ "id": "l1", "name": "Chores", "isDefault": true, "isSubscribed": true, "myRights": { "mayWrite": true } }),
        ],
        ..Default::default()
    })?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    b.sync(&a, Folder::Inbox, 50)?;
    assert!(b.offers_mailbox_sharing(&a));
    let work = Mailbox::Remote("Work".into());
    let acl = b.mailbox_acl(&a, &work)?;
    assert!(acl.administers && acl.entries.is_empty());
    assert_eq!(acl.mine.as_deref(), Some("lrswipkxtea"));
    // Bo, by address: read; then Full control; Cy by name: read & write.
    let acl = b.set_mailbox_acl(&a, &work, "bo@example.se", Some(AclPreset::Read.letters()))?;
    assert_eq!(acl.entries[0].identifier, "P1");
    assert_eq!(acl.entries[0].rights, "lrs");
    assert_eq!(acl.names["P1"], "Bo Lindqvist <bo@example.se>");
    {
        let s = server.lock().unwrap();
        let kept = &s.shares["Mailbox/w"]["P1"];
        assert_eq!(kept["mayReadItems"], true);
        assert_eq!(kept["maySetSeen"], true);
        assert_eq!(kept["mayAddItems"], false);
        assert_eq!(kept["mayShare"], false);
        // Written while the mailboxes were as just read.
        assert!(s.if_in_state.iter().any(|(m, _)| m == "Mailbox/set"));
    }
    b.set_mailbox_acl(&a, &work, "P1", Some(AclPreset::Manage.letters()))?;
    let acl = b.set_mailbox_acl(&a, &work, "Cy Twombly", Some(AclPreset::Write.letters()))?;
    let rights: Vec<(&str, Option<AclPreset>)> = acl
        .entries
        .iter()
        .map(|e| (e.identifier.as_str(), AclPreset::of(&e.rights)))
        .collect();
    assert!(
        rights.contains(&("P1", Some(AclPreset::Manage))),
        "{rights:?}"
    );
    assert!(
        rights.contains(&("P2", Some(AclPreset::Write))),
        "{rights:?}"
    );
    // A right taken away alone; then sharing stopped.
    let acl = b.set_mailbox_acl(&a, &work, "P2", Some("-te"))?;
    let cy = acl.entries.iter().find(|e| e.identifier == "P2").unwrap();
    assert_eq!(cy.rights, "lrswip");
    let acl = b.set_mailbox_acl(&a, &work, "P2", None)?;
    assert!(acl.entries.iter().all(|e| e.identifier != "P2"));
    // Not everyone, nor rights taken away from someone, nor nobody.
    assert!(b.set_mailbox_acl(&a, &work, "anyone", Some("lr")).is_err());
    assert!(b.set_mailbox_acl(&a, &work, "-P1", Some("w")).is_err());
    assert!(
        b.set_mailbox_acl(&a, &work, "nobody@nowhere", Some("lr"))
            .is_err()
    );
    let groups = b.mailbox_listrights(&a, &work, "P1")?.unwrap();
    assert!(groups.offers('a') && groups.group_of('t') == "te");

    // Task lists.
    b.connect_jmap_calendar(&a)?;
    assert!(b.shares_task_list("jmap:l1"));
    assert!(b.task_list_shares("jmap:l1")?.is_empty());
    let found = b.find_task_list_people("jmap:l1", "bo")?;
    assert_eq!(found[0].href, "P1");
    b.share_task_list("jmap:l1", "P1", Some(Access::Read))?;
    b.share_task_list("jmap:l1", "P2", Some(Access::ReadWrite))?;
    assert!(
        b.share_task_list("jmap:l1", "P2", Some(Access::FreeBusy))
            .is_err()
    );
    let list = b.task_list_shares("jmap:l1")?;
    assert_eq!(
        list.iter()
            .map(|s| (s.principal.as_str(), s.access))
            .collect::<Vec<_>>(),
        [("P1", Access::Read), ("P2", Access::ReadWrite)]
    );
    {
        let s = server.lock().unwrap();
        let kept = &s.shares["TaskList/l1"];
        assert_eq!(kept["P1"]["mayReadItems"], true);
        assert_eq!(kept["P1"]["mayWriteAll"], false);
        assert_eq!(kept["P2"]["mayWriteAll"], true);
    }
    b.share_task_list("jmap:l1", "P1", None)?;
    assert_eq!(b.task_list_shares("jmap:l1")?.len(), 1);
    Ok(())
}

/// RFC 8887: one WebSocket carries the session's requests, several at
/// once, and its pushed changes: following changes opens no second
/// connection, and requests go on over the same one while it does.
#[test]
fn jmap_requests_and_pushes_share_one_websocket() -> Result<()> {
    let mut fixture = Server {
        state: 1,
        websocket_api: true,
        ws_push: true,
        ..Default::default()
    };
    fixture.blobs.insert("B-M1".into(), MESSAGE.to_vec());
    fixture.emails.push(Message {
        id: "M1".into(),
        blob: "B-M1".into(),
        mailboxes: vec!["i".into()],
        keywords: vec![],
        subject: "Pushed".into(),
        received: "2026-10-24T10:00:00Z".into(),
    });
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    // The check's own session has a connection of its own.
    b.check_jmap(&a, &b.test_secret.clone().unwrap())?;
    let before = server.lock().unwrap().ws_connections;
    assert_eq!(b.sync(&a, Folder::Inbox, 50)?.len(), 1);
    // Eight requests at once, answered over the one connection.
    b.with_jmap(&a, |s| {
        let items: Vec<usize> = (0..8).collect();
        s.in_parallel(&items, |_| s.echo())
            .into_iter()
            .collect::<Result<Vec<()>>>()
    })?;
    // Following changes, until the first: the StateChange comes over the
    // same connection, and a request made meanwhile is answered on it.
    let stop = AtomicBool::new(false);
    let mut heard = Vec::new();
    let push = crate::sync::jmap::Push {
        types: Vec::new(),
        close_after_state: true,
        pim: false,
    };
    b.with_jmap(&a, |s| {
        assert!(s.pushes());
        s.listen_for(&push, &stop, &mut |h| {
            heard.push(h);
            s.echo()
        })
    })?;
    assert_eq!(heard.len(), 1);
    assert!(heard[0].mail);
    b.with_jmap(&a, |s| s.echo())?;
    let s = server.lock().unwrap();
    assert_eq!(s.ws_connections, before + 1, "{:?}", s.paths);
    assert_eq!(s.http_requests, 0);
    assert_eq!(s.ws_push_enables.len(), 1);
    assert_eq!(
        s.ws_push_enables[0]["dataTypes"],
        json!(["Email", "Mailbox"])
    );
    Ok(())
}

/// Mail in a mailbox never synced (no state it was seen in) is checked
/// against the server before it's moved or deleted: one moved elsewhere
/// isn't moved again or deleted, and the write is conditional on the
/// state checked.
#[test]
fn jmap_mail_never_synced_is_checked_before_its_written() -> Result<()> {
    let mut fixture = Server {
        states_checked: true,
        ..Default::default()
    };
    for id in ["M1", "M2", "M3"] {
        fixture.blobs.insert(format!("B{id}"), MESSAGE.to_vec());
        fixture.emails.push(Message {
            id: id.into(),
            blob: format!("B{id}"),
            mailboxes: vec!["t".into()],
            keywords: vec![],
            subject: format!("Mail {id}"),
            received: "2026-10-24T10:00:00Z".into(),
        });
    }
    let (cert, port, server, _running) = start(fixture)?;
    let (b, mut a, path) = backend(&cert)?;
    let _cleanup = Cleanup(path);
    a.provider = Provider::Jmap;
    a.incoming_port = port;
    b.store.save_account(&a)?;
    let trash = b.sync(&a, Folder::Trash, 50)?;
    let row = |id: &str| {
        trash
            .iter()
            .find(|m| m.id.ends_with(&format!(":jmap:{id}")))
            .unwrap()
            .clone()
    };
    // As if Trash were never synced: no state its mail was seen in.
    let key = format!("jmap_state:{}:{}", a.id, Mailbox::from(Folder::Trash).key());
    b.store.set_preference(&key, "")?;
    // Elsewhere: M2 restored to the inbox.
    {
        let mut s = server.lock().unwrap();
        s.emails
            .iter_mut()
            .find(|m| m.id == "M2")
            .unwrap()
            .mailboxes = vec!["i".into()];
        s.touch("M2", false);
    }
    let e = b
        .change_many(&a, &[row("M2")], Change::MoveTo("Work".into()))
        .unwrap_err();
    assert!(conflicted(&e), "{e:#}");
    let place = |id: &str| {
        server
            .lock()
            .unwrap()
            .emails
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.mailboxes.clone())
    };
    assert_eq!(place("M2").unwrap(), ["i"], "left where it went");
    let before = server.lock().unwrap().if_in_state.len();
    b.change_many(&a, &[row("M1")], Change::Move(Folder::Inbox))?;
    assert_eq!(place("M1").unwrap(), ["i"]);
    assert!(
        server.lock().unwrap().if_in_state[before..]
            .iter()
            .any(|(m, _)| m == "Email/set"),
        "conditional on the state checked"
    );
    b.store.set_preference(&key, "")?;
    b.delete_forever(&a, &[row("M2"), row("M3")])?;
    assert_eq!(place("M3"), None, "deleted");
    assert_eq!(place("M2").unwrap(), ["i"], "restored, so kept");
    Ok(())
}
