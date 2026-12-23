//! A small Microsoft Graph over loopback HTTP, by Microsoft's
//! documentation, and tests of the client against it. Manage's tests
//! (`manage/graph_tests.rs`) use it too.
use super::*;
use crate::sync::rest::test_server::{self, Answer, Request, json as answer};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub(crate) struct FakeFolder {
    pub id: String,
    pub name: String,
    pub parent: String,
    pub well_known: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct FakeMessage {
    pub id: String,
    pub folder: String,
    pub raw: Vec<u8>,
    pub subject: String,
    pub read: bool,
    pub flagged: bool,
    pub categories: Vec<String>,
    pub received: i64,
    pub draft: bool,
    pub verb: Option<i64>,
    /// The Focused Inbox's "focused" or "other"; empty where it isn't on.
    pub classification: String,
}

#[derive(Default)]
pub(crate) struct Fake {
    pub folders: Vec<FakeFolder>,
    pub messages: Vec<FakeMessage>,
    pub sent: Vec<Vec<u8>>,
    /// Sent from a shared mailbox (`/users/{mailbox}/sendMail`).
    pub shared_sent: Vec<(String, Vec<u8>)>,
    /// Shared mailboxes the account can't reach (refused).
    pub shared_refused: Vec<String>,
    /// Requests under a shared mailbox's own messages: (method, path
    /// from its address on).
    pub shared_paths: Vec<String>,
    pub rules: Vec<Value>,
    pub replies: Value,
    pub next: u64,
    pub batches: usize,
    /// Calendars, events, contacts (for `graph/dav.rs`'s tests).
    pub calendars: Vec<Value>,
    pub events: Vec<Value>,
    pub contacts: Vec<Value>,
    pub people: Vec<Value>,
    /// Messages made from their parts lose their files.
    pub drops_files: bool,
    /// Files given with each message made from its parts: (id, how many).
    pub attachments: Vec<(String, usize)>,
    /// Drafts sent (`/send`): their source and deferred delivery time.
    pub sent_drafts: Vec<(Vec<u8>, Option<String>)>,
    /// Deferred delivery times set on drafts, by id.
    pub deferred: Vec<(String, String)>,
    /// Files uploaded in pieces: (message id, name, bytes so far, size).
    pub uploads: Vec<(String, String, Vec<u8>, usize)>,
    /// Message classes (PR_MESSAGE_CLASS) other than IPM.Note, by id.
    pub classes: Vec<(String, String)>,
    /// Sources read (`$value`), and files read by attachment id.
    pub raws: usize,
    pub attachment_reads: usize,
    /// Change notification subscriptions, as made (`/subscriptions`).
    pub subscriptions: Vec<Value>,
    /// Calendars' permissions (`graph/share.rs`), each with its
    /// calendar's id as `calendar`.
    pub permissions: Vec<Value>,
    /// Reminders dismissed or snoozed: (event id, `dismissReminder` or
    /// `snoozeReminder`).
    pub reminders: Vec<(String, String)>,
}

const ROOT: &str = "root";

/// The MIME Graph gives for a message made from its parts (JSON): what it
/// was given and no more.
fn made_from_parts(v: &Value, files: bool) -> Vec<u8> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let person = |v: &Value| {
        let v = &v["emailAddress"];
        format!("\"{}\" <{}>", text(&v["name"]), text(&v["address"]))
    };
    let mut out = String::new();
    let mut field = |name: &str, value: String| {
        if !value.is_empty() {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
    };
    field("From", person(&v["from"]));
    for (name, key) in [("To", "toRecipients"), ("Cc", "ccRecipients")] {
        let people = v[key].as_array().into_iter().flatten().map(person);
        field(name, people.collect::<Vec<_>>().join(", "));
    }
    field("Subject", text(&v["subject"]));
    field("Message-ID", text(&v["internetMessageId"]));
    for p in v["singleValueExtendedProperties"]
        .as_array()
        .into_iter()
        .flatten()
    {
        if p["id"] == "SystemTime 0x0039"
            && let Ok(at) = chrono::DateTime::parse_from_rfc3339(&text(&p["value"]))
        {
            field("Date", at.to_rfc2822());
        }
    }
    let kind = match text(&v["body"]["contentType"]).as_str() {
        "html" => "html",
        _ => "plain",
    };
    let body = format!(
        "Content-Type: text/{kind}; charset=utf-8\r\n\r\n{}\r\n",
        text(&v["body"]["content"])
    );
    out.push_str("MIME-Version: 1.0\r\n");
    if v["attachments"].as_array().is_none_or(Vec::is_empty) {
        return (out + &body).into_bytes();
    }
    out.push_str(&format!(
        "Content-Type: multipart/mixed; boundary=made\r\n\r\n--made\r\n{body}"
    ));
    for f in v["attachments"].as_array().into_iter().flatten() {
        if files {
            out.push_str(&format!(
                "--made\r\nContent-Type: {}; name=\"{name}\"\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n",
                text(&f["contentType"]),
                text(&f["contentBytes"]),
                name = text(&f["name"]),
            ));
        }
    }
    out.push_str("--made--\r\n");
    out.into_bytes()
}

impl Fake {
    pub fn new() -> Self {
        let mut f = Fake {
            next: 1,
            ..Default::default()
        };
        for (id, name, wk) in [
            ("f-inbox", "Inbox", "inbox"),
            ("f-sent", "Sent Items", "sentitems"),
            ("f-drafts", "Drafts", "drafts"),
            ("f-trash", "Deleted Items", "deleteditems"),
            ("f-junk", "Junk Email", "junkemail"),
            ("f-archive", "Archive", "archive"),
            ("f-outbox", "Outbox", "outbox"),
        ] {
            f.folders.push(FakeFolder {
                id: id.into(),
                name: name.into(),
                parent: ROOT.into(),
                well_known: Some(wk.into()),
            });
        }
        f.replies = json!({"status": "disabled", "externalAudience": "all", "internalReplyMessage": "", "externalReplyMessage": ""});
        f
    }
    fn id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}=", self.next)
    }
    pub fn folder(&mut self, name: &str, parent: &str) -> String {
        let id = self.id("f-");
        self.folders.push(FakeFolder {
            id: id.clone(),
            name: name.into(),
            parent: parent.into(),
            well_known: None,
        });
        id
    }
    /// A folder by id or well-known name.
    fn resolve(&self, key: &str) -> Option<String> {
        if key == "msgfolderroot" {
            return Some(ROOT.into());
        }
        self.folders
            .iter()
            .find(|f| f.id == key || f.well_known.as_deref() == Some(key))
            .map(|f| f.id.clone())
    }
    pub fn add(&mut self, subject: &str, folder: &str, minutes_ago: i64) -> String {
        let id = self.id("AAMk");
        let folder = self.resolve(folder).unwrap();
        let received = chrono::Utc::now().timestamp() - minutes_ago * 60;
        let date = chrono::DateTime::from_timestamp(received, 0)
            .unwrap()
            .to_rfc2822();
        let raw = format!(
            "From: Bo Berg <bo@example.se>\r\nTo: qa@example.com\r\nSubject: {subject}\r\nDate: {date}\r\nMessage-ID: <{id}@example.se>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nAbout {subject}.\r\n"
        );
        self.messages.push(FakeMessage {
            id: id.clone(),
            folder,
            raw: raw.into_bytes(),
            subject: subject.into(),
            read: false,
            flagged: false,
            categories: Vec::new(),
            received,
            draft: false,
            verb: None,
            classification: String::new(),
        });
        id
    }
    /// A message with its text, HTML and a PDF of `size` bytes.
    pub fn add_with_pdf(&mut self, subject: &str, folder: &str, size: usize) -> String {
        let id = self.add(subject, folder, 0);
        let m = self.messages.iter_mut().find(|m| m.id == id).unwrap();
        m.raw = crate::sync::apart::fake::with_pdf(
            &format!(
                "From: Bo Berg <bo@example.se>\r\nTo: qa@example.com\r\nSubject: {subject}\r\nMessage-ID: <{id}@example.se>\r\n"
            ),
            size,
        );
        id
    }
    /// A message's `body`, as Graph gives it: its HTML where it has
    /// some, else its text.
    fn body_json(m: &FakeMessage) -> Value {
        let leaves = crate::sync::apart::fake::leaves(&m.raw);
        let text = |mime: &str| {
            leaves
                .iter()
                .find(|l| !l.file && l.mime == mime)
                .map(|l| crate::sync::apart::decode_text(&l.bytes, &l.content_type))
        };
        match (text("text/html"), text("text/plain")) {
            (Some(html), _) => json!({"contentType": "html", "content": html}),
            (None, Some(plain)) => json!({"contentType": "text", "content": plain}),
            _ => json!({"contentType": "text", "content": ""}),
        }
    }
    /// A message's attachments, without their contents (`$select`): each
    /// file's id is `a-N`, N its leaf.
    fn attachments_json(m: &FakeMessage) -> Value {
        let list: Vec<Value> = crate::sync::apart::fake::leaves(&m.raw)
            .into_iter()
            .filter(|l| l.file)
            .map(|l| {
                json!({
                    "@odata.type": "#microsoft.graph.fileAttachment",
                    "id": format!("a-{}", l.index), "name": l.name,
                    "contentType": l.mime, "size": l.bytes.len(), "isInline": l.inline,
                })
            })
            .collect();
        json!({"value": list})
    }
    pub fn message(&self, id: &str) -> Option<&FakeMessage> {
        self.messages.iter().find(|m| m.id == id)
    }
    fn message_json(&self, m: &FakeMessage) -> Value {
        let mut props = vec![json!({"id": "Integer 0xe08", "value": m.raw.len().to_string()})];
        if let Some(v) = m.verb {
            props.push(json!({"id": "Integer 0x1081", "value": v.to_string()}));
        }
        let class = self
            .classes
            .iter()
            .find(|(id, _)| *id == m.id)
            .map_or("IPM.Note", |(_, c)| c.as_str());
        props.push(json!({"id": "String 0x1A", "value": class}));
        json!({
            "id": m.id, "conversationId": format!("c-{}", m.subject), "parentFolderId": m.folder,
            "subject": m.subject,
            "from": {"emailAddress": {"name": "Bo Berg", "address": "bo@example.se"}},
            "toRecipients": [{"emailAddress": {"name": "", "address": "qa@example.com"}}],
            "ccRecipients": [], "replyTo": [],
            "receivedDateTime": graph_time(m.received), "isRead": m.read,
            "flag": {"flagStatus": if m.flagged { "flagged" } else { "notFlagged" }},
            "categories": m.categories, "hasAttachments": crate::sync::apart::fake::has_files(&m.raw), "bodyPreview": format!("About {}.", m.subject),
            "internetMessageId": format!("<{}@example.se>", m.id), "isDraft": m.draft,
            "singleValueExtendedProperties": props,
            "inferenceClassification": m.classification,
        })
    }
    fn folder_json(&self, f: &FakeFolder) -> Value {
        json!({
            "id": f.id, "displayName": f.name, "parentFolderId": f.parent,
            "childFolderCount": self.folders.iter().filter(|c| c.parent == f.id).count(),
            "totalItemCount": self.messages.iter().filter(|m| m.folder == f.id).count(),
        })
    }
    fn page(&self, items: Vec<Value>, params: &[(String, String)], path: &str) -> Value {
        let param = |name: &str| {
            params
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        };
        let top: usize = param("$top").and_then(|t| t.parse().ok()).unwrap_or(10);
        let skip: usize = param("$skip").and_then(|t| t.parse().ok()).unwrap_or(0);
        let mut v =
            json!({"value": items.iter().skip(skip).take(top).cloned().collect::<Vec<_>>()});
        if skip + top < items.len() {
            let mut next = url::Url::parse("http://x").unwrap().join(path).unwrap();
            {
                let mut q = next.query_pairs_mut();
                for (k, value) in params.iter().filter(|(k, _)| k != "$skip") {
                    q.append_pair(k, value);
                }
                q.append_pair("$skip", &(skip + top).to_string());
            }
            v["@odata.nextLink"] =
                format!("{{base}}{}?{}", next.path(), next.query().unwrap()).into();
        }
        v
    }

    pub fn respond(&mut self, r: &Request, base: &str) -> Answer {
        let (path, query) = r.path.split_once('?').unwrap_or((&r.path, ""));
        let params: Vec<(String, String)> = url::form_urlencoded::parse(query.as_bytes())
            .into_owned()
            .collect();
        let param = |name: &str| {
            params
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        };
        let ok = |v: Value| answer(200, v);
        let missing = || {
            answer(
                404,
                json!({"error": {"code": "ErrorItemNotFound", "message": "Not found"}}),
            )
        };
        if let Some(n) = path.strip_prefix("/upload-session/") {
            let upload = &mut self.uploads[n.parse::<usize>().unwrap()];
            upload.2.extend_from_slice(&r.body);
            return answer(
                if upload.2.len() >= upload.3 { 201 } else { 200 },
                json!({}),
            );
        }
        let Some(path) = path.strip_prefix("/v1.0") else {
            return missing();
        };
        // Each segment as the server reads it, percent-decoded.
        let decoded: Vec<String> = path
            .trim_start_matches('/')
            .split('/')
            .map(|p| {
                url::form_urlencoded::parse(format!("x={}", p.replace('+', "%2B")).as_bytes())
                    .next()
                    .unwrap()
                    .1
                    .into_owned()
            })
            .collect();
        let mut parts: Vec<&str> = decoded.iter().map(String::as_str).collect();
        // A shared mailbox's own messages, as the signed-in one's are
        // (`/users/{mailbox}/messages…`): noted, then served alike.
        if parts.len() > 2 && parts[0] == "users" && parts[2] != "sendMail" {
            self.shared_paths
                .push(format!("{} {}", r.method, parts[1..].join("/")));
            parts.splice(0..2, ["me"]);
        }
        let fix = |v: Value| -> Answer {
            // Next links name the server's own address.
            let text = v.to_string().replace("{base}", base);
            (200, "application/json".into(), text.into_bytes())
        };
        match (r.method.as_str(), parts.as_slice()) {
            ("POST", ["$batch"]) => {
                self.batches += 1;
                let mut responses = Vec::new();
                for q in r.json()["requests"].as_array().unwrap() {
                    let inner = Request {
                        method: q["method"].as_str().unwrap().into(),
                        path: format!("/v1.0{}", q["url"].as_str().unwrap()),
                        content_type: "application/json".into(),
                        body: if q["body"].is_null() {
                            Vec::new()
                        } else {
                            q["body"].to_string().into_bytes()
                        },
                        authorization: String::new(),
                        ..Default::default()
                    };
                    let (status, _, body) = self.respond(&inner, base);
                    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                    responses.push(json!({"id": q["id"], "status": status, "body": body}));
                }
                ok(json!({"responses": responses}))
            }
            ("GET", ["me"]) => ok(json!({"mail": "qa@example.com", "displayName": "QA"})),
            ("GET", ["me", "mailFolders"]) => {
                let items = self
                    .folders
                    .iter()
                    .filter(|f| f.parent == ROOT)
                    .map(|f| self.folder_json(f))
                    .collect();
                fix(self.page(items, &params, &r.path))
            }
            ("POST", ["me", "mailFolders"]) => {
                let id = self.folder(r.json()["displayName"].as_str().unwrap(), ROOT);
                ok(json!({"id": id}))
            }
            ("GET", ["me", "mailFolders", key, "childFolders"]) => {
                let Some(id) = self.resolve(key) else {
                    return missing();
                };
                let items = self
                    .folders
                    .iter()
                    .filter(|f| f.parent == id)
                    .map(|f| self.folder_json(f))
                    .collect();
                fix(self.page(items, &params, &r.path))
            }
            ("POST", ["me", "mailFolders", key, "childFolders"]) => {
                let Some(parent) = self.resolve(key) else {
                    return missing();
                };
                let id = self.folder(r.json()["displayName"].as_str().unwrap(), &parent);
                ok(json!({"id": id}))
            }
            ("GET", ["me", "mailFolders", key]) => match self.resolve(key) {
                Some(id) if id != ROOT => {
                    let f = self.folders.iter().find(|f| f.id == id).unwrap().clone();
                    let mut v = self.folder_json(&f);
                    // The folder's size, as an extended property asked for.
                    if param("$expand").is_some_and(|e| {
                        e.contains("singleValueExtendedProperties") && e.contains("0x0E08")
                    }) {
                        let size: usize = self
                            .messages
                            .iter()
                            .filter(|m| m.folder == f.id)
                            .map(|m| m.raw.len())
                            .sum();
                        v["singleValueExtendedProperties"] =
                            json!([{"id": "Long 0xe08", "value": size.to_string()}]);
                    }
                    ok(v)
                }
                _ => missing(),
            },
            ("PATCH", ["me", "mailFolders", key]) => {
                let Some(id) = self.resolve(key) else {
                    return missing();
                };
                let name = r.json()["displayName"].as_str().unwrap().to_owned();
                self.folders.iter_mut().find(|f| f.id == id).unwrap().name = name;
                ok(json!({"id": id}))
            }
            ("DELETE", ["me", "mailFolders", key]) => {
                let Some(id) = self.resolve(key) else {
                    return missing();
                };
                self.folders.retain(|f| f.id != id);
                for m in self.messages.iter_mut().filter(|m| m.folder == id) {
                    m.folder = "f-trash".into();
                }
                answer(204, Value::Null)
            }
            ("GET", ["me", "mailFolders", _, "messages"]) | ("GET", ["me", "messages"]) => {
                let folder = match parts.as_slice() {
                    [_, _, key, _] => match self.resolve(key) {
                        Some(f) => Some(f),
                        None => return missing(),
                    },
                    _ => None,
                };
                let filter = param("$filter").unwrap_or_default();
                let search = param("$search").map(|s| s.trim_matches('"').to_lowercase());
                let mut found: Vec<&FakeMessage> = self
                    .messages
                    .iter()
                    .filter(|m| folder.as_ref().is_none_or(|f| *f == m.folder || f == ROOT))
                    .filter(|m| !filter.contains("isRead eq false") || !m.read)
                    .filter(|m| !filter.contains("flagStatus eq 'flagged'") || m.flagged)
                    .filter(|m| {
                        search
                            .as_ref()
                            .is_none_or(|s| m.subject.to_lowercase().contains(s))
                    })
                    // A conversation: its id is "c-" and the subject here.
                    .filter(|m| {
                        !filter.contains("conversationId eq")
                            || filter == format!("conversationId eq 'c-{}'", m.subject)
                    })
                    .collect();
                found.sort_by_key(|m| std::cmp::Reverse(m.received));
                let items = found.iter().map(|m| self.message_json(m)).collect();
                fix(self.page(items, &params, &r.path))
            }
            ("POST", ["me", "mailFolders", _, "messages"]) | ("POST", ["me", "messages"]) => {
                let folder = match parts.as_slice() {
                    [_, _, key, _] => self.resolve(key).unwrap(),
                    _ => "f-drafts".into(),
                };
                // Made from its parts (JSON): a draft unless its flags say
                // it was delivered.
                if r.content_type.starts_with("application/json") {
                    let v = r.json();
                    let delivered = v["singleValueExtendedProperties"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|p| {
                            p["id"] == "Integer 0x0E07"
                                && p["value"]
                                    .as_str()
                                    .and_then(|x| x.parse::<i64>().ok())
                                    .is_some_and(|f| f & 8 == 0)
                        });
                    let subject = v["subject"].as_str().unwrap_or_default().to_owned();
                    let raw = made_from_parts(&v, !self.drops_files);
                    let id = self.id("AAMk");
                    self.messages.push(FakeMessage {
                        id: id.clone(),
                        folder,
                        raw,
                        subject,
                        read: v["isRead"].as_bool().unwrap_or(false),
                        flagged: v["flag"]["flagStatus"] == "flagged",
                        categories: Vec::new(),
                        received: chrono::Utc::now().timestamp(),
                        draft: !delivered,
                        verb: None,
                        classification: String::new(),
                    });
                    self.attachments.push((
                        id.clone(),
                        v["attachments"].as_array().map_or(0, |a| a.len()),
                    ));
                    return ok(json!({"id": id}));
                }
                assert_eq!(r.content_type, "text/plain");
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(&r.body)
                    .unwrap();
                let subject = mailparse::parse_mail(&raw)
                    .unwrap()
                    .headers
                    .iter()
                    .find(|h| h.get_key() == "Subject")
                    .map(|h| h.get_value())
                    .unwrap_or_default();
                let id = self.id("AAMk");
                self.messages.push(FakeMessage {
                    id: id.clone(),
                    folder,
                    raw,
                    subject,
                    read: true,
                    flagged: false,
                    categories: Vec::new(),
                    received: chrono::Utc::now().timestamp(),
                    draft: true,
                    verb: None,
                    classification: String::new(),
                });
                ok(json!({"id": id}))
            }
            ("GET", ["me", "messages", id])
                if param("$select").is_some_and(|s| s.split(',').any(|f| f == "body")) =>
            {
                match self.message(id) {
                    Some(m) => ok(json!({"id": m.id, "body": Self::body_json(m)})),
                    None => missing(),
                }
            }
            ("GET", ["me", "messages", id]) => match self.message(id) {
                Some(m) => ok(self.message_json(m)),
                None => missing(),
            },
            ("GET", ["me", "messages", id, "$value"]) => {
                self.raws += 1;
                match self.message(id) {
                    Some(m) => (200, "message/rfc822".into(), m.raw.clone()),
                    None => missing(),
                }
            }
            ("GET", ["me", "messages", id, "attachments"]) => match self.message(id) {
                Some(m) => {
                    // Without their contents, as asked.
                    assert!(
                        param("$select").is_some_and(|s| !s.contains("contentBytes")),
                        "{params:?}"
                    );
                    ok(Self::attachments_json(m))
                }
                None => missing(),
            },
            ("GET", ["me", "messages", id, "attachments", file, "$value"]) => {
                let Some(m) = self.message(id) else {
                    return missing();
                };
                let Some(leaf) = file
                    .strip_prefix("a-")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|n| crate::sync::apart::fake::leaves(&m.raw).into_iter().nth(n))
                else {
                    return missing();
                };
                self.attachment_reads += 1;
                (200, leaf.mime, leaf.bytes)
            }
            ("PATCH", ["me", "messages", id]) => {
                let v = r.json();
                let Some(m) = self.messages.iter_mut().find(|m| m.id == *id) else {
                    return missing();
                };
                if let Some(read) = v["isRead"].as_bool() {
                    m.read = read;
                }
                if let Some(flag) = v["flag"]["flagStatus"].as_str() {
                    m.flagged = flag == "flagged";
                }
                if let Some(c) = v["categories"].as_array() {
                    m.categories = c
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect();
                }
                let mut deferred = None;
                for p in v["singleValueExtendedProperties"]
                    .as_array()
                    .into_iter()
                    .flatten()
                {
                    if p["id"] == "SystemTime 0x3FEF" {
                        deferred = p["value"].as_str().map(str::to_owned);
                    } else {
                        m.verb = p["value"].as_str().and_then(|v| v.parse().ok());
                    }
                }
                if let Some(at) = deferred {
                    self.deferred.push((id.to_string(), at));
                }
                ok(json!({"id": id}))
            }
            ("DELETE", ["me", "messages", id])
            | ("POST", ["me", "messages", id, "permanentDelete"]) => {
                let before = self.messages.len();
                self.messages.retain(|m| m.id != *id);
                if before == self.messages.len() {
                    missing()
                } else {
                    answer(204, Value::Null)
                }
            }
            ("POST", ["me", "messages", id, "move"]) => {
                let Some(target) = self.resolve(r.json()["destinationId"].as_str().unwrap()) else {
                    return missing();
                };
                let Some(m) = self.messages.iter_mut().find(|m| m.id == *id) else {
                    return missing();
                };
                // Immutable ids: the same after the move.
                m.folder = target;
                ok(json!({"id": id}))
            }
            ("POST", ["me", "messages", id, "send"]) => {
                let Some(i) = self.messages.iter().position(|m| m.id == *id && m.draft) else {
                    return missing();
                };
                let m = self.messages.remove(i);
                let at = self
                    .deferred
                    .iter()
                    .find(|(d, _)| d == id)
                    .map(|(_, t)| t.clone());
                let files: Vec<String> = self
                    .uploads
                    .iter()
                    .filter(|u| u.0 == *id)
                    .map(|u| u.1.clone())
                    .collect();
                let mut raw = m.raw;
                for name in files {
                    raw.extend_from_slice(format!("\r\n[attached {name}]").as_bytes());
                }
                self.sent_drafts.push((raw, at));
                answer(202, Value::Null)
            }
            ("POST", ["me", "messages", id, "attachments", "createUploadSession"]) => {
                let item = r.json()["AttachmentItem"].clone();
                let n = self.uploads.len();
                self.uploads.push((
                    id.to_string(),
                    item["name"].as_str().unwrap().into(),
                    Vec::new(),
                    item["size"].as_u64().unwrap() as usize,
                ));
                ok(json!({"uploadUrl": format!("{base}/upload-session/{n}")}))
            }
            ("POST", ["users", mailbox, "sendMail"]) => {
                if self.shared_refused.iter().any(|m| m == mailbox) {
                    return answer(
                        403,
                        json!({"error": {"code": "ErrorAccessDenied", "message": "Access is denied. Check credentials and try again."}}),
                    );
                }
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(&r.body)
                    .unwrap();
                self.shared_sent.push(((*mailbox).to_owned(), raw));
                answer(202, Value::Null)
            }
            ("POST", ["me", "sendMail"]) => {
                assert_eq!(r.content_type, "text/plain");
                let raw = base64::engine::general_purpose::STANDARD
                    .decode(&r.body)
                    .unwrap();
                self.sent.push(raw);
                answer(202, Value::Null)
            }
            ("GET", ["me", "mailFolders", "inbox", "messageRules"]) => {
                ok(json!({"value": self.rules}))
            }
            ("POST", ["me", "mailFolders", "inbox", "messageRules"]) => {
                let mut rule = r.json();
                rule["id"] = self.id("rule").into();
                self.rules.push(rule.clone());
                ok(rule)
            }
            ("PATCH", ["me", "mailFolders", "inbox", "messageRules", id]) => {
                let v = r.json();
                let Some(rule) = self.rules.iter_mut().find(|x| x["id"] == *id) else {
                    return missing();
                };
                for (k, value) in v.as_object().unwrap() {
                    rule[k] = value.clone();
                }
                ok(rule.clone())
            }
            ("DELETE", ["me", "mailFolders", "inbox", "messageRules", id]) => {
                self.rules.retain(|x| x["id"] != *id);
                answer(204, Value::Null)
            }
            ("GET", ["me", "mailboxSettings", "automaticRepliesSetting"]) => {
                ok(self.replies.clone())
            }
            ("PATCH", ["me", "mailboxSettings"]) => {
                self.replies = r.json()["automaticRepliesSetting"].clone();
                ok(Value::Null)
            }
            ("POST", ["subscriptions"]) => {
                let mut made = r.json();
                assert_eq!(made["resource"], "me/mailFolders('inbox')/messages");
                assert_eq!(made["changeType"], "created");
                made["id"] = format!("7f105c7d-2dc5-4530-97cd-4e7a{:08}", self.next).into();
                self.next += 1;
                self.subscriptions.push(made.clone());
                answer(201, made)
            }
            ("PATCH", ["subscriptions", id]) => {
                let v = r.json();
                let Some(made) = self.subscriptions.iter_mut().find(|x| x["id"] == *id) else {
                    return missing();
                };
                made["expirationDateTime"] = v["expirationDateTime"].clone();
                ok(made.clone())
            }
            ("DELETE", ["subscriptions", id]) => {
                let before = self.subscriptions.len();
                self.subscriptions.retain(|x| x["id"] != *id);
                if self.subscriptions.len() == before {
                    return missing();
                }
                answer(204, Value::Null)
            }
            _ => self.respond_dav(r, &parts, &params, base),
        }
    }
    /// Calendars, contacts and people: see `graph/dav.rs`.
    fn respond_dav(
        &mut self,
        r: &Request,
        parts: &[&str],
        params: &[(String, String)],
        base: &str,
    ) -> Answer {
        super::dav::tests::respond(self, r, parts, params, base)
    }
}

