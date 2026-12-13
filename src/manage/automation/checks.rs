//! The limits each request keeps to (`Request::checked`, `Compose::checked`),
//! and how accounts are named and text is cleaned for other programs.
use super::*;
use crate::manage::model::Account;
use std::path::PathBuf;

/// Whether `text` is a single line of at most `max` bytes, with no control
/// characters but tabs.
pub(super) fn one_line(text: &str, max: usize) -> bool {
    text.len() <= max && !text.chars().any(|c| c.is_control() && c != '\t')
}

impl Request {
    /// Whether doing it changes something (a check, the lock, a window's
    /// new message), rather than only reading: what an idempotency key
    /// keeps from being done twice. Its operation's tier says
    /// (`Tier::changes_something`), and action items added as tasks
    /// change the task lists.
    pub fn changes_something(&self) -> bool {
        self.operation().tier.changes_something()
            || matches!(self, Request::ActionItemsExtract(r) if r.add_tasks)
    }

    /// Whether it may be answered with a fingerprint alone
    /// (`Asked::fingerprint`), which isn't recorded: only what a watched
    /// resource reads (`mcp::resources`), named by what it is, never by
    /// words looked for, which would make an unrecorded search of whether
    /// mail says something.
    pub fn fingerprintable(&self) -> bool {
        matches!(
            self,
            Request::Status {}
                | Request::Unread { .. }
                | Request::Accounts(_)
                | Request::Folders(_)
                | Request::MessageGet(_)
                | Request::ThreadGet(_)
                | Request::CalendarEvents(_)
                | Request::DigestShow(_)
        )
    }

