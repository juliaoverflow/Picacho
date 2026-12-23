//! JMAP accounts: what the account operations do when an account talks
//! JMAP (`sync/jmap.rs`) instead of IMAP/SMTP.
//!
//! A JMAP message keeps one id wherever it goes, so it is one row here
//! (`{account}:jmap:{id}`), in the mailbox it is in: the standard folders
//! are found by role (RFC 8457), the rest are the account's own folders,
//! named by their path ("Work/Clients"). Starred is the `$flagged`
//! keyword, and other keywords are the row's labels, as IMAP keywords are.
//! Moving a message changes its mailbox at the server and its row here,
//! rather than removing it and finding it again as IMAP does.
//!
//! Sources download as blobs and are cached as they are, so search,
//! attachments and offline reading work the same as for IMAP. Mail is
//! sent through the server itself (EmailSubmission), which files it in
//! Sent.
use super::*;
use crate::sync::jmap::{self, Email, Session};
use crate::sync::sieve;
use serde_json::{Map, Value, json};

/// The most messages one listing request asks for.
const PAGE: usize = 250;
/// The most messages of one mailbox a server search lists.
const SEARCH_MOST: usize = 500;

/// A mailbox with where it shows here: one of the standard folders, or
/// (`folder` None) one of the account's own, by `path`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Place {
    pub id: String,
    pub path: String,
    pub depth: usize,
    pub folder: Option<Folder>,
    /// Roles of mailboxes that collect others' mail (All Mail, Flagged…):
    /// neither standard folders nor folders of the account's own.
    pub collection: bool,
    /// Whether folders may be made inside it (RFC 8621 §2: `myRights`'
    /// `mayCreateChild`).
    pub nestable: bool,
    /// Whether it is subscribed to (RFC 8621 §2: `isSubscribed`).
    pub subscribed: Option<bool>,
}

/// The standard folder a mailbox role stands for.
fn standard(role: &str) -> Option<Folder> {
    Some(match role.to_ascii_lowercase().as_str() {
        "inbox" => Folder::Inbox,
        "sent" => Folder::Sent,
        "drafts" => Folder::Drafts,
        "archive" => Folder::Archive,
        "junk" | "spam" => Folder::Junk,
        "trash" => Folder::Trash,
        _ => return None,
    })
}
/// Names servers without roles give their standard folders.
fn standard_by_name(name: &str) -> Option<Folder> {
    Some(match name.to_ascii_lowercase().as_str() {
        "inbox" => Folder::Inbox,
        "sent" | "sent items" | "sent mail" | "sent messages" => Folder::Sent,
        "drafts" => Folder::Drafts,
        "archive" | "archives" => Folder::Archive,
        "junk" | "spam" | "junk mail" | "junk e-mail" => Folder::Junk,
        "trash" | "deleted items" | "deleted messages" | "bin" => Folder::Trash,
        _ => return None,
    })
}

/// The account's mailboxes with their paths and where each shows here.
pub(super) fn places(mailboxes: &[jmap::Mailbox]) -> Vec<Place> {
    let by_id: HashMap<&str, &jmap::Mailbox> =
        mailboxes.iter().map(|m| (m.id.as_str(), m)).collect();
    // The order a person set (sortOrder, RFC 8621 §2), then by name, at
    // each level: a folder's children stay right under it.
    let order_of = |m: &jmap::Mailbox| -> Vec<(u32, String)> {
        let mut key = vec![(m.sort_order, m.name.to_lowercase())];
        let mut parent = m.parent_id.as_deref();
        while let Some(p) = parent.and_then(|p| by_id.get(p)) {
            if key.len() > 32 {
                break;
            }
            key.push((p.sort_order, p.name.to_lowercase()));
            parent = p.parent_id.as_deref();
        }
        key.reverse();
        key
    };
    let orders: HashMap<&str, Vec<(u32, String)>> = mailboxes
        .iter()
        .map(|m| (m.id.as_str(), order_of(m)))
        .collect();
    let path_of = |m: &jmap::Mailbox| -> (String, usize) {
        let mut names = vec![m.name.clone()];
        let mut parent = m.parent_id.as_deref();
        // Bounded, should a server's parents ever loop.
        while let Some(p) = parent.and_then(|p| by_id.get(p)) {
            if names.len() > 32 {
                break;
            }
            names.push(p.name.clone());
            parent = p.parent_id.as_deref();
        }
        names.reverse();
        let depth = names.len() - 1;
        (names.join("/"), depth)
    };
    let mut out: Vec<Place> = mailboxes
        .iter()
        .map(|m| {
            let (path, depth) = path_of(m);
            let role = m.role.as_deref().unwrap_or("");
            Place {
                id: m.id.clone(),
                path,
                depth,
                folder: standard(role),
                // RFC 9979 §8.3's memos are shown on the messages they
                // annotate, not as a folder.
                collection: matches!(
                    role.to_ascii_lowercase().as_str(),
                    "all" | "flagged" | "important" | "subscribed" | "memos"
                ),
                nestable: m.may_create_child(),
                subscribed: m.is_subscribed,
            }
        })
        .collect();
    // Standard folders without a role, found by name at the top level.
    for f in [
        Folder::Inbox,
        Folder::Sent,
        Folder::Drafts,
        Folder::Archive,
        Folder::Junk,
        Folder::Trash,
    ] {
        if out.iter().any(|p| p.folder == Some(f)) {
            continue;
        }
        if let Some(p) = out.iter_mut().find(|p| {
            p.folder.is_none()
                && !p.collection
                && p.depth == 0
                && standard_by_name(&p.path) == Some(f)
        }) {
            p.folder = Some(f);
        }
    }
    out.sort_by(|a, b| {
        orders
            .get(a.id.as_str())
            .cmp(&orders.get(b.id.as_str()))
            .then_with(|| a.path.to_lowercase().cmp(&b.path.to_lowercase()))
    });
    out
}

/// Each mailbox's path and id, which is its MAILBOXID for Sieve's
/// `mailboxid` (RFC 9042, RFC 9661).
fn place_ids(places: &[Place]) -> Vec<(String, String)> {
    places
        .iter()
        .map(|p| (p.path.clone(), p.id.clone()))
        .collect()
}

/// The account's own folders, as the folder list shows them.
pub(super) fn remote_folders(places: &[Place]) -> Vec<RemoteFolder> {
    places
        .iter()
        .filter(|p| p.folder.is_none() && !p.collection)
        .map(|p| RemoteFolder {
            name: p.path.clone(),
            label: p.path.rsplit('/').next().unwrap_or(&p.path).to_owned(),
            depth: p.depth,
            nestable: p.nestable,
            subscribed: p.subscribed,
        })
        .collect()
}

/// The mailbox id behind a standard folder or one of the account's own.
pub(super) fn mailbox_id(places: &[Place], mailbox: &Mailbox) -> Result<String> {
    match mailbox {
        Mailbox::Standard(folder) => places
            .iter()
            .find(|p| p.folder == Some(*folder))
            .map(|p| p.id.clone())
            .with_context(|| {
                t!(
                    "manage-jmap-this-account-has-no-folder",
                    label = folder.label()
                )
            }),
        Mailbox::Remote(name) => places
            .iter()
            .find(|p| p.folder.is_none() && &p.path == name)
            .map(|p| p.id.clone())
            .with_context(|| t!("manage-jmap-the-folder-no-longer-exists-on", name = name)),
    }
}

/// One of the account's own folders, by path: not a standard folder, nor
/// one that collects others' mail (All Mail, Flagged…), which aren't the
/// account's to rename, move, subscribe to or delete.
fn own_folder<'a>(places: &'a [Place], name: &str) -> Result<&'a Place> {
    places
        .iter()
        .find(|p| p.folder.is_none() && !p.collection && p.path == name)
        .with_context(|| t!("manage-jmap-the-folder-no-longer-exists-on", name = name))
}

/// The folders whose paths a rename or move changed, by id: (old, new).
fn moved_paths(before: &[Place], after: &[Place]) -> Vec<(String, String)> {
    let now: HashMap<&str, &str> = after
        .iter()
        .map(|p| (p.id.as_str(), p.path.as_str()))
        .collect();
    before
        .iter()
        .filter(|p| p.folder.is_none())
        .filter_map(|old| {
            let new = *now.get(old.id.as_str())?;
            (new != old.path).then(|| (old.path.clone(), new.to_owned()))
        })
        .collect()
}

/// The path of the folder a folder's path is inside, if any.
fn parent_path(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(parent, _)| parent)
}

/// Whether `other` is `folder` or one of the folders inside it.
fn inside_or_same(folder: &str, other: &str) -> bool {
    other == folder
        || other
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The most mailboxes a list of them kept here holds (subscribed folders).
const MOST_MAILBOXES: usize = 10_000;

/// The preference keeping the account's subscribed folders and their
/// query state (`Backend::subscribed_folders_jmap`).
pub(super) fn subscribed_key(account: &str) -> String {
    format!("jmap_subscribed:{account}")
}

/// A Mailbox/query's ids after the changes Mailbox/queryChanges told (RFC
/// 8620 §5.6): removed ids leave; added (or moved) ones go in at their new
/// index, lowest first, so each lands where the server says.
fn apply_query_changes(ids: &[String], c: &jmap::QueryChanges) -> Vec<String> {
    let mut added: Vec<&(String, usize)> = c.added.iter().take(MOST_MAILBOXES).collect();
    added.sort_by_key(|(_, at)| *at);
    let gone: HashSet<&str> = c
        .removed
        .iter()
        .map(String::as_str)
        .chain(added.iter().map(|(id, _)| id.as_str()))
        .collect();
    let mut out: Vec<String> = ids
        .iter()
        .filter(|id| !gone.contains(id.as_str()))
        .take(MOST_MAILBOXES)
        .cloned()
        .collect();
    for (id, at) in added {
        out.insert((*at).min(out.len()), id.clone());
    }
    out
}

/// What a mailbox lists, as a JMAP filter, within the sync window.
pub(super) fn filter_for(
    places: &[Place],
    mailbox: &Mailbox,
    days: u32,
    now: i64,
) -> Result<Value> {
    let condition = match mailbox.folder() {
        Folder::Starred => json!({ "hasKeyword": "$flagged" }),
        // Everything but drafts.
        Folder::All => {
            let drafts: Vec<&str> = places
                .iter()
                .filter(|p| p.folder == Some(Folder::Drafts))
                .map(|p| p.id.as_str())
                .collect();
            json!({ "inMailboxOtherThan": drafts })
        }
        _ => json!({ "inMailbox": mailbox_id(places, mailbox)? }),
    };
    Ok(if days > 0 {
        // From the start of a day: the same filter all day long, which
        // Email/queryChanges needs (RFC 8620 §5.6: the query's state is
        // for one filter). It moves on once a day, and the listing is read
        // again then.
        let start = (now - i64::from(days) * 86_400).div_euclid(86_400) * 86_400;
        let after = jmap::utc_date(start);
        // Pinned mail stays whatever its age, as over IMAP; Starred keeps
        // its window.
        let within = if mailbox.folder() == Folder::Starred {
            json!({ "after": after })
        } else {
            json!({ "operator": "OR", "conditions": [{ "after": after }, { "hasKeyword": PINNED }] })
        };
        json!({ "operator": "AND", "conditions": [condition, within] })
    } else {
        condition
    })
}

/// Where a message shows, from its mailboxes: (folder, mailbox path). A
/// message in several is shown where it matters most: the inbox, then
/// Trash, Spam, Drafts, Sent and Archive, then the account's own folders.
pub(super) fn location(e: &Email, places: &[Place]) -> (Folder, String) {
    for f in [
        Folder::Inbox,
        Folder::Trash,
        Folder::Junk,
        Folder::Drafts,
        Folder::Sent,
        Folder::Archive,
    ] {
        if let Some(p) = places
            .iter()
            .find(|p| p.folder == Some(f) && e.in_mailbox(&p.id))
        {
            return (f, p.path.clone());
        }
    }
    if let Some(p) = places
        .iter()
        .find(|p| p.folder.is_none() && !p.collection && e.in_mailbox(&p.id))
    {
        return (Folder::Other, p.path.clone());
    }
    (Folder::Archive, "Archive".into())
}

/// The away reply as the filter settings show it, from JMAP's automatic
/// reply (whose dates are UTC date-times; the settings keep days).
fn vacation_state(reply: &jmap::VacationResponse) -> sieve::State {
    let day = |d: &Option<String>| d.as_deref().and_then(|d| d.get(..10)).map(str::to_owned);
    sieve::State {
        filters: sieve::Filters {
            rules: Vec::new(),
            vacation: sieve::Vacation {
                on: reply.is_enabled,
                subject: reply.subject.clone().unwrap_or_default(),
                body: reply.text_body.clone().unwrap_or_default(),
                days: 7,
                from: day(&reply.from_date),
                until: day(&reply.to_date),
                html: reply.html_body.clone().filter(|h| !h.trim().is_empty()),
                html_for: reply
                    .html_body
                    .as_ref()
                    .filter(|h| !h.trim().is_empty())
                    .and(reply.text_body.clone())
                    .unwrap_or_default(),
                ..Default::default()
            },
            include: None,
            raw: None,
            server_reply_off: false,
            mailbox_ids: Default::default(),
        },
        // What the settings offer for it: the reply, between two dates.
        extensions: vec!["vacation".into(), "date".into(), "relational".into()],
        other_active: None,
        active: reply.is_enabled,
        vacation_only: true,
        ..Default::default()
    }
}
/// JMAP's automatic reply for the away reply in the settings: from the
/// start of its first day until the end of its last, in UTC.
fn vacation_response(v: &sieve::Vacation) -> jmap::VacationResponse {
    let valid = |d: &Option<String>| {
        d.as_deref()
            .filter(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok())
            .map(str::to_owned)
    };
    jmap::VacationResponse {
        is_enabled: v.on,
        from_date: valid(&v.from).map(|d| format!("{d}T00:00:00Z")),
        to_date: valid(&v.until).map(|d| format!("{d}T23:59:59Z")),
        subject: Some(v.subject.clone()).filter(|s| !s.trim().is_empty()),
        text_body: Some(v.body.clone()),
        // The formatted reply stays while its text does; a text changed
        // here gets HTML made from it, so both say the same.
        html_body: v.html.as_ref().map(|html| {
            if v.body == v.html_for {
                html.clone()
            } else {
                html_of_text(&v.body)
            }
        }),
    }
}
/// Plain text as HTML: escaped, paragraphs at blank lines, line breaks.
pub(super) fn html_of_text(text: &str) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace("\r\n", "\n");
    escaped
        .split("\n\n")
        .filter(|p| !p.trim().is_empty())
        .map(|p| format!("<p>{}</p>", p.trim_matches('\n').replace('\n', "<br>")))
        .collect()
}