/// The fake, serving.
pub(crate) fn serve(fake: Fake) -> (test_server::Server, Arc<Mutex<Fake>>) {
    let fake = Arc::new(Mutex::new(fake));
    let shared = fake.clone();
    let base = Arc::new(Mutex::new(String::new()));
    let seen_base = base.clone();
    let server = test_server::start(move |r| {
        let base = seen_base.lock().unwrap().clone();
        shared.lock().unwrap().respond(r, &base)
    });
    *base.lock().unwrap() = server.base.clone();
    (server, fake)
}

fn tls() -> native_tls::TlsConnector {
    native_tls::TlsConnector::new().unwrap()
}

#[test]
fn folders_messages_and_batches() -> Result<()> {
    let mut fake = Fake::new();
    let projects = fake.folder("Projects", "f-inbox");
    fake.folder("2026", &projects);
    let first = fake.add("Budget", "inbox", 5);
    let second = fake.add("Agenda", "inbox", 10);
    let (server, fake) = serve(fake);
    let s = Session::open(&server.base, "token", tls())?;
    assert_eq!(s.me()?.0, "qa@example.com");
    let folders = s.reload_folders()?;
    let nested = folders.iter().find(|f| f.name == "2026").unwrap();
    assert_eq!(
        (nested.path.as_str(), nested.depth),
        ("Inbox/Projects/2026", 2)
    );
    assert_eq!(
        folders
            .iter()
            .find(|f| f.name == "Inbox")
            .unwrap()
            .well_known
            .as_deref(),
        Some("inbox")
    );
    assert_eq!(
        folders
            .iter()
            .find(|f| f.name == "Outbox")
            .unwrap()
            .well_known
            .as_deref(),
        Some("outbox")
    );
    // Newest first, a page at a time, the next page at the server's address.
    let (page, next) = s.list("inbox", None, None, 1)?;
    assert_eq!(page[0].id, first);
    assert!(next.as_deref().is_some_and(|n| n.starts_with(&server.base)));
    let (page, next) = s.list("inbox", None, next.as_deref(), 1)?;
    assert_eq!((page[0].id.as_str(), next), (second.as_str(), None));
    let m = &page[0];
    assert_eq!(
        m.from.as_ref().unwrap().shown(),
        "\"Bo Berg\" <bo@example.se>"
    );
    assert!(m.size > 0 && !m.read && m.received > 0);
    // Changed together; one gone meanwhile counts as done.
    s.update(&[first.clone(), "gone".into()], &json!({"isRead": true}))?;
    assert!(fake.lock().unwrap().message(&first).unwrap().read);
    s.move_to(std::slice::from_ref(&first), "archive")?;
    assert_eq!(
        fake.lock().unwrap().message(&first).unwrap().folder,
        "f-archive"
    );
    assert_eq!(s.messages(&[first.clone(), "gone".into()])?.len(), 1);
    // The mail's size: its folders' sizes added up.
    let size: usize = fake
        .lock()
        .unwrap()
        .messages
        .iter()
        .map(|m| m.raw.len())
        .sum();
    assert_eq!(s.mailbox_size()?, Some(size as u64));
    // Sent as MIME.
    s.send(b"To: a@example.org\r\nSubject: Hi\r\n\r\nHello\r\n")?;
    assert!(String::from_utf8_lossy(&fake.lock().unwrap().sent[0]).contains("Subject: Hi"));
    Ok(())
}