    /// The request, if it keeps to every limit; otherwise the reply that
    /// says which it breaks. Paths to attach keep to the rules for paths
    /// programs name (`attachable_files`), and are resolved (the links of
    /// the folders above them followed).
    pub fn checked(self) -> Result<Self, Reply> {
        let account_ok = |a: &Option<String>| a.as_deref().is_none_or(|a| one_line(a, MAX_ACCOUNT));
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        match self {
            Request::Unread { ref account } | Request::Sync { ref account } => {
                if !account_ok(account) {
                    return bad("account");
                }
                Ok(self)
            }
            Request::Lock {} | Request::Hello {} | Request::Status {} => Ok(self),
            Request::Search(mut s) => {
                s.query = s.query.trim().to_owned();
                if s.query.is_empty() || !one_line(&s.query, MAX_QUERY) {
                    return bad("query");
                }
                if !account_ok(&s.account) {
                    return bad("account");
                }
                s.limit = s.limit.clamp(1, MAX_RESULTS);
                s.max_body_chars = s.max_body_chars.map(|n| n.clamp(1, MAX_BODY_CHARS));
                // A cursor made for this search, or an offset within bounds.
                s.start()?;
                Ok(Request::Search(s))
            }
            Request::Accounts(mut l) => {
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start("accounts")?;
                Ok(Request::Accounts(l))
            }
            Request::Workspaces(mut l) => {
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start("workspaces")?;
                Ok(Request::Workspaces(l))
            }
            Request::Folders(mut f) => {
                if !account_ok(&f.account) {
                    return bad("account");
                }
                f.limit = f.limit.clamp(1, MAX_LIST);
                f.start()?;
                Ok(Request::Folders(f))
            }
            Request::Compose(c) => c.checked().map(Request::Compose),
            Request::MessageGet(r) => r.checked().map(Request::MessageGet),
            Request::ThreadGet(r) => r.checked().map(Request::ThreadGet),
            Request::AttachmentList(r) => r.checked().map(Request::AttachmentList),
            Request::AttachmentSave(r) => r.checked().map(Request::AttachmentSave),
            Request::SummaryGet(r) => r.checked().map(Request::SummaryGet),
            Request::Ask(mut a) => {
                a.question = a.question.trim().to_owned();
                if a.question.is_empty() || !one_line(&a.question, MAX_QUESTION) {
                    return bad("question");
                }
                if !account_ok(&a.account) {
                    return bad("account");
                }
                Ok(Request::Ask(a))
            }
            Request::Find(mut f) => {
                f.query = f.query.trim().to_owned();
                if f.query.is_empty() || !one_line(&f.query, MAX_FIND_QUERY) {
                    return bad("query");
                }
                if !account_ok(&f.account) {
                    return bad("account");
                }
                f.limit = f.limit.map(|n| n.clamp(1, MAX_FIND));
                let mut kinds = Vec::new();
                for k in f.kinds {
                    if !kinds.contains(&k) {
                        kinds.push(k);
                    }
                }
                f.kinds = kinds;
                Ok(Request::Find(f))
            }
            Request::ActionItemsExtract(r) => r.checked().map(Request::ActionItemsExtract),
            Request::DigestShow(d) => d.checked().map(Request::DigestShow),
            Request::ParcelsList(mut l) => {
                if !account_ok(&l.account) {
                    return bad("account");
                }
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start(PARCELS_LIST.command)?;
                Ok(Request::ParcelsList(l))
            }
            Request::ReceiptsList(mut l) => {
                if !account_ok(&l.account) {
                    return bad("account");
                }
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start(RECEIPTS_LIST.command)?;
                Ok(Request::ReceiptsList(l))
            }
            Request::TripsList(mut t) => {
                if !account_ok(&t.account) {
                    return bad("account");
                }
                t.limit = t.limit.clamp(1, MAX_LIST);
                t.start()?;
                Ok(Request::TripsList(t))
            }
            Request::DraftCreate(d) => d.checked().map(Request::DraftCreate),
            Request::DraftList(mut l) => {
                if !account_ok(&l.account) {
                    return bad("account");
                }
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start()?;
                Ok(Request::DraftList(l))
            }
            Request::DraftUpdate(d) => d.checked().map(Request::DraftUpdate),
            Request::DraftDelete(mut d) => {
                d.id = draft_id(&d.id)?;
                Ok(Request::DraftDelete(d))
            }
            Request::Open(o) => o.checked().map(Request::Open),
            Request::MessageMark(mut m) => {
                m.ids = triage_ids(m.ids)?;
                if m.read.is_none() && m.starred.is_none() {
                    return bad("read");
                }
                Ok(Request::MessageMark(m))
            }
            Request::MessageMove(mut m) => {
                m.ids = triage_ids(m.ids)?;
                m.to = m.to.trim().to_owned();
                if m.to.is_empty() || !one_line(&m.to, MAX_FOLDER_NAME) || m.to.contains('\t') {
                    return bad("to");
                }
                Ok(Request::MessageMove(m))
            }
            Request::MessageArchive(mut m) => {
                m.ids = triage_ids(m.ids)?;
                Ok(Request::MessageArchive(m))
            }
            Request::MessageTrash(mut m) => {
                m.ids = triage_ids(m.ids)?;
                Ok(Request::MessageTrash(m))
            }
            Request::MessageSnooze(mut s) => {
                s.ids = triage_ids(s.ids)?;
                if !snooze_time_ok(s.until, chrono::Utc::now().timestamp()) {
                    return bad("until");
                }
                Ok(Request::MessageSnooze(s))
            }
            Request::MessageUndo(mut u) => {
                u.token = u.token.trim().to_owned();
                if !undo_token_ok(&u.token) {
                    return bad("token");
                }
                Ok(Request::MessageUndo(u))
            }
            Request::CalendarList(mut l) => {
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start(CALENDAR_LIST.command)?;
                Ok(Request::CalendarList(l))
            }
            Request::CalendarEvents(r) => r.checked().map(Request::CalendarEvents),
            Request::CalendarFreebusy(r) => r.checked().map(Request::CalendarFreebusy),
            Request::CalendarEventCreate(e) => e.checked().map(Request::CalendarEventCreate),
            Request::CalendarEventUpdate(e) => e.checked().map(Request::CalendarEventUpdate),
            Request::ContactsSearch(mut s) => {
                s.query = s.query.trim().to_owned();
                if !one_line(&s.query, MAX_CONTACT_QUERY) {
                    return bad("query");
                }
                s.limit = s.limit.clamp(1, MAX_LIST);
                s.start()?;
                Ok(Request::ContactsSearch(s))
            }
            Request::ContactsGet(mut c) => {
                c.id = c.id.trim().to_owned();
                if c.id.is_empty() || !one_line(&c.id, MAX_CONTACT_ID) {
                    return bad("id");
                }
                Ok(Request::ContactsGet(c))
            }
            Request::TasksList(mut l) => {
                list_key(&mut l.list)?;
                l.limit = l.limit.clamp(1, MAX_LIST);
                l.start()?;
                Ok(Request::TasksList(l))
            }
            Request::TasksAdd(t) => t.checked().map(Request::TasksAdd),
            Request::TasksComplete(mut t) => {
                t.uid = task_uid(&t.uid, "uid")?;
                Ok(Request::TasksComplete(t))
            }
        }
    }
}