/// The IMAP folders `imap` (as listed: names in the server's own form,
/// each with its leaf name and depth) as the same JMAP server lists them
/// (`places`): (IMAP name, JMAP path) for each found under another name.
/// A folder is the same where its path matches with the hierarchy
/// delimiter taken as `/` and a personal namespace's `INBOX.` taken off
/// (Cyrus keeps folders inside INBOX), case aside.
fn imap_to_jmap_paths(imap: &[RemoteFolder], places: &[Place]) -> Vec<(String, String)> {
    let delimiter_of = |f: &RemoteFolder| -> Option<char> {
        if f.depth == 0 || f.label.is_empty() || !f.name.ends_with(&f.label) {
            return None;
        }
        f.name[..f.name.len() - f.label.len()].chars().next_back()
    };
    let mut counts: HashMap<char, usize> = HashMap::new();
    for d in imap.iter().filter_map(delimiter_of) {
        *counts.entry(d).or_default() += 1;
    }
    let delimiter = counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map_or('/', |(d, _)| d);
    let own: Vec<&Place> = places
        .iter()
        .filter(|p| p.folder.is_none() && !p.collection)
        .collect();
    let mut out = Vec::new();
    for f in imap {
        let mut name = f.name.as_str();
        let inbox = format!("INBOX{delimiter}");
        if name.len() > inbox.len() && name[..inbox.len()].eq_ignore_ascii_case(&inbox) {
            name = &name[inbox.len()..];
        }
        let wanted: String = name.split(delimiter).collect::<Vec<_>>().join("/");
        let found = own
            .iter()
            .find(|p| p.path == wanted)
            .or_else(|| own.iter().find(|p| p.path.eq_ignore_ascii_case(&wanted)));
        if let Some(p) = found
            && p.path != f.name
        {
            out.push((f.name.clone(), p.path.clone()));
        }
    }
    out
}

/// Where a JMAP session an IMAP server named (GETJMAPACCESS) is: its host
/// and port, where the account's password may go there: https, within the
/// IMAP server's registrable domain (as sign-in redirects are), and no
/// credentials in the address.
fn jmap_access_target(imap_host: &str, url: &str) -> Result<(String, u16)> {
    let at = url::Url::parse(url)?;
    let imap = url::Url::parse(&format!("https://{imap_host}/"))?;
    let host = at.host_str().unwrap_or_default().to_owned();
    ensure!(
        at.scheme() == "https"
            && !host.is_empty()
            && jmap::session_redirect_allowed(&imap, &at).is_ok()
            && at.username().is_empty()
            && at.password().is_none(),
        t!("manage-jmap-the-jmap-server-is-elsewhere", host = host)
    );
    Ok((host, at.port_or_known_default().unwrap_or(443)))
}

fn jmap_remote(id: &str) -> RemoteDraft {
    RemoteDraft {
        mailbox: format!("jmap:{id}"),
        validity: 0,
        uid: 0,
    }
}
/// A JMAP draft, as a `RemoteDraft` (which IMAP fills with its mailbox,
/// UIDVALIDITY and UID): the message's id, after `jmap:`.
fn jmap_draft(r: &RemoteDraft) -> Option<&str> {
    r.mailbox.strip_prefix("jmap:")
}

/// The JMAP message id of one of our rows.
pub(super) fn jmap_id<'a>(a: &Account, m: &'a Mail) -> Option<&'a str> {
    m.id.strip_prefix(&a.id)?.strip_prefix(":jmap:")
}
pub(super) fn row_id(a: &Account, id: &str) -> String {
    format!("{}:jmap:{id}", a.id)
}
fn ids(a: &Account, mails: &[Mail]) -> Vec<String> {
    mails
        .iter()
        .filter_map(|m| jmap_id(a, m).map(str::to_owned))
        .collect()
}
fn bracketed(id: &str) -> String {
    format!("<{}>", id.trim().trim_matches(['<', '>']))
}

/// A mailbox's last synchronization: the Email state it was read in.
#[derive(serde::Serialize, serde::Deserialize)]
struct Synced {
    state: String,
    days: u32,
    /// The mailbox query's state then (Email/queryChanges), where the
    /// server keeps one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    query_state: String,
}

/// `PINNED_KEYWORD` as JMAP spells keywords (RFC 8621 §4.1.1: IMAP's,
/// in lower case).
const PINNED: &str = "$pinned";

/// The patch that makes a change to one message.
fn patch_for(places: &[Place], change: &Change) -> Result<Map<String, Value>> {
    let mut p = Map::new();
    let mut keyword = |k: &str, on: bool| {
        p.insert(
            format!("keywords/{k}"),
            if on { Value::Bool(true) } else { Value::Null },
        );
    };
    match change {
        Change::Read(read) => keyword("$seen", *read),
        Change::Star(star) => {
            keyword("$flagged", *star);
            // RFC 9979 §3.2: its flag's color goes with it.
            if !star {
                for (k, on) in crate::manage::keywords::jmap_patch(
                    crate::manage::keywords::Keywords::NONE,
                    crate::manage::keywords::Keywords::FLAG_COLOR,
                ) {
                    keyword(&k, on);
                }
            }
        }
        Change::Pin(pin) => keyword(PINNED, *pin),
        Change::Keywords { add, remove } => {
            for (k, on) in crate::manage::keywords::jmap_patch(*add, *remove) {
                keyword(&k, on);
            }
        }
        Change::Mark(Mark::Answered) => keyword("$answered", true),
        Change::Mark(Mark::Forwarded) => keyword("$forwarded", true),
        Change::Mark(Mark::ReceiptHandled) => keyword("$mdnsent", true),
        Change::Label(name, add) => {
            let k = keyword_of(name)?;
            keyword(&k, *add);
        }
        Change::Move(folder) => {
            ensure!(
                !folder.is_virtual() && *folder != Folder::Other,
                t!("manage-jmap-mail-cant-be-moved-to", label = folder.label())
            );
            let id = mailbox_id(places, &Mailbox::Standard(*folder))?;
            p.insert("mailboxIds".into(), json!({ id: true }));
        }
        Change::MoveTo(name) => {
            let id = mailbox_id(places, &Mailbox::Remote(name.clone()))?;
            p.insert("mailboxIds".into(), json!({ id: true }));
        }
    }
    Ok(p)
}
/// A label as a JMAP keyword: an IMAP atom, which servers keep in lower case.
fn keyword_of(label: &str) -> Result<String> {
    Ok(keyword(label)?.to_ascii_lowercase())
}