#[test]
fn large_messages_lose_their_files_to_upload_them_apart() -> Result<()> {
    let raw = b"From: a@example.org\r\nTo: b@example.org\r\nSubject: Files\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"xx\"\r\n\r\n--xx\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n--xx\r\nContent-Type: application/pdf; name=\"a.pdf\"\r\nContent-Disposition: attachment; filename=\"a.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERg==\r\n--xx--\r\n";
    let parsed = mailparse::parse_mail(raw)?;
    let (text, files) = split_attachments(raw, &parsed)?;
    let text = String::from_utf8(text).unwrap();
    assert!(
        text.contains("See attached.") && !text.contains("JVBERg=="),
        "{text}"
    );
    assert_eq!(files.len(), 1);
    assert_eq!(
        (
            files[0].0.as_str(),
            files[0].1.as_str(),
            files[0].3.as_slice()
        ),
        ("a.pdf", "application/pdf", &b"%PDF"[..])
    );
    Ok(())
}

#[test]
fn attachments_are_listed_without_links_or_notes() {
    let mut parts = Parts {
        complete: true,
        ..Default::default()
    };
    add_files(
        &mut parts,
        &json!({"value": [
            {"@odata.type": "#microsoft.graph.fileAttachment", "id": "a1", "name": "a.pdf", "contentType": "application/pdf", "size": 10},
            {"@odata.type": "#microsoft.graph.itemAttachment", "id": "a2", "name": "Lunch plans", "size": 20},
            {"@odata.type": "#microsoft.graph.referenceAttachment", "id": "a3", "name": "On OneDrive"},
            {"@odata.type": "#microsoft.graph.fileAttachment", "id": "a4", "name": "gone", "contentType": "text/x-moz-deleted"},
            {"@odata.type": "#microsoft.graph.fileAttachment", "id": "a5", "name": "x", "contentType": null},
        ]}),
    );
    assert!(parts.complete);
    assert_eq!(
        parts
            .files
            .iter()
            .map(|f| (f.id.as_str(), f.name.as_str(), f.mime.as_str()))
            .collect::<Vec<_>>(),
        [
            ("a1", "a.pdf", "application/pdf"),
            ("a2", "Lunch plans.eml", "message/rfc822"),
            ("a5", "x", "application/octet-stream"),
        ]
    );
}

