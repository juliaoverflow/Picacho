//! A small Exchange Server over loopback HTTP, answering EWS SOAP as the
//! documentation describes and signing in with NTLMv2 (checked against
//! its password), and tests of the client against it. Manage's tests
//! (`manage/ews_tests.rs`) use it too.
use super::*;
use crate::sync::rest::test_server::{self, FullAnswer, Request};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub(crate) struct FakeFolder {
    pub id: String,
    pub name: String,
    pub parent: String,
    pub distinguished: Option<String>,
    pub class: String,
}
#[derive(Clone, Debug)]
pub(crate) struct FakeItem {
    pub id: String,
    pub folder: String,
    /// MIME (a message's source, an event's iCalendar, a contact's vCard).
    pub mime: Vec<u8>,
    pub subject: String,
    pub read: bool,
    pub flagged: bool,
    pub categories: Vec<String>,
    pub verb: Option<i64>,
    pub received: i64,
    /// PR_MESSAGE_FLAGS as made (8: unsent, a draft).
    pub flags: i64,
    pub kind: &'static str,
    #[allow(dead_code)]
    pub deferred: Option<String>,
}

/// A task, as Exchange keeps it: its fields as EWS writes them.
#[derive(Clone, Debug, Default)]
pub(crate) struct FakeTask {
    pub id: String,
    pub folder: String,
    pub subject: String,
    pub body: String,
    pub categories: Vec<String>,
    pub importance: String,
    /// `DueDate`, `StartDate` and `CompleteDate` as written ("" none).
    pub due: String,
    pub start: String,
    pub status: String,
    pub complete_date: String,
    /// `ReminderDueBy`, where a reminder is set.
    pub reminder: Option<String>,
    /// The `t:Recurrence` element's content, as XML ("" none).
    pub recurrence: String,
    /// Named properties: (name, value).
    pub props: Vec<(String, String)>,
    /// Changed this many times (its change key).
    pub changes: u32,
}

pub(crate) struct Fake {
    pub password: String,
    pub folders: Vec<FakeFolder>,
    pub items: Vec<FakeItem>,
    pub sent: Vec<(Vec<u8>, Option<String>)>,
    pub rules: Vec<String>,
    pub oof: String,
    pub next: u64,
    pub challenge: [u8; 8],
    /// Operations called, in order.
    pub calls: Vec<String>,
    /// Signed-in requests, and refused ones.
    pub signed_in: usize,
    pub refused: usize,
    /// Accepted, tentatively accepted or declined meetings, by id.
    pub answered: Vec<(String, String)>,
    /// People the directory knows: (name, address).
    pub people: Vec<(String, String)>,
    /// What each streaming request answers, in turn: "event" (a new
    /// message), "forget" (the subscription is gone); then only keep-alives.
    pub stream: Vec<&'static str>,
    /// An address Autodiscover sends on to another (from, to).
    pub redirect_addr: Option<(String, String)>,
    /// Refuses a calendar item whose UID one in its folder already has.
    pub unique_uids: bool,
    /// Item classes other than IPM.Note, by item id.
    pub classes: Vec<(String, String)>,
    pub tasks: Vec<FakeTask>,
    /// A repeating task marked done moves on to its next occurrence,
    /// leaving a done copy, as Exchange does; otherwise it's just done.
    pub regenerates: bool,
    /// Sources read (`MimeContent`), and files read by attachment id.
    pub raws: usize,
    pub attachment_reads: usize,
    /// Folders' permission sets (`share.rs`): each folder's id and its
    /// entries' XML, as last written.
    pub permissions: Vec<(String, String)>,
    /// Each folder's change key, counted up with each change of its
    /// permissions.
    pub folder_changes: u32,
    /// Shared mailboxes the copy of a sent message was saved in.
    pub shared_saves: Vec<String>,
    /// Shared mailboxes the account can't open (their folders refused).
    pub no_access: Vec<String>,
    /// What Autodiscover's AlternateMailboxes lists: (type, address, name).
    pub alternate: Vec<(String, String, String)>,
    /// The EWS address POX Autodiscover answers, other than this server's.
    pub ews_url: Option<String>,
    /// Reminders dismissed or snoozed: (item id, Dismiss or Snooze).
    pub reminder_actions: Vec<(String, String)>,
    /// EWS isn't there (404), as on a server with only ActiveSync.
    pub ews_off: bool,
    /// The same mailbox through ActiveSync (`activesync/tests.rs`).
    pub eas: super::activesync::tests::EasFake,
}