/// A task list named in a request (its id or name), trimmed: one line of
/// 1 to `MAX_CALENDAR` bytes.
fn list_key(text: &mut Option<String>) -> Result<(), Reply> {
    if let Some(key) = text.take() {
        let key = key.trim().to_owned();
        if key.is_empty() || !one_line(&key, MAX_CALENDAR) || key.contains('\t') {
            return Err(Reply::failed(Failure::BadRequest, "list"));
        }
        *text = Some(key);
    }
    Ok(())
}

/// A task's UID, trimmed, if it's one line of 1 to `MAX_TASK_UID` bytes;
/// otherwise the reply naming `name`.
fn task_uid(uid: &str, name: &str) -> Result<String, Reply> {
    let uid = uid.trim();
    if uid.is_empty() || !one_line(uid, MAX_TASK_UID) || uid.contains('\t') {
        return Err(Reply::failed(Failure::BadRequest, name));
    }
    Ok(uid.to_owned())
}

impl TaskAdd {
    /// The task, if its title is one line (not only spaces) of at most
    /// `MAX_TASK_TITLE` bytes, its notes within `MAX_TASK_NOTES` (no NUL),
    /// its due time one `parse_when` reads, its priority at most 9, its
    /// tags at most `MAX_TASK_TAGS` lines of at most `MAX_TASK_TAG` bytes
    /// (each without a `#` before it, once whatever its case), and its list
    /// and parent names. Whether the due time is within reach is looked
    /// at where it's added.
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        self.title = self.title.trim().to_owned();
        if self.title.is_empty() || !one_line(&self.title, MAX_TASK_TITLE) {
            return bad("title");
        }
        if self
            .notes
            .as_deref()
            .is_some_and(|n| n.len() > MAX_TASK_NOTES || n.contains('\0'))
        {
            return bad("notes");
        }
        maybe_when("due", &mut self.due, None)?;
        if self.priority.is_some_and(|p| p > 9) {
            return bad("priority");
        }
        if self.tags.len() > MAX_TASK_TAGS
            || self
                .tags
                .iter()
                .any(|t| !one_line(t, MAX_TASK_TAG) || t.contains(','))
        {
            return bad("tags");
        }
        self.tags = crate::manage::backend::calendar::tasks::TaskDraft::tags_from_each(
            std::mem::take(&mut self.tags),
        );
        list_key(&mut self.list)?;
        self.parent = match self.parent.take() {
            Some(p) => Some(task_uid(&p, "parent")?),
            None => None,
        };
        Ok(self)
    }
}

impl ActionItemsRequest {
    /// The request, if its id is one (`message_id`), and its list a name
    /// (`list_key`) given only with `add_tasks`.
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.id = message_id(&self.id)?;
        if self.list.is_some() && !self.add_tasks {
            return Err(Reply::failed(Failure::BadRequest, "list"));
        }
        list_key(&mut self.list)?;
        Ok(self)
    }
}