impl Backend {
    /// The account's JMAP session, signed in on first use, then kept; with
    /// browser sign-in, until its access token is about to expire, when
    /// the token is renewed (`credentials`) and the session opened again.
    fn jmap_session(&self, a: &Account) -> Result<Arc<Session>> {
        let _route = crate::sync::proxy::scope(&a.id);
        let now = chrono::Utc::now().timestamp();
        // A session the server says changed (`stale`) is read again.
        if let Some((s, expires)) = self.jmap.lock().unwrap().get(&a.id)
            && (*expires == 0 || *expires > now + 120)
            && !s.stale()
        {
            return Ok(s.clone());
        }
        let secret = self.credentials(a)?;
        let session = Arc::new(self.open_jmap(a, &secret)?);
        let expires = if a.oauth { secret.expires_at } else { 0 };
        self.jmap
            .lock()
            .unwrap()
            .insert(a.id.clone(), (session.clone(), expires));
        Ok(session)
    }
    /// Whether the JMAP account `id`'s server has a directory of people
    /// (JMAP Principals, RFC 9670), by which calendars and address books
    /// are shared (§3) and people found, as far as known without asking
    /// it: where no session is open yet, it's assumed to, and what's asked
    /// of it says so if not. Never touches the network.
    pub(crate) fn jmap_has_directory(&self, id: &str) -> bool {
        self.jmap
            .lock()
            .unwrap()
            .get(id)
            .is_none_or(|(s, _)| s.principals_account().is_some())
    }
    /// Signs in with the account's password, or its access token.
    /// RFC 8620 §2.2: the session resource's address after the redirects
    /// of the last sign-in is kept, so later ones start there. Where it no
    /// longer works, the entered server's well-known address is tried.
    fn open_jmap(&self, a: &Account, secret: &Secret) -> Result<Session> {
        let _route = crate::sync::proxy::scope(&a.id);
        let entered = crate::sync::jmap::session_url(&a.incoming_host, a.incoming_port);
        let key = format!("jmap_session_url:{}:{entered}", a.id);
        let saved = self
            .store
            .preference(&key)
            .filter(|u| !u.is_empty() && *u != entered);
        let open = |start: &str| -> Result<Session> {
            if a.oauth {
                Session::open_token(
                    start,
                    &secret.access_token,
                    secret.dpop_key(),
                    &a.jmap_account,
                    self.token_tls(a, secret)?,
                )
            } else {
                Session::open_at(
                    start,
                    a.login(),
                    &secret.password,
                    &a.jmap_account,
                    self.account_tls(a)?,
                )
            }
        };
        let session = match saved.as_deref().map(open) {
            Some(Ok(s)) => s,
            Some(Err(e)) if e.downcast_ref::<AccessFailure>().is_some() => return Err(e),
            _ => open(&entered)?,
        };
        if saved.as_deref() != Some(session.resource_url()) {
            let kept = if session.resource_url() == entered {
                ""
            } else {
                session.resource_url()
            };
            let _ = self.store.set_preference(&key, kept);
        }
        Ok(session)
    }
    /// Moves an IMAP account to the JMAP server its IMAP server names for
    /// the same mailbox (GETJMAPACCESS, RFC 9698): the same account, its
    /// settings, rules and signatures kept, now reached over JMAP with the
    /// same sign-in. The mail cached over IMAP is forgotten and listed
    /// again (its messages have other ids now); drafts are kept and upload
    /// anew. Refused while changes made offline still wait for the IMAP
    /// server, and for a JMAP server outside the IMAP server's domain,
    /// which the password would go to.
    pub fn switch_to_jmap(
        &self,
        a: &Account,
        cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<Account> {
        ensure!(
            a.imap() && a.provider != Provider::Jmap,
            t!("manage-jmap-only-imap-accounts-move-to-jmap")
        );
        ensure!(
            !a.kerberos,
            t!("manage-jmap-kerberos-accounts-stay-on-imap")
        );
        ensure!(
            self.queued_messages(&a.id) == 0,
            t!("manage-jmap-changes-made-offline-wait-for-the-imap-server")
        );
        let url = self
            .jmap_access(a)?
            .with_context(|| t!("manage-jmap-the-imap-server-names-no-jmap-server"))?;
        let (host, port) = jmap_access_target(&a.incoming_host, &url)?;
        let next = Account {
            provider: Provider::Jmap,
            incoming_host: host.clone(),
            incoming_port: port,
            incoming_starttls: false,
            jmap_account: String::new(),
            // A browser sign-in is made anew with the JMAP server's own
            // registration (`reconnect`).
            client_id: if a.oauth {
                String::new()
            } else {
                a.client_id.clone()
            },
            client_secret: String::new(),
            ..a.clone()
        };
        // Where the IMAP server said the session is, rather than the
        // well-known address (`open_jmap`).
        let entered = jmap::session_url(&host, port);
        let key = format!("jmap_session_url:{}:{entered}", a.id);
        if url != entered {
            self.store.set_preference(&key, &url)?;
        }
        let password = if a.oauth {
            String::new()
        } else {
            self.credentials(a)?.password
        };
        let saved = match self.reconnect(&next, password, cancel) {
            Ok(saved) => saved,
            Err(e) => {
                let _ = self.store.remove_preference(&key);
                return Err(e);
            }
        };
        let imap_folders = self.store.listed_folders(&a.id);
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.jmap.lock().unwrap().remove(&a.id);
        self.forget_reached_mail(&saved)?;
        // What names the IMAP folders (cleanup rules, favorites, virtual
        // folders, offline choices, snoozed mail) names the same folders
        // over JMAP. Not worth failing the switch over: the folders are
        // still there, under their JMAP names.
        if let Ok(places) = self.with_jmap(&saved, |s| self.jmap_places(&saved, s, true)) {
            let moved = imap_to_jmap_paths(&imap_folders, &places);
            let _ = self.follow_switched_folders(&saved, &moved);
        }
        Ok(saved)
    }
    /// After a switch to JMAP: what named the IMAP folders `moved` from
    /// (old, new) now names them by their JMAP paths.
    fn follow_switched_folders(&self, a: &Account, moved: &[(String, String)]) -> Result<()> {
        if moved.is_empty() {
            return Ok(());
        }
        self.store.rename_remotes(&a.id, moved)?;
        let mut retention = super::retention::RetentionSettings::load(&self.store);
        if retention.follow_renames(&a.id, moved) {
            retention.save(&self.store)?;
        }
        crate::manage::offline_policy::follow_renames(&self.store, &a.id, moved)?;
        let mut snoozed = self.snoozed(&a.id);
        let mut changed = false;
        for s in &mut snoozed {
            if let Some((_, new)) = moved.iter().find(|(old, _)| *old == s.folder) {
                s.folder = new.clone();
                changed = true;
            }
        }
        if changed {
            self.save_snoozed(None, &a.id, &snoozed)?;
        }
        Ok(())
    }
    /// Whether `a`'s JMAP server keeps files (draft-ietf-jmap-filenode),
    /// as far as known without asking it: from the session open, if any.
    pub fn jmap_keeps_files(&self, a: &Account) -> bool {
        a.provider == Provider::Jmap
            && self
                .jmap
                .lock()
                .unwrap()
                .get(&a.id)
                .is_some_and(|(s, _)| s.file_account().is_some())
    }
    /// Keeps attachment `part` of `m` as a file on its JMAP account's
    /// server (draft-ietf-jmap-filenode), in its Mail Attachments
    /// directory: read from Picacho's copy as it uploads, never whole in
    /// memory.
    pub fn save_attachment_to_server(
        &self,
        a: &Account,
        m: &Mail,
        part: usize,
    ) -> Result<jmap::SavedFile> {
        let attachment = m
            .attachments()
            .iter()
            .find(|x| x.part == part)
            .cloned()
            .with_context(|| t!("manage-backend-attachment-not-found"))?;
        let path = self.attachment_file(a, m, part, &attachment.name)?;
        let (reader, len) = crate::manage::sealed_files::reader(&path)?;
        self.with_jmap(a, |s| {
            s.save_file(&attachment.name, &attachment.mime, reader, len)
        })
    }
    /// The newest files `a`'s JMAP server keeps, to attach from.
    pub fn jmap_server_files(&self, a: &Account) -> Result<Vec<jmap::ServerFile>> {
        self.with_jmap(a, |s| s.recent_files())
    }
    /// Attaches a file `a`'s JMAP server keeps to draft `draft`: copied
    /// among the draft's own files (sealed where the database is), which
    /// last as long as it does. Returns the file.
    pub fn attach_server_file(
        &self,
        a: &Account,
        draft: &str,
        file: &jmap::ServerFile,
    ) -> Result<std::path::PathBuf> {
        let bytes = self.with_jmap(a, |s| s.file_bytes(file))?;
        self.save_pasted(draft, &file.name, &bytes)
    }
    /// The name the server's session gives the account (its address, on
    /// most servers), for a browser sign-in that didn't say.
    pub(super) fn jmap_username(&self, a: &Account, secret: &Secret) -> Result<String> {
        Ok(self.open_jmap(a, secret)?.username().to_owned())
    }
    /// Runs `work` with the account's session; a refused sign-in drops it,
    /// so the next try signs in again.
    pub(crate) fn with_jmap<T>(
        &self,
        a: &Account,
        work: impl FnOnce(&Session) -> Result<T>,
    ) -> Result<T> {
        let _route = crate::sync::proxy::scope(&a.id);
        let session = self.jmap_session(a)?;
        let result = work(&session);
        if let Err(e) = &result {
            if e.downcast_ref::<AccessFailure>().is_some() {
                self.jmap.lock().unwrap().remove(&a.id);
            }
            // 429 or 503: background work pauses, as for IMAP.
            self.note_limit(a, e);
        }
        result
    }
    /// The other JMAP accounts with mail that `a`'s sign-in reaches (shared
    /// with it), not added yet: (id at the server, name).
    pub fn jmap_shared(&self, a: &Account) -> Result<Vec<(String, String)>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-accounts-are-shared-this")
        );
        let added: Vec<String> = self
            .store
            .accounts()?
            .into_iter()
            .filter(|o| o.credentials_of == a.id)
            .map(|o| o.jmap_account)
            .collect();
        let owner = if a.credentials_of.is_empty() {
            a.id.as_str()
        } else {
            a.credentials_of.as_str()
        };
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            Ok(s.other_accounts()
                .into_iter()
                .filter(|(id, _)| !added.contains(id) && owner == a.id)
                .collect())
        })
    }
    /// Adds the JMAP account `jmap_id` (`name`) shared with `owner`'s
    /// sign-in, as an account of its own that signs in as `owner` does.
    pub fn add_jmap_shared(&self, owner: &Account, jmap_id: &str, name: &str) -> Result<Account> {
        ensure!(
            owner.provider == Provider::Jmap && owner.credentials_of.is_empty(),
            t!("manage-jmap-only-a-jmap-accounts-own-sign")
        );
        ensure!(
            !self
                .store
                .accounts()?
                .iter()
                .any(|o| o.credentials_of == owner.id && o.jmap_account == jmap_id),
            t!("manage-jmap-this-shared-account-is-already-added")
        );
        let mut shared = owner.clone();
        shared.id = uuid::Uuid::new_v4().to_string();
        shared.jmap_account = jmap_id.to_owned();
        shared.credentials_of = owner.id.clone();
        shared.name = name.to_owned();
        shared.nickname = String::new();
        shared.identities = Vec::new();
        shared.server_send_later = false;
        // It must open before it's added.
        self.with_jmap(&shared, |s| s.reload_mailboxes().map(drop))?;
        self.store.save_account(&shared)?;
        Ok(shared)
    }
    /// Signs in to check the account (adding or reconnecting it): its
    /// folders are read, or, for an account without mail (a server's
    /// calendars, contacts or task lists alone), Core/echo is asked.
    pub(super) fn check_jmap(&self, a: &Account, secret: &Secret) -> Result<()> {
        let _route = crate::sync::proxy::scope(&a.id);
        let s = self.open_jmap(a, secret)?;
        if s.has_mail() {
            s.reload_mailboxes()?;
        } else {
            s.echo()?;
        }
        Ok(())
    }
    /// The account's folders; none for an account without mail.
    pub(super) fn jmap_places(&self, a: &Account, s: &Session, reload: bool) -> Result<Vec<Place>> {
        if !s.has_mail() {
            if reload {
                let _ = self.store.save_folders(&a.id, &[]);
            }
            return Ok(Vec::new());
        }
        let mailboxes = if reload {
            s.reload_mailboxes()?
        } else {
            s.mailboxes()?
        };
        let places = places(&mailboxes);
        if reload {
            let _ = self.store.save_folders(&a.id, &remote_folders(&places));
        }
        Ok(places)
    }

    /// A row for a listed message: the cached one with its flags, folder
    /// and labels brought up to date, or a new one from the listing.
    fn jmap_mail(
        &self,
        a: &Account,
        places: &[Place],
        e: &Email,
        pre: Option<&Prefetched>,
    ) -> Result<Mail> {
        let id = row_id(a, &e.id);
        let (folder, remote) = location(e, places);
        let first = e.from.as_ref().and_then(|f| f.first());
        let mut mail = match Prefetched::cached(pre, &self.store, &id)? {
            Some(cached) => cached,
            None => {
                let mut m = Mail {
                    id,
                    account: a.id.as_str().into(),
                    from: first
                        .map(|f| f.email().to_owned())
                        .unwrap_or_default()
                        .into(),
                    sender: first
                        .map(|f| {
                            if f.name().is_empty() {
                                f.email().to_owned()
                            } else {
                                f.name().to_owned()
                            }
                        })
                        .unwrap_or_default()
                        .into(),
                    to: jmap::addresses(&e.to).into(),
                    reply_to: jmap::addresses(&e.reply_to).into(),
                    subject: e.subject.clone().unwrap_or_default(),
                    snippet: e.preview.clone().unwrap_or_default(),
                    date: e.time(),
                    message_id: e
                        .message_id
                        .as_ref()
                        .and_then(|ids| ids.first())
                        .map(|id| bracketed(id))
                        .unwrap_or_default(),
                    has_attachments: e.has_attachment,
                    list_unsubscribe: e.unsubscribe().into(),
                    one_click: e
                        .list_unsubscribe_post
                        .as_deref()
                        .is_some_and(|p| p.to_ascii_lowercase().contains("one-click")),
                    ..Default::default()
                };
                if let Some(auto) = e.auto_submitted.as_deref().map(str::trim) {
                    m.set_automatic(!auto.is_empty() && !auto.eq_ignore_ascii_case("no"));
                }
                m.set_priority(crate::sync::mime::priority_of(&|name| {
                    e.priority_header(name)
                }));
                e.set_sender_fields(&mut m);
                let references = e.references.as_ref().or(e.in_reply_to.as_ref());
                if let Some(refs) = references {
                    m.set_references(
                        refs.iter()
                            .map(|r| bracketed(r))
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
                if let Some(to) = e
                    .receipt_to
                    .as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                {
                    m.set_receipt_to(to);
                }
                if let Some(to) = e.delivered_to.as_deref() {
                    m.set_delivered_to(crate::sync::mime::delivered_address(to));
                }
                m.set_spam_report(crate::manage::junk::from_headers(&|name| {
                    e.spam_header(name)
                }));
                m.set_sender_auth(
                    e.authentication_results
                        .as_ref()
                        .and_then(|all| all.first())
                        .and_then(|first| crate::sync::mime::sender_authenticated(&m.from, first)),
                );
                m
            }
        };
        if mail.date <= 0 {
            mail.date = e.time();
        }
        // RFC 9219: the server's verdict, which may change (a certificate
        // revoked since), kept fresh with each listing.
        // What was wrong with a signature that failed follows on lines of
        // its own.
        let mut status = e.smime_status.clone().unwrap_or_default();
        for problem in e.smime_errors.iter().flatten() {
            status.push('\n');
            status.push_str(problem.trim());
        }
        mail.set_smime_status(status);
        // What it was when delivered, which a later check may differ from,
        // and when that later check was.
        let verified_at = e
            .smime_verified_at
            .as_deref()
            .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
            .map_or(0, |t| t.timestamp());
        mail.set_smime_at_delivery(
            e.smime_status_at_delivery.as_deref().unwrap_or_default(),
            verified_at,
        );
        mail.set_cc(jmap::addresses(&e.cc));
        mail.set_bcc(jmap::addresses(&e.bcc));
        if !e.thread_id.is_empty() {
            mail.set_thread_id(format!("jmap:{}", e.thread_id));
        }
        mail.folder = folder;
        mail.remote_folder = remote.into();
        mail.unread = !e.has_keyword("$seen");
        mail.starred = e.has_keyword("$flagged");
        mail.set_pinned(e.has_keyword(PINNED));
        mail.answered = e.has_keyword("$answered");
        mail.forwarded = e.has_keyword("$forwarded");
        mail.mdn_sent = e.has_keyword("$mdnsent");
        // RFC 9979 §4.1: `hasAttachment` already says what its keywords do.
        crate::manage::keywords::read(
            &mut mail,
            crate::manage::keywords::Keywords::from_names(
                e.keywords
                    .iter()
                    .filter(|(_, on)| **on)
                    .map(|(k, _)| k.as_str()),
            ),
            None,
        );
        mail.size = u32::try_from(e.size).unwrap_or(u32::MAX);
        let mut labels: Vec<String> = e
            .keywords
            .iter()
            .filter(|(k, on)| **on && label_keyword(k))
            .map(|(k, _)| k.clone())
            .collect();
        labels.sort();
        mail.set_labels(labels);
        Ok(mail)
    }

    fn jmap_state_key(a: &Account, mailbox: &Mailbox) -> String {
        format!("jmap_state:{}:{}", a.id, mailbox.key())
    }

    /// Brings a mailbox up to date: when nothing changed since its last
    /// sync, that is one short request; otherwise its newest `limit`
    /// messages are listed, and cached ones that weren't are asked about
    /// again (moved elsewhere, or deleted).
    pub(super) fn sync_jmap(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        limit: usize,
    ) -> Result<Vec<Mail>> {
        // Drafts are kept on this computer, as with IMAP accounts.
        if mailbox.folder() == Folder::Drafts {
            return Ok(vec![]);
        }
        // Changes made while offline reach the server before anything is read.
        self.replay_offline_jmap(a)?;
        let key = Self::jmap_state_key(a, mailbox);
        self.with_jmap(a, |s| {
            if !s.has_mail() {
                return Ok(Vec::new());
            }
            let saved: Option<Synced> = self
                .store
                .preference(&key)
                .and_then(|v| serde_json::from_str(&v).ok())
                .filter(|v: &Synced| v.days == a.sync.days && !v.state.is_empty());
            if let Some(saved) = &saved
                && let Some(changes) = s.changes(&saved.state)?
                && changes.is_empty()
                && !changes.has_more
            {
                // Nothing changed anywhere in the account.
                return self.store.newest(&a.id, mailbox.clone(), limit);
            }
            let places = self.jmap_places(a, s, true)?;
            let filter = filter_for(
                &places,
                mailbox,
                a.sync.days,
                chrono::Utc::now().timestamp(),
            )?;
            // What changed in this mailbox's listing since (Email/
            // queryChanges): those added are read and those removed asked
            // about, rather than the newest listed again.
            if let Some(saved) = saved.as_ref().filter(|s| !s.query_state.is_empty())
                && let Some(changes) = s.query_changes(&filter, &saved.query_state, None)?
                && changes.added.len() + changes.removed.len() <= PAGE
            {
                let added: Vec<String> = changes.added.iter().map(|(id, _)| id.clone()).collect();
                let mut rows = Vec::new();
                let emails = s.emails(&added)?;
                let pre = Prefetched::new(
                    &self.store,
                    emails.iter().map(|e| row_id(a, &e.id)).collect(),
                )?;
                for e in &emails {
                    rows.push(self.jmap_mail(a, &places, e, Some(&pre))?);
                }
                // Removed from this mailbox's results: moved elsewhere
                // (asked again, to update the row) or gone.
                if !changes.removed.is_empty() {
                    let current = s.emails(&changes.removed)?;
                    let still: HashSet<String> = current.iter().map(|e| row_id(a, &e.id)).collect();
                    let pre = Prefetched::new(
                        &self.store,
                        current.iter().map(|e| row_id(a, &e.id)).collect(),
                    )?;
                    for e in &current {
                        rows.push(self.jmap_mail(a, &places, e, Some(&pre))?);
                    }
                    let gone: Vec<String> = changes
                        .removed
                        .iter()
                        .map(|id| row_id(a, id))
                        .filter(|id| !still.contains(id))
                        .collect();
                    if !gone.is_empty() {
                        self.store.delete_ids(&a.id, &gone)?;
                    }
                }
                // Flags of what stayed: Email/changes said which changed.
                if let Some(c) = s.changes(&saved.state)?.filter(|c| !c.has_more) {
                    let listed: HashSet<String> = rows.iter().map(|m| m.id.clone()).collect();
                    let updated: Vec<String> = c
                        .updated
                        .into_iter()
                        .filter(|id| !listed.contains(&row_id(a, id)))
                        .filter(|id| self.store.has_message(&row_id(a, id)).unwrap_or(false))
                        .collect();
                    let emails = s.emails(&updated)?;
                    let pre = Prefetched::new(
                        &self.store,
                        emails.iter().map(|e| row_id(a, &e.id)).collect(),
                    )?;
                    for e in &emails {
                        rows.push(self.jmap_mail(a, &places, e, Some(&pre))?);
                    }
                    self.store.save_messages(&rows)?;
                    self.store.set_preference(
                        &key,
                        &serde_json::to_string(&Synced {
                            state: c.new_state,
                            days: a.sync.days,
                            query_state: changes.new_state,
                        })?,
                    )?;
                    return self.store.newest(&a.id, mailbox.clone(), limit);
                }
            }
            let mut listed: Vec<Email> = Vec::new();
            let mut state = String::new();
            let mut query_state = String::new();
            let mut complete = false;
            while listed.len() < limit {
                let want = (limit - listed.len()).min(PAGE);
                let after = listed.last().map(|e| e.id.as_str());
                let page = s.query_after(&filter, after, listed.len(), want, false)?;
                if state.is_empty() {
                    state = page.state.clone();
                    query_state = page.query_state.clone();
                }
                let short = page.emails.len() < want;
                listed.extend(page.emails);
                if short {
                    complete = true;
                    break;
                }
            }
            let mut rows = Vec::with_capacity(listed.len());
            let pre = Prefetched::new(
                &self.store,
                listed.iter().map(|e| row_id(a, &e.id)).collect(),
            )?;
            for e in &listed {
                rows.push(self.jmap_mail(a, &places, e, Some(&pre))?);
            }
            // What the cache has here that wasn't listed: within the listed
            // range (or anywhere, when the whole mailbox was listed), it has
            // moved or gone.
            let oldest = listed
                .iter()
                .map(Email::time)
                .filter(|&t| t > 0)
                .min()
                .unwrap_or(i64::MIN);
            let listed_ids: HashSet<&str> = rows.iter().map(|m| m.id.as_str()).collect();
            // Only their ids are needed: without bodies, every sync no
            // longer reads (and parses) the whole cached mailbox's text.
            let unlisted: Vec<Mail> = self
                .store
                .cached_since(
                    &a.id,
                    mailbox.clone(),
                    if complete { i64::MIN } else { oldest },
                )?
                .into_iter()
                .filter(|m| jmap_id(a, m).is_some() && !listed_ids.contains(m.id.as_str()))
                .filter(|m| complete || m.date >= oldest)
                .collect();
            if !unlisted.is_empty() {
                let current = s.emails(&ids(a, &unlisted))?;
                let still: HashSet<String> = current.iter().map(|e| row_id(a, &e.id)).collect();
                let pre = Prefetched::new(
                    &self.store,
                    current.iter().map(|e| row_id(a, &e.id)).collect(),
                )?;
                for e in &current {
                    rows.push(self.jmap_mail(a, &places, e, Some(&pre))?);
                }
                let gone: Vec<String> = unlisted
                    .iter()
                    .map(|m| m.id.clone())
                    .filter(|id| !still.contains(id))
                    .collect();
                if !gone.is_empty() {
                    self.store.delete_ids(&a.id, &gone)?;
                    let gone: HashSet<&String> = gone.iter().collect();
                    self.readable
                        .lock()
                        .unwrap()
                        .retain(|id, _| !gone.contains(id));
                }
            }
            self.store.save_messages(&rows)?;
            if !state.is_empty() {
                self.store.set_preference(
                    &key,
                    &serde_json::to_string(&Synced {
                        state,
                        days: a.sync.days,
                        query_state,
                    })?,
                )?;
            }
            self.store.newest(&a.id, mailbox.clone(), limit)
        })
    }

    /// Lists `batch` more of a mailbox's messages beyond those cached,
    /// newest first.
    pub(super) fn catalog_jmap(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        batch: usize,
    ) -> Result<Catalog> {
        self.with_jmap(a, |s| {
            if !s.has_mail() {
                return Ok(Catalog {
                    cataloged: 0,
                    total: 0,
                    added: Vec::new(),
                    layout: None,
                });
            }
            let places = self.jmap_places(a, s, false)?;
            let filter = filter_for(
                &places,
                mailbox,
                a.sync.days,
                chrono::Utc::now().timestamp(),
            )?;
            let cached = self.store.count_messages(&a.id, mailbox.clone())?;
            let mut position = cached;
            let mut added = Vec::new();
            let mut total = None;
            let mut ended = false;
            // The last message listed, where the next page starts after.
            let mut last: Option<String> = None;
            // Pages already cached (messages arrived or went since) are
            // passed over, a few at a time, until new ones turn up.
            for _ in 0..8 {
                // A sync or an opened message is waiting: let it go first.
                if !added.is_empty() && self.someone_waiting(&a.id) {
                    break;
                }
                let want = batch.clamp(1, PAGE);
                let page =
                    s.query_after(&filter, last.as_deref(), position, want, total.is_none())?;
                total = total.or(page.total);
                let short = page.emails.len() < want;
                position += page.emails.len();
                if let Some(e) = page.emails.last() {
                    last = Some(e.id.clone());
                }
                for e in &page.emails {
                    if !self.store.has_message(&row_id(a, &e.id))? {
                        added.push(self.jmap_mail(a, &places, e, None)?);
                    }
                }
                if short {
                    ended = true;
                    break;
                }
                if added.len() >= batch {
                    break;
                }
            }
            self.store.save_messages(&added)?;
            let cataloged = cached + added.len();
            let total = total.unwrap_or(cataloged);
            let done = ended || added.is_empty();
            Ok(Catalog {
                cataloged: if done {
                    total.max(cataloged)
                } else {
                    cataloged
                },
                total: if done { total.max(cataloged) } else { total },
                added,
                layout: None,
            })
        })
    }

    /// Downloads one message's source and caches it.
    pub(super) fn download_jmap(&self, a: &Account, m: &Mail) -> Result<Vec<u8>> {
        let id =
            jmap_id(a, m).with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?;
        let raw = self.with_jmap(a, |s| s.source(id, large::MAX_DOWNLOAD))?;
        self.note_traffic(a, raw.len());
        self.store.save_raw(&m.id, &raw)?;
        Ok(raw)
    }

    /// A message too large to download whole: its text is read alone, and
    /// each attachment downloads when it is saved (`jmap_attachment`).
    pub(super) fn read_jmap_parts(&self, a: &Account, m: &Mail) -> Result<Mail> {
        let id =
            jmap_id(a, m).with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?;
        let parts = self.with_jmap(a, |s| s.parts(id))?;
        let mut next = m.clone();
        // Multilingual: kept to say so (`text_only_row` has it read whole).
        next.set_languages(
            parts
                .languages
                .iter()
                .map(|tag| LanguageVersion {
                    tag: tag.clone(),
                    ..LanguageVersion::default()
                })
                .collect(),
        );
        next.body = Some(if parts.text.is_empty() {
            html_to_text(&parts.html)
        } else {
            parts.text
        })
        .into();
        next.html = (!parts.html.is_empty()).then_some(parts.html).into();
        next.set_attachments(
            parts
                .attachments
                .into_iter()
                .enumerate()
                // Notes left where attachments were removed aren't ones.
                .filter(|(_, (_, _, _, mime))| !crate::sync::mime::strip::is_removed(mime))
                .map(|(i, (blob, name, size, mime))| Attachment {
                    name,
                    size,
                    mime,
                    part: 10_000 + i,
                    section: blob,
                    encoding: String::new(),
                })
                .collect(),
        );
        next.has_attachments = !next.attachments().is_empty();
        next.partial = true;
        Ok(next)
    }
    /// The text of a message read apart from its attachments.
    pub(super) fn jmap_text(&self, a: &Account, m: &Mail) -> Result<String> {
        let id =
            jmap_id(a, m).with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?;
        Ok(self.with_jmap(a, |s| s.parts(id))?.text)
    }
    /// A JMAP message's header block alone, for one too large to keep
    /// (where the server reads parts of blobs).
    pub fn jmap_header_block(&self, a: &Account, m: &Mail) -> Result<Option<Vec<u8>>> {
        if a.provider != Provider::Jmap {
            return Ok(None);
        }
        let id =
            jmap_id(a, m).with_context(|| t!("manage-jmap-this-message-isnt-from-this-jmap"))?;
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| s.header_block(id))
    }
    /// One attachment of a message too large to download whole.
    /// `jmap_attachment`, written to `out` as it downloads: up to the size
    /// of attachment a message too large to keep may have (`large::MAX_PART`),
    /// as it is never held whole in memory. Returns its size.
    pub(super) fn jmap_attachment_into(
        &self,
        a: &Account,
        attachment: &Attachment,
        out: &mut dyn std::io::Write,
    ) -> Result<u64> {
        self.with_jmap(a, |s| {
            s.download_to(
                &attachment.section,
                &attachment.name,
                &attachment.mime,
                large::MAX_PART,
                out,
            )
        })
    }
    pub(super) fn jmap_attachment(&self, a: &Account, attachment: &Attachment) -> Result<Vec<u8>> {
        self.with_jmap(a, |s| {
            s.download(
                &attachment.section,
                &attachment.name,
                &attachment.mime,
                large::MAX_DOWNLOAD,
            )
        })
    }

    /// Background downloads: up to `max` messages only listed so far.
    pub(super) fn download_batch_jmap(
        &self,
        a: &Account,
        max: usize,
        plan: &crate::manage::offline_policy::Plan,
    ) -> Result<usize> {
        let pending = self
            .store
            .missing_planned(&a.id, MAX_MESSAGE, max.min(20), plan)?;
        if pending.is_empty() {
            return Ok(0);
        }
        // Mail the server lists with attachments: its text alone now, the
        // attachments when it is opened (`Prefetch::Text`).
        let (mut pending, texts): (Vec<Mail>, Vec<Mail>) = pending
            .into_iter()
            .partition(|m| plan.prefetch_of(m) != Prefetch::Text || !m.has_attachments);
        let mut stored = 0;
        for m in texts {
            if stored > 0 && self.someone_waiting(&a.id) {
                return Ok(stored);
            }
            let next = self.read_jmap_parts(a, &m)?;
            match text_only_row(&m, next) {
                Some(row) => {
                    self.store.save_messages(std::slice::from_ref(&row))?;
                    stored += 1;
                }
                // Encrypted: read whole.
                None => pending.push(m),
            }
        }
        if pending.is_empty() {
            return Ok(stored);
        }
        let blobs = self.with_jmap(a, |s| s.blob_ids(&ids(a, &pending)))?;
        // Saved a few megabytes at a time, each in one transaction.
        let mut saving = self.store.source_batch();
        for m in pending {
            // Someone is opening a message: let them go first.
            if stored > 0 && self.someone_waiting(&a.id) {
                break;
            }
            let Some(blob) = jmap_id(a, &m).and_then(|id| blobs.get(id)) else {
                continue;
            };
            let raw = self.with_jmap(a, |s| {
                s.download(blob, "message.eml", "message/rfc822", MAX_MESSAGE)
            })?;
            self.note_traffic(a, raw.len());
            // The source and the row brought up to date in one transaction.
            let row = crate::sync::mime::parse_message_summary(
                &raw,
                a,
                &m.id,
                m.folder,
                &m.remote_folder,
                m.uid,
            )
            .ok()
            .map(|mut parsed| {
                let mut next = m.clone();
                next.has_attachments = !parsed.attachments().is_empty();
                next.set_attachments(parsed.take_attachments());
                if next.snippet.is_empty() {
                    next.snippet = std::mem::take(&mut parsed.snippet);
                }
                if next.references().is_empty() {
                    next.set_references(parsed.references());
                }
                if parsed.automatic() {
                    next.set_automatic(true);
                }
                next
            });
            saving.push(&m.id, raw, row)?;
            stored += 1;
        }
        saving.finish()?;
        Ok(stored)
    }

    /// Makes a change at the server: one Email/set for all the messages.
    pub(super) fn change_jmap(&self, a: &Account, current: &[Mail], change: &Change) -> Result<()> {
        self.change_jmap_since(a, current, change, None)
    }
    /// `change_jmap`, conditional on the Email state the messages were
    /// seen in (`ifInState`): `seen` where a queued change kept it, else
    /// their mailboxes' last sync's. A message moved elsewhere meanwhile
    /// isn't moved again from where it no longer is (`StateConflict`).
    pub(super) fn change_jmap_since(
        &self,
        a: &Account,
        current: &[Mail],
        change: &Change,
        seen: Option<&str>,
    ) -> Result<()> {
        if ids(a, current).is_empty() {
            return Ok(());
        }
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let patch = patch_for(&places, change)?;
            // A pin stays with its folder: a pinned message moved elsewhere
            // is unpinned in the same patch.
            let mut unpinning = patch.clone();
            if change.moves() {
                unpinning.insert(format!("keywords/{PINNED}"), Value::Null);
            }
            let (patch, unpinning) = (Value::Object(patch), Value::Object(unpinning));
            // One write per state the messages were seen in.
            for (state, mails) in self.by_seen_state(a, current, seen) {
                let mut expected = HashMap::new();
                let patches: Map<String, Value> = mails
                    .iter()
                    .filter_map(|m| {
                        let id = jmap_id(a, m)?.to_owned();
                        if let Ok(b) = mailbox_id(&places, &m.mailbox()) {
                            expected.insert(id.clone(), b);
                        }
                        let p = if m.pinned() { &unpinning } else { &patch };
                        Some((id, p.clone()))
                    })
                    .collect();
                s.update_if(patches, state.as_deref(), &expected)?;
            }
            Ok(())
        })
    }
    /// `mails` by the Email state they were seen in: `seen` for all where
    /// given, else the last sync's of each one's mailbox (none where it
    /// wasn't synced).
    fn by_seen_state<'a>(
        &self,
        a: &Account,
        mails: &'a [Mail],
        seen: Option<&str>,
    ) -> Vec<(Option<String>, Vec<&'a Mail>)> {
        if let Some(seen) = seen.filter(|s| !s.is_empty()) {
            return vec![(Some(seen.to_owned()), mails.iter().collect())];
        }
        let mut states: HashMap<String, Option<String>> = HashMap::new();
        let mut out: Vec<(Option<String>, Vec<&Mail>)> = Vec::new();
        for m in mails {
            let mailbox = m.mailbox();
            let state = states
                .entry(mailbox.key())
                .or_insert_with(|| self.jmap_seen_state(a, &mailbox))
                .clone();
            match out.iter_mut().find(|(s, _)| *s == state) {
                Some((_, list)) => list.push(m),
                None => out.push((state, vec![m])),
            }
        }
        out
    }
    /// The Email state `mailbox` was last synced in, where it was.
    pub(super) fn jmap_seen_state(&self, a: &Account, mailbox: &Mailbox) -> Option<String> {
        self.store
            .preference(&Self::jmap_state_key(a, mailbox))
            .and_then(|v| serde_json::from_str::<Synced>(&v).ok())
            .map(|v| v.state)
            .filter(|s| !s.is_empty())
    }
    /// The rows pinned at the server in `m`'s mailbox (`$pinned`), the
    /// newest `most` + 1 at most: enough to tell a full folder.
    pub(super) fn jmap_pinned_ids(
        &self,
        a: &Account,
        m: &Mail,
        most: usize,
    ) -> Result<std::collections::HashSet<String>> {
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let filter = json!({ "operator": "AND", "conditions": [
                { "inMailbox": mailbox_id(&places, &m.mailbox())? },
                { "hasKeyword": PINNED }
            ] });
            let ids = s.query_ids(&filter, 0, most.saturating_add(1).min(PAGE))?;
            Ok(ids.into_iter().map(|id| row_id(a, &id)).collect())
        })
    }
    /// Sends queued changes to the server, oldest first, as
    /// `replay_offline` does for IMAP. Callers hold the lock.
    pub(super) fn replay_offline_jmap(&self, a: &Account) -> Result<()> {
        self.replay_queue(&a.id, Some(a), |row| match row {
            offline::Queued::Change(q) => {
                self.change_jmap_since(a, &q.mails, &q.change, q.email_state.as_deref())
            }
            offline::Queued::Action(q) => self.apply_action_api(a, &q.action),
        })
    }

    /// Deletes messages for good at the server, while they're where they
    /// were seen: one moved elsewhere meanwhile stays there (`destroy_if`).
    pub(super) fn delete_jmap(&self, a: &Account, mails: &[Mail]) -> Result<()> {
        if !ids(a, mails).is_empty() {
            self.with_jmap(a, |s| {
                let places = self.jmap_places(a, s, false)?;
                for (state, group) in self.by_seen_state(a, mails, None) {
                    let mut expected = HashMap::new();
                    let ids: Vec<String> = group
                        .iter()
                        .filter_map(|m| {
                            let id = jmap_id(a, m)?.to_owned();
                            if let Ok(b) = mailbox_id(&places, &m.mailbox()) {
                                expected.insert(id.clone(), b);
                            }
                            Some(id)
                        })
                        .collect();
                    s.destroy_if(&ids, state.as_deref(), &expected)?;
                }
                Ok(())
            })?;
        }
        self.store.commit_changes(mails, true)
    }

    /// Deletes everything in Trash or Spam for good.
    pub(super) fn empty_jmap(&self, a: &Account, folder: Folder) -> Result<usize> {
        let mailbox = Mailbox::Standard(folder);
        let count = self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let target = mailbox_id(&places, &mailbox)?;
            let filter = json!({ "inMailbox": target });
            let mut count = 0;
            // Read before what it lists: a message moved out meanwhile
            // (restored elsewhere) is left where it went (`destroy_if`).
            let mut state = Some(s.state()?).filter(|st| !st.is_empty());
            // Bounded: a mailbox refilling as it empties can't keep this going.
            for _ in 0..1000 {
                let page = s.query_ids(&filter, 0, PAGE)?;
                if page.is_empty() {
                    break;
                }
                let expected: HashMap<String, String> =
                    page.iter().map(|id| (id.clone(), target.clone())).collect();
                state = s.destroy_if(&page, state.as_deref(), &expected)?;
                count += page.len();
            }
            Ok(count)
        })?;
        // Deleted where they are, without reading them.
        self.store.delete_mailbox(&a.id, mailbox)?;
        Ok(count)
    }

    /// A mailbox's messages in the server's order `by` (Email/query's
    /// `sort`, RFC 8621 §4.4.2: `from` and `to` by the name shown, else
    /// the address; `subject` without "Re:"; `size`), `descending` from Z
    /// to A or largest first, ties newest first: the ids of every message
    /// it has, listed here or not. `None` where the server doesn't sort so
    /// (its `emailQuerySortOptions`).
    pub(super) fn jmap_server_order(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        by: crate::sync::transport::SortBy,
        descending: bool,
    ) -> Result<Option<super::MailboxOrder>> {
        use crate::sync::transport::SortBy;
        let property = match by {
            SortBy::Sender => "from",
            SortBy::Recipient => "to",
            SortBy::Subject => "subject",
            SortBy::Size => "size",
        };
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            if !s.has_mail() || !s.sorts_by(property) {
                return Ok(None);
            }
            let places = self.jmap_places(a, s, false)?;
            let id = mailbox_id(&places, mailbox)?;
            let remote = places
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.path.clone())
                .unwrap_or_default();
            let filter = json!({ "inMailbox": id });
            let (ids, complete) =
                s.sorted_ids(&filter, property, !descending, super::extras::MOST_ORDERED)?;
            Ok(Some(super::MailboxOrder {
                prefix: format!("{}:jmap:", a.id),
                remote,
                uids: Vec::new(),
                ids: ids.iter().map(|id| row_id(a, id)).collect(),
                complete,
            }))
        })
    }

    /// Server search: the server matches the whole mailbox, contents too.
    /// With `conversations`, each conversation's newest match alone
    /// (`collapseThreads`).
    pub(super) fn search_jmap(
        &self,
        a: &Account,
        mailbox: &Mailbox,
        query: &str,
        limit: usize,
        conversations: bool,
    ) -> Result<ServerResults> {
        let search =
            crate::manage::search::Search::parse(query).with_accounts(std::slice::from_ref(a));
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let mut conditions = vec![filter_for(&places, mailbox, 0, 0)?];
            let searched = search.jmap_conditions(s.smime_verify());
            let text = !searched.is_empty();
            conditions.extend(searched);
            let filter = json!({ "operator": "AND", "conditions": conditions });
            let most = limit.clamp(1, SEARCH_MOST);
            let page = if conversations {
                s.query_conversations(&filter, most)?
            } else {
                s.query(&filter, 0, most, true)?
            };
            let mut out = ServerResults::default();
            let pre = Prefetched::new(
                &self.store,
                page.emails.iter().map(|e| row_id(a, &e.id)).collect(),
            )?;
            for e in &page.emails {
                out.mails.push(self.jmap_mail(a, &places, e, Some(&pre))?);
            }
            out.total = page.total.unwrap_or(out.mails.len());
            self.store.save_messages(&out.mails)?;
            // Each result shows the part of it that matched (SearchSnippet),
            // not just its beginning; kept out of the cache, which keeps
            // the message's own preview. Without them, the preview stays.
            if text {
                let ids: Vec<String> = page.emails.iter().map(|e| e.id.clone()).collect();
                if let Ok(mut snippets) = s.search_snippets(&filter, &ids) {
                    for (m, e) in out.mails.iter_mut().zip(&page.emails) {
                        let Some(mut found) = snippets.remove(&e.id) else {
                            continue;
                        };
                        // The preview that matched; where only the subject
                        // did, the message's own preview stays.
                        found.preview = found.preview.filter(|p| !p.text.trim().is_empty());
                        if let Some(preview) = &found.preview {
                            m.snippet = preview.text.clone();
                        }
                        // The subject's marks only over the subject shown.
                        found.subject = found
                            .subject
                            .filter(|s| !s.marks.is_empty() && s.text == m.subject);
                        if found.subject.is_some() || found.preview.is_some() {
                            out.snippets.insert(m.id.clone(), found);
                        }
                    }
                }
            }
            // What JMAP can't be asked (a folder, an account, a thread) is
            // checked here.
            let before = out.mails.len();
            out.mails
                .retain(|m| search.keeps(m, crate::manage::search::Dialect::Jmap));
            out.total = out.total.saturating_sub(before - out.mails.len());
            let kept: std::collections::HashSet<&str> =
                out.mails.iter().map(|m| m.id.as_str()).collect();
            out.snippets.retain(|id, _| kept.contains(id.as_str()));
            out.mails.sort_by(Mail::newest_first);
            Ok(out)
        })
    }

    /// Marks everything unread in a mailbox read at the server, listed or not.
    pub(super) fn mark_all_read_jmap(&self, a: &Account, mailbox: &Mailbox) -> Result<()> {
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let filter = json!({
                "operator": "AND",
                "conditions": [filter_for(&places, mailbox, 0, 0)?, { "notKeyword": "$seen" }],
            });
            // Each round marks some read, so they leave the query.
            for _ in 0..1000 {
                let unread = s.query_ids(&filter, 0, PAGE)?;
                if unread.is_empty() {
                    break;
                }
                let patches: Map<String, Value> = unread
                    .into_iter()
                    .map(|id| (id, json!({ "keywords/$seen": true })))
                    .collect();
                s.update(patches)?;
            }
            Ok(())
        })?;
        self.store.mark_mailbox_read(&a.id, mailbox.clone())
    }

    pub(super) fn quota_jmap(&self, a: &Account) -> Result<Option<Quota>> {
        self.with_jmap(a, |s| {
            Ok(s.quota()?
                .filter(|(_, max)| *max > 0)
                .map(|(used, max)| Quota {
                    used_kib: used / 1024,
                    limit_kib: max / 1024,
                    ..Quota::default()
                }))
        })
    }

    /// What a JMAP submission's envelope carries of `d` and its account
    /// besides delivery reports and holds (RFC 8621 §7, as SMTP's MAIL FROM
    /// and RCPT TO would): the reports asked for (NOTIFY, RET), tracking
    /// (MTRK), its priority (MT-PRIORITY) and since when each recipient's
    /// address is theirs (RRVS).
    pub(super) fn jmap_envelope_options(a: &Account, d: &Draft) -> jmap::SendOptions {
        jmap::SendOptions {
            notify: Some(a.dsn.notify()),
            ret: Some(a.dsn.ret().into()),
            track: true,
            priority: (!d.priority.is_normal()).then(|| d.priority.mt_priority()),
            valid_since: d.valid_since.clone(),
            ..Default::default()
        }
    }
    /// Sends a finished message through the server, as the identity that
    /// sends as `from`; the server files it in Sent.
    pub(super) fn send_jmap(
        &self,
        a: &Account,
        from: &str,
        to: &[String],
        raw: &[u8],
        options: &jmap::SendOptions,
    ) -> Result<jmap::Submitted> {
        ensure!(!to.is_empty(), t!("manage-jmap-add-at-least-one-recipient"));
        // The address the message's From names, where it differs from the
        // envelope's (a plus address of the mailbox's): an identity for
        // it is chosen first, so a server that checks From against the
        // identity (RFC 8621 §7.5, `forbiddenFrom`) finds them the same.
        let named = header_from(raw).filter(|h| !h.eq_ignore_ascii_case(from));
        self.with_jmap(a, |s| {
            let identities = s.identities()?;
            let pick = |address: &str| identities.iter().position(|i| i.covers(address));
            let identity = named
                .as_deref()
                .and_then(pick)
                .or_else(|| pick(from))
                .map(|i| identities[i].clone())
                .with_context(|| {
                    t!(
                        "manage-jmap-the-server-has-no-sending-identity",
                        from = from
                    )
                })?;
            let places = self.jmap_places(a, s, false)?;
            let id = |f: Folder| mailbox_id(&places, &Mailbox::Standard(f)).ok();
            s.send(
                &identity.id,
                from,
                to,
                raw,
                id(Folder::Drafts).as_deref(),
                id(Folder::Sent).as_deref(),
                options,
            )
        })
    }

    /// Encrypted with Bcc (RFC 5322 §3.6.3): as SMTP does, the To/Cc copy
    /// is encrypted to them only, and each Bcc recipient gets a copy of
    /// their own, encrypted to them alone and the sender, with the same
    /// Message-ID. Each submission's copy is destroyed once sent (RFC 8621
    /// §7.5, `onSuccessDestroyEmail`), and the sender's own copy, with its
    /// Bcc field, is filed in Sent once. What was filed, and whether
    /// delivery reports were asked for.
    pub(super) fn send_jmap_bcc_apart(
        &self,
        a: &Account,
        d: &Draft,
        options: &jmap::SendOptions,
    ) -> Result<(Vec<u8>, bool, Vec<crate::sync::smtp::Tracking>)> {
        use crate::sync::smtp;
        let visible = Draft {
            bcc: String::new(),
            ..d.clone()
        };
        let message_id = smtp::message_id_for(a, d)?;
        let (ring, certs) = (self.keyring(), self.certificates());
        let keys = smtp::Keys {
            ring: &ring,
            certs: &certs,
        };
        let options = jmap::SendOptions {
            keep_no_copy: true,
            ..options.clone()
        };
        let mut tracking = Vec::new();
        let mut submit = |only_to: Option<&str>, n: usize| -> Result<(Vec<u8>, jmap::Submitted)> {
            let message = smtp::build_to(a, &visible, false, only_to, Some(&message_id))?;
            let raw = smtp::protected(&message, &visible, &keys)?;
            let envelope = message.envelope();
            let from = envelope
                .from()
                .map(|f| f.to_string())
                .with_context(|| t!("manage-jmap-the-message-has-no-sender"))?;
            let to: Vec<String> = envelope.to().iter().map(|t| t.to_string()).collect();
            // Each Bcc copy its own envelope id, so reports and tracking
            // tell the copies apart, as SMTP's transactions do.
            let options = jmap::SendOptions {
                receipts: options.receipts.as_ref().map(|r| {
                    if n == 0 {
                        r.clone()
                    } else {
                        format!("{r}-bcc{n}")
                    }
                }),
                ..options.clone()
            };
            let submitted = self.send_jmap(a, &from, &to, &raw, &options)?;
            self.note_submission(a, &message_id, &submitted.id);
            tracking.extend(submitted.tracking.clone());
            Ok((raw, submitted))
        };
        let mut first: Option<(Vec<u8>, bool)> = None;
        if !smtp::recipients(&d.to)?.is_empty() || !smtp::recipients(&d.cc)?.is_empty() {
            let (raw, submitted) = submit(None, 0)?;
            first = Some((raw, submitted.receipts));
        }
        for (n, (_, address)) in smtp::recipients(&d.bcc)?.into_iter().enumerate() {
            let sent = submit(Some(&address), n + 1);
            let (raw, submitted) = match first {
                Some(_) => sent.with_context(|| {
                    t!(
                        "manage-jmap-the-message-went-to-its-other",
                        address = address
                    )
                })?,
                None => sent?,
            };
            first.get_or_insert((raw, submitted.receipts));
        }
        let (raw, receipts) =
            first.with_context(|| t!("manage-jmap-add-at-least-one-recipient"))?;
        // The sender's copy shows whom it also went to. Sent once every
        // copy is: from here on a failure is noted, never an error that
        // would invite sending it again.
        // Kept to try again with the next mail check, as other sent copies
        // are.
        let filed = smtp::with_bcc(raw, d)?;
        if self.file_sent_copy_jmap(a, &filed).is_err() {
            let _ = self.queue_sent_copy(&a.id, &filed);
        }
        Ok((filed, receipts, tracking))
    }

    /// Messages the JMAP server holds to send later (handed over with
    /// HOLDUNTIL) or is still trying: (submission id, subject, when).
    pub fn held_submissions(&self, a: &Account) -> Result<Vec<HeldSubmission>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-hold-messages-this")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            let ids = s.pending_submissions()?;
            if ids.is_empty() {
                return Ok(Vec::new());
            }
            // RFC 8620 §5.1: at most `maxObjectsInGet` ids in one /get.
            let mut list = Vec::new();
            for chunk in ids.chunks(s.max_get()) {
                let v = s.call_one(
                    "EmailSubmission/get",
                    json!({ "accountId": s.account(), "ids": chunk, "properties": ["id", "emailId", "sendAt"] }),
                )?;
                list.extend(v["list"].as_array().cloned().unwrap_or_default());
            }
            let emails: Vec<String> = list
                .iter()
                .filter_map(|e| e["emailId"].as_str().map(str::to_owned))
                .collect();
            let subjects: std::collections::HashMap<String, String> = s
                .emails(&emails)?
                .into_iter()
                .map(|e| (e.id.clone(), e.subject.clone().unwrap_or_default()))
                .collect();
            Ok(list
                .iter()
                .filter_map(|e| {
                    Some(HeldSubmission {
                        id: e["id"].as_str()?.to_owned(),
                        subject: e["emailId"]
                            .as_str()
                            .and_then(|i| subjects.get(i).cloned())
                            .unwrap_or_default(),
                        send_at: e["sendAt"]
                            .as_str()
                            .and_then(crate::sync::jmap::timestamp)
                            .unwrap_or(0),
                    })
                })
                .collect())
        })
    }
    /// Takes back a message the JMAP server holds to send later: it isn't
    /// sent, goes back to Drafts, and its submission's record is removed.
    /// False if it had already gone.
    pub fn cancel_held(&self, a: &Account, submission: &str) -> Result<bool> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-hold-messages-this")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let taken = self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let drafts = mailbox_id(&places, &Mailbox::Standard(Folder::Drafts)).ok();
            let taken = s.cancel_submission(submission, drafts.as_deref())?;
            // A canceled submission's record serves nothing more (RFC 8621
            // §7.5): the server is asked to forget it, as it would later.
            if taken {
                let _ = s.forget_submissions(&[submission.to_owned()]);
            }
            Ok(taken)
        })?;
        drop(_operation);
        if taken {
            let _ = self.sync_drafts(a);
        }
        Ok(taken)
    }
    /// Remembers which submission sent the message with `message_id`.
    pub(super) fn note_submission(&self, a: &Account, message_id: &str, submission: &str) {
        if message_id.is_empty() || submission.is_empty() {
            return;
        }
        let key = format!("jmap_submissions:{}", a.id);
        let mut all: Vec<(String, String)> = self
            .store
            .preference(&key)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        all.push((message_id.to_owned(), submission.to_owned()));
        // The last few hundred: servers forget submissions after a while too.
        let excess = all.len().saturating_sub(500);
        all.drain(..excess);
        if let Ok(json) = serde_json::to_string(&all) {
            let _ = self.store.set_preference(&key, &json);
        }
    }
    /// Which conversations changed on a JMAP server since `since`
    /// (Thread/changes): ids changed and gone, and the new state; `None`
    /// where the server can't say. With an empty `since`, the current
    /// state alone.
    pub fn jmap_thread_changes(
        &self,
        a: &Account,
        since: &str,
    ) -> Result<Option<crate::sync::jmap::ThreadChanges>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-keep-threads")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| {
            if since.is_empty() {
                let v = s.call_one("Thread/get", json!({ "accountId": s.account(), "ids": [] }))?;
                return Ok(Some((
                    Vec::new(),
                    Vec::new(),
                    v["state"].as_str().unwrap_or_default().to_owned(),
                )));
            }
            s.thread_changes(since)
        })
    }
    /// The ids of messages sent from here whose delivery changed since
    /// `since` (EmailSubmission/changes), mapped to their Message-IDs, and
    /// the new state.
    pub fn jmap_delivery_changes(
        &self,
        a: &Account,
        since: &str,
    ) -> Result<Option<(Vec<String>, String)>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-report-this")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        // Without a state yet: the current one, to ask from.
        if since.is_empty() {
            let state = self.with_jmap(a, |s| {
                let v = s.call_one(
                    "EmailSubmission/get",
                    json!({ "accountId": s.account(), "ids": [] }),
                )?;
                Ok(v["state"].as_str().unwrap_or_default().to_owned())
            })?;
            return Ok(Some((Vec::new(), state)));
        }
        let Some((changed, state)) = self.with_jmap(a, |s| s.submission_changes(since))? else {
            return Ok(None);
        };
        let all: Vec<(String, String)> = self
            .store
            .preference(&format!("jmap_submissions:{}", a.id))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let ids = all
            .into_iter()
            .filter(|(_, sub)| changed.contains(sub))
            .map(|(id, _)| id)
            .collect();
        Ok(Some((ids, state)))
    }
    /// What became of a sent message, by its Message-ID, where it went over
    /// JMAP from here.
    pub fn delivery_of(
        &self,
        a: &Account,
        m: &Mail,
    ) -> Result<Option<crate::sync::jmap::SubmissionStatus>> {
        if a.provider != Provider::Jmap || m.message_id.is_empty() {
            return Ok(None);
        }
        let all: Vec<(String, String)> = self
            .store
            .preference(&format!("jmap_submissions:{}", a.id))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let bare = |id: &str| {
            id.trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .to_ascii_lowercase()
        };
        let wanted = bare(&m.message_id);
        let Some((_, submission)) = all.iter().rev().find(|(id, _)| bare(id) == wanted) else {
            return Ok(None);
        };
        self.submission_status(a, submission)
    }
    /// What became of a message sent over JMAP: each recipient's delivery
    /// as the server knows it.
    pub fn submission_status(
        &self,
        a: &Account,
        submission: &str,
    ) -> Result<Option<crate::sync::jmap::SubmissionStatus>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-report-this")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| s.submission_status(submission))
    }
    /// The account's sending identities on the JMAP server.
    pub fn jmap_identities(&self, a: &Account) -> Result<Vec<crate::sync::jmap::Identity>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-keep-identities")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        self.with_jmap(a, |s| self.jmap_identities_in(a, s))
    }
    /// `jmap_identities` on an open session, the account's lock held: once
    /// read, only what changed since (Identity/changes); kept with the
    /// state read in.
    fn jmap_identities_in(
        &self,
        a: &Account,
        s: &Session,
    ) -> Result<Vec<crate::sync::jmap::Identity>> {
        let key = format!("jmap_identities:{}", a.id);
        let saved: Option<(Vec<crate::sync::jmap::Identity>, String)> = self
            .store
            .preference(&key)
            .and_then(|j| serde_json::from_str(&j).ok());
        let (list, state) = if !s.has_mail() {
            (Vec::new(), String::new())
        } else if let Some((known, since)) = &saved
            && !since.is_empty()
            && let Some(fresh) = s.identity_changes(since, known)?
        {
            fresh
        } else {
            s.identities_with_state()?
        };
        let _ = self
            .store
            .set_preference(&key, &serde_json::to_string(&(&list, &state))?);
        Ok(list)
    }
    /// The Identity state the identities shown were read in
    /// (`jmap_identities`): what changing them is conditional on.
    fn jmap_identity_state(&self, a: &Account) -> Option<String> {
        self.store
            .preference(&format!("jmap_identities:{}", a.id))
            .and_then(|j| {
                serde_json::from_str::<(Vec<crate::sync::jmap::Identity>, String)>(&j).ok()
            })
            .map(|(_, state)| state)
            .filter(|s| !s.is_empty())
    }
    /// Changes a sending identity on the JMAP server (name, Reply-To,
    /// signatures).
    pub fn update_jmap_identity(
        &self,
        a: &Account,
        id: &str,
        change: &crate::sync::jmap::IdentityChange,
    ) -> Result<()> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-keep-identities")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let seen = self.jmap_identity_state(a);
        // What's shown moves on with the change, so the next one is
        // conditional on it rather than refused for it.
        self.with_jmap(a, |s| {
            s.update_identity(id, change, seen.as_deref())?;
            let _ = self.jmap_identities_in(a, s);
            Ok(())
        })
    }
    /// Adds a sending identity on the JMAP server.
    pub fn create_jmap_identity(&self, a: &Account, email: &str, name: &str) -> Result<String> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-keep-identities")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let seen = self.jmap_identity_state(a);
        self.with_jmap(a, |s| {
            let id = s.create_identity(email, name, seen.as_deref())?;
            let _ = self.jmap_identities_in(a, s);
            Ok(id)
        })
    }
    /// Removes a sending identity from the JMAP server.
    pub fn destroy_jmap_identity(&self, a: &Account, id: &str) -> Result<()> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-servers-keep-identities")
        );
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let seen = self.jmap_identity_state(a);
        self.with_jmap(a, |s| {
            s.destroy_identity(id, seen.as_deref())?;
            let _ = self.jmap_identities_in(a, s);
            Ok(())
        })
    }
    /// The whole conversation `thread` (its id without "jmap:") on a JMAP
    /// server (Thread/get), across mailboxes, its newest `most` messages:
    /// those not listed here yet are fetched (listing only) and kept, and
    /// all of them returned oldest first. The account's lock held
    /// (`Backend::server_conversation`).
    pub(super) fn jmap_thread(&self, a: &Account, thread: &str, most: usize) -> Result<Vec<Mail>> {
        let thread = thread.to_owned();
        self.with_jmap(a, |s| {
            let mut ids = s
                .threads(std::slice::from_ref(&thread))?
                .remove(&thread)
                .unwrap_or_default();
            // Oldest first (RFC 8621 §3): the newest are the last.
            if ids.len() > most {
                ids.drain(..ids.len() - most);
            }
            let mut out = Vec::new();
            let mut missing = Vec::new();
            for id in &ids {
                match self.store.message(&row_id(a, id))? {
                    Some(m) => out.push(m),
                    None => missing.push(id.clone()),
                }
            }
            if !missing.is_empty() {
                let places = self.jmap_places(a, s, false)?;
                let rows: Vec<Mail> = s
                    .emails(&missing)?
                    .iter()
                    .map(|e| self.jmap_mail(a, &places, e, None))
                    .collect::<Result<_>>()?;
                self.store.save_messages(&rows)?;
                out.extend(rows);
            }
            out.sort_by_key(|m| m.date);
            Ok(out)
        })
    }
    /// Copies messages from another JMAP account this sign-in reaches
    /// (shared with it, and added here as `from`) into `a`'s `mailbox`, on
    /// the server (Email/copy): nothing is downloaded and uploaded again.
    pub fn copy_between_jmap(
        &self,
        from: &Account,
        mails: &[Mail],
        a: &Account,
        mailbox: &Mailbox,
    ) -> Result<usize> {
        ensure!(
            from.provider == Provider::Jmap && a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-accounts-copy-between-themselves")
        );
        let same_sign_in = |x: &Account| {
            if x.credentials_of.is_empty() {
                x.id.clone()
            } else {
                x.credentials_of.clone()
            }
        };
        ensure!(
            same_sign_in(from) == same_sign_in(a),
            t!("manage-jmap-these-accounts-dont-share-a-sign")
        );
        let ids: Vec<String> = mails
            .iter()
            .filter_map(|m| jmap_id(from, m).map(str::to_owned))
            .collect();
        // Where the sources' contents are, in case the copy goes by blob:
        // asked under `from`'s lock alone, before `a`'s is taken. Holding one
        // while waiting for the other let two copies the opposite ways wait
        // for each other for good (and one into the same account, itself).
        let from_blobs: HashMap<String, String> = {
            let ids = ids.clone();
            let flock = self.account_lock(&from.id);
            let _from = flock.lock().unwrap();
            self.with_jmap(from, |s| s.blob_ids(&ids))
                .unwrap_or_default()
        };
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        let from_account = from.jmap_account.clone();
        ensure!(
            !from_account.is_empty() || from.credentials_of.is_empty(),
            t!("manage-jmap-the-account-to-copy-from-isnt")
        );
        let copied = self.with_jmap(a, |s| {
            let from_account = if from_account.is_empty() {
                // The sign-in's own account.
                s.primary_mail_account().to_owned()
            } else {
                from_account.clone()
            };
            let places = self.jmap_places(a, s, false)?;
            let target = mailbox_id(&places, mailbox)?;
            match s.copy_from(&from_account, &ids, &target, &[]) {
                Ok(copied) => Ok(copied),
                // A server without Email/copy: the sources' blobs copied
                // across (Blob/copy), then imported as messages.
                Err(e) if e.downcast_ref::<crate::sync::jmap::MethodError>().is_some() => {
                    let blobs: Vec<String> = from_blobs.values().cloned().collect();
                    let copied = s.copy_blobs(&from_account, &blobs)?;
                    let mut out = HashMap::new();
                    for (id, blob) in &from_blobs {
                        let Some(new_blob) = copied.get(blob) else {
                            continue;
                        };
                        let new = s.import_blob(new_blob, &[&target], &["$seen"])?;
                        out.insert(id.clone(), new);
                    }
                    Ok(out)
                }
                Err(e) => Err(e),
            }
        })?;
        Ok(copied.len())
    }
    /// A short summary of an attached message (`message/rfc822` or
    /// `.eml`): who wrote it, to whom, when, its subject and the start of
    /// its text. On a JMAP server with the message not downloaded, the
    /// server reads it (Email/parse); otherwise it is read here.
    pub fn preview_attached(&self, a: &Account, m: &Mail, part: usize) -> Result<String> {
        let attachment = m
            .attachments()
            .iter()
            .find(|x| x.part == part)
            .cloned()
            .with_context(|| t!("manage-jmap-attachment-not-found"))?;
        if a.provider == Provider::Jmap
            && !attachment.section.is_empty()
            && !crate::sync::mime::is_nested(part)
            && self.store.raw(&m.id)?.is_none()
        {
            let lock = self.account_lock(&a.id);
            let _operation = lock.lock().unwrap();
            // The start of its text, as a downloaded one shows (RFC 8621
            // §4.9: bodyValues); its preview where it has none.
            if let Some((e, text)) =
                self.with_jmap(a, |s| s.parse_blob_with_text(&attachment.section, 4096))?
            {
                let start: String = text.chars().take(600).collect();
                return Ok(format!(
                    "From: {}\nTo: {}\nDate: {}\nSubject: {}\n\n{}",
                    crate::sync::jmap::addresses(&e.from),
                    crate::sync::jmap::addresses(&e.to),
                    e.sent_at.clone().unwrap_or_default(),
                    e.subject.clone().unwrap_or_default(),
                    if start.trim().is_empty() {
                        e.preview.clone().unwrap_or_default()
                    } else {
                        start
                    }
                ));
            }
        }
        let bytes = self.attachment(a, m, part)?;
        let parsed = parse_message(&bytes, a, "preview", Folder::Other, "", 0)?;
        Ok(format!(
            "From: {}\nTo: {}\nSubject: {}\n\n{}",
            parsed.from,
            parsed.to,
            parsed.subject,
            parsed
                .body
                .unwrap_or_default()
                .chars()
                .take(600)
                .collect::<String>()
        ))
    }

    /// Saves a copy of a message sent through another server in Sent (an
    /// identity with its own outgoing server), unless one is there already.
    pub(super) fn file_sent_copy_jmap(&self, a: &Account, raw: &[u8]) -> Result<()> {
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let sent = mailbox_id(&places, &Mailbox::Standard(Folder::Sent))?;
            let id = message_id_of(raw);
            if !id.is_empty() {
                let filter = json!({
                    "operator": "AND",
                    "conditions": [{ "inMailbox": sent }, { "header": ["Message-ID", id] }],
                });
                if !s.query_ids(&filter, 0, 1)?.is_empty() {
                    return Ok(());
                }
            }
            s.import(raw, &[&sent], &["$seen"]).map(|_| ())
        })
    }
    /// Files Sent copies that couldn't be saved when they were sent.
    fn file_queued_sent_copies_jmap(&self, a: &Account) -> Result<usize> {
        let Ok(entries) = crate::sys::fs::read_dir(self.sent_queue(&a.id)) else {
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
            let stale = crate::sys::fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > std::time::Duration::from_secs(14 * 86_400));
            let raw = crate::sys::fs::read(&path)?;
            match self.file_sent_copy_jmap(a, &raw) {
                Ok(()) => {
                    let _ = crate::sys::fs::remove_file(&path);
                    filed += 1;
                }
                Err(e) if stale || !crate::sync::retry::later(&e) => {
                    let _ = crate::sys::fs::remove_file(&path);
                }
                Err(e) => return Err(e),
            }
        }
        Ok(filed)
    }

    /// Keeps the account's drafts and the server's Drafts in step: drafts
    /// written here are uploaded (replacing their earlier copy), drafts
    /// written elsewhere appear here, and drafts sent or deleted on either
    /// side go from the other. A draft changed here since its last upload
    /// is never thrown away. Returns how many drafts changed here.
    pub(super) fn sync_drafts_jmap(&self, a: &Account) -> Result<usize> {
        // Copies for Sent that couldn't be saved when sent go first; a
        // failure leaves them for the next check without holding up drafts.
        let _ = self.file_queued_sent_copies_jmap(a);
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let Ok(drafts) = mailbox_id(&places, &Mailbox::Standard(Folder::Drafts)) else {
                // No Drafts on the server: drafts stay here.
                return Ok(0);
            };
            // Drafts sent or deleted here: their copies on the server go.
            let pending = self.draft_removals(&a.id);
            let gone: Vec<String> = pending
                .iter()
                .filter_map(jmap_draft)
                .map(str::to_owned)
                .collect();
            if !gone.is_empty()
                && let Err(e) = s.destroy(&gone)
                && crate::sync::retry::later(&e)
            {
                return Err(e);
            }
            self.clear_draft_removals(&a.id, &pending)?;
            // Every draft on the server, a page at a time. Only a complete
            // listing shows that a draft missing from it is gone.
            const PAGE: usize = 500;
            const MOST: usize = 20_000;
            let mut on_server: Vec<String> = Vec::new();
            let complete = loop {
                let page = s.query_ids_after(
                    &json!({ "inMailbox": drafts }),
                    on_server.last().map(String::as_str),
                    on_server.len(),
                    PAGE,
                )?;
                if page.is_empty() {
                    break true;
                }
                on_server.extend(page);
                if on_server.len() >= MOST {
                    break false;
                }
            };
            let listed: std::collections::HashSet<&str> =
                on_server.iter().map(String::as_str).collect();
            let mut changed = 0;
            let mut locals = self.store.drafts(&a.id)?;
            // Copies gone from the server (sent or deleted elsewhere):
            // unchanged drafts go here too; changed ones upload again.
            for d in &mut locals {
                let Some(id) = d.remote.as_ref().and_then(jmap_draft) else {
                    continue;
                };
                if !complete || listed.contains(id) {
                    continue;
                }
                if d.uploaded == d.fingerprint() {
                    self.store.delete_draft(&d.id)?;
                    let _ = crate::sys::fs::remove_dir_all(self.draft_files(&d.id));
                    d.id.clear();
                    changed += 1;
                } else {
                    d.remote = None;
                }
            }
            locals.retain(|d| !d.id.is_empty());
            // Drafts written elsewhere.
            let claimed: std::collections::HashSet<String> = locals
                .iter()
                .filter_map(|d| d.remote.as_ref().and_then(jmap_draft).map(str::to_owned))
                .collect();
            for id in &on_server {
                if claimed.contains(id) {
                    continue;
                }
                let raw = s.source(id, MAX_MESSAGE)?;
                let mut d = self.draft_from(a, &uuid::Uuid::new_v4().to_string(), &raw)?;
                d.remote = Some(jmap_remote(id));
                d.uploaded = d.fingerprint();
                self.store.save_draft(&d)?;
                locals.push(d);
                changed += 1;
            }
            // Drafts written or changed here.
            for d in &locals {
                let fingerprint = d.fingerprint();
                if d.remote.is_some() && d.uploaded == fingerprint {
                    continue;
                }
                // Mail to be encrypted goes up encrypted, or not at all.
                let Some(raw) = self.draft_upload(a, d)? else {
                    // Its earlier copy (perhaps readable) is no longer it.
                    if let Some(old) = d.remote.as_ref().and_then(jmap_draft) {
                        if let Err(e) = s.destroy(&[old.to_owned()])
                            && crate::sync::retry::later(&e)
                        {
                            return Err(e);
                        }
                        self.keep_draft_here(d)?;
                    }
                    continue;
                };
                let id = s.create_email(&raw, &[&drafts], &["$draft", "$seen"])?;
                if let Some(old) = d.remote.as_ref().and_then(jmap_draft)
                    && old != id
                {
                    let _ = s.destroy(&[old.to_owned()]);
                }
                if !self.finish_draft_upload(d, jmap_remote(&id), fingerprint)?
                    && s.destroy(std::slice::from_ref(&id)).is_err()
                {
                    // Discarded while uploading: its new copy goes too.
                    self.queue_draft_removal(&a.id, jmap_remote(&id))?;
                }
            }
            Ok(changed)
        })
    }

    // Folders.

    pub(super) fn create_folder_jmap(
        &self,
        a: &Account,
        parent: Option<&str>,
        leaf: &str,
    ) -> Result<FolderChange> {
        ensure!(
            !leaf.trim().is_empty() && !leaf.contains('/'),
            t!("manage-jmap-enter-a-folder-name-without")
        );
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let parent = match parent {
                Some(p) => Some(mailbox_id(&places, &Mailbox::Remote(p.to_owned()))?),
                None => None,
            };
            s.create_mailbox(leaf.trim(), parent.as_deref())?;
            let folders = remote_folders(&self.jmap_places(a, s, true)?);
            Ok(FolderChange {
                moved: Vec::new(),
                folders,
            })
        })
    }

    pub(super) fn rename_folder_jmap(
        &self,
        a: &Account,
        name: &str,
        leaf: &str,
    ) -> Result<FolderChange> {
        ensure!(
            !leaf.trim().is_empty() && !leaf.contains('/'),
            t!("manage-jmap-enter-a-folder-name-without")
        );
        let change = self.with_jmap(a, |s| {
            let before = self.jmap_places(a, s, false)?;
            let id = own_folder(&before, name)?.id.clone();
            // Mailbox/set reads the mailboxes again once it is done.
            s.rename_mailbox(&id, leaf.trim())?;
            let after = self.jmap_places(a, s, false)?;
            Ok(FolderChange {
                moved: moved_paths(&before, &after),
                folders: remote_folders(&after),
            })
        })?;
        self.store.save_folders(&a.id, &change.folders)?;
        // Rows keep their ids; only the folder they show in is renamed.
        self.store.rename_remotes(&a.id, &change.moved)?;
        Ok(change)
    }

    /// Moves one of the account's JMAP folders under `parent` (another of
    /// its own), or (`None`) to the top (RFC 8621 §2: `parentId`); the
    /// folders inside it go with it, and so do their cached rows, which
    /// keep their ids. A folder already there isn't asked to move. The
    /// caller holds the account's lock (`Backend::move_remote_folder`).
    pub(super) fn move_folder_jmap(
        &self,
        a: &Account,
        name: &str,
        parent: Option<&str>,
    ) -> Result<FolderChange> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-folders-are-moved-this")
        );
        if let Some(p) = parent {
            ensure!(
                !inside_or_same(name, p),
                t!("manage-jmap-a-folder-cant-go-inside-itself")
            );
        }
        let change = self.with_jmap(a, |s| {
            let before = self.jmap_places(a, s, false)?;
            let id = own_folder(&before, name)?.id.clone();
            let parent_id = match parent {
                Some(p) => {
                    let target = own_folder(&before, p)?;
                    ensure!(
                        target.nestable,
                        t!("manage-jmap-you-may-not-make-folders-inside", folder = p)
                    );
                    Some(target.id.clone())
                }
                None => None,
            };
            if parent_path(name) == parent {
                return Ok(FolderChange {
                    moved: Vec::new(),
                    folders: remote_folders(&before),
                });
            }
            // Mailbox/set reads the mailboxes again once it is done.
            s.move_mailbox(&id, parent_id.as_deref())?;
            let after = self.jmap_places(a, s, false)?;
            Ok(FolderChange {
                moved: moved_paths(&before, &after),
                folders: remote_folders(&after),
            })
        })?;
        self.store.save_folders(&a.id, &change.folders)?;
        self.store.rename_remotes(&a.id, &change.moved)?;
        Ok(change)
    }

    /// Subscribes to one of the account's JMAP folders, or not (RFC 8621
    /// §2: `isSubscribed`). Returns the account's folders afterwards, each
    /// saying whether it is subscribed to. The caller holds the account's
    /// lock (`Backend::subscribe_remote_folder`).
    pub(super) fn subscribe_folder_jmap(
        &self,
        a: &Account,
        name: &str,
        subscribed: bool,
    ) -> Result<Vec<RemoteFolder>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-folders-are-subscribed-to")
        );
        let folders = self.with_jmap(a, |s| {
            let id = own_folder(&self.jmap_places(a, s, false)?, name)?
                .id
                .clone();
            // Asked even where the list here already says so: another app
            // may have changed it since it was read.
            s.subscribe_mailbox(&id, subscribed)?;
            Ok(remote_folders(&self.jmap_places(a, s, false)?))
        })?;
        self.store.save_folders(&a.id, &folders)?;
        Ok(folders)
    }

    /// The account's JMAP folders that are subscribed to (Mailbox/query on
    /// `isSubscribed`, RFC 8621 §2.3), by path, in the server's order. Once
    /// listed, only what changed in the list is asked (Mailbox/queryChanges).
    /// The caller holds the account's lock
    /// (`Backend::subscribed_remote_folders`).
    pub(super) fn subscribed_folders_jmap(&self, a: &Account) -> Result<Vec<String>> {
        ensure!(
            a.provider == Provider::Jmap,
            t!("manage-jmap-only-jmap-folders-are-listed-this")
        );
        let key = subscribed_key(&a.id);
        let saved: Option<(Vec<String>, String)> = self
            .store
            .preference(&key)
            .and_then(|j| serde_json::from_str(&j).ok());
        let filter = json!({ "isSubscribed": true });
        let (mut ids, state, places) = self.with_jmap(a, |s| {
            let changed = match saved.as_ref().filter(|(_, since)| !since.is_empty()) {
                Some((ids, since)) => s
                    .mailbox_query_changes(filter.clone(), since)?
                    .map(|c| (apply_query_changes(ids, &c), c.new_state)),
                None => None,
            };
            let (ids, state) = match changed {
                Some(found) => found,
                None => s.query_mailboxes(filter.clone(), true)?,
            };
            Ok((ids, state, self.jmap_places(a, s, false)?))
        })?;
        // However many a server lists, what is kept stays bounded.
        ids.truncate(MOST_MAILBOXES);
        let _ = self
            .store
            .set_preference(&key, &serde_json::to_string(&(&ids, &state))?);
        let by_id: HashMap<&str, &Place> = places.iter().map(|p| (p.id.as_str(), p)).collect();
        Ok(ids
            .iter()
            .filter_map(|id| by_id.get(id.as_str()).map(|p| p.path.clone()))
            .collect())
    }

    /// Deletes a folder with the messages only it holds, as the delete
    /// dialog says (RFC 8621 §2.5: `onDestroyRemoveEmails`); messages also
    /// in other folders stay there.
    pub(super) fn delete_folder_jmap(&self, a: &Account, name: &str) -> Result<Vec<RemoteFolder>> {
        let folders = self.with_jmap(a, |s| {
            let id = own_folder(&self.jmap_places(a, s, false)?, name)?
                .id
                .clone();
            s.destroy_mailbox_with(&id, true)?;
            Ok(remote_folders(&self.jmap_places(a, s, true)?))
        })?;
        self.store.save_folders(&a.id, &folders)?;
        self.store.forget_mailbox(&a.id, name)?;
        Ok(folders)
    }

    /// The account's server filters and vacation reply, over JMAP for Sieve
    /// Scripts (RFC 9661): the same script as through ManageSieve.
    pub(super) fn filters_jmap(&self, a: &Account) -> Result<sieve::State> {
        self.with_jmap(a, |s| {
            // Without Sieve, the automatic reply while away alone.
            if s.sieve_extensions().is_none() && s.has_vacation() {
                let reply = s.vacation()?.unwrap_or_default();
                return Ok(vacation_state(&reply));
            }
            // Saving them again is conditional on their being as shown.
            let scripts = s.sieve_scripts_shown()?;
            let listed: Vec<(String, bool)> = scripts
                .iter()
                .map(|x| (x.name.clone().unwrap_or_default(), x.is_active))
                .collect();
            let own = match scripts
                .iter()
                .find(|x| x.name.as_deref() == Some(sieve::SCRIPT))
            {
                Some(x) => Some(s.sieve_text(x)?),
                None => None,
            };
            let extensions = s.sieve_extensions().unwrap_or_default().to_vec();
            let mut state = sieve::loaded(extensions, &listed, own.as_deref());
            state.notify_methods = s.notify_methods.clone();
            // RFC 9042: rules follow mailboxes renamed since they were saved.
            if !state.filters.mailbox_ids.is_empty() {
                sieve::follow_renames(
                    &mut state.filters,
                    &place_ids(&self.jmap_places(a, s, false)?),
                );
            }
            // Another app's away reply kept by the server itself, which
            // Picacho's script doesn't show (RFC 9661 §4).
            if s.has_vacation()
                && let Ok(Some(reply)) = s.vacation()
                && reply.is_enabled
            {
                state.server_reply = Some(vacation_state(&reply).filters.vacation);
            }
            // The other app's active script, to offer its rules, and its
            // text, to start a script written by hand from.
            let other = scripts
                .iter()
                .find(|x| x.is_active && x.name.as_deref() != Some(sieve::SCRIPT))
                .and_then(|x| s.sieve_text(x).ok());
            state.other_rules = other
                .as_deref()
                .and_then(|text| crate::sync::sieve_parse::read(text).ok());
            state.other_text = other;
            Ok(state)
        })
    }
    /// Turns off the away reply a JMAP server keeps itself
    /// (VacationResponse), set by another app beside Picacho's filters.
    pub fn turn_off_server_reply_jmap(&self, a: &Account) -> Result<()> {
        self.with_jmap(a, |s| s.turn_off_vacation())
    }
    /// Saves Picacho's script and makes it the active one; without rules
    /// or a vacation reply it is turned off instead (back to the script it
    /// ran first, if any).
    pub(super) fn save_filters_jmap(
        &self,
        a: &Account,
        filters: &sieve::Filters,
        addresses: &[String],
    ) -> Result<sieve::State> {
        self.with_jmap(a, |s| {
            if s.sieve_extensions().is_none() && s.has_vacation() {
                ensure!(
                    filters.rules.is_empty() && filters.raw.is_none(),
                    t!("manage-jmap-this-jmap-server-has-no-server")
                );
                let reply = vacation_response(&filters.vacation);
                s.set_vacation(&reply)?;
                return Ok(vacation_state(&reply));
            }
            let extensions = s.sieve_extensions().unwrap_or_default().to_vec();
            ensure!(
                s.sieve_extensions().is_some(),
                t!("manage-jmap-this-jmap-server-doesnt-offer-server")
            );
            let has = |e: &str| extensions.iter().any(|x| x.eq_ignore_ascii_case(e));
            // The server's own reply taken into Picacho's: it stops, so mail
            // isn't answered twice. One limited to dates Sieve can't tell
            // (no `date` and `relational`) stays the server's own, which
            // keeps dates, and Picacho's script has none.
            let dated = filters.vacation.from.is_some() || filters.vacation.until.is_some();
            let stays_on_server = filters.server_reply_off
                && s.has_vacation()
                && dated
                && !(has("date") && has("relational"));
            let mut filters = filters.clone();
            let mut server_reply = None;
            if stays_on_server {
                let reply = vacation_response(&filters.vacation);
                s.set_vacation(&reply)?;
                server_reply = Some(vacation_state(&reply).filters.vacation).filter(|v| v.on);
                filters.vacation.on = false;
            } else if filters.server_reply_off && s.has_vacation() {
                s.turn_off_vacation()?;
            }
            filters.server_reply_off = false;
            sieve::note_mailbox_ids(&mut filters, &place_ids(&self.jmap_places(a, s, false)?));
            let filters = &filters;
            let text = sieve::script(filters, &extensions, addresses)?;
            let scripts = s.sieve_scripts()?;
            let own = scripts
                .iter()
                .find(|x| x.name.as_deref() == Some(sieve::SCRIPT));
            let empty = filters.is_empty();
            if empty {
                if own.is_some_and(|x| x.is_active) {
                    let back = filters.include.as_deref().and_then(|name| {
                        scripts
                            .iter()
                            .find(|x| x.name.as_deref() == Some(name))
                            .map(|x| x.id.as_str())
                    });
                    s.sieve_activate(back)?;
                }
            } else {
                let blob = s.sieve_upload(&text)?;
                s.sieve_validate(&blob)?;
                s.sieve_put(sieve::SCRIPT, &blob, own.map(|x| x.id.as_str()))?;
            }
            let other = scripts
                .iter()
                .find(|x| x.is_active && x.name.as_deref() != Some(sieve::SCRIPT))
                .and_then(|x| x.name.clone())
                .filter(|_| empty);
            Ok(sieve::State {
                filters: filters.clone(),
                extensions,
                other_active: other,
                active: !empty,
                vacation_only: false,
                scripted: true,
                server_reply,
                notify_methods: s.notify_methods.clone(),
                ..Default::default()
            })
        })
    }
    /// Has the server check Picacho's script for `filters` without saving
    /// it (SieveScript/validate, RFC 9661 §2.4).
    pub(super) fn check_filters_jmap(
        &self,
        a: &Account,
        filters: &sieve::Filters,
        addresses: &[String],
    ) -> Result<sieve::Checked> {
        self.with_jmap(a, |s| {
            let extensions = s
                .sieve_extensions()
                .with_context(|| t!("manage-jmap-this-jmap-server-doesnt-offer-server"))?
                .to_vec();
            let text = sieve::script(filters, &extensions, addresses)?;
            let blob = s.sieve_upload(&text)?;
            s.sieve_validate(&blob)?;
            Ok(sieve::Checked {
                warnings: None,
                by_server: true,
            })
        })
    }

    /// The mailboxes changes since `since` touched, for the watcher, and
    /// the state to ask from next. `None` when the server can't say.
    pub(super) fn jmap_changed_mailboxes(
        &self,
        a: &Account,
        s: &Session,
        since: &str,
    ) -> Result<(Vec<Mailbox>, String)> {
        let Some(changes) = s.changes(since)? else {
            return Ok((vec![Mailbox::Standard(Folder::Inbox)], s.state()?));
        };
        let mut boxes: Vec<Mailbox> = Vec::new();
        let mut add = |b: Mailbox| {
            if !boxes.contains(&b) {
                boxes.push(b);
            }
        };
        let touched: Vec<String> = changes
            .created
            .iter()
            .chain(&changes.updated)
            .take(200)
            .cloned()
            .collect();
        if !touched.is_empty() {
            let places = places(&s.reload_mailboxes()?);
            for e in s.emails(&touched)? {
                let (folder, path) = location(&e, &places);
                add(if folder == Folder::Other {
                    Mailbox::Remote(path)
                } else {
                    Mailbox::Standard(folder)
                });
                if e.has_keyword("$flagged") {
                    add(Mailbox::Standard(Folder::Starred));
                }
            }
        }
        // Where they were before: deleted or moved messages.
        for id in changes.updated.iter().chain(&changes.destroyed) {
            if let Ok(Some(old)) = self.store.message(&row_id(a, id)) {
                add(old.mailbox());
            }
        }
        if changes.has_more {
            add(Mailbox::Standard(Folder::Inbox));
        }
        Ok((boxes, changes.new_state))
    }
}