impl Fake {
    pub fn new(password: &str) -> Self {
        let mut f = Fake {
            password: password.into(),
            folders: Vec::new(),
            items: Vec::new(),
            sent: Vec::new(),
            rules: Vec::new(),
            oof: "<t:OofState>Disabled</t:OofState>".into(),
            next: 1,
            challenge: [7; 8],
            calls: Vec::new(),
            signed_in: 0,
            refused: 0,
            answered: Vec::new(),
            people: Vec::new(),
            stream: Vec::new(),
            redirect_addr: None,
            unique_uids: false,
            classes: Vec::new(),
            tasks: Vec::new(),
            regenerates: true,
            raws: 0,
            attachment_reads: 0,
            permissions: Vec::new(),
            folder_changes: 0,
            shared_saves: Vec::new(),
            no_access: Vec::new(),
            alternate: Vec::new(),
            ews_url: None,
            reminder_actions: Vec::new(),
            ews_off: false,
            eas: Default::default(),
        };
        f.folders.push(FakeFolder {
            id: "root".into(),
            name: "Top of Information Store".into(),
            parent: "mailbox".into(),
            distinguished: Some("msgfolderroot".into()),
            class: String::new(),
        });
        for (id, name, d, class) in [
            ("f-inbox", "Inbox", Some("inbox"), "IPF.Note"),
            ("f-sent", "Sent Items", Some("sentitems"), "IPF.Note"),
            ("f-drafts", "Drafts", Some("drafts"), "IPF.Note"),
            ("f-trash", "Deleted Items", Some("deleteditems"), "IPF.Note"),
            ("f-junk", "Junk Email", Some("junkemail"), "IPF.Note"),
            ("f-outbox", "Outbox", Some("outbox"), "IPF.Note"),
            ("f-archive", "Archive", None, "IPF.Note"),
            ("f-cal", "Calendar", Some("calendar"), "IPF.Appointment"),
            ("f-contacts", "Contacts", Some("contacts"), "IPF.Contact"),
            ("f-tasks", "Tasks", Some("tasks"), "IPF.Task"),
        ] {
            f.folders.push(FakeFolder {
                id: id.into(),
                name: name.into(),
                parent: "root".into(),
                distinguished: d.map(str::to_owned),
                class: class.into(),
            });
        }
        f
    }
    fn id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}AAMk{}=", self.next)
    }
    fn resolve(&self, n: Node) -> Option<String> {
        match n.tag_name().name() {
            "DistinguishedFolderId" => {
                let d = n.attribute("Id")?;
                self.folders
                    .iter()
                    .find(|f| f.distinguished.as_deref() == Some(d))
                    .map(|f| f.id.clone())
            }
            _ => n.attribute("Id").map(str::to_owned),
        }
    }
    pub fn folder(&mut self, name: &str, parent: &str) -> String {
        let id = self.id("F");
        self.folders.push(FakeFolder {
            id: id.clone(),
            name: name.into(),
            parent: parent.into(),
            distinguished: None,
            class: "IPF.Note".into(),
        });
        id
    }
    pub fn add(&mut self, subject: &str, folder: &str, minutes_ago: i64) -> String {
        let id = self.id("I");
        let received = chrono::Utc::now().timestamp() - minutes_ago * 60;
        let date = chrono::DateTime::from_timestamp(received, 0)
            .unwrap()
            .to_rfc2822();
        let mime = format!(
            "From: Bo Berg <bo@example.se>\r\nTo: qa@corp.example\r\nSubject: {subject}\r\nDate: {date}\r\nMessage-ID: <{id}@corp.example>\r\nMIME-Version: 1.0\r\nContent-Type: text/plain\r\n\r\nAbout {subject}.\r\n"
        );
        self.items.push(FakeItem {
            id: id.clone(),
            folder: folder.into(),
            mime: mime.into_bytes(),
            subject: subject.into(),
            read: false,
            flagged: false,
            categories: Vec::new(),
            verb: None,
            received,
            flags: 1,
            kind: "Message",
            deferred: None,
        });
        id
    }
    /// A message with its text, HTML and a PDF of `size` bytes.
    pub fn add_with_pdf(&mut self, subject: &str, folder: &str, size: usize) -> String {
        let id = self.add(subject, folder, 0);
        let item = self.items.iter_mut().find(|i| i.id == id).unwrap();
        item.mime = crate::sync::apart::fake::with_pdf(
            &format!(
                "From: Bo Berg <bo@example.se>\r\nTo: qa@corp.example\r\nSubject: {subject}\r\nMessage-ID: <{id}@corp.example>\r\n"
            ),
            size,
        );
        id
    }
    /// A message's body (its HTML, as asked) and attachments, as GetItem
    /// gives `item:Body` and `item:Attachments`: each file's id is the
    /// item's, `|`, and its leaf.
    fn parts_xml(i: &FakeItem) -> String {
        let leaves = crate::sync::apart::fake::leaves(&i.mime);
        let text = |mime: &str| {
            leaves
                .iter()
                .find(|l| !l.file && l.mime == mime)
                .map(|l| crate::sync::apart::decode_text(&l.bytes, &l.content_type))
        };
        let body = match (text("text/html"), text("text/plain")) {
            (Some(html), _) => format!(
                r#"<t:Body BodyType="HTML" IsTruncated="false">{}</t:Body>"#,
                esc(&html)
            ),
            (None, Some(plain)) => format!(r#"<t:Body BodyType="Text">{}</t:Body>"#, esc(&plain)),
            _ => r#"<t:Body BodyType="Text"/>"#.to_owned(),
        };
        let files: String = leaves
            .iter()
            .filter(|l| l.file)
            .map(|l| {
                format!(
                    r#"<t:FileAttachment><t:AttachmentId Id="{}|{}"/><t:Name>{}</t:Name><t:ContentType>{}</t:ContentType><t:Size>{}</t:Size><t:IsInline>{}</t:IsInline></t:FileAttachment>"#,
                    esc(&i.id), l.index, esc(&l.name), esc(&l.mime), l.bytes.len(), l.inline
                )
            })
            .collect();
        format!(
            r#"<t:Message xmlns:t="{TYPES}"><t:ItemId Id="{}" ChangeKey="ck"/>{body}<t:Attachments>{files}</t:Attachments></t:Message>"#,
            esc(&i.id)
        )
    }
    pub fn item(&self, id: &str) -> Option<&FakeItem> {
        self.items.iter().find(|i| i.id == id)
    }
    /// A task folder inside Tasks; its id.
    pub fn task_folder(&mut self, name: &str) -> String {
        let id = self.folder(name, "f-tasks");
        self.folders.last_mut().unwrap().class = "IPF.Task".into();
        id
    }
    /// A task, with a new id; its id.
    pub fn add_task(&mut self, mut task: FakeTask) -> String {
        task.id = self.id("T");
        if task.status.is_empty() {
            task.status = "NotStarted".into();
        }
        if task.importance.is_empty() {
            task.importance = "Normal".into();
        }
        let id = task.id.clone();
        self.tasks.push(task);
        id
    }
    pub fn task(&self, id: &str) -> Option<&FakeTask> {
        self.tasks.iter().find(|t| t.id == id)
    }
    fn is_task_folder(&self, id: &str) -> bool {
        self.folders
            .iter()
            .any(|f| f.id == id && f.class.starts_with("IPF.Task"))
    }
    fn task_xml(&self, t: &FakeTask) -> String {
        let mut x = format!(
            r#"<t:Task xmlns:t="{TYPES}"><t:ItemId Id="{}" ChangeKey="ck{}"/><t:ParentFolderId Id="{}"/><t:Subject>{}</t:Subject><t:Body BodyType="Text">{}</t:Body>"#,
            esc(&t.id),
            t.changes,
            esc(&t.folder),
            esc(&t.subject),
            esc(&t.body)
        );
        if !t.categories.is_empty() {
            x.push_str("<t:Categories>");
            for c in &t.categories {
                x.push_str(&format!("<t:String>{}</t:String>", esc(c)));
            }
            x.push_str("</t:Categories>");
        }
        x.push_str(&format!("<t:Importance>{}</t:Importance>", t.importance));
        if let Some(r) = &t.reminder {
            x.push_str(&format!("<t:ReminderDueBy>{r}</t:ReminderDueBy>"));
        }
        x.push_str(&format!(
            "<t:ReminderIsSet>{}</t:ReminderIsSet>",
            t.reminder.is_some()
        ));
        for (name, value) in &t.props {
            x.push_str(&format!(
                r#"<t:ExtendedProperty><t:ExtendedFieldURI PropertySetId="{}" PropertyName="{name}" PropertyType="String"/><t:Value>{}</t:Value></t:ExtendedProperty>"#,
                tasks::PROPERTY_SET,
                esc(value)
            ));
        }
        if !t.due.is_empty() {
            x.push_str(&format!("<t:DueDate>{}</t:DueDate>", t.due));
        }
        if !t.recurrence.is_empty() {
            x.push_str(&format!("<t:Recurrence>{}</t:Recurrence>", t.recurrence));
        }
        if !t.start.is_empty() {
            x.push_str(&format!("<t:StartDate>{}</t:StartDate>", t.start));
        }
        x.push_str(&format!("<t:Status>{}</t:Status>", t.status));
        if !t.complete_date.is_empty() {
            x.push_str(&format!(
                "<t:CompleteDate>{}</t:CompleteDate>",
                t.complete_date
            ));
        }
        x.push_str("</t:Task>");
        x
    }
    /// A task as CreateItem's `t:Task` has it.
    fn task_from(&mut self, n: Node, folder: String) -> FakeTask {
        let mut t = FakeTask {
            folder,
            subject: text(n, "Subject"),
            body: text(n, "Body"),
            categories: child(n, "Categories")
                .map(|c| {
                    children(c, "String")
                        .filter_map(|s| s.text())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            importance: text(n, "Importance"),
            due: text(n, "DueDate"),
            start: text(n, "StartDate"),
            status: text(n, "Status"),
            reminder: (text(n, "ReminderIsSet") == "true").then(|| text(n, "ReminderDueBy")),
            recurrence: child(n, "Recurrence")
                .map(|r| {
                    r.children()
                        .filter(|c| c.is_element())
                        .map(serialize)
                        .collect()
                })
                .unwrap_or_default(),
            props: children(n, "ExtendedProperty")
                .filter_map(|p| {
                    let name = child(p, "ExtendedFieldURI")?.attribute("PropertyName")?;
                    Some((name.to_owned(), text(p, "Value")))
                })
                .collect(),
            ..Default::default()
        };
        if t.status == "Completed" {
            t.complete_date = ews_time(chrono::Utc::now().timestamp());
        }
        t.id = self.id("T");
        t
    }
    /// Applies one UpdateItem change to task `index`.
    fn update_task(&mut self, index: usize, set: Node) {
        let delete = set.tag_name().name() == "DeleteItemField";
        let value = child(set, "Task");
        if let Some(name) = child(set, "ExtendedFieldURI").and_then(|u| u.attribute("PropertyName"))
        {
            let t = &mut self.tasks[index];
            t.props.retain(|(n, _)| n != name);
            if !delete {
                let v = value
                    .and_then(|v| child(v, "ExtendedProperty"))
                    .map(|p| text(p, "Value"))
                    .unwrap_or_default();
                t.props.push((name.to_owned(), v));
            }
            return;
        }
        let Some(uri) = child(set, "FieldURI").and_then(|f| f.attribute("FieldURI")) else {
            return;
        };
        let field = |name: &str| value.map(|v| text(v, name)).unwrap_or_default();
        let t = &mut self.tasks[index];
        match uri {
            "item:Subject" => t.subject = field("Subject"),
            "item:Body" => t.body = field("Body"),
            "item:Importance" => t.importance = field("Importance"),
            "item:Categories" => {
                t.categories = value
                    .and_then(|v| child(v, "Categories"))
                    .map(|c| {
                        children(c, "String")
                            .filter_map(|s| s.text())
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default()
            }
            "item:ReminderDueBy" => t.reminder = Some(field("ReminderDueBy")),
            "item:ReminderIsSet" => {
                if delete || field("ReminderIsSet") != "true" {
                    t.reminder = None;
                }
            }
            "task:DueDate" => {
                t.due = if delete {
                    String::new()
                } else {
                    field("DueDate")
                }
            }
            "task:StartDate" => {
                t.start = if delete {
                    String::new()
                } else {
                    field("StartDate")
                }
            }
            "task:PercentComplete" => {}
            "task:Recurrence" => {
                t.recurrence = if delete {
                    String::new()
                } else {
                    value
                        .and_then(|v| child(v, "Recurrence"))
                        .map(|r| {
                            r.children()
                                .filter(|c| c.is_element())
                                .map(serialize)
                                .collect()
                        })
                        .unwrap_or_default()
                }
            }
            "task:Status" => {
                let status = field("Status");
                let now = ews_time(chrono::Utc::now().timestamp());
                if status == "Completed" && !t.recurrence.is_empty() && self.regenerates {
                    // Exchange: a done copy, and the task due next.
                    let mut copy = self.tasks[index].clone();
                    copy.recurrence = String::new();
                    copy.status = "Completed".into();
                    copy.complete_date = now;
                    copy.id = self.id("T");
                    let t = &mut self.tasks[index];
                    let days = if t.recurrence.contains("WeeklyRecurrence") {
                        7
                    } else if t.recurrence.contains("DailyRecurrence") {
                        1
                    } else {
                        30
                    };
                    let due = tasks::due_date(&crate::sync::ical::Event {
                        start: chrono::DateTime::parse_from_rfc3339(&t.due)
                            .map_or(0, |d| d.timestamp()),
                        all_day: true,
                        ..Default::default()
                    })
                    .unwrap_or_default();
                    t.due = ews_time(due + days * 86_400);
                    t.status = "NotStarted".into();
                    self.tasks.push(copy);
                } else {
                    t.status = status;
                    t.complete_date = if t.status == "Completed" {
                        now
                    } else {
                        String::new()
                    };
                }
            }
            _ => {}
        }
    }
    fn item_xml(&self, i: &FakeItem, mime: bool) -> String {
        let mut x = format!(
            r#"<t:{} xmlns:t="{TYPES}"><t:ItemId Id="{}" ChangeKey="ck"/>"#,
            i.kind,
            esc(&i.id)
        );
        if mime {
            x.push_str(&format!("<t:MimeContent>{}</t:MimeContent>", b64(&i.mime)));
        }
        x.push_str(&format!(
            r#"<t:ParentFolderId Id="{}"/><t:Subject>{}</t:Subject><t:DateTimeReceived>{}</t:DateTimeReceived><t:Size>{}</t:Size><t:HasAttachments>{}</t:HasAttachments><t:DisplayTo>qa</t:DisplayTo>"#,
            esc(&i.folder), esc(&i.subject), ews_time(i.received), i.mime.len(),
            i.kind == "Message" && crate::sync::apart::fake::has_files(&i.mime)
        ));
        if !i.categories.is_empty() {
            x.push_str("<t:Categories>");
            for c in &i.categories {
                x.push_str(&format!("<t:String>{}</t:String>", esc(c)));
            }
            x.push_str("</t:Categories>");
        }
        x.push_str(&format!(r#"<t:ExtendedProperty><t:ExtendedFieldURI PropertyTag="0x1090" PropertyType="Integer"/><t:Value>{}</t:Value></t:ExtendedProperty>"#, if i.flagged { 2 } else { 0 }));
        if let Some(v) = i.verb {
            x.push_str(&format!(r#"<t:ExtendedProperty><t:ExtendedFieldURI PropertyTag="0x1081" PropertyType="Integer"/><t:Value>{v}</t:Value></t:ExtendedProperty>"#));
        }
        // A conversation is its subject here.
        let class = self
            .classes
            .iter()
            .find(|(id, _)| *id == i.id)
            .map_or("IPM.Note", |(_, c)| c.as_str());
        x.push_str(&format!(
            r#"<t:ItemClass>{}</t:ItemClass><t:ConversationId Id="c-{}"/>"#,
            esc(class),
            esc(&i.subject)
        ));
        x.push_str(&format!(r#"<t:From><t:Mailbox><t:Name>Bo Berg</t:Name><t:EmailAddress>bo@example.se</t:EmailAddress></t:Mailbox></t:From><t:IsRead>{}</t:IsRead><t:InternetMessageId>&lt;{}@corp.example&gt;</t:InternetMessageId>"#, i.read, esc(&i.id)));
        x.push_str(&format!("</t:{}>", i.kind));
        x
    }

    /// Answers a request, checking its NTLM sign-in.
    pub fn respond(&mut self, r: &Request) -> FullAnswer {
        let xml = |status: u16, body: String| -> FullAnswer {
            (
                status,
                "text/xml; charset=utf-8".into(),
                body.into_bytes(),
                Vec::new(),
            )
        };
        // An access token from the organization's sign-in.
        let bearer = r.authorization == "Bearer entra-token";
        // NTLM: NEGOTIATE gets the challenge; AUTHENTICATE is checked.
        let Some(token) = r
            .authorization
            .strip_prefix("NTLM ")
            .or(bearer.then_some(""))
        else {
            self.refused += 1;
            return (
                401,
                "text/plain".into(),
                Vec::new(),
                vec![("WWW-Authenticate".into(), "NTLM".into())],
            );
        };
        let message = unb64(token).unwrap_or_default();
        if !bearer && message.get(8) == Some(&1) {
            let mut c = b"NTLMSSP\0".to_vec();
            c.extend_from_slice(&2u32.to_le_bytes());
            c.extend_from_slice(&[0; 8]);
            c.extend_from_slice(&0xa288_8205u32.to_le_bytes());
            c.extend_from_slice(&self.challenge);
            c.extend_from_slice(&[0; 8]);
            c.extend_from_slice(&[0; 8]); // no target info
            return (
                401,
                "text/plain".into(),
                Vec::new(),
                vec![("WWW-Authenticate".into(), format!("NTLM {}", b64(&c)))],
            );
        }
        if !bearer && !self.ntlm_ok(&message) {
            self.refused += 1;
            return (
                401,
                "text/plain".into(),
                Vec::new(),
                vec![("WWW-Authenticate".into(), "NTLM".into())],
            );
        }
        self.signed_in += 1;
        if r.path.starts_with(super::activesync::PATH) {
            return self.respond_eas(r);
        }
        if self.ews_off && r.path.starts_with("/EWS/") {
            return (404, "text/html".into(), b"Not Found".to_vec(), Vec::new());
        }
        let text = String::from_utf8_lossy(&r.body).into_owned();
        let ours = format!("http://127.0.0.1:{}/EWS/Exchange.asmx", self.port());
        let url = self.ews_url.clone().unwrap_or(ours);
        // A server with POX turned off: SOAP Autodiscover only.
        if r.path.starts_with("/nopox/") && r.path.ends_with("/autodiscover.xml") {
            return (404, "text/plain".into(), Vec::new(), Vec::new());
        }
        if r.path.ends_with("/autodiscover/autodiscover.svc") && text.contains("AlternateMailboxes")
        {
            let mailboxes: String = self
                .alternate
                .iter()
                .map(|(kind, email, name)| format!("<AlternateMailbox><Type>{kind}</Type><DisplayName>{}</DisplayName><SmtpAddress>{}</SmtpAddress><OwnerSmtpAddress>{}</OwnerSmtpAddress></AlternateMailbox>", esc(name), esc(email), esc(email)))
                .collect();
            return xml(
                200,
                format!(
                    r#"<?xml version="1.0"?><s:Envelope xmlns:s="{SOAP}"><s:Body><GetUserSettingsResponseMessage xmlns="http://schemas.microsoft.com/exchange/2010/Autodiscover"><Response><ErrorCode>NoError</ErrorCode><UserResponses><UserResponse><ErrorCode>NoError</ErrorCode><UserSettings><AlternateMailboxCollectionSetting><Name>AlternateMailboxes</Name><AlternateMailboxes>{mailboxes}</AlternateMailboxes></AlternateMailboxCollectionSetting></UserSettings></UserResponse></UserResponses></Response></GetUserSettingsResponseMessage></s:Body></s:Envelope>"#
                ),
            );
        }
        if r.path.ends_with("/autodiscover/autodiscover.svc") {
            return xml(
                200,
                format!(
                    r#"<?xml version="1.0"?><s:Envelope xmlns:s="{SOAP}"><s:Body><GetUserSettingsResponseMessage xmlns="http://schemas.microsoft.com/exchange/2010/Autodiscover"><Response><ErrorCode>NoError</ErrorCode><UserResponses><UserResponse><ErrorCode>NoError</ErrorCode><UserSettings><UserSetting><Name>ExternalEwsUrl</Name><Value>https://outside.example/EWS/Exchange.asmx</Value></UserSetting><UserSetting><Name>InternalEwsUrl</Name><Value>{url}</Value></UserSetting></UserSettings></UserResponse></UserResponses></Response></GetUserSettingsResponseMessage></s:Body></s:Envelope>"#
                ),
            );
        }
        if r.path.ends_with("/autodiscover/autodiscover.xml") {
            let asked = String::from_utf8_lossy(&r.body)
                .split("<EMailAddress>")
                .nth(1)
                .and_then(|t| t.split('<').next())
                .unwrap_or_default()
                .to_owned();
            if let Some((from, to)) = &self.redirect_addr
                && *from == asked
            {
                return xml(
                    200,
                    format!(
                        r#"<?xml version="1.0"?><Autodiscover xmlns="http://schemas.microsoft.com/exchange/autodiscover/responseschema/2006"><Response xmlns="http://schemas.microsoft.com/exchange/autodiscover/outlook/responseschema/2006a"><Account><Action>redirectAddr</Action><RedirectAddr>{to}</RedirectAddr></Account></Response></Autodiscover>"#
                    ),
                );
            }
            return xml(
                200,
                format!(
                    r#"<?xml version="1.0"?><Autodiscover xmlns="http://schemas.microsoft.com/exchange/autodiscover/responseschema/2006"><Response xmlns="http://schemas.microsoft.com/exchange/autodiscover/outlook/responseschema/2006a"><Account><Protocol><Type>EXCH</Type><EwsUrl>{url}</EwsUrl></Protocol></Account></Response></Autodiscover>"#
                ),
            );
        }
        let doc = roxmltree::Document::parse(&text).expect("SOAP");
        let body = find(doc.root(), "Body").expect("a body");
        let op = body
            .children()
            .find(|c| c.is_element())
            .expect("an operation");
        let name = op.tag_name().name().to_owned();
        self.calls.push(name.clone());
        // Streaming: envelopes one after another, the last closing it.
        if name == "GetStreamingEvents" {
            let envelope = |inner: &str| {
                format!(
                    r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><m:GetStreamingEventsResponse xmlns:m="{MESSAGES}" xmlns:t="{TYPES}"><m:ResponseMessages>{inner}</m:ResponseMessages></m:GetStreamingEventsResponse></s:Body></s:Envelope>"#
                )
            };
            let keep_alive = Self::ok(
                "GetStreamingEvents",
                "<m:ConnectionStatus>OK</m:ConnectionStatus>",
            );
            let closed = Self::ok(
                "GetStreamingEvents",
                "<m:ConnectionStatus>Closed</m:ConnectionStatus>",
            );
            let next = if self.stream.is_empty() {
                "quiet"
            } else {
                self.stream.remove(0)
            };
            let body = match next {
                "event" => format!(
                    "{}{}{}",
                    envelope(&keep_alive),
                    envelope(&Self::ok(
                        "GetStreamingEvents",
                        "<m:Notifications><m:Notification><t:SubscriptionId>sub</t:SubscriptionId><t:NewMailEvent><t:TimeStamp>2026-11-25T10:00:00Z</t:TimeStamp><t:ItemId Id=\"x\"/><t:ParentFolderId Id=\"f-inbox\"/></t:NewMailEvent></m:Notification></m:Notifications>"
                    )),
                    envelope(&closed)
                ),
                "forget" => envelope(&Self::error(
                    "GetStreamingEvents",
                    "ErrorSubscriptionNotFound",
                )),
                _ => format!("{}{}", envelope(&keep_alive), envelope(&closed)),
            };
            return xml(200, body);
        }
        // GetUserPhoto answers without response messages, and only to
        // Exchange 2013's schema.
        if name == "GetUserPhoto" {
            let version = find(doc.root(), "RequestServerVersion")
                .and_then(|v| v.attribute("Version"))
                .unwrap_or_default();
            let wanted = super::text(op, "Email").to_lowercase();
            let inner = if version != "Exchange2013" {
                r#"<m:ResponseCode>ErrorInvalidServerVersion</m:ResponseCode>"#.to_owned()
            } else if self.people.iter().any(|(_, e)| *e == wanted) {
                r#"<m:ResponseCode>NoError</m:ResponseCode><m:HasChanged>true</m:HasChanged><m:PictureData>iVBO
Rw0K</m:PictureData>"#
                    .to_owned()
            } else {
                r#"<m:ResponseCode>ErrorItemNotFound</m:ResponseCode>"#.to_owned()
            };
            let class = if inner.contains("NoError") {
                "Success"
            } else {
                "Error"
            };
            return xml(
                200,
                format!(
                    r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="{SOAP}"><s:Body><m:GetUserPhotoResponse ResponseClass="{class}" xmlns:m="{MESSAGES}">{inner}</m:GetUserPhotoResponse></s:Body></s:Envelope>"#
                ),
            );
        }
        // PerformReminderAction is Exchange 2013's: refused in another
        // version's schema.
        if name == "PerformReminderAction" {
            let version = find(doc.root(), "RequestServerVersion")
                .and_then(|v| v.attribute("Version"))
                .unwrap_or_default();
            let inner = if version != "Exchange2013" {
                Self::error(&name, "ErrorInvalidServerVersion")
            } else {
                for a in children(
                    child(op, "ReminderItemActions").unwrap(),
                    "ReminderItemAction",
                ) {
                    let id = child(a, "ItemId")
                        .and_then(|i| i.attribute("Id"))
                        .unwrap_or_default()
                        .to_owned();
                    let kind = super::text(a, "ActionType");
                    if kind == "Snooze" {
                        assert!(!super::text(a, "NewReminderTime").is_empty());
                    }
                    self.reminder_actions.push((id, kind));
                }
                Self::ok(&name, "")
            };
            return xml(
                200,
                format!(
                    r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="{SOAP}"><s:Body><m:{name}Response xmlns:m="{MESSAGES}" xmlns:t="{TYPES}"><m:ResponseMessages>{inner}</m:ResponseMessages></m:{name}Response></s:Body></s:Envelope>"#
                ),
            );
        }
        let inner = self.operation(&name, op);
        xml(
            200,
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="{SOAP}"><s:Body><m:{name}Response xmlns:m="{MESSAGES}" xmlns:t="{TYPES}"><m:ResponseMessages>{inner}</m:ResponseMessages></m:{name}Response></s:Body></s:Envelope>"#
            ),
        )
    }
    fn port(&self) -> u16 {
        PORT.with(|p| *p.borrow())
    }
    fn ntlm_ok(&self, m: &[u8]) -> bool {
        let field = |at: usize| -> Option<Vec<u8>> {
            let len = u16::from_le_bytes(m.get(at..at + 2)?.try_into().ok()?) as usize;
            let off = u32::from_le_bytes(m.get(at + 4..at + 8)?.try_into().ok()?) as usize;
            m.get(off..off + len).map(<[u8]>::to_vec)
        };
        let (Some(nt), Some(domain), Some(user)) = (field(20), field(28), field(36)) else {
            return false;
        };
        if nt.len() < 16 {
            return false;
        }
        let from16 = |b: &[u8]| {
            String::from_utf16_lossy(
                &b.chunks(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect::<Vec<_>>(),
            )
        };
        let id = ntlm::Identity {
            user: from16(&user),
            domain: from16(&domain),
            password: self.password.clone(),
        };
        let blob = &nt[16..];
        // Recomputed from the client's own blob: the same proof only with the password.
        let challenge = ntlm::Challenge {
            flags: 0,
            server_challenge: self.challenge,
            target_info: blob[28..blob.len() - 4].to_vec(),
        };
        let time: [u8; 8] = blob[8..16].try_into().unwrap();
        let client: [u8; 8] = blob[16..24].try_into().unwrap();
        ntlm::ntlmv2_response(&id, &challenge, time, client) == nt
    }

    fn ok(name: &str, inner: &str) -> String {
        format!(
            r#"<m:{name}ResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode>{inner}</m:{name}ResponseMessage>"#
        )
    }
    fn error(name: &str, code: &str) -> String {
        format!(
            r#"<m:{name}ResponseMessage ResponseClass="Error"><m:MessageText>{code}</m:MessageText><m:ResponseCode>{code}</m:ResponseCode></m:{name}ResponseMessage>"#
        )
    }
    fn folder_xml(&self, f: &FakeFolder) -> String {
        let total = self.items.iter().filter(|i| i.folder == f.id).count();
        let tag = if f.class == "IPF.Appointment" {
            "CalendarFolder"
        } else if f.class == "IPF.Contact" {
            "ContactsFolder"
        } else if f.class == "IPF.Task" {
            "TasksFolder"
        } else {
            "Folder"
        };
        let size: usize = self
            .items
            .iter()
            .filter(|i| i.folder == f.id)
            .map(|i| i.mime.len())
            .sum();
        format!(
            r#"<t:{tag}><t:FolderId Id="{}"/><t:ParentFolderId Id="{}"/><t:FolderClass>{}</t:FolderClass><t:DisplayName>{}</t:DisplayName><t:TotalCount>{total}</t:TotalCount><t:UnreadCount>{}</t:UnreadCount><t:ExtendedProperty><t:ExtendedFieldURI PropertyTag="0xe08" PropertyType="Long"/><t:Value>{size}</t:Value></t:ExtendedProperty></t:{tag}>"#,
            esc(&f.id),
            esc(&f.parent),
            f.class,
            esc(&f.name),
            self.items
                .iter()
                .filter(|i| i.folder == f.id && !i.read)
                .count()
        )
    }
    /// A folder with its permissions (Default and Anonymous see nothing
    /// until written otherwise).
    fn permission_xml(&self, f: &FakeFolder) -> String {
        let calendar = f.class == "IPF.Appointment";
        let (tag, list, entry, level) = if calendar {
            (
                "CalendarFolder",
                "CalendarPermissions",
                "CalendarPermission",
                "CalendarPermissionLevel",
            )
        } else if f.class == "IPF.Contact" {
            (
                "ContactsFolder",
                "Permissions",
                "Permission",
                "PermissionLevel",
            )
        } else {
            ("Folder", "Permissions", "Permission", "PermissionLevel")
        };
        let entries = self
            .permissions
            .iter()
            .find(|(id, _)| *id == f.id)
            .map(|(_, e)| e.clone())
            .unwrap_or_else(|| {
                ["Default", "Anonymous"]
                    .iter()
                    .map(|who| format!("<t:{entry}><t:UserId><t:DistinguishedUser>{who}</t:DistinguishedUser></t:UserId><t:{level}>None</t:{level}></t:{entry}>"))
                    .collect()
            });
        format!(
            r#"<t:{tag}><t:FolderId Id="{}" ChangeKey="ck{}"/><t:PermissionSet><t:{list}>{entries}</t:{list}></t:PermissionSet></t:{tag}>"#,
            esc(&f.id),
            self.folder_changes
        )
    }
    fn operation(&mut self, name: &str, op: Node) -> String {
        // Saved in another mailbox's folder: which, and refused where the
        // account can't open it (nothing is made or sent then).
        let shared = (name == "CreateItem")
            .then(|| child(op, "SavedItemFolderId"))
            .flatten()
            .and_then(|s| find(s, "EmailAddress"))
            .and_then(|e| e.text())
            .map(str::to_owned);
        if let Some(mailbox) = &shared {
            if self.no_access.contains(mailbox) {
                return Self::error("CreateItem", "ErrorAccessDenied");
            }
            self.shared_saves.push(mailbox.clone());
        }
        match name {
            "GetFolder" => child(op, "FolderIds")
                .unwrap()
                .children()
                .filter(|c| c.is_element())
                .map(|f| {
                    match self
                        .resolve(f)
                        .and_then(|id| self.folders.iter().find(|x| x.id == id).cloned())
                    {
                        Some(folder)
                            if find(op, "AdditionalProperties").is_some_and(|a| {
                                a.descendants().any(|f| {
                                    f.attribute("FieldURI") == Some("folder:PermissionSet")
                                })
                            }) =>
                        {
                            Self::ok(
                                "GetFolder",
                                &format!("<m:Folders>{}</m:Folders>", self.permission_xml(&folder)),
                            )
                        }
                        Some(folder) => Self::ok(
                            "GetFolder",
                            &format!("<m:Folders>{}</m:Folders>", self.folder_xml(&folder)),
                        ),
                        None => Self::error("GetFolder", "ErrorFolderNotFound"),
                    }
                })
                .collect(),
            "FindFolder" => {
                let parent = self
                    .resolve(
                        child(
                            child(op, "ParentFolderIds").unwrap(),
                            "DistinguishedFolderId",
                        )
                        .or_else(|| child(child(op, "ParentFolderIds").unwrap(), "FolderId"))
                        .unwrap(),
                    )
                    .unwrap();
                // Deep: everything under the parent.
                let mut under = vec![parent];
                let mut found = Vec::new();
                while let Some(p) = under.pop() {
                    for f in self.folders.iter().filter(|f| f.parent == p) {
                        found.push(f.clone());
                        under.push(f.id.clone());
                    }
                }
                let folders: String = found.iter().map(|f| self.folder_xml(f)).collect();
                Self::ok(
                    "FindFolder",
                    &format!(
                        r#"<m:RootFolder IncludesLastItemInRange="true" TotalItemsInView="{}"><t:Folders>{folders}</t:Folders></m:RootFolder>"#,
                        found.len()
                    ),
                )
            }
            "CreateFolder" => {
                let parent = self
                    .resolve(
                        child(op, "ParentFolderId")
                            .unwrap()
                            .children()
                            .find(|c| c.is_element())
                            .unwrap(),
                    )
                    .unwrap();
                let made = find(op, "DisplayName").unwrap().text().unwrap().to_owned();
                let calendar = find(op, "CalendarFolder").is_some();
                let tasks = find(op, "TasksFolder").is_some();
                let id = self.folder(&made, &parent);
                if calendar {
                    self.folders.last_mut().unwrap().class = "IPF.Appointment".into();
                }
                if tasks {
                    self.folders.last_mut().unwrap().class = "IPF.Task".into();
                }
                Self::ok(
                    "CreateFolder",
                    &format!(
                        r#"<m:Folders><t:Folder><t:FolderId Id="{id}"/></t:Folder></m:Folders>"#
                    ),
                )
            }
            "UpdateFolder" if find(op, "PermissionSet").is_some() => {
                let at = find(op, "FolderId").unwrap();
                let id = self.resolve(at).unwrap();
                if at.attribute("ChangeKey") != Some(&format!("ck{}", self.folder_changes)) {
                    return Self::error("UpdateFolder", "ErrorIrresolvableConflict");
                }
                let set = find(op, "PermissionSet").unwrap();
                let list = set.children().find(|c| c.is_element()).unwrap();
                let calendar = self
                    .folders
                    .iter()
                    .any(|f| f.id == id && f.class == "IPF.Appointment");
                if list.tag_name().name()
                    != if calendar {
                        "CalendarPermissions"
                    } else {
                        "Permissions"
                    }
                {
                    return Self::error("UpdateFolder", "ErrorInvalidPropertySet");
                }
                // Exchange refuses people it doesn't know.
                for address in list
                    .descendants()
                    .filter(|n| n.tag_name().name() == "PrimarySmtpAddress")
                    .filter_map(|n| n.text())
                {
                    if address.ends_with("@nowhere.example") {
                        return Self::error("UpdateFolder", "ErrorInvalidUserInfo");
                    }
                }
                let entries: String = list
                    .children()
                    .filter(|c| c.is_element())
                    .map(serialize)
                    .collect();
                self.permissions.retain(|(f, _)| *f != id);
                self.permissions.push((id, entries));
                self.folder_changes += 1;
                Self::ok("UpdateFolder", "")
            }
            "UpdateFolder" => {
                let id = self.resolve(find(op, "FolderId").unwrap()).unwrap();
                let new = find(child(op, "FolderChanges").unwrap(), "DisplayName")
                    .and_then(|n| n.text())
                    .unwrap()
                    .to_owned();
                self.folders.iter_mut().find(|f| f.id == id).unwrap().name = new;
                Self::ok("UpdateFolder", "")
            }
            "DeleteFolder" => {
                let id = self.resolve(find(op, "FolderId").unwrap()).unwrap();
                self.folders.retain(|f| f.id != id);
                for i in self.items.iter_mut().filter(|i| i.folder == id) {
                    i.folder = "f-trash".into();
                }
                for t in self.tasks.iter_mut().filter(|t| t.folder == id) {
                    t.folder = "f-trash".into();
                }
                Self::ok("DeleteFolder", "")
            }
            "FindItem" => {
                let parents = child(op, "ParentFolderIds").unwrap();
                let folder = self
                    .resolve(parents.children().find(|c| c.is_element()).unwrap())
                    .unwrap();
                if self.is_task_folder(&folder) {
                    let restriction = child(op, "Restriction");
                    let open = restriction.and_then(|r| find(r, "IsNotEqualTo")).is_some();
                    let done = restriction.and_then(|r| find(r, "IsEqualTo")).is_some();
                    let found: String = self
                        .tasks
                        .iter()
                        .filter(|t| t.folder == folder)
                        .filter(|t| !open || t.status != "Completed")
                        .filter(|t| !done || t.status == "Completed")
                        .map(|t| {
                            let done = if t.complete_date.is_empty() {
                                String::new()
                            } else {
                                format!("<t:CompleteDate>{}</t:CompleteDate>", t.complete_date)
                            };
                            format!(
                                r#"<t:Task><t:ItemId Id="{}" ChangeKey="ck{}"/>{done}</t:Task>"#,
                                esc(&t.id),
                                t.changes
                            )
                        })
                        .collect();
                    return Self::ok(
                        "FindItem",
                        &format!(
                            r#"<m:RootFolder IncludesLastItemInRange="true"><t:Items>{found}</t:Items></m:RootFolder>"#
                        ),
                    );
                }
                let view = child(op, "IndexedPageItemView");
                let max: usize = view
                    .and_then(|v| v.attribute("MaxEntriesReturned"))
                    .and_then(|m| m.parse().ok())
                    .unwrap_or(1000);
                let offset: usize = view
                    .and_then(|v| v.attribute("Offset"))
                    .and_then(|m| m.parse().ok())
                    .unwrap_or(0);
                let unread_only = find(op, "IsEqualTo")
                    .and_then(|e| find(e, "FieldURI"))
                    .and_then(|f| f.attribute("FieldURI"))
                    == Some("message:IsRead");
                let query = child(op, "QueryString")
                    .and_then(|q| q.text())
                    .map(|q| q.to_lowercase());
                let mut found: Vec<&FakeItem> = self
                    .items
                    .iter()
                    // The root holds no mail of its own: only a search
                    // (AQS) finds mail under it.
                    .filter(|i| i.folder == folder || (folder == "root" && query.is_some()))
                    .filter(|i| !unread_only || !i.read)
                    .filter(|i| {
                        query
                            .as_ref()
                            .is_none_or(|q| i.subject.to_lowercase().contains(q))
                    })
                    .collect();
                found.sort_by_key(|i| std::cmp::Reverse(i.received));
                let page: String = found
                    .iter()
                    .skip(offset)
                    .take(max)
                    .map(|i| self.item_xml(i, false))
                    .collect();
                let last = offset + max >= found.len();
                Self::ok(
                    "FindItem",
                    &format!(
                        r#"<m:RootFolder IncludesLastItemInRange="{last}" TotalItemsInView="{}"><t:Items>{page}</t:Items></m:RootFolder>"#,
                        found.len()
                    ),
                )
            }
            "GetConversationItems" => {
                let id = find(op, "ConversationId")
                    .and_then(|c| c.attribute("Id"))
                    .unwrap_or_default()
                    .to_owned();
                let ignored = ["f-trash", "f-drafts"];
                let items: String = self
                    .items
                    .iter()
                    .filter(|i| {
                        format!("c-{}", i.subject) == id && !ignored.contains(&i.folder.as_str())
                    })
                    .map(|i| self.item_xml(i, false))
                    .collect();
                Self::ok(
                    "GetConversationItems",
                    &format!(
                        "<m:Conversation><t:ConversationNodes><t:ConversationNode><t:Items>{items}</t:Items></t:ConversationNode></t:ConversationNodes></m:Conversation>"
                    ),
                )
            }
            "GetItem"
                if op
                    .descendants()
                    .any(|f| f.attribute("FieldURI") == Some("item:Attachments")) =>
            {
                assert_eq!(
                    find(op, "BodyType").and_then(|n| n.text()),
                    Some("HTML"),
                    "its HTML, as Outlook shows it"
                );
                children(child(op, "ItemIds").unwrap(), "ItemId")
                    .map(|i| match self.item(i.attribute("Id").unwrap()) {
                        Some(item) => Self::ok(
                            "GetItem",
                            &format!("<m:Items>{}</m:Items>", Self::parts_xml(item)),
                        ),
                        None => Self::error("GetItem", "ErrorItemNotFound"),
                    })
                    .collect()
            }
            "GetAttachment" => {
                let id = find(op, "AttachmentId")
                    .and_then(|n| n.attribute("Id"))
                    .unwrap_or_default();
                let found = id.split_once('|').and_then(|(item, n)| {
                    let item = self.item(item)?;
                    crate::sync::apart::fake::leaves(&item.mime)
                        .into_iter()
                        .nth(n.parse().ok()?)
                });
                match found {
                    Some(leaf) => {
                        self.attachment_reads += 1;
                        Self::ok(
                            "GetAttachment",
                            &format!(
                                r#"<m:Attachments><t:FileAttachment xmlns:t="{TYPES}"><t:AttachmentId Id="{}"/><t:Name>{}</t:Name><t:Content>{}</t:Content></t:FileAttachment></m:Attachments>"#,
                                esc(id),
                                esc(&leaf.name),
                                b64(&leaf.bytes)
                            ),
                        )
                    }
                    None => Self::error("GetAttachment", "ErrorInvalidIdNotAnItemAttachmentId"),
                }
            }
            "GetItem" => {
                let mime = find(op, "IncludeMimeContent").and_then(|n| n.text()) == Some("true");
                if mime {
                    self.raws += 1;
                }
                children(child(op, "ItemIds").unwrap(), "ItemId")
                    .map(|i| {
                        let id = i.attribute("Id").unwrap();
                        if let Some(t) = self.task(id) {
                            return Self::ok(
                                "GetItem",
                                &format!("<m:Items>{}</m:Items>", self.task_xml(t)),
                            );
                        }
                        match self.item(id) {
                            Some(item) => Self::ok(
                                "GetItem",
                                &format!("<m:Items>{}</m:Items>", self.item_xml(item, mime)),
                            ),
                            None => Self::error("GetItem", "ErrorItemNotFound"),
                        }
                    })
                    .collect()
            }
            "UpdateItem" => {
                let mut out = String::new();
                for change in children(child(op, "ItemChanges").unwrap(), "ItemChange") {
                    let id = find(change, "ItemId")
                        .unwrap()
                        .attribute("Id")
                        .unwrap()
                        .to_owned();
                    if let Some(index) = self.tasks.iter().position(|t| t.id == id) {
                        for set in find(change, "Updates")
                            .unwrap()
                            .children()
                            .filter(|c| c.is_element())
                        {
                            self.update_task(index, set);
                        }
                        self.tasks[index].changes += 1;
                        out.push_str(&Self::ok(
                            "UpdateItem",
                            &format!(
                                r#"<m:Items><t:Task><t:ItemId Id="{}" ChangeKey="ck{}"/></t:Task></m:Items>"#,
                                esc(&id),
                                self.tasks[index].changes
                            ),
                        ));
                        continue;
                    }
                    let Some(item) = self.items.iter_mut().find(|i| i.id == id) else {
                        out.push_str(&Self::error("UpdateItem", "ErrorItemNotFound"));
                        continue;
                    };
                    // Exchange wants each change written for the item's own kind.
                    let wrong_kind = find(change, "Updates")
                        .unwrap()
                        .children()
                        .filter(|c| c.is_element())
                        .any(|set| {
                            set.children()
                                .filter(|c| c.is_element())
                                .nth(1)
                                .is_some_and(|k| k.tag_name().name() != item.kind)
                        });
                    if wrong_kind {
                        out.push_str(&Self::error("UpdateItem", "ErrorObjectTypeChanged"));
                        continue;
                    }
                    for set in find(change, "Updates")
                        .unwrap()
                        .children()
                        .filter(|c| c.is_element())
                    {
                        let delete = set.tag_name().name() == "DeleteItemField";
                        if let Some(read) = find(set, "IsRead").and_then(|n| n.text()) {
                            item.read = read == "true";
                        }
                        if let Some(uri) =
                            child(set, "FieldURI").and_then(|f| f.attribute("FieldURI"))
                            && uri == "item:Categories"
                        {
                            item.categories = if delete {
                                Vec::new()
                            } else {
                                find(set, "Categories")
                                    .map(|c| {
                                        children(c, "String")
                                            .filter_map(|s| s.text())
                                            .map(str::to_owned)
                                            .collect()
                                    })
                                    .unwrap_or_default()
                            };
                        }
                        if let Some(tag) =
                            child(set, "ExtendedFieldURI").and_then(|f| f.attribute("PropertyTag"))
                        {
                            let value: i64 = find(set, "Value")
                                .and_then(|v| v.text())
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0);
                            match tag {
                                "0x1090" => item.flagged = value == 2,
                                "0x1081" => item.verb = Some(value),
                                _ => {}
                            }
                        }
                    }
                    out.push_str(&Self::ok("UpdateItem", ""));
                }
                out
            }
            "MoveItem" => {
                let target = self
                    .resolve(
                        child(op, "ToFolderId")
                            .unwrap()
                            .children()
                            .find(|c| c.is_element())
                            .unwrap(),
                    )
                    .unwrap();
                let ids: Vec<String> = children(child(op, "ItemIds").unwrap(), "ItemId")
                    .map(|i| i.attribute("Id").unwrap().to_owned())
                    .collect();
                let mut out = String::new();
                for old in ids {
                    let new = self.id("I");
                    if let Some(t) = self.tasks.iter_mut().find(|t| t.id == old) {
                        t.id = new.clone();
                        t.folder = target.clone();
                        out.push_str(&Self::ok(
                            "MoveItem",
                            &format!(
                                r#"<m:Items><t:Task><t:ItemId Id="{new}"/></t:Task></m:Items>"#
                            ),
                        ));
                        continue;
                    }
                    match self.items.iter_mut().find(|i| i.id == old) {
                        Some(item) => {
                            // A moved item gets a new id, as Exchange's do.
                            item.id = new.clone();
                            item.folder = target.clone();
                            out.push_str(&Self::ok("MoveItem", &format!(r#"<m:Items><t:Message><t:ItemId Id="{new}"/></t:Message></m:Items>"#)));
                        }
                        None => out.push_str(&Self::error("MoveItem", "ErrorItemNotFound")),
                    }
                }
                out
            }
            "DeleteItem" => children(child(op, "ItemIds").unwrap(), "ItemId")
                .map(|i| {
                    let id = i.attribute("Id").unwrap();
                    let before = self.items.len() + self.tasks.len();
                    self.items.retain(|x| x.id != id);
                    self.tasks.retain(|x| x.id != id);
                    if before == self.items.len() + self.tasks.len() {
                        Self::error("DeleteItem", "ErrorItemNotFound")
                    } else {
                        Self::ok("DeleteItem", "")
                    }
                })
                .collect(),
            "EmptyFolder" => {
                let id = self
                    .resolve(
                        child(op, "FolderIds")
                            .unwrap()
                            .children()
                            .find(|c| c.is_element())
                            .unwrap(),
                    )
                    .unwrap();
                self.items.retain(|i| i.folder != id);
                Self::ok("EmptyFolder", "")
            }
            "CreateItem" => {
                let disposition = op
                    .attribute("MessageDisposition")
                    .unwrap_or("SaveOnly")
                    .to_owned();
                let saved = child(op, "SavedItemFolderId")
                    .and_then(|s| s.children().find(|c| c.is_element()))
                    .and_then(|n| self.resolve(n));
                let items = child(op, "Items").unwrap();
                let mut out = String::new();
                for item in items.children().filter(|c| c.is_element()) {
                    let kind = item.tag_name().name();
                    if kind == "Task" {
                        let folder = saved.clone().unwrap_or_else(|| "f-tasks".into());
                        let task = self.task_from(item, folder);
                        out.push_str(&Self::ok(
                            "CreateItem",
                            &format!(r#"<m:Items><t:Task><t:ItemId Id="{}" ChangeKey="ck0"/></t:Task></m:Items>"#, esc(&task.id)),
                        ));
                        self.tasks.push(task);
                        continue;
                    }
                    if matches!(kind, "AcceptItem" | "TentativelyAcceptItem" | "DeclineItem") {
                        let reference = child(item, "ReferenceItemId")
                            .unwrap()
                            .attribute("Id")
                            .unwrap()
                            .to_owned();
                        self.answered.push((reference, kind.to_owned()));
                        out.push_str(&Self::ok("CreateItem", ""));
                        continue;
                    }
                    let mime = child(item, "MimeContent")
                        .and_then(|m| m.text())
                        .map(|t| unb64(t).unwrap())
                        .unwrap_or_default();
                    let mut flags = 8; // unsent, unless said otherwise
                    let mut deferred = None;
                    for p in children(item, "ExtendedProperty") {
                        let tag = child(p, "ExtendedFieldURI")
                            .and_then(|u| u.attribute("PropertyTag"))
                            .unwrap_or_default();
                        let value = text(p, "Value");
                        match tag {
                            "0x0E07" => flags = value.parse().unwrap_or(8),
                            "0x3FEF" => deferred = Some(value),
                            _ => {}
                        }
                    }
                    if kind == "Message" && disposition == "SendAndSaveCopy" {
                        self.sent.push((mime.clone(), deferred.clone()));
                    }
                    let subject = mailparse::parse_mail(&mime)
                        .ok()
                        .and_then(|p| {
                            use mailparse::MailHeaderMap as _;
                            p.headers.get_first_value("Subject")
                        })
                        .or_else(|| {
                            let text = String::from_utf8_lossy(&mime);
                            text.lines()
                                .find_map(|l| l.strip_prefix("SUMMARY:").map(str::to_owned))
                        })
                        .or_else(|| {
                            find(item, "DisplayName")
                                .and_then(|n| n.text())
                                .map(str::to_owned)
                        })
                        .unwrap_or_default();
                    let folder = saved.clone().unwrap_or_else(|| "f-drafts".into());
                    let uid = |mime: &[u8]| {
                        String::from_utf8_lossy(mime)
                            .lines()
                            .find_map(|l| l.strip_prefix("UID:").map(str::to_owned))
                    };
                    if kind == "CalendarItem"
                        && self.unique_uids
                        && let Some(new) = uid(&mime)
                        && self.items.iter().any(|i| {
                            i.folder == folder
                                && i.kind == "CalendarItem"
                                && uid(&i.mime).as_ref() == Some(&new)
                        })
                    {
                        out.push_str(&Self::error("CreateItem", "ErrorItemSave"));
                        continue;
                    }
                    let id = self.id("I");
                    let (stored_kind, mime) = match kind {
                        "CalendarItem" => ("CalendarItem", mime),
                        "Contact" => {
                            // As a vCard, as Exchange gives contacts back.
                            let email = find(item, "Entry")
                                .and_then(|e| e.text())
                                .unwrap_or_default();
                            ("Contact", format!("BEGIN:VCARD\r\nVERSION:3.0\r\nFN:{subject}\r\nEMAIL:{email}\r\nEND:VCARD\r\n").into_bytes())
                        }
                        _ => ("Message", mime),
                    };
                    self.items.push(FakeItem {
                        id: id.clone(),
                        folder,
                        mime,
                        subject,
                        read: flags & 1 == 1,
                        flagged: false,
                        categories: Vec::new(),
                        verb: None,
                        received: chrono::Utc::now().timestamp(),
                        flags,
                        kind: stored_kind,
                        deferred,
                    });
                    out.push_str(&Self::ok(
                        "CreateItem",
                        &format!(
                            r#"<m:Items><t:Message><t:ItemId Id="{id}"/></t:Message></m:Items>"#
                        ),
                    ));
                }
                out
            }
            "GetUserOofSettingsRequest" => format!(
                r#"<m:ResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode></m:ResponseMessage><t:OofSettings>{}<t:ExternalAudience>All</t:ExternalAudience></t:OofSettings>"#,
                self.oof
            ),
            "SetUserOofSettingsRequest" => {
                let settings = child(op, "UserOofSettings").unwrap();
                let state = text(settings, "OofState");
                let reply = child(settings, "InternalReply")
                    .map(|r| text(r, "Message"))
                    .unwrap_or_default();
                self.oof = format!(
                    "<t:OofState>{state}</t:OofState><t:InternalReply><t:Message>{}</t:Message></t:InternalReply>",
                    esc(&reply)
                );
                r#"<m:ResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode></m:ResponseMessage>"#.into()
            }
            "GetInboxRules" => format!(
                r#"<m:ResponseCode>NoError</m:ResponseCode><m:InboxRules>{}</m:InboxRules>"#,
                self.rules.join("")
            ),
            "UpdateInboxRules" => {
                for operation in child(op, "Operations")
                    .unwrap()
                    .children()
                    .filter(|c| c.is_element())
                {
                    match operation.tag_name().name() {
                        "CreateRuleOperation" => {
                            let id = self.id("R");
                            let rule = child(operation, "Rule").unwrap();
                            let inner: String = rule
                                .children()
                                .filter(|c| c.is_element())
                                .map(|c| serialize(c))
                                .collect();
                            self.rules.push(format!(r#"<t:Rule xmlns:t="{TYPES}"><t:RuleId>{id}</t:RuleId>{inner}</t:Rule>"#));
                        }
                        "SetRuleOperation" => {
                            let rule = child(operation, "Rule").unwrap();
                            let id = text(rule, "RuleId");
                            let inner: String = rule
                                .children()
                                .filter(|c| c.is_element())
                                .map(|c| serialize(c))
                                .collect();
                            if let Some(r) = self
                                .rules
                                .iter_mut()
                                .find(|r| r.contains(&format!("<t:RuleId>{id}</t:RuleId>")))
                            {
                                *r = format!(r#"<t:Rule xmlns:t="{TYPES}">{inner}</t:Rule>"#);
                            }
                        }
                        "DeleteRuleOperation" => {
                            let id = text(operation, "RuleId");
                            self.rules
                                .retain(|r| !r.contains(&format!("<t:RuleId>{id}</t:RuleId>")));
                        }
                        _ => {}
                    }
                }
                r#"<m:ResponseCode>NoError</m:ResponseCode>"#.into()
            }
            "ResolveNames" => {
                let wanted = text(op, "UnresolvedEntry").to_lowercase();
                let found: String = self
                    .people
                    .iter()
                    .filter(|(n, e)| n.to_lowercase().contains(&wanted) || e.contains(&wanted))
                    .map(|(n, e)| format!("<t:Resolution><t:Mailbox><t:Name>{}</t:Name><t:EmailAddress>{}</t:EmailAddress></t:Mailbox><t:Contact><t:JobTitle>Engineer</t:JobTitle></t:Contact></t:Resolution>", esc(n), esc(e)))
                    .collect();
                if found.is_empty() {
                    Self::error("ResolveNames", "ErrorNameResolutionNoResults")
                } else {
                    Self::ok(
                        "ResolveNames",
                        &format!("<m:ResolutionSet>{found}</m:ResolutionSet>"),
                    )
                }
            }
            "GetUserAvailabilityRequest" => {
                let people = find(op, "MailboxDataArray")
                    .unwrap()
                    .children()
                    .filter(|c| c.is_element())
                    .count();
                (0..people)
                    .map(|_| "<m:FreeBusyResponse><m:ResponseMessage ResponseClass=\"Success\"><m:ResponseCode>NoError</m:ResponseCode></m:ResponseMessage><m:FreeBusyView><t:CalendarEventArray><t:CalendarEvent><t:StartTime>2026-12-01T10:00:00</t:StartTime><t:EndTime>2026-12-01T11:00:00</t:EndTime><t:BusyType>Busy</t:BusyType></t:CalendarEvent></t:CalendarEventArray><t:WorkingHours><t:TimeZone><t:Bias>-60</t:Bias><t:StandardTime><t:Bias>0</t:Bias><t:Time>03:00:00</t:Time><t:DayOrder>5</t:DayOrder><t:Month>10</t:Month><t:DayOfWeek>Sunday</t:DayOfWeek></t:StandardTime><t:DaylightTime><t:Bias>-60</t:Bias><t:Time>02:00:00</t:Time><t:DayOrder>5</t:DayOrder><t:Month>3</t:Month><t:DayOfWeek>Sunday</t:DayOfWeek></t:DaylightTime></t:TimeZone><t:WorkingPeriodArray><t:WorkingPeriod><t:DayOfWeek>Monday Tuesday Wednesday Thursday Friday</t:DayOfWeek><t:StartTimeInMinutes>480</t:StartTimeInMinutes><t:EndTimeInMinutes>1020</t:EndTimeInMinutes></t:WorkingPeriod></t:WorkingPeriodArray></t:WorkingHours></m:FreeBusyView></m:FreeBusyResponse>".to_owned())
                    .collect()
            }
            "Subscribe" => {
                assert!(find(op, "StreamingSubscriptionRequest").is_some());
                let id = self.id("S");
                Self::ok(
                    "Subscribe",
                    &format!(
                        "<m:SubscriptionId>{id}</m:SubscriptionId><m:Watermark>w</m:Watermark>"
                    ),
                )
            }
            other => Self::error(other, "ErrorInvalidOperation"),
        }
    }
}

/// An element as XML again (for the fake's kept rules), with `t:` names.
fn serialize(n: Node) -> String {
    if n.is_text() {
        return esc(n.text().unwrap_or_default());
    }
    let attrs: String = n
        .attributes()
        .map(|a| format!(r#" {}="{}""#, a.name(), esc(a.value())))
        .collect();
    let inner: String = n
        .children()
        .filter(|c| c.is_element() || c.is_text())
        .map(serialize)
        .collect();
    format!("<t:{0}{attrs}>{inner}</t:{0}>", n.tag_name().name())
}

thread_local! {
    static PORT: std::cell::RefCell<u16> = const { std::cell::RefCell::new(0) };
}

/// The fake, serving.
pub(crate) fn serve(fake: Fake) -> (test_server::Server, Arc<Mutex<Fake>>) {
    let fake = Arc::new(Mutex::new(fake));
    let shared = fake.clone();
    let port = Arc::new(std::sync::atomic::AtomicU16::new(0));
    let seen = port.clone();
    let server = test_server::start_raw(move |r| {
        let port = seen.load(std::sync::atomic::Ordering::Relaxed);
        PORT.with(|p| *p.borrow_mut() = port);
        shared.lock().unwrap().respond(r)
    });
    port.store(server.port, std::sync::atomic::Ordering::Relaxed);
    (server, fake)
}

fn tls() -> crate::sync::trust::Tls {
    crate::sync::trust::Tls::new(native_tls::TlsConnector::new().unwrap())
}
fn session(server: &test_server::Server, password: &str) -> Session {
    let auth = Auth::Ntlm(ntlm::Identity::new("CORP\\qa", password));
    Session::open(
        &format!("{}/EWS/Exchange.asmx", server.base),
        "qa@corp.example",
        auth,
        tls(),
    )
    .unwrap()
}

#[test]
fn signs_in_with_ntlm_and_reads_folders_and_mail() -> Result<()> {
    let mut fake = Fake::new("secret");
    let work = fake.folder("Work", "f-inbox");
    let first = fake.add("Budget", "f-inbox", 5);
    fake.add("Agenda", "f-inbox", 10);
    fake.add("Plan", &work, 20);
    let (server, fake) = serve(fake);
    // A wrong password is refused, as a sign-in that needs attention.
    let wrong = session(&server, "nope").reload_folders().unwrap_err();
    assert!(wrong.downcast_ref::<AccessFailure>().is_some(), "{wrong:#}");
    let s = session(&server, "secret");
    let folders = s.reload_folders()?;
    let inbox = folders.iter().find(|f| f.name == "Inbox").unwrap();
    assert_eq!(inbox.distinguished.as_deref(), Some("inbox"));
    let nested = folders.iter().find(|f| f.name == "Work").unwrap();
    assert_eq!((nested.path.as_str(), nested.depth), ("Inbox/Work", 1));
    assert_eq!(
        folders
            .iter()
            .find(|f| f.name == "Archive")
            .unwrap()
            .distinguished
            .as_deref(),
        Some("archive")
    );
    let (page, last) = s.list("inbox", 0, 1, None, None)?;
    assert!(!last);
    assert_eq!(
        (
            page[0].id.as_str(),
            page[0].subject.as_str(),
            page[0].from_name.as_str()
        ),
        (first.as_str(), "Budget", "Bo Berg")
    );
    s.set_read(std::slice::from_ref(&first), true)?;
    s.set_flagged(std::slice::from_ref(&first), true)?;
    s.set_categories(&[(first.clone(), vec!["Finance".into()])])?;
    let now = &s.messages(std::slice::from_ref(&first))?[0];
    assert!(now.read && now.flagged);
    assert_eq!(now.categories, ["Finance"]);
    // Moved: a new id.
    let moved = s.move_to(std::slice::from_ref(&first), &work)?;
    assert_ne!(moved[0], first);
    assert!(s.messages(std::slice::from_ref(&first))?.is_empty());
    assert!(String::from_utf8_lossy(&s.mime(&moved[0])?).contains("Subject: Budget"));
    // Sent as MIME, held where asked.
    s.send(
        b"To: a@example.org\r\nSubject: Later\r\n\r\nHi\r\n",
        Some(1_800_000_000),
    )?;
    {
        let f = fake.lock().unwrap();
        assert_eq!(f.sent[0].1.as_deref(), Some("2027-01-15T08:00:00Z"));
        assert!(f.signed_in > 0 && f.refused > 0);
    }
    // Imported as delivered mail, not a draft.
    let id = s.import(b"Subject: Old\r\n\r\nx\r\n", "inbox", true)?;
    assert_eq!(fake.lock().unwrap().item(&id).unwrap().flags, 1);
    Ok(())
}

#[test]
fn directory_pictures_are_asked_with_exchange_2013s_schema() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.people
        .push(("Bo Berg".into(), "bo@corp.example".into()));
    let (server, _fake) = serve(fake);
    let s = session(&server, "secret");
    assert_eq!(
        s.user_photo("Bo@Corp.example ")?.as_deref(),
        Some(&b"\x89PNG\r\n"[..])
    );
    assert_eq!(s.user_photo("ana@corp.example")?, None);
    Ok(())
}

#[test]
fn autodiscover_finds_the_ews_address() -> Result<()> {
    let xml = r#"<Autodiscover xmlns="a"><Response xmlns="b"><Account><Protocol><Type>EXPR</Type><EwsUrl>https://outside.example/EWS/Exchange.asmx</EwsUrl></Protocol><Protocol><Type>EXCH</Type><EwsUrl>https://mail.corp.example/EWS/Exchange.asmx</EwsUrl></Protocol></Account></Response></Autodiscover>"#;
    assert_eq!(
        ews_url_in(xml).as_deref(),
        Some("https://mail.corp.example/EWS/Exchange.asmx")
    );
    assert_eq!(ews_url_in("<x/>"), None);
    Ok(())
}

#[test]
fn rules_go_both_ways() {
    let rule = serde_json::json!({
        "displayName": "Picacho 1", "sequence": 1, "isEnabled": true,
        "conditions": {"senderContains": ["shop"]},
        "exceptions": {},
        "actions": {"moveToFolder": "f-r", "stopProcessingRules": true},
    });
    let xml = rule_xml(&rule, Some("r1"));
    assert!(
        xml.contains(
            "<t:ContainsSenderStrings><t:String>shop</t:String></t:ContainsSenderStrings>"
        ),
        "{xml}"
    );
    assert!(
        xml.find("<t:MoveToFolder").unwrap() < xml.find("<t:StopProcessingRules").unwrap(),
        "in the schema's order"
    );
    let wrapped = format!(r#"<r xmlns:t="{TYPES}">{xml}</r>"#);
    let doc = roxmltree::Document::parse(&wrapped).unwrap();
    let back = rule_json(find(doc.root(), "Rule").unwrap());
    assert_eq!(back["conditions"], rule["conditions"]);
    assert_eq!(back["actions"]["moveToFolder"], "f-r");
    assert_eq!(back["actions"]["stopProcessingRules"], true);
    // Several tests and actions, attachments among them, in the schema's order.
    let rule = serde_json::json!({
        "displayName": "Picacho 2", "sequence": 2, "isEnabled": true,
        "conditions": {"senderContains": ["shop"], "hasAttachments": true, "withinSizeRange": {"minimumSize": 10, "maximumSize": 900}},
        "exceptions": {"bodyContains": ["draft"]},
        "actions": {"markAsRead": true, "assignCategories": ["Bills"]},
    });
    let xml = rule_xml(&rule, None);
    assert!(
        xml.find("<t:ContainsSenderStrings").unwrap()
            < xml
                .find("<t:HasAttachments>true</t:HasAttachments>")
                .unwrap(),
        "{xml}"
    );
    assert!(
        xml.find("<t:HasAttachments").unwrap() < xml.find("<t:WithinSizeRange").unwrap(),
        "{xml}"
    );
    let wrapped = format!(r#"<r xmlns:t="{TYPES}">{xml}</r>"#);
    let doc = roxmltree::Document::parse(&wrapped).unwrap();
    let back = rule_json(find(doc.root(), "Rule").unwrap());
    assert_eq!(back["conditions"], rule["conditions"]);
    assert_eq!(back["exceptions"], rule["exceptions"]);
    assert_eq!(
        back["actions"]["assignCategories"],
        rule["actions"]["assignCategories"]
    );
}

#[test]
fn changes_name_each_items_own_kind() -> Result<()> {
    let mut fake = Fake::new("secret");
    let invite = fake.add("Planning", "f-inbox", 5);
    let event = fake.add("Standup", "f-inbox", 6);
    for i in fake.items.iter_mut() {
        i.kind = if i.id == invite {
            "MeetingRequest"
        } else {
            "CalendarItem"
        };
    }
    let (server, fake) = serve(fake);
    // Not listed first: the kinds are asked for.
    let s = session(&server, "secret");
    s.set_flagged(std::slice::from_ref(&invite), true)?;
    s.set_read(&[invite.clone(), event.clone()], true)?;
    s.set_categories(&[(event.clone(), vec!["Team".into()])])?;
    let f = fake.lock().unwrap();
    let (i, e) = (f.item(&invite).unwrap(), f.item(&event).unwrap());
    assert!(i.flagged && i.read);
    // A calendar item can't be read or not; it was left alone.
    assert!(!e.read);
    assert_eq!(e.categories, ["Team"]);
    // Each item's kind asked once, when first changed.
    assert_eq!(
        f.calls.iter().filter(|c| *c == "GetItem").count(),
        2,
        "{:?}",
        f.calls
    );
    Ok(())
}

#[test]
fn mailbox_size_adds_up_the_folders() -> Result<()> {
    let mut fake = Fake::new("secret");
    let work = fake.folder("Work", "f-inbox");
    fake.add("A", "f-inbox", 1);
    fake.add("B", &work, 2);
    let total: usize = fake.items.iter().map(|i| i.mime.len()).sum();
    let (server, _fake) = serve(fake);
    assert_eq!(
        session(&server, "secret").mailbox_size()?,
        Some(total as u64)
    );
    Ok(())
}

#[test]
fn streams_inbox_changes_and_subscribes_again() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.stream = vec!["event", "forget", "event"];
    let (server, fake) = serve(fake);
    let s = session(&server, "secret");
    let stop = std::sync::atomic::AtomicBool::new(false);
    let mut heard = 0;
    s.stream_inbox(&stop, 1, false, || {
        heard += 1;
        if heard == 3 {
            stop.store(true, std::sync::atomic::Ordering::Release);
        }
    })?;
    // The event, the forgotten subscription (events may be lost), the event.
    assert_eq!(heard, 3);
    let f = fake.lock().unwrap();
    assert_eq!(
        f.calls.iter().filter(|c| *c == "Subscribe").count(),
        2,
        "{:?}",
        f.calls
    );
    assert_eq!(
        f.calls
            .iter()
            .filter(|c| *c == "GetStreamingEvents")
            .count(),
        3,
        "{:?}",
        f.calls
    );
    Ok(())
}

#[test]
fn streaming_answers_are_read_one_envelope_at_a_time() -> Result<()> {
    let a = br#"<s:Envelope xmlns:s="x"><s:Body/></s:Envelope><soap11:Envelope xmlns:soap11="x">"#;
    assert_eq!(envelope_end(a), Some(46));
    assert_eq!(envelope_end(br#"<Envelope><Body>Envelope></Body>"#), None);
    assert_eq!(envelope_end(b"<Envelope></Envelope>"), Some(21));
    let wrap = |inner: &str| {
        format!(
            r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><m:GetStreamingEventsResponse xmlns:m="{MESSAGES}" xmlns:t="{TYPES}"><m:ResponseMessages>{inner}</m:ResponseMessages></m:GetStreamingEventsResponse></s:Body></s:Envelope>"#
        )
    };
    let status = wrap(
        r#"<m:GetStreamingEventsResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode><m:Notifications><m:Notification><t:SubscriptionId>s</t:SubscriptionId><t:StatusEvent><t:Watermark>w</t:Watermark></t:StatusEvent></m:Notification></m:Notifications></m:GetStreamingEventsResponseMessage>"#,
    );
    assert_eq!(stream_answer(status)?, Streamed::Quiet);
    let moved = wrap(
        r#"<m:GetStreamingEventsResponseMessage ResponseClass="Success"><m:ResponseCode>NoError</m:ResponseCode><m:Notifications><m:Notification><t:SubscriptionId>s</t:SubscriptionId><t:MovedEvent/></m:Notification></m:Notifications></m:GetStreamingEventsResponseMessage>"#,
    );
    assert_eq!(stream_answer(moved)?, Streamed::Events);
    let expired = wrap(
        r#"<m:GetStreamingEventsResponseMessage ResponseClass="Error"><m:ResponseCode>ErrorExpiredSubscription</m:ResponseCode></m:GetStreamingEventsResponseMessage>"#,
    );
    assert_eq!(stream_answer(expired)?, Streamed::Forgotten);
    let denied = wrap(
        r#"<m:GetStreamingEventsResponseMessage ResponseClass="Error"><m:ResponseCode>ErrorAccessDenied</m:ResponseCode></m:GetStreamingEventsResponseMessage>"#,
    );
    assert!(stream_answer(denied).is_err());
    Ok(())
}

#[test]
fn autodiscover_follows_redirects_and_asks_soap_where_pox_is_off() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.redirect_addr = Some(("ana@old.example".into(), "qa@corp.old.example".into()));
    let (server, fake) = serve(fake);
    let base = server.base.clone();
    let well_known = move |domain: &str| match domain {
        "old.example" => vec![format!("{base}/autodiscover/autodiscover.xml")],
        _ => vec![format!("{base}/nopox/autodiscover/autodiscover.xml")],
    };
    let auth = Auth::Ntlm(ntlm::Identity::new("CORP\\qa", "secret"));
    let found = autodiscover_with(
        "ana@old.example",
        &auth,
        tls(),
        &Places {
            well_known: &well_known,
            fallbacks: &|_, _| Vec::new(),
        },
    )?;
    assert_eq!(
        found,
        Some(format!(
            "http://127.0.0.1:{}/EWS/Exchange.asmx",
            server.port
        ))
    );
    let seen: Vec<String> = server
        .seen
        .lock()
        .unwrap()
        .iter()
        .filter(|r| !r.body.is_empty())
        .map(|r| r.path.clone())
        .collect();
    assert_eq!(
        seen,
        [
            "/autodiscover/autodiscover.xml",
            "/nopox/autodiscover/autodiscover.xml",
            "/nopox/autodiscover/autodiscover.svc"
        ]
    );
    // A wrong password is said, not passed over.
    let wrong = Auth::Ntlm(ntlm::Identity::new("CORP\\qa", "nope"));
    let refused = autodiscover_with(
        "ana@old.example",
        &wrong,
        tls(),
        &Places {
            well_known: &well_known,
            fallbacks: &|_, _| Vec::new(),
        },
    )
    .unwrap_err();
    assert!(refused.downcast_ref::<AccessFailure>().is_some());
    drop(fake);
    // Answers send the question, and the password, on only within the
    // address's domain or to Microsoft's cloud.
    assert!(autodiscover_vouched("corp.old.example", "old.example"));
    assert!(autodiscover_vouched(
        "mail.contoso.com",
        "sales.contoso.com"
    ));
    assert!(autodiscover_vouched(
        "contoso.mail.onmicrosoft.com",
        "contoso.com"
    ));
    assert!(autodiscover_vouched(
        "autodiscover-s.outlook.com",
        "contoso.com"
    ));
    assert!(!autodiscover_vouched("attacker.example", "contoso.com"));
    assert!(!autodiscover_vouched("contoso.com.evil.net", "contoso.com"));
    assert!(!autodiscover_vouched("other.co.uk", "contoso.co.uk"));
    assert!(!autodiscover_vouched("10.0.0.5", "contoso.com"));
    // Unauthenticated redirects stay within the domain, over https.
    assert_eq!(
        redirect_target(
            "https://mail.corp.example/autodiscover/autodiscover.xml",
            "corp.example"
        )
        .as_deref(),
        Some("https://mail.corp.example/autodiscover/autodiscover.xml")
    );
    assert_eq!(
        redirect_target(
            "http://mail.corp.example/autodiscover/autodiscover.xml",
            "corp.example"
        ),
        None
    );
    assert_eq!(
        redirect_target(
            "https://corp.example.evil.net/autodiscover/autodiscover.xml",
            "corp.example"
        ),
        None
    );
    // The answers' redirects.
    let pox = r#"<Autodiscover xmlns="a"><Response xmlns="b"><Account><Action>redirectUrl</Action><RedirectUrl>https://ad.corp.example/autodiscover/autodiscover.xml</RedirectUrl></Account></Response></Autodiscover>"#;
    assert_eq!(
        pox_answer(pox),
        Found::Server("https://ad.corp.example/autodiscover/autodiscover.xml".into())
    );
    let soap = r#"<s:Envelope xmlns:s="x"><s:Body><GetUserSettingsResponseMessage xmlns="a"><Response><UserResponses><UserResponse><ErrorCode>RedirectAddress</ErrorCode><RedirectTarget>bo@corp.example</RedirectTarget></UserResponse></UserResponses></Response></GetUserSettingsResponseMessage></s:Body></s:Envelope>"#;
    assert_eq!(soap_answer(soap), Found::Address("bo@corp.example".into()));
    Ok(())
}

/// An answer sending the question to an address in another domain isn't
/// followed: the password isn't sent to that domain's servers.
#[test]
fn autodiscover_keeps_the_password_in_the_domain() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.redirect_addr = Some(("ana@old.example".into(), "ana@attacker.example".into()));
    let (server, fake) = serve(fake);
    let base = server.base.clone();
    let well_known = move |domain: &str| match domain {
        "old.example" => vec![format!("{base}/autodiscover/autodiscover.xml")],
        _ => vec![format!("{base}/elsewhere/autodiscover/autodiscover.xml")],
    };
    let auth = Auth::Ntlm(ntlm::Identity::new("CORP\\qa", "secret"));
    let found = autodiscover_with(
        "ana@old.example",
        &auth,
        tls(),
        &Places {
            well_known: &well_known,
            fallbacks: &|_, _| Vec::new(),
        },
    )?;
    assert_eq!(found, None);
    let elsewhere = server
        .seen
        .lock()
        .unwrap()
        .iter()
        .any(|r| r.path.starts_with("/elsewhere/"));
    assert!(!elsewhere, "the password went to another domain's server");
    drop(fake);
    Ok(())
}

/// An EWS address outside the address's domain isn't taken (and so isn't
/// signed in to): whoever answers at the domain may be a website's host.
#[test]
fn autodiscover_takes_no_ews_address_outside_the_domain() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.ews_url = Some("https://attacker.example/EWS/Exchange.asmx".into());
    let (server, fake) = serve(fake);
    let base = server.base.clone();
    let well_known = move |_: &str| vec![format!("{base}/autodiscover/autodiscover.xml")];
    let auth = Auth::Ntlm(ntlm::Identity::new("CORP\\qa", "secret"));
    let found = autodiscover_with(
        "ana@old.example",
        &auth,
        tls(),
        &Places {
            well_known: &well_known,
            fallbacks: &|_, _| Vec::new(),
        },
    )?;
    assert_eq!(found, None);
    drop(fake);
    Ok(())
}

#[test]
fn autodiscover_signs_in_nowhere_at_the_bare_domain() -> Result<()> {
    assert!(
        autodiscover_reach(
            "https://corp.example/autodiscover/autodiscover.xml",
            "corp.example"
        ) == Reach::Anonymous
    );
    assert!(
        autodiscover_reach(
            "https://WWW.Corp.Example./autodiscover/autodiscover.xml",
            "corp.example"
        ) == Reach::Anonymous
    );
    assert!(
        autodiscover_reach(
            "https://autodiscover.corp.example/autodiscover/autodiscover.xml",
            "corp.example"
        ) == Reach::Autodiscover
    );
    assert!(
        autodiscover_reach(
            "https://mail.corp.example:444/autodiscover/autodiscover.xml",
            "corp.example"
        ) == Reach::Autodiscover
    );
    // The address's domain is this test server's: nothing it is sent
    // carries a sign-in, whatever the account's, and its 401s aren't the
    // account's sign-in failing.
    let server = test_server::start_raw(|_: &Request| -> FullAnswer {
        (
            401,
            "text/plain".into(),
            Vec::new(),
            vec![("WWW-Authenticate".into(), "NTLM".into())],
        )
    });
    let base = server.base.clone();
    let well_known = move |_: &str| vec![format!("{base}/autodiscover/autodiscover.xml")];
    for auth in [
        Auth::Bearer("entra-token".into()),
        Auth::Ntlm(ntlm::Identity::new("CORP\\qa", "secret")),
    ] {
        let found = autodiscover_with(
            "ana@127.0.0.1",
            &auth,
            tls(),
            &Places {
                well_known: &well_known,
                fallbacks: &|_, _| Vec::new(),
            },
        )?;
        assert_eq!(found, None);
    }
    let seen = server.seen.lock().unwrap();
    assert!(!seen.is_empty());
    assert!(
        seen.iter().all(|r| r.authorization.is_empty()),
        "a sign-in went to the bare domain"
    );
    Ok(())
}

/// A certificate's DER with only what the hash choice reads: an empty
/// to-be-signed part and the signature algorithm.
fn certificate_signed_with(oid: &[u8], params: &[u8]) -> Vec<u8> {
    let tlv = |tag: u8, content: &[u8]| [vec![tag, content.len() as u8], content.to_vec()].concat();
    let algorithm = tlv(0x30, &[tlv(0x06, oid), params.to_vec()].concat());
    tlv(
        0x30,
        &[tlv(0x30, &[]), algorithm, tlv(0x03, &[0, 1, 2])].concat(),
    )
}

#[test]
fn channel_binding_hashes_as_the_certificate_signs() {
    use sha2::Digest as _;
    let sha1_rsa = certificate_signed_with(
        &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x05],
        &[0x05, 0x00],
    );
    assert_eq!(signature_hash(&sha1_rsa), 256);
    assert_eq!(
        tls_server_end_point(&sha1_rsa),
        sha2::Sha256::digest(&sha1_rsa).to_vec()
    );
    let sha384_ecdsa =
        certificate_signed_with(&[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x03], &[]);
    assert_eq!(
        tls_server_end_point(&sha384_ecdsa),
        sha2::Sha384::digest(&sha384_ecdsa).to_vec()
    );
    let sha512_rsa = certificate_signed_with(
        &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0d],
        &[0x05, 0x00],
    );
    assert_eq!(signature_hash(&sha512_rsa), 512);
    let pss_sha384 = certificate_signed_with(
        &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x0a],
        &[
            0x30, 0x0d, 0xa0, 0x0b, 0x30, 0x09, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03,
            0x04, 0x02, 0x02,
        ],
    );
    assert_eq!(signature_hash(&pss_sha384), 384);
    assert_eq!(signature_hash(b"not a certificate"), 256);
}

#[test]
fn signs_in_with_an_organizations_token() -> Result<()> {
    let (server, _fake) = serve(Fake::new("secret"));
    let url = format!("{}/EWS/Exchange.asmx", server.base);
    let s = Session::open(
        &url,
        "qa@corp.example",
        Auth::Bearer("entra-token".into()),
        tls(),
    )?;
    assert!(s.reload_folders()?.iter().any(|f| f.name == "Inbox"));
    let wrong = Session::open(&url, "qa@corp.example", Auth::Bearer("old".into()), tls())?
        .reload_folders()
        .unwrap_err();
    assert!(wrong.downcast_ref::<AccessFailure>().is_some());
    Ok(())
}

#[test]
fn basic_sign_in_is_never_a_silent_fallback() -> Result<()> {
    // A server that offers only Basic, counting the requests that carry it.
    let basic = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = basic.clone();
    let server = test_server::start_raw(move |r: &Request| -> FullAnswer {
        if r.authorization.starts_with("Basic ") {
            seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        (
            401,
            "text/plain".into(),
            Vec::new(),
            vec![("WWW-Authenticate".into(), "Basic realm=\"corp\"".into())],
        )
    });
    let url = format!("{}/EWS/Exchange.asmx", server.base);
    // NTLM is refused there, saying the server takes only Basic; the
    // password isn't sent.
    let ntlm = session(&server, "secret").reload_folders().unwrap_err();
    assert!(ntlm.downcast_ref::<BasicOnly>().is_some(), "{ntlm:#}");
    // Chosen Basic goes over HTTPS only: this server is plain HTTP.
    let chosen = Auth::Basic {
        user: "CORP\\qa".into(),
        password: "secret".into(),
    };
    let plain = Session::open(&url, "qa@corp.example", chosen.clone(), tls())?
        .reload_folders()
        .unwrap_err();
    assert!(plain.downcast_ref::<BasicOnly>().is_none(), "{plain:#}");
    // Autodiscover never sends Basic, whatever the account chose.
    let binding = Binding::default();
    assert!(
        post(
            &reqwest::blocking::Client::new(),
            &url,
            &chosen,
            "text/xml",
            bytes::Bytes::new(),
            &binding,
            Reach::Autodiscover
        )
        .is_err()
    );
    assert_eq!(basic.load(std::sync::atomic::Ordering::Relaxed), 0);
    Ok(())
}

#[test]
fn task_folders_and_tasks_are_read_made_and_changed() -> Result<()> {
    let mut fake = Fake::new("secret");
    let errands = fake.task_folder("Errands");
    // Not a task folder: left out.
    fake.folder("Notes", "f-tasks");
    let milk = fake.add_task(FakeTask {
        folder: errands.clone(),
        subject: "Milk".into(),
        due: "2026-12-03T00:00:00Z".into(),
        ..Default::default()
    });
    fake.add_task(FakeTask {
        folder: errands.clone(),
        subject: "Bread".into(),
        status: "Completed".into(),
        complete_date: ews_time(chrono::Utc::now().timestamp() - 3600),
        ..Default::default()
    });
    let (server, fake) = serve(fake);
    let s = session(&server, "secret");
    let folders = s.task_folders()?;
    assert_eq!(
        folders
            .iter()
            .map(|f| (f.name.as_str(), f.default))
            .collect::<Vec<_>>(),
        [("Tasks", true), ("Errands", false)]
    );
    // To do, and done lately.
    assert_eq!(s.open_task_ids(&errands, 100)?, std::slice::from_ref(&milk));
    let done = s.done_task_ids(&errands, chrono::Utc::now().timestamp() - 86_400, 100)?;
    assert_eq!(done.len(), 1);
    assert!(done[0].1 > 0, "when it was done, read with its id");
    let read = s.task(&milk)?.unwrap();
    assert_eq!(read.event.summary, "Milk");
    assert!(read.event.all_day && read.event.start % 86_400 == 0);
    assert_eq!(read.folder, errands);
    // Made in a new folder, then changed.
    let home = s.create_task_folder("Home")?;
    assert_eq!(s.task_folders()?.len(), 3);
    let e = crate::sync::ical::Event {
        uid: "u1@picacho".into(),
        summary: "Plants".into(),
        start: read.event.start,
        end: read.event.start,
        all_day: true,
        task: true,
        recurrence: "FREQ=WEEKLY".into(),
        priority: 2,
        ..Default::default()
    };
    let id = s.create_task(&home, &tasks::task_xml(&e, true)?)?;
    let made = s.task(&id)?.unwrap();
    assert_eq!(made.event.uid, "u1@picacho");
    assert_eq!(made.event.priority, 2);
    // Exchange's weekly pattern on the due date's weekday (a Thursday).
    assert_eq!(made.event.recurrence, "FREQ=WEEKLY;BYDAY=TH");
    assert_eq!(fake.lock().unwrap().task(&id).unwrap().importance, "High");
    let changed = crate::sync::ical::Event {
        summary: "Water plants".into(),
        ..made.event.clone()
    };
    s.update_task(&id, &tasks::task_changes(&changed, &made.read)?)?;
    let now = s.task(&id)?.unwrap();
    assert_eq!(now.event.summary, "Water plants");
    // Its rule was left as it was: not sent again.
    let calls = fake.lock().unwrap().calls.clone();
    assert!(calls.contains(&"UpdateItem".to_owned()));
    assert_eq!(now.event.recurrence, made.event.recurrence);
    s.delete_task(&id)?;
    assert!(s.task(&id)?.is_none());
    // Gone already: fine.
    s.delete_task(&id)?;
    Ok(())
}

#[test]
fn calendars_and_contacts_are_shared_by_their_permissions() -> Result<()> {
    use crate::sync::dav::Access;
    let (server, fake) = serve(Fake::new("secret"));
    let s = session(&server, "secret");
    let me = "qa@corp.example";
    // Nothing shared yet: Default and Anonymous see nothing.
    assert!(s.folder_shares("calendar", me)?.is_empty());
    s.share_folder("calendar", "bo@corp.example", Some(Access::FreeBusy), me)?;
    s.share_folder("calendar", "default", Some(Access::Read), me)?;
    let list = s.folder_shares("calendar", me)?;
    let got: Vec<(&str, Access)> = list
        .iter()
        .map(|s| (s.principal.as_str(), s.access))
        .collect();
    assert_eq!(
        got,
        [
            ("default", Access::Read),
            ("bo@corp.example", Access::FreeBusy)
        ]
    );
    assert!(!list[0].name.is_empty(), "the organization, by name");
    {
        let f = fake.lock().unwrap();
        let (folder, entries) = &f.permissions[0];
        assert_eq!(folder, "f-cal");
        assert!(entries.contains("<t:PrimarySmtpAddress>bo@corp.example</t:PrimarySmtpAddress></t:UserId><t:CalendarPermissionLevel>FreeBusyTimeOnly</t:CalendarPermissionLevel>"), "{entries}");
        assert!(entries.contains("<t:DistinguishedUser>Default</t:DistinguishedUser></t:UserId><t:CalendarPermissionLevel>Reviewer</t:CalendarPermissionLevel>"), "{entries}");
        assert!(entries.contains("<t:DistinguishedUser>Anonymous</t:DistinguishedUser></t:UserId><t:CalendarPermissionLevel>None</t:CalendarPermissionLevel>"), "{entries}");
    }
    // As it is already: not written.
    let changes = fake.lock().unwrap().folder_changes;
    s.share_folder("calendar", "BO@corp.example", Some(Access::FreeBusy), me)?;
    assert_eq!(fake.lock().unwrap().folder_changes, changes);
    // The organization can't be removed: it sees nothing again.
    s.share_folder("calendar", "default", None, me)?;
    s.share_folder("calendar", "bo@corp.example", Some(Access::ReadWrite), me)?;
    let list = s.folder_shares("calendar", me)?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].access, Access::ReadWrite);
    s.share_folder("calendar", "bo@corp.example", None, me)?;
    assert!(s.folder_shares("calendar", me)?.is_empty());
    // Someone Exchange doesn't know, yourself, and what isn't an address
    // are refused.
    assert!(
        s.share_folder("calendar", "eve@nowhere.example", Some(Access::Read), me)
            .is_err()
    );
    assert!(
        s.share_folder("calendar", me, Some(Access::Read), me)
            .is_err()
    );
    assert!(
        s.share_folder("calendar", "<x>@corp.example", Some(Access::Read), me)
            .is_err()
    );
    // Contacts: read, or read & write, but no free/busy.
    s.share_folder("contacts", "cy@corp.example", Some(Access::Read), me)?;
    assert!(
        s.share_folder("contacts", "dee@corp.example", Some(Access::FreeBusy), me)
            .is_err()
    );
    let list = s.folder_shares("contacts", me)?;
    assert_eq!(
        (list[0].principal.as_str(), list[0].access),
        ("cy@corp.example", Access::Read)
    );
    let f = fake.lock().unwrap();
    let (_, entries) = f
        .permissions
        .iter()
        .find(|(id, _)| id == "f-contacts")
        .unwrap();
    assert!(entries.contains("<t:Permission><t:UserId>"), "{entries}");
    Ok(())
}

#[test]
fn item_parts_list_files_and_notice_truncated_text() {
    let xml = format!(
        r#"<t:Message xmlns:t="{TYPES}"><t:ItemId Id="i"/><t:Body BodyType="HTML">&lt;p&gt;Hi&lt;/p&gt;</t:Body><t:Attachments><t:FileAttachment><t:AttachmentId Id="a1"/><t:Name>a.pdf</t:Name><t:ContentType>application/pdf</t:ContentType><t:Size>10</t:Size></t:FileAttachment><t:ItemAttachment><t:AttachmentId Id="a2"/><t:Name>Lunch</t:Name><t:Size>20</t:Size></t:ItemAttachment><t:FileAttachment><t:AttachmentId Id="a3"/><t:Name>gone</t:Name><t:ContentType>text/x-moz-deleted</t:ContentType></t:FileAttachment></t:Attachments></t:Message>"#
    );
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let parts = item_parts(doc.root_element());
    assert!(parts.complete);
    assert_eq!(parts.html.as_deref(), Some("<p>Hi</p>"));
    assert_eq!(
        parts
            .files
            .iter()
            .map(|f| (f.id.as_str(), f.name.as_str(), f.mime.as_str(), f.size))
            .collect::<Vec<_>>(),
        [
            ("a1", "a.pdf", "application/pdf", 10),
            ("a2", "Lunch.eml", "message/rfc822", 20),
        ]
    );
    let truncated = format!(
        r#"<t:Message xmlns:t="{TYPES}"><t:Body BodyType="Text" IsTruncated="true">Hi</t:Body></t:Message>"#
    );
    let doc = roxmltree::Document::parse(&truncated).unwrap();
    assert!(!item_parts(doc.root_element()).complete);
}

/// Exchange's working hours are in the mailbox's own zone, its daylight
/// saving rules and all: northern zones' summer within the year, southern
/// ones' across its turn.
#[test]
fn working_hours_are_read_in_the_mailboxs_own_zone() {
    let hours = |zone: &str| {
        format!(
            "<WorkingHours><TimeZone>{zone}</TimeZone><WorkingPeriodArray><WorkingPeriod><DayOfWeek>Weekday</DayOfWeek><StartTimeInMinutes>540</StartTimeInMinutes><EndTimeInMinutes>1020</EndTimeInMinutes></WorkingPeriod></WorkingPeriodArray></WorkingHours>"
        )
    };
    use chrono::TimeZone;
    let utc = |y, m, d, h| {
        chrono::Utc
            .with_ymd_and_hms(y, m, d, h, 0, 0)
            .unwrap()
            .timestamp()
    };
    let away = |xml: &str, from: i64| {
        let doc = roxmltree::Document::parse(xml).unwrap();
        working_hours_away(doc.root_element(), from, from + 86_400)
    };
    // Central Europe: an hour ahead in winter, two in summer (from the
    // last Sunday of March to the last of October).
    let europe = hours(
        "<Bias>-60</Bias><StandardTime><Bias>0</Bias><Time>03:00:00</Time><DayOrder>5</DayOrder><Month>10</Month><DayOfWeek>Sunday</DayOfWeek></StandardTime><DaylightTime><Bias>-60</Bias><Time>02:00:00</Time><DayOrder>5</DayOrder><Month>3</Month><DayOfWeek>Sunday</DayOfWeek></DaylightTime>",
    );
    // Wednesday 1 July 2026: 9:00–17:00 there is 7:00–15:00 UTC.
    let july = utc(2026, 7, 1, 0);
    assert_eq!(
        away(&europe, july),
        [
            (july, utc(2026, 7, 1, 7)),
            (utc(2026, 7, 1, 15), july + 86_400)
        ]
    );
    // Wednesday 2 December 2026: 8:00–16:00 UTC.
    let december = utc(2026, 12, 2, 0);
    assert_eq!(
        away(&europe, december),
        [
            (december, utc(2026, 12, 2, 8)),
            (utc(2026, 12, 2, 16), december + 86_400)
        ]
    );
    // Sydney: ten hours ahead, eleven from the first Sunday of October
    // to the first of April. Its Wednesday 2 December, 9:00–17:00, is
    // Tuesday 22:00 to Wednesday 6:00 UTC.
    let sydney = hours(
        "<Bias>-600</Bias><StandardTime><Bias>0</Bias><Time>03:00:00</Time><DayOrder>1</DayOrder><Month>4</Month><DayOfWeek>Sunday</DayOfWeek></StandardTime><DaylightTime><Bias>-60</Bias><Time>02:00:00</Time><DayOrder>1</DayOrder><Month>10</Month><DayOfWeek>Sunday</DayOfWeek></DaylightTime>",
    );
    let from = utc(2026, 12, 1, 12);
    assert_eq!(
        away(&sydney, from),
        [
            (from, utc(2026, 12, 1, 22)),
            (utc(2026, 12, 2, 6), from + 86_400)
        ]
    );
    // No zone given: nothing known.
    let doc = roxmltree::Document::parse("<WorkingHours/>").unwrap();
    assert!(working_hours_away(doc.root_element(), from, from + 86_400).is_empty());
}

/// Exchange's pin as EWS writes it: PR_RENEW_TIME set to Outlook's pin
/// time, or removed; and read back from an item's extended properties.
#[test]
fn exchange_pins_are_written_and_read() {
    let set = Update::Pinned(true).xml("Message").unwrap();
    assert!(set.contains(r#"PropertyTag="0x0F02" PropertyType="SystemTime""#));
    assert!(set.contains(&format!(
        "<t:Value>{}</t:Value>",
        crate::sync::graph::PIN_TIME
    )));
    assert!(set.contains("<t:Message>"));
    let cleared = Update::Pinned(false).xml("MeetingRequest").unwrap();
    assert!(cleared.starts_with("<t:DeleteItemField>") && cleared.contains("0x0F02"));
    assert!(Update::Pinned(true).xml("Bad Kind").is_none());
    let doc = roxmltree::Document::parse(
        r#"<t:Message xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types"><t:ItemId Id="i1"/><t:ExtendedProperty><t:ExtendedFieldURI PropertyTag="0xf02" PropertyType="SystemTime"/><t:Value>4500-09-01T00:00:00Z</t:Value></t:ExtendedProperty><t:ExtendedProperty><t:ExtendedFieldURI PropertyTag="0x1090" PropertyType="Integer"/><t:Value>2</t:Value></t:ExtendedProperty></t:Message>"#,
    )
    .unwrap();
    let m = Message::of(doc.root_element());
    assert!(m.pinned && m.flagged);
}

/// Author, SIO-Label and Message-Context are asked for as the internet
/// headers Exchange keeps as properties, and read from them alone.
#[test]
fn listings_read_what_senders_say() {
    let property = |set: &str, name: &str, value: &str| {
        format!(
            r#"<t:ExtendedProperty><t:ExtendedFieldURI DistinguishedPropertySetId="{set}" PropertyName="{name}" PropertyType="String"/><t:Value>{value}</t:Value></t:ExtendedProperty>"#
        )
    };
    for name in crate::sync::mime::sender_fields::NAMES {
        let asked = format!(
            r#"DistinguishedPropertySetId="InternetHeaders" PropertyName="{name}" PropertyType="String"/>"#
        );
        assert!(ITEM_PROPERTIES.contains(&asked), "{name}");
    }
    let item = format!(
        r#"<t:Message xmlns:t="http://schemas.microsoft.com/exchange/services/2006/types"><t:ItemId Id="i1"/>{}{}{}</t:Message>"#,
        property("PublicStrings", "SIO-Label", "marking=OTHER"),
        property("InternetHeaders", "SIO-Label", "marking=SECRET"),
        property("InternetHeaders", "Message-Context", "fax-message"),
    );
    let doc = roxmltree::Document::parse(&item).unwrap();
    let m = Message::of(doc.root_element());
    let mut mail = crate::manage::model::Mail::default();
    crate::sync::mime::sender_fields::set_listed(&mut mail, &m.headers);
    assert_eq!(mail.security_label().unwrap().marking, "SECRET");
    assert_eq!(mail.context().header_value(), Some("fax-message"));
}

/// The server's version is read from an answer's SOAP header, for
/// Settings → Developer → Sync Diagnostics: its plain attributes only, each cut short.
#[test]
fn server_version_is_read_from_the_header() {
    let answer = r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Header><h:ServerVersionInfo MajorVersion="15" MinorVersion="2" MajorBuildNumber="1544" MinorBuildNumber="4" Version="V2017_07_11" xmlns:h="http://schemas.microsoft.com/exchange/services/2006/types" xmlns="http://schemas.microsoft.com/exchange/services/2006/types"/></s:Header><s:Body/></s:Envelope>"#;
    let version = server_version(answer).unwrap();
    assert_eq!(
        version,
        vec![
            ("MajorVersion".to_owned(), "15".to_owned()),
            ("MinorVersion".to_owned(), "2".to_owned()),
            ("MajorBuildNumber".to_owned(), "1544".to_owned()),
            ("MinorBuildNumber".to_owned(), "4".to_owned()),
            ("Version".to_owned(), "V2017_07_11".to_owned()),
        ]
    );
    assert_eq!(server_version("<s:Envelope><s:Body/></s:Envelope>"), None);
    // Only the start of an answer is looked at.
    let late = format!("{}<h:ServerVersionInfo Version=\"x\"/>", " ".repeat(10_000));
    assert_eq!(server_version(&late), None);
    // Unterminated or odd input reads as nothing, never panics.
    assert_eq!(server_version("<h:ServerVersionInfo Version=\"15"), None);
    assert_eq!(server_version("ServerVersionInfo é=\"1\">"), None);
}

/// A shared mailbox's sent copy is saved in its own Sent Items; where the
/// account can't open it, the message goes saving the copy in its own,
/// sent once.
#[test]
fn sent_copies_go_to_the_shared_mailbox_where_it_can_be_opened() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.no_access.push("locked@corp.example".into());
    let (server, fake) = serve(fake);
    let s = session(&server, "secret");
    let raw = b"From: sales@corp.example\r\nTo: a@example.org\r\nSubject: Q\r\n\r\nHi\r\n";
    assert!(s.send_saving(raw, None, Some("sales@corp.example"))?);
    {
        let f = fake.lock().unwrap();
        assert_eq!(f.shared_saves, ["sales@corp.example"]);
        assert_eq!(f.sent.len(), 1);
    }
    assert!(!s.send_saving(raw, None, Some("locked@corp.example"))?);
    let f = fake.lock().unwrap();
    assert_eq!(f.sent.len(), 2, "sent once, from the account's own");
    assert_eq!(f.shared_saves, ["sales@corp.example"]);
    assert!(shared_folder_id("sentitems", "a&b@corp.example").contains("a&amp;b@corp.example"));
    Ok(())
}

/// Autodiscover's alternate mailboxes are the shared mailboxes offered:
/// delegate and team mailboxes with an address, once each, never archives
/// or the account itself.
#[test]
fn shared_mailboxes_come_from_autodiscover() -> Result<()> {
    let mut fake = Fake::new("secret");
    fake.alternate = vec![
        (
            "Delegate".into(),
            "sales@corp.example".into(),
            "Sales".into(),
        ),
        (
            "Delegate".into(),
            "SALES@corp.example".into(),
            "Sales again".into(),
        ),
        (
            "TeamMailbox".into(),
            "team@corp.example".into(),
            "Team".into(),
        ),
        (
            "Archive".into(),
            "archive@corp.example".into(),
            "Archive".into(),
        ),
        ("Delegate".into(), "qa@corp.example".into(), "Me".into()),
        ("Delegate".into(), "not an address".into(), "Bad".into()),
    ];
    let (server, _fake) = serve(fake);
    let found = session(&server, "secret").shared_mailboxes()?;
    let emails: Vec<&str> = found.iter().map(|m| m.email.as_str()).collect();
    assert_eq!(emails, ["sales@corp.example", "team@corp.example"]);
    assert_eq!(found[0].name, "Sales");
    // Bounded, and nothing from what doesn't parse.
    let many: String = (0..MAX_SHARED_MAILBOXES + 50)
        .map(|i| format!("<AlternateMailbox><Type>Delegate</Type><SmtpAddress>m{i}@corp.example</SmtpAddress></AlternateMailbox>"))
        .collect();
    assert_eq!(
        alternate_mailboxes(&format!("<r>{many}</r>"), "qa@corp.example").len(),
        MAX_SHARED_MAILBOXES
    );
    assert!(alternate_mailboxes("<r><AlternateMailbox>", "qa@corp.example").is_empty());
    Ok(())
}

/// Base64 wrapped in lines, as Exchange sends it, decodes a piece at a time
/// to what it was, past a piece's length and with padding at the end; a
/// MIME body is encoded into the request in place.
#[test]
fn base64_reads_and_writes_without_copies_of_its_own() {
    use base64::Engine as _;
    for len in [0, 1, 2, 3, 12_287, 12_288, 12_289, 100_001] {
        let bytes: Vec<u8> = (0..len).map(|i| (i * 7 % 251) as u8).collect();
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let wrapped: String = encoded
            .as_bytes()
            .chunks(76)
            .map(|line| format!("{}\r\n ", std::str::from_utf8(line).unwrap()))
            .collect();
        assert_eq!(unb64(&wrapped).unwrap(), bytes, "{len}");
        let mut out = b"<a>".to_vec();
        b64_into(&mut out, &bytes);
        assert_eq!(out, format!("<a>{encoded}").into_bytes(), "{len}");
    }
    assert!(unb64("not base64!").is_err());
}