/// `text` trimmed, if it's a time `parse_when` reads (in `zone`, where a
/// date and time is local); otherwise the reply naming `name`.
fn when_text(name: &str, text: &str, zone: Option<chrono_tz::Tz>) -> Result<String, Reply> {
    let text = text.trim();
    if !one_line(text, MAX_WHEN) || parse_when(text, zone).is_none() {
        return Err(Reply::failed(Failure::BadRequest, name));
    }
    Ok(text.to_owned())
}

/// An optional time, as `when_text` checks it.
fn maybe_when(
    name: &str,
    text: &mut Option<String>,
    zone: Option<chrono_tz::Tz>,
) -> Result<(), Reply> {
    if let Some(t) = text.take() {
        *text = Some(when_text(name, &t, zone)?);
    }
    Ok(())
}

/// A calendar named in a request (its id or name), trimmed: one line of 1
/// to `MAX_CALENDAR` bytes.
fn calendar_key(text: &mut Option<String>) -> Result<(), Reply> {
    if let Some(key) = text.take() {
        let key = key.trim().to_owned();
        if key.is_empty() || !one_line(&key, MAX_CALENDAR) {
            return Err(Reply::failed(Failure::BadRequest, "calendar"));
        }
        *text = Some(key);
    }
    Ok(())
}

/// The zone `text` names (`scheduling::find_zone`), by its IANA name;
/// otherwise the reply naming `time_zone`.
fn zone_named(text: &mut Option<String>) -> Result<Option<chrono_tz::Tz>, Reply> {
    let Some(name) = text.take() else {
        return Ok(None);
    };
    let zone = (one_line(&name, MAX_TIME_ZONE))
        .then(|| crate::manage::backend::scheduling::find_zone(&name))
        .flatten()
        .ok_or_else(|| Reply::failed(Failure::BadRequest, "time_zone"))?;
    *text = Some(zone.name().to_owned());
    Ok(Some(zone))
}

/// What an event written says of itself, checked: its title (one line,
/// not only spaces, when given), location (one line) and description
/// (within `MAX_EVENT_DESCRIPTION`, no NUL), and its length
/// (`duration_minutes`, not with `end`).
fn event_text(
    title: Option<&mut String>,
    location: &mut Option<String>,
    description: &Option<String>,
    end: &Option<String>,
    duration_minutes: Option<u32>,
) -> Result<(), Reply> {
    let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
    if let Some(title) = title {
        *title = title.trim().to_owned();
        if title.is_empty() || !one_line(title, MAX_EVENT_TITLE) {
            return bad("title");
        }
    }
    if let Some(l) = location {
        *l = l.trim().to_owned();
        if !one_line(l, MAX_EVENT_LOCATION) {
            return bad("location");
        }
    }
    if description
        .as_deref()
        .is_some_and(|d| d.len() > MAX_EVENT_DESCRIPTION || d.contains('\0'))
    {
        return bad("description");
    }
    if let Some(minutes) = duration_minutes {
        if end.is_some() {
            return bad("duration_minutes");
        }
        if minutes == 0 || minutes > MAX_EVENT_MINUTES {
            return bad("duration_minutes");
        }
    }
    Ok(())
}

impl EventsRequest {
    /// The request, if its times are ones `parse_when` reads and its
    /// calendar a name of at most `MAX_CALENDAR` bytes (each trimmed);
    /// `limit` brought within 1 to `MAX_LIST`. Whether the times make a
    /// range is looked at where it's answered.
    pub fn checked(mut self) -> Result<Self, Reply> {
        maybe_when("from", &mut self.from, None)?;
        maybe_when("to", &mut self.to, None)?;
        calendar_key(&mut self.calendar)?;
        self.limit = self.limit.clamp(1, MAX_LIST);
        self.start()?;
        Ok(self)
    }
}