// Follow-up reminders and notes (`follow_up`, `notes`).
impl Backend {
    /// Picacho's mailbox on a JMAP server (made with `create`), by id.
    fn picacho_mailbox(&self, a: &Account, s: &Session, create: bool) -> Result<Option<String>> {
        let parent = super::snooze::PARENT;
        let places = self.jmap_places(a, s, false)?;
        if let Some(p) = places
            .iter()
            .find(|p| p.folder.is_none() && p.depth == 0 && p.path.eq_ignore_ascii_case(parent))
        {
            return Ok(Some(p.id.clone()));
        }
        if !create {
            return Ok(None);
        }
        let id = s.create_mailbox(parent, None)?;
        let _ = self.jmap_places(a, s, true);
        Ok(Some(id))
    }
    /// The notes in Picacho's mailbox (found by the server), by email id.
    pub(super) fn read_notes_jmap(
        &self,
        a: &Account,
        kind: &str,
    ) -> Result<super::notes::NoteSources> {
        self.with_jmap(a, |s| {
            let Some(mailbox) = self.picacho_mailbox(a, s, false)? else {
                return Ok(None);
            };
            let filter = json!({
                "operator": "AND",
                "conditions": [{ "inMailbox": mailbox }, { "header": [super::notes::NOTE_HEADER, kind] }],
            });
            let mut out = Vec::new();
            for id in s.query_ids(&filter, 0, 50)? {
                out.push((id.clone(), s.source(&id, 1 << 20)?));
            }
            Ok(Some(out))
        })
    }
    /// Puts a note (read) in Picacho's mailbox, then destroys `old`.
    pub(super) fn write_note_jmap(&self, a: &Account, raw: &[u8], old: &[String]) -> Result<()> {
        self.with_jmap(a, |s| {
            let mailbox = self
                .picacho_mailbox(a, s, true)?
                .with_context(|| t!("manage-snooze-the-server-didnt-keep-the-new"))?;
            s.import(raw, &[&mailbox], &["$seen"])?;
            if !old.is_empty() {
                s.destroy(old)?;
            }
            Ok(())
        })
    }
    /// The account's messages that name `message_id` in In-Reply-To or
    /// References, found by the server, as rows (not saved).
    pub(super) fn jmap_replies(&self, a: &Account, message_id: &str) -> Result<Vec<Mail>> {
        self.with_jmap(a, |s| {
            let places = self.jmap_places(a, s, false)?;
            let filter = json!({
                "operator": "OR",
                "conditions": [
                    { "header": ["In-Reply-To", message_id] },
                    { "header": ["References", message_id] },
                ],
            });
            s.query(&filter, 0, 20, false)?
                .emails
                .iter()
                .map(|e| self.jmap_mail(a, &places, e, None))
                .collect()
        })
    }
}