/// Exchange's pin (PR_RENEW_TIME far in the future, as Outlook pins) is
/// read whatever spelling Graph gives its id; an unpinned message's renew
/// time is its arrival.
#[test]
fn exchange_pins_are_read() {
    let with = |id: &str, value: &str| {
        Message::from_json(&serde_json::json!({
            "id": "m1",
            "singleValueExtendedProperties": [
                { "id": id, "value": value },
                { "id": "Integer 0xe08", "value": "1234" }
            ]
        }))
    };
    assert!(with("SystemTime 0xf02", PIN_TIME).pinned);
    assert!(with("SystemTime 0x0F02", "4500-09-01T00:00:00.0000000Z").pinned);
    assert!(!with("SystemTime 0xf02", "2026-10-24T10:00:00Z").pinned);
    assert!(!with("Integer 0xf02", PIN_TIME).pinned, "another type");
    assert_eq!(with("SystemTime 0xf02", PIN_TIME).size, 1234);
    assert!(!Message::from_json(&serde_json::json!({ "id": "m2" })).pinned);
    for bad in ["", "45", "4500", "x500-01-01", "999999-01-01"] {
        assert!(!pinned_time(bad), "{bad:?}");
    }
    assert!(pinned_time(" 4500-09-01T00:00:00Z"));
}

#[test]
fn directory_pictures_are_read_by_address() -> Result<()> {
    let server = test_server::start(|r| {
        if r.path.ends_with("/photos/96x96/$value") && r.path.contains("/users/bo%40corp.example/")
        {
            (200, "image/jpeg".into(), b"\xff\xd8\xff".to_vec())
        } else {
            answer(
                404,
                serde_json::json!({"error": {"code": "ImageNotFound", "message": "none"}}),
            )
        }
    });
    let s = Session::open(&server.base, "token", tls())?;
    assert_eq!(
        s.person_photo("bo@corp.example")?.as_deref(),
        Some(&b"\xff\xd8\xff"[..])
    );
    assert_eq!(s.person_photo("ana@corp.example")?, None);
    Ok(())
}