impl FreeBusyRequest {
    /// The request, if its times are ones `parse_when` reads, its people
    /// at most `MAX_FREEBUSY_ATTENDEES` addresses (each made bare and
    /// lowercase, once) and its account a name; `length_minutes` brought
    /// within a quarter hour and `scheduling::MOST_LENGTH`.
    pub fn checked(mut self) -> Result<Self, Reply> {
        use crate::manage::backend::scheduling::{MOST_LENGTH, STEP};
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        maybe_when("from", &mut self.from, None)?;
        maybe_when("to", &mut self.to, None)?;
        let mut people: Vec<String> = Vec::new();
        for a in std::mem::take(&mut self.attendees) {
            if a.trim().is_empty() {
                continue;
            }
            let Some(address) = bare_address(&a) else {
                return bad("attendees");
            };
            if !people.contains(&address) {
                people.push(address);
            }
        }
        if people.len() > MAX_FREEBUSY_ATTENDEES {
            return bad("attendees");
        }
        self.attendees = people;
        if self
            .account
            .as_deref()
            .is_some_and(|a| !one_line(a, MAX_ACCOUNT))
        {
            return bad("account");
        }
        self.length_minutes = self
            .length_minutes
            .map(|m| m.clamp((STEP / 60) as u32, (MOST_LENGTH / 60) as u32));
        Ok(self)
    }
}

/// The address `text` gives (`ana@example.org`, `Ana <ana@example.org>`,
/// `mailto:ana@example.org`), lowercase: one line of at most
/// `MAX_ACCOUNT` bytes, with an `@` and no spaces.
fn bare_address(text: &str) -> Option<String> {
    let text = text.trim();
    if !one_line(text, MAX_ADDRESS) {
        return None;
    }
    let inner = match (text.rfind('<'), text.rfind('>')) {
        (Some(open), Some(close)) if open < close => &text[open + 1..close],
        _ => text,
    };
    let inner = inner.trim();
    let inner = inner
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map_or(inner, |_| &inner[7..]);
    let ok = !inner.is_empty()
        && inner.len() <= MAX_ACCOUNT
        && inner.contains('@')
        && !inner.starts_with('@')
        && !inner.ends_with('@')
        && !inner
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | ',' | ';'));
    ok.then(|| inner.to_lowercase())
}

impl EventCreate {
    /// The event, if its title is one line (not only spaces), its times
    /// ones `parse_when` reads in its zone (a zone `find_zone` knows, kept
    /// by its IANA name), and the rest within their limits (`event_text`).
    /// Whether its times make an event is looked at where it's written.
    pub fn checked(mut self) -> Result<Self, Reply> {
        calendar_key(&mut self.calendar)?;
        let zone = zone_named(&mut self.time_zone)?;
        self.start = when_text("start", &self.start, zone)?;
        maybe_when("end", &mut self.end, zone)?;
        event_text(
            Some(&mut self.title),
            &mut self.location,
            &self.description,
            &self.end,
            self.duration_minutes,
        )?;
        Ok(self)
    }
}

impl EventUpdate {
    /// The change, if its UID is one line of 1 to `MAX_EVENT_UID` bytes
    /// and what it gives keeps to what a new event does
    /// (`EventCreate::checked`).
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.uid = self.uid.trim().to_owned();
        if self.uid.is_empty() || !one_line(&self.uid, MAX_EVENT_UID) {
            return Err(Reply::failed(Failure::BadRequest, "uid"));
        }
        calendar_key(&mut self.calendar)?;
        let zone = zone_named(&mut self.time_zone)?;
        maybe_when("start", &mut self.start, zone)?;
        maybe_when("end", &mut self.end, zone)?;
        event_text(
            self.title.as_mut(),
            &mut self.location,
            &self.description,
            &self.end,
            self.duration_minutes,
        )?;
        Ok(self)
    }
}

/// The ids of a triage command's messages, each trimmed and once, in the
/// order given: 1 to `MAX_TRIAGE_IDS` of them, each an id (`message_id`).
fn triage_ids(ids: Vec<String>) -> Result<Vec<String>, Reply> {
    if ids.is_empty() || ids.len() > MAX_TRIAGE_IDS {
        return Err(Reply::failed(Failure::BadRequest, "ids"));
    }
    let mut seen = std::collections::HashSet::with_capacity(ids.len());
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let id = message_id(&id).map_err(|_| Reply::failed(Failure::BadRequest, "ids"))?;
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    Ok(out)
}