#[cfg(test)]
#[test]
fn the_from_header_names_the_plus_address() {
    let raw = b"From: Me <me+shop@example.com>\r\nTo: ana@x.org\r\n\r\nHi\r\n";
    assert_eq!(header_from(raw).as_deref(), Some("me+shop@example.com"));
    assert_eq!(header_from(b"To: ana@x.org\r\n\r\nHi\r\n"), None);
    assert_eq!(header_from(b"From: nobody\r\n\r\n"), None);
}

/// The address a message's From header names (the first, where it names
/// several), read from its headers alone; `None` without one.
fn header_from(raw: &[u8]) -> Option<String> {
    use mailparse::MailHeaderMap;
    let (headers, _) = mailparse::parse_headers(raw).ok()?;
    let from = headers.get_first_value("From")?;
    crate::sync::smtp::recipients(&from)
        .ok()?
        .into_iter()
        .next()
        .map(|(_, email)| email)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mailbox(id: &str, name: &str, parent: Option<&str>, role: Option<&str>) -> jmap::Mailbox {
        jmap::Mailbox {
            id: id.into(),
            name: name.into(),
            parent_id: parent.map(Into::into),
            role: role.map(Into::into),
            ..Default::default()
        }
    }
    fn sample() -> Vec<Place> {
        places(&[
            mailbox("i", "Inbox", None, Some("inbox")),
            mailbox("s", "Sent Items", None, None),
            mailbox("t", "Bin", None, Some("trash")),
            mailbox("w", "Work", None, None),
            mailbox("c", "Clients", Some("w"), None),
            mailbox("a", "All Mail", None, Some("all")),
            mailbox("n", "Memos", None, Some("memos")),
        ])
    }
    fn email(mailboxes: &[&str]) -> Email {
        Email {
            id: "M1".into(),
            mailbox_ids: mailboxes.iter().map(|m| ((*m).to_owned(), true)).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn imap_folders_are_found_by_their_jmap_paths() {
        let imap = |name: &str, label: &str, depth: usize| RemoteFolder {
            name: name.into(),
            label: label.into(),
            depth,
            nestable: true,
            subscribed: None,
        };
        let place = |id: &str, path: &str| Place {
            id: id.into(),
            path: path.into(),
            depth: path.matches('/').count(),
            folder: None,
            collection: false,
            nestable: true,
            subscribed: None,
        };
        let listed = [
            imap("INBOX.Work", "Work", 0),
            imap("INBOX.Work.Clients", "Clients", 1),
            imap("INBOX.Picacho.Snoozed", "Snoozed", 1),
            imap("Gone", "Gone", 0),
        ];
        let places = [
            place("w", "Work"),
            place("c", "Work/Clients"),
            place("s", "picacho/Snoozed"),
        ];
        assert_eq!(
            imap_to_jmap_paths(&listed, &places),
            [
                ("INBOX.Work".to_owned(), "Work".to_owned()),
                ("INBOX.Work.Clients".to_owned(), "Work/Clients".to_owned()),
                (
                    "INBOX.Picacho.Snoozed".to_owned(),
                    "picacho/Snoozed".to_owned()
                ),
            ]
        );
        // The same names already: nothing to move.
        let slash = [imap("Work/Clients", "Clients", 1)];
        assert!(imap_to_jmap_paths(&slash, &places).is_empty());
    }

    #[test]
    fn jmap_access_goes_only_within_the_imap_servers_domain() {
        assert_eq!(
            jmap_access_target("imap.fastmail.com", "https://api.fastmail.com/jmap/session")
                .unwrap(),
            ("api.fastmail.com".into(), 443)
        );
        assert_eq!(
            jmap_access_target("mail.example.org", "https://jmap.example.org:8443/s").unwrap(),
            ("jmap.example.org".into(), 8443)
        );
        for elsewhere in [
            "https://jmap.example.net/s",
            "http://jmap.example.org/s",
            "https://user:pw@jmap.example.org/s",
            "not a url",
        ] {
            assert!(
                jmap_access_target("mail.example.org", elsewhere).is_err(),
                "{elsewhere}"
            );
        }
    }

    #[test]
    fn vacation_html_follows_its_text() {
        let mut v = sieve::Vacation {
            body: "Away.".into(),
            html: Some("<p><i>Away.</i></p>".into()),
            html_for: "Away.".into(),
            ..Default::default()
        };
        assert_eq!(
            vacation_response(&v).html_body.as_deref(),
            Some("<p><i>Away.</i></p>")
        );
        v.body = "Back on the 5th & later.\nAsk Bo.".into();
        assert_eq!(
            vacation_response(&v).html_body.as_deref(),
            Some("<p>Back on the 5th &amp; later.<br>Ask Bo.</p>")
        );
        v.html = None;
        assert_eq!(vacation_response(&v).html_body, None);
    }

    #[test]
    fn places_find_standard_folders_and_paths() {
        let p = sample();
        assert_eq!(mailbox_id(&p, &Folder::Inbox.into()).unwrap(), "i");
        // Found by name where the server gives no role.
        assert_eq!(mailbox_id(&p, &Folder::Sent.into()).unwrap(), "s");
        assert_eq!(mailbox_id(&p, &Folder::Trash.into()).unwrap(), "t");
        assert_eq!(
            mailbox_id(&p, &Mailbox::Remote("Work/Clients".into())).unwrap(),
            "c"
        );
        assert!(mailbox_id(&p, &Folder::Archive.into()).is_err());
        let folders = remote_folders(&p);
        let names: Vec<&str> = folders.iter().map(|f| f.name.as_str()).collect();
        // Collections like All Mail aren't folders of the account's own,
        // nor is where memos are kept (RFC 9979 §8.3).
        assert_eq!(names, ["Work", "Work/Clients"]);
        assert_eq!(folders[1].label, "Clients");
        assert_eq!(folders[1].depth, 1);
    }

    #[test]
    fn location_prefers_where_the_message_matters() {
        let p = sample();
        assert_eq!(location(&email(&["a", "i", "c"]), &p).0, Folder::Inbox);
        assert_eq!(location(&email(&["t", "s"]), &p).0, Folder::Trash);
        assert_eq!(
            location(&email(&["a", "c"]), &p),
            (Folder::Other, "Work/Clients".to_owned())
        );
        assert_eq!(location(&email(&["a"]), &p).0, Folder::Archive);
    }

    #[test]
    fn filters_and_patches() {
        let p = sample();
        assert_eq!(
            filter_for(&p, &Folder::Inbox.into(), 0, 0).unwrap(),
            json!({ "inMailbox": "i" })
        );
        assert_eq!(
            filter_for(&p, &Folder::Starred.into(), 0, 0).unwrap(),
            json!({ "hasKeyword": "$flagged" })
        );
        // Within the window, or pinned whatever its age.
        let windowed = filter_for(&p, &Folder::Inbox.into(), 1, 86_400).unwrap();
        assert_eq!(windowed["operator"], "AND");
        assert_eq!(
            windowed["conditions"][1],
            json!({ "operator": "OR", "conditions": [
                { "after": "1970-01-01T00:00:00Z" },
                { "hasKeyword": "$pinned" }
            ] })
        );
        // Starred keeps its window alone.
        let starred = filter_for(&p, &Folder::Starred.into(), 1, 86_400).unwrap();
        assert_eq!(
            starred["conditions"][1],
            json!({ "after": "1970-01-01T00:00:00Z" })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Read(false)).unwrap()),
            json!({ "keywords/$seen": null })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Pin(true)).unwrap()),
            json!({ "keywords/$pinned": true })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Pin(false)).unwrap()),
            json!({ "keywords/$pinned": null })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Move(Folder::Trash)).unwrap()),
            json!({ "mailboxIds": { "t": true } })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Label("Later".into(), true)).unwrap()),
            json!({ "keywords/later": true })
        );
        assert!(patch_for(&p, &Change::Move(Folder::Archive)).is_err());
        // RFC 9979: keywords in lower case; unstarring clears the color.
        use crate::manage::keywords::Keywords;
        assert_eq!(
            Value::Object(
                patch_for(
                    &p,
                    &Change::Keywords {
                        add: Keywords::FOLLOWED,
                        remove: Keywords::MUTED
                    }
                )
                .unwrap()
            ),
            json!({ "keywords/$muted": null, "keywords/$followed": true })
        );
        assert_eq!(
            Value::Object(patch_for(&p, &Change::Star(false)).unwrap()),
            json!({
                "keywords/$flagged": null,
                "keywords/$mailflagbit0": null,
                "keywords/$mailflagbit1": null,
                "keywords/$mailflagbit2": null
            })
        );
    }

    #[test]
    fn rows_and_drafts_know_their_ids() {
        let mut a = Account::new(Provider::Jmap);
        a.id = "acct".into();
        let m = Mail {
            id: row_id(&a, "Mabc"),
            ..Default::default()
        };
        assert_eq!(jmap_id(&a, &m), Some("Mabc"));
        assert_eq!(jmap_draft(&jmap_remote("Mabc")), Some("Mabc"));
        let imap = RemoteDraft {
            mailbox: "Drafts".into(),
            validity: 7,
            uid: 3,
        };
        assert_eq!(jmap_draft(&imap), None);
    }
}

/// A message the JMAP server holds to send later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldSubmission {
    pub id: String,
    pub subject: String,
    /// When it goes (Unix seconds).
    pub send_at: i64,
}

#[cfg(test)]
mod folder_tests {
    use super::*;

    fn place(id: &str, path: &str, folder: Option<Folder>, collection: bool) -> Place {
        Place {
            id: id.into(),
            path: path.into(),
            depth: path.matches('/').count(),
            folder,
            collection,
            nestable: true,
            subscribed: Some(true),
        }
    }

    /// Mailbox/queryChanges (RFC 8620 §5.6): removed ids leave, added and
    /// moved ones land at their index, lowest first.
    #[test]
    fn query_changes_apply_in_order() {
        let ids: Vec<String> = ["a", "b", "c", "d"].map(str::to_owned).to_vec();
        let c = jmap::QueryChanges {
            removed: vec!["b".into(), "d".into()],
            // "c" moved to the front; "e" is new, at the end.
            added: vec![("e".into(), 2), ("c".into(), 0)],
            total: None,
            new_state: "2".into(),
        };
        assert_eq!(apply_query_changes(&ids, &c), ["c", "a", "e"]);
        // An index past the end goes at the end, rather than panicking.
        let c = jmap::QueryChanges {
            added: vec![("z".into(), 99)],
            ..Default::default()
        };
        assert_eq!(apply_query_changes(&ids, &c), ["a", "b", "c", "d", "z"]);
    }