/// Whether messages may be snoozed until `until` (Unix seconds) at `now`:
/// later than now, and no more than `MAX_SNOOZE_AHEAD` later.
pub fn snooze_time_ok(until: i64, now: i64) -> bool {
    until > now && until - now <= MAX_SNOOZE_AHEAD
}

/// Whether `token` can be an undo token (`UndoInfo::token`): 1 to
/// `MAX_UNDO_TOKEN` ASCII letters, digits, `-` and `_`.
pub fn undo_token_ok(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= MAX_UNDO_TOKEN
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// `list` without blank addresses, each trimmed, if there are at most
/// `MAX_ADDRESSES` and each is one line of at most `MAX_ADDRESS` bytes;
/// otherwise the reply naming `name`.
fn addresses(name: &str, list: &mut Vec<String>) -> Result<(), Reply> {
    list.retain(|a| !a.trim().is_empty());
    if list.len() > MAX_ADDRESSES {
        return Err(Reply::failed(Failure::BadRequest, name));
    }
    for a in list.iter_mut() {
        *a = a.trim().to_owned();
        if !one_line(a, MAX_ADDRESS) {
            return Err(Reply::failed(Failure::BadRequest, name));
        }
    }
    Ok(())
}

/// A draft's id, trimmed, if it's one line of 1 to `MAX_MESSAGE_ID`
/// bytes.
fn draft_id(id: &str) -> Result<String, Reply> {
    message_id(id)
}

/// `files`, if there are at most `MAX_ATTACHMENTS` and each is one a
/// program may attach (`attachable_files` with this computer's rules,
/// hidden paths left to `path_rules` where the store is known), resolved;
/// otherwise the reply saying what's wrong.
fn files_to_attach(files: Vec<PathBuf>) -> Result<Vec<PathBuf>, Reply> {
    if files.len() > MAX_ATTACHMENTS {
        return Err(Reply::failed(Failure::BadRequest, "attachments"));
    }
    if files.is_empty() {
        return Ok(files);
    }
    attachable_files(
        &crate::manage::attachment_files::Rules::here().deferring_hidden(),
        files,
    )
}

impl DraftCreate {
    /// The draft, if it keeps to every limit (as `Compose::checked`), its
    /// files are ones programs may attach, and `reply_all` comes with the
    /// message it answers.
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        if self
            .from
            .as_deref()
            .is_some_and(|a| !one_line(a, MAX_ACCOUNT))
        {
            return bad("from");
        }
        addresses("to", &mut self.to)?;
        addresses("cc", &mut self.cc)?;
        addresses("bcc", &mut self.bcc)?;
        if self
            .subject
            .as_deref()
            .is_some_and(|s| !one_line(s, MAX_SUBJECT))
        {
            return bad("subject");
        }
        if self.body.len() > MAX_BODY || self.body.contains('\0') {
            return bad("body");
        }
        self.reply_to = match self.reply_to.take() {
            Some(id) => {
                Some(message_id(&id).map_err(|_| Reply::failed(Failure::BadRequest, "reply_to"))?)
            }
            None if self.reply_all => return bad("reply_all"),
            None => None,
        };
        self.attachments = files_to_attach(std::mem::take(&mut self.attachments))?;
        Ok(self)
    }
}

impl DraftUpdate {
    /// The change, if its id is one and what it gives keeps to the limits
    /// a new draft does (its text to `MAX_DRAFT_BODY`, as a draft holds
    /// its signature and quote too).
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        self.id = draft_id(&self.id)?;
        for (name, list) in [
            ("to", &mut self.to),
            ("cc", &mut self.cc),
            ("bcc", &mut self.bcc),
        ] {
            if let Some(list) = list {
                addresses(name, list)?;
            }
        }
        if self
            .subject
            .as_deref()
            .is_some_and(|s| !one_line(s, MAX_SUBJECT))
        {
            return bad("subject");
        }
        if self
            .body
            .as_deref()
            .is_some_and(|b| b.len() > MAX_DRAFT_BODY || b.contains('\0'))
        {
            return bad("body");
        }
        if let Some(files) = self.attachments.take() {
            self.attachments = Some(files_to_attach(files)?);
        }
        Ok(self)
    }

    /// Whether it changes nothing.
    pub fn is_empty(&self) -> bool {
        self.to.is_none()
            && self.cc.is_none()
            && self.bcc.is_none()
            && self.subject.is_none()
            && self.body.is_none()
            && self.attachments.is_none()
    }
}