    /// However many ids a server sends, what is kept stays bounded.
    #[test]
    fn query_changes_are_bounded() {
        let c = jmap::QueryChanges {
            added: (0..MOST_MAILBOXES + 50)
                .map(|i| (format!("m{i}"), i))
                .collect(),
            ..Default::default()
        };
        assert_eq!(apply_query_changes(&[], &c).len(), MOST_MAILBOXES);
    }

    /// Only the account's own folders are renamed, moved, subscribed to or
    /// deleted: not standard folders, nor those collecting others' mail.
    #[test]
    fn own_folders_leave_out_standard_and_collections() {
        let places = [
            place("i", "Inbox", Some(Folder::Inbox), false),
            place("all", "All Mail", None, true),
            place("w", "Work", None, false),
            place("c", "Work/Clients", None, false),
        ];
        assert_eq!(own_folder(&places, "Work").unwrap().id, "w");
        assert!(own_folder(&places, "Inbox").is_err());
        assert!(own_folder(&places, "All Mail").is_err());
        assert!(own_folder(&places, "Nowhere").is_err());
    }

    #[test]
    fn moved_paths_follow_ids() {
        let before = [
            place("w", "Work", None, false),
            place("c", "Work/Clients", None, false),
            place("p", "Personal", None, false),
        ];
        let after = [
            place("w", "Archive/Work", None, false),
            place("c", "Archive/Work/Clients", None, false),
            place("p", "Personal", None, false),
        ];
        assert_eq!(
            moved_paths(&before, &after),
            [
                ("Work".to_owned(), "Archive/Work".to_owned()),
                ("Work/Clients".to_owned(), "Archive/Work/Clients".to_owned()),
            ]
        );
        assert!(inside_or_same("Work", "Work/Clients"));
        assert!(!inside_or_same("Work", "Workshop"));
        assert_eq!(parent_path("Work/Clients"), Some("Work"));
        assert_eq!(parent_path("Work"), None);
    }
}