impl OpenRequest {
    /// The request, if its link is a draft's (`draft_link`), trimmed.
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.link = self.link.trim().to_owned();
        if !one_line(&self.link, MAX_LINK) || draft_of_link(&self.link).is_none() {
            return Err(Reply::failed(Failure::BadRequest, "link"));
        }
        Ok(self)
    }
}

impl ThreadRequest {
    /// The request, if its id is one (`message_id`).
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.id = message_id(&self.id)?;
        Ok(self)
    }
}

impl DigestRequest {
    /// The request, if its account is one line of at most `MAX_ACCOUNT`
    /// bytes and its day a date written `YYYY-MM-DD` (trimmed).
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        if self
            .account
            .as_deref()
            .is_some_and(|a| !one_line(a, MAX_ACCOUNT))
        {
            return bad("account");
        }
        if let Some(day) = &mut self.day {
            *day = day.trim().to_owned();
            if digest_day(day).is_none() {
                return bad("day");
            }
        }
        Ok(self)
    }
}

/// The date `day` writes as `YYYY-MM-DD` (and no longer than `MAX_DAY`).
pub(super) fn digest_day(day: &str) -> Option<chrono::NaiveDate> {
    if day.len() != MAX_DAY || !day.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return None;
    }
    chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok()
}

/// The message's id, trimmed, if it's one line of 1 to `MAX_MESSAGE_ID`
/// bytes.
fn message_id(id: &str) -> Result<String, Reply> {
    let id = id.trim();
    if id.is_empty() || !one_line(id, MAX_MESSAGE_ID) {
        return Err(Reply::failed(Failure::BadRequest, "id"));
    }
    Ok(id.to_owned())
}

impl AttachmentListRequest {
    /// The request, if its id is one (`message_id`).
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.id = message_id(&self.id)?;
        Ok(self)
    }
}

impl AttachmentSaveRequest {
    /// The request, if its id is one (`message_id`), its part at most
    /// `MAX_PART` and `out` an absolute path of one line and at most
    /// `MAX_PATH` bytes (the rest of the rules for paths are looked at
    /// where it's saved: `attachment_files::Rules::destination`);
    /// `max_bytes` brought within 1 to `MAX_SAVE_BYTES`.
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        self.id = message_id(&self.id)?;
        if self.part > MAX_PART {
            return bad("part");
        }
        let out = self.out.to_string_lossy();
        if !self.out.is_absolute() || !one_line(&out, MAX_PATH) || out.contains('\t') {
            return bad("out");
        }
        self.max_bytes = self.max_bytes.map(|n| n.clamp(1, MAX_SAVE_BYTES));
        Ok(self)
    }
}

impl ReadRequest {
    /// The request, if its id is one line of 1 to `MAX_MESSAGE_ID` bytes
    /// (trimmed); `max_body_chars` brought within 1 to `MAX_READ_CHARS`.
    pub fn checked(mut self) -> Result<Self, Reply> {
        self.id = self.id.trim().to_owned();
        if self.id.is_empty() || !one_line(&self.id, MAX_MESSAGE_ID) {
            return Err(Reply::failed(Failure::BadRequest, "id"));
        }
        self.max_body_chars = self.max_body_chars.map(|n| n.clamp(1, MAX_READ_CHARS));
        Ok(self)
    }
}

impl Compose {
    /// The message, if it keeps to every limit and its attachments are
    /// files programs may attach (`attachable_files` with this computer's
    /// rules: regular files, never links or hard-linked, not the system's
    /// or Picacho's own, within the sizes; hidden ones are refused where
    /// the store's settings are known), each once, resolved to where it
    /// is; otherwise the reply that says what's wrong.
    pub fn checked(mut self) -> Result<Self, Reply> {
        let bad = |what: &str| Err(Reply::failed(Failure::BadRequest, what.to_owned()));
        if self
            .from
            .as_deref()
            .is_some_and(|a| !one_line(a, MAX_ACCOUNT))
        {
            return bad("from");
        }
        for (name, list) in [
            ("to", &mut self.to),
            ("cc", &mut self.cc),
            ("bcc", &mut self.bcc),
        ] {
            list.retain(|a| !a.trim().is_empty());
            if list.len() > MAX_ADDRESSES {
                return bad(name);
            }
            for a in list.iter_mut() {
                *a = a.trim().to_owned();
                if !one_line(a, MAX_ADDRESS) {
                    return bad(name);
                }
            }
        }
        if !one_line(&self.subject, MAX_SUBJECT) {
            return bad("subject");
        }
        if self.body.len() > MAX_BODY || self.body.contains('\0') {
            return bad("body");
        }
        if self.attachments.len() > MAX_ATTACHMENTS {
            return bad("attachments");
        }
        if !self.attachments.is_empty() {
            // Hidden paths are refused where the store is known, with the
            // folders the person lets programs use (`path_rules`): by
            // `answer`, and as the window copies the files.
            let rules = crate::manage::attachment_files::Rules::here().deferring_hidden();
            self.attachments = attachable_files(&rules, std::mem::take(&mut self.attachments))?;
        }
        Ok(self)
    }

    /// As a launch request (`COMPOSE_REQUEST` and its JSON).
    pub fn to_request(&self) -> String {
        format!(
            "{COMPOSE_REQUEST}{}",
            serde_json::to_string(self).unwrap_or_default()
        )
    }

    /// The message a launch request asks for, checked again (`checked`):
    /// the request may have waited in a file meanwhile.
    pub fn from_request(request: &str) -> Option<Self> {
        let json = request.strip_prefix(COMPOSE_REQUEST)?;
        // A request at most this long: the limits' sum, with room for JSON.
        if json.len() > 4 * (MAX_BODY + MAX_ATTACHMENTS * MAX_PATH) {
            return None;
        }
        serde_json::from_str::<Self>(json).ok()?.checked().ok()
    }
}

/// `text` with control characters (terminal escapes among them) made
/// spaces: what Picacho gives other programs of what mail says.
pub fn clean(text: &str) -> String {
    if !text.chars().any(char::is_control) {
        return text.to_owned();
    }
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// `text` with its line breaks and tabs kept and other control characters
/// (terminal escapes among them) made spaces, carriage returns dropped: a
/// message's text as given to other programs.
pub fn clean_text(text: &str) -> String {
    if !text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
    {
        return text.to_owned();
    }
    text.chars()
        .filter(|c| *c != '\r')
        .map(|c| {
            if c.is_control() && !matches!(c, '\n' | '\t') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// An account's name as shown: its nickname or name, else its address.
pub(super) fn label(a: &Account) -> String {
    let label = a.label().trim();
    if label.is_empty() {
        a.email.clone()
    } else {
        label.to_owned()
    }
}

/// The account `key` names: by id, else by address, else by name (case
/// aside), the name only when one account has it.
pub fn find_account<'a>(accounts: &'a [Account], key: &str) -> Option<&'a Account> {
    let key = key.trim();
    if key.is_empty() {
        return None;
    }
    if let Some(a) = accounts.iter().find(|a| a.id == key) {
        return Some(a);
    }
    if let Some(a) = accounts.iter().find(|a| a.email.eq_ignore_ascii_case(key)) {
        return Some(a);
    }
    let lower = key.to_lowercase();
    let mut named = accounts
        .iter()
        .filter(|a| a.label().trim().to_lowercase() == lower);
    match (named.next(), named.next()) {
        (Some(a), None) => Some(a),
        _ => None,
    }
}
