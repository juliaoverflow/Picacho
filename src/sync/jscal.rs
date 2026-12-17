//! Calendars, tasks and contacts over JMAP: JMAP for Calendars (JSCalendar
//! events, RFC 8984), JMAP for Task Lists (JSCalendar tasks) and JMAP for
//! Contacts (RFC 9610, JSContact cards, RFC 9553), turned into and from
//! the same events, tasks and cards CalDAV and CardDAV give
//! (`ical::Event`, `carddav::Card`), so the rest of Picacho treats them
//! alike.
//!
//! What Picacho doesn't show is kept: an event or card read from the server
//! keeps its JSON, and a change patches only the properties Picacho edits.
use crate::sync::caldav::Share;
use crate::sync::dav::{Access, FoundPrincipal};
use crate::sync::jmap::{CALENDARS, CONTACTS, TASKS};
use crate::sync::{carddav::Card, ical, jmap::Session};
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use serde_json::{Map, Value, json};

/// A card's further properties as JSContact.
mod card_fields;

// Calendars.

/// A calendar on a JMAP server.
/// A method refused for a reason worth handling: `stateMismatch`
/// (`ifInState` no longer holds), `unknownMethod`, `forbidden`…
fn refused(e: &anyhow::Error, kind: &str) -> bool {
    e.downcast_ref::<crate::sync::jmap::MethodError>()
        .is_some_and(|m| m.is(kind))
}
// Others' accounts.
//
// What others share with the sign-in (calendars, task lists, address
// books: RFC 8620 §2 accounts with `isPersonal` false, JMAP Sharing RFC
// 9670) is in their accounts, read alongside its own. An id from another's
// account is `<account>:<id>` here (`:` is never in a JMAP id, RFC 8620
// §1.2), so the rest of Picacho keeps it as it keeps any id, and a state
// over several accounts is one string (`states_text`). Where nothing is
// shared, ids and states are the server's, as before.

/// Between an account and an id from it, in ids from others' accounts.
const ACCOUNT_SEP: char = ':';
/// What starts a state over several accounts (JSON: by account).
const STATES: &str = "picacho-states:";
/// The longest state over several accounts read back.
const MAX_STATES_TEXT: usize = 64 * 1024;

/// An id from `account` as the rest of Picacho has it.
fn qualified(account: &str, own: &str, id: &str) -> String {
    if account == own {
        id.to_owned()
    } else {
        format!("{account}{ACCOUNT_SEP}{id}")
    }
}
/// The account an id here is from (`own` unless another's sharing `cap`
/// qualifies it), and the id the server gave.
fn route<'a>(s: &Session, cap: &str, own: &str, id: &'a str) -> Result<(String, &'a str)> {
    match id.split_once(ACCOUNT_SEP) {
        None => Ok((own.to_owned(), id)),
        Some((account, raw)) => {
            ensure!(
                s.shares(account, cap),
                t!("sync-jscal-the-server-no-longer-has-it")
            );
            Ok((account.to_owned(), raw))
        }
    }
}
/// The accounts read for `cap`: the sign-in's own, then others' sharing
/// it, with their owners' names: the owner's principal's where the server
/// says who that is (RFC 9670 §1.5.2), else the account's.
fn accounts_for(s: &Session, cap: &str, own: &str) -> Vec<(String, Option<String>)> {
    let mut out = vec![(own.to_owned(), None)];
    for (id, name) in s.shared_accounts(cap) {
        if id != own {
            let owner = s.owner_name(id).unwrap_or_else(|| name.to_owned());
            out.push((id.to_owned(), Some(owner)));
        }
    }
    out
}
/// `ids` by the account they're from, as the server gave them: the own
/// account first (always, even with none), then others' with any. Ids of
/// accounts that no longer share are left out.
fn by_account(s: &Session, cap: &str, own: &str, ids: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = vec![(own.to_owned(), Vec::new())];
    for id in ids {
        let Ok((account, raw)) = route(s, cap, own, id) else {
            continue;
        };
        match out.iter_mut().find(|(a, _)| *a == account) {
            Some((_, list)) => list.push(raw.to_owned()),
            None => out.push((account, vec![raw.to_owned()])),
        }
    }
    out
}
/// A collection's name, with its owner's where it's another's.
fn shown_name(name: &str, owner: Option<&str>) -> String {
    match owner {
        Some(o) => format!("{name} ({o})"),
        None => name.to_owned(),
    }
}
/// The states in a state string, by account: a plain state is the own
/// account's (as before anything was shared). `None` where it can't be read.
fn states_of(text: &str, own: &str) -> Option<std::collections::BTreeMap<String, String>> {
    match text.strip_prefix(STATES) {
        None => Some([(own.to_owned(), text.to_owned())].into_iter().collect()),
        Some(_) if text.len() > MAX_STATES_TEXT => None,
        Some(json) => serde_json::from_str(json).ok(),
    }
}
/// States by account as one string: the own account's alone as it is.
fn states_text(states: &std::collections::BTreeMap<String, String>, own: &str) -> String {
    match states.iter().next() {
        Some((a, st)) if states.len() == 1 && a == own => st.clone(),
        _ => format!(
            "{STATES}{}",
            serde_json::to_string(states).unwrap_or_default()
        ),
    }
}
/// Whether states read before (`known`) cover exactly the accounts read
/// now: an account newly shared, or no longer, means reading all again.
fn same_accounts(known: &std::collections::BTreeMap<String, String>, now: &[String]) -> bool {
    known.len() == now.len() && now.iter().all(|a| known.contains_key(a))
}

/// What `Foo/changes` said since a state: created, updated and destroyed
/// ids, and the new state. `None` when the server can't say (too old a
/// state, or more changes than asked for at once), and everything is to
/// be read again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub changed: Vec<String>,
    pub destroyed: Vec<String>,
    pub state: String,
}
fn changes(s: &Session, method: &str, account: &str, since: &str) -> Result<Option<Changed>> {
    let mut out = Changed::default();
    let mut since = since.to_owned();
    // Several pages where there is more (hasMoreChanges), up to a bound:
    // past it, reading whole is cheaper.
    for _ in 0..20 {
        let v = match s.call_one(
            method,
            json!({ "accountId": account, "sinceState": since, "maxChanges": 500 }),
        ) {
            Ok(v) => v,
            // RFC 8620 §5.2: too old a state, or a server without the
            // method: everything is read again.
            Err(e) if crate::sync::jmap::must_resync(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let ids = |key: &str| -> Vec<String> {
            v[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().map(str::to_owned))
                .collect()
        };
        out.changed.extend(ids("created"));
        out.changed.extend(ids("updated"));
        out.destroyed.extend(ids("destroyed"));
        since = v["newState"].as_str().unwrap_or_default().to_owned();
        out.state = since.clone();
        if !v["hasMoreChanges"].as_bool().unwrap_or(false) {
            let destroyed: std::collections::HashSet<&String> = out.destroyed.iter().collect();
            out.changed.retain(|id| !destroyed.contains(id));
            out.changed.sort();
            out.changed.dedup();
            return Ok(Some(out));
        }
    }
    Ok(None)
}
/// `Foo/get` of `ids` in pieces the server takes (`maxObjectsInGet`):
/// the objects and the state they were read in.
fn get_all(
    s: &Session,
    method: &str,
    account: &str,
    ids: &[String],
) -> Result<(Vec<Value>, String)> {
    let mut list = Vec::new();
    let mut state = String::new();
    for chunk in ids.chunks(s.max_get()) {
        let v = s.call_one(method, json!({ "accountId": account, "ids": chunk }))?;
        list.extend(v["list"].as_array().cloned().unwrap_or_default());
        state = v["state"].as_str().unwrap_or_default().to_owned();
    }
    Ok((list, state))
}
/// Every id `Foo/query` lists for `filter`, a page at a time (each from
/// just past the last one's final id, `Session::query_page`), so a
/// server's own limit on results doesn't cut the list short.
fn query_all(s: &Session, method: &str, account: &str, filter: Value) -> Result<Vec<String>> {
    let mut ids: Vec<String> = Vec::new();
    let page = s.max_get().min(500);
    loop {
        let v = s.query_page(
            method,
            json!({ "accountId": account, "filter": filter, "limit": page, "calculateTotal": true }),
            ids.last().map(String::as_str),
            ids.len(),
        )?;
        let got: Vec<String> = v["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str().map(str::to_owned))
            .collect();
        let n = got.len();
        ids.extend(got);
        let total = v["total"].as_u64().map(|t| t as usize);
        // Done: all listed, or a short page from a server without totals.
        if n == 0 || total.is_some_and(|t| ids.len() >= t) || (total.is_none() && n < page) {
            break;
        }
        // A bound against a server that never says it's done.
        if ids.len() > 200_000 {
            break;
        }
    }
    Ok(ids)
}
/// An event's version on the server now (`event_version`), by id.
pub fn version_of(s: &Session, id: &str) -> Result<String> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let (account, id) = route(s, CALENDARS, own, id)?;
    let (list, _) = get_all(s, "CalendarEvent/get", &account, &[id.to_owned()])?;
    Ok(list.first().map(event_version).unwrap_or_default())
}
/// An event's version for `Stored::etag`: as a card's.
pub fn event_version(v: &Value) -> String {
    card_version(v)
}
/// Events created or changed, ids gone, and the new state.
pub type EventChanges = (Vec<JmapEvent>, Vec<String>, String);
/// Cards created or changed, hrefs gone, and the new state.
pub type CardChanges = (Vec<Card>, Vec<String>, String);
/// A card's version for `Card::etag`: JSContact's `updated` where the
/// server keeps it, else a hash of the card as given (any change changes it).
fn card_version(v: &Value) -> String {
    if let Some(u) = v["updated"].as_str().filter(|u| !u.is_empty()) {
        return u.to_owned();
    }
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(v.to_string().as_bytes());
    digest.iter().take(12).map(|b| format!("{b:02x}")).collect()
}
/// A write refused because the server's copy changed since it was read
/// (`stateMismatch`): read it again rather than overwrite what changed.
#[derive(Debug)]
pub struct Conflict(pub &'static str);
impl std::fmt::Display for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Conflict {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JmapCalendar {
    pub id: String,
    pub name: String,
    pub color: String,
    pub writable: bool,
}

/// The calendars of the sign-in's calendar account, then those others
/// share with it (named with their owner's name; those it unsubscribed
/// from, `isSubscribed` false, left out).
pub fn calendars(s: &Session) -> Result<Vec<JmapCalendar>> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let mut out = Vec::new();
    for (account, owner) in accounts_for(s, CALENDARS, own) {
        let v = match s.call_one("Calendar/get", json!({ "accountId": account, "ids": null })) {
            Ok(v) => v,
            // Another's account that stopped sharing meanwhile.
            Err(_) if owner.is_some() => continue,
            Err(e) => return Err(e),
        };
        out.extend(calendars_of(&v, &account, own, owner.as_deref()));
    }
    Ok(out)
}
/// The calendars in a `Calendar/get` answer from `account`.
fn calendars_of(v: &Value, account: &str, own: &str, owner: Option<&str>) -> Vec<JmapCalendar> {
    v["list"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| owner.is_none() || c["isSubscribed"].as_bool() != Some(false))
        .filter_map(|c| {
            Some(JmapCalendar {
                id: qualified(account, own, c["id"].as_str()?),
                name: shown_name(c["name"].as_str().unwrap_or("Calendar"), owner),
                color: c["color"].as_str().unwrap_or_default().to_owned(),
                // Without rights listed, assume it can be written; with
                // them, as they say.
                writable: if c["myRights"].is_object() {
                    c["myRights"]["mayWriteAll"].as_bool().unwrap_or(false)
                        || c["myRights"]["mayWriteOwn"].as_bool().unwrap_or(false)
                } else {
                    true
                },
            })
        })
        .collect()
}

/// A calendars or contacts account's limits (JMAP for Calendars and RFC
/// 9610 §1.3): how many calendars or books an event or card may be in, and
/// whether new ones may be made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollectionLimits {
    pub max_per_item: Option<usize>,
    pub may_create: bool,
}
/// The limits of the sign-in's calendars (`Calendar`) or contacts
/// (`AddressBook`) account, from the session.
// Backend-only until the UI calls it: calendars' and contacts' account
// limits.
#[cfg_attr(not(test), allow(dead_code))]
pub fn collection_limits(caps: &Value, kind: &str) -> CollectionLimits {
    let (per, create) = match kind {
        "Calendar" => ("maxCalendarsPerEvent", "mayCreateCalendar"),
        _ => ("maxAddressBooksPerCard", "mayCreateAddressBook"),
    };
    CollectionLimits {
        max_per_item: caps[per]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n > 0),
        may_create: caps[create].as_bool().unwrap_or(true),
    }
}

/// The most people one calendar or address book is shown shared with, and
/// the most a directory search lists: bounds against a server's answer,
/// whatever its size.
const MOST_SHARES: usize = 1_000;
pub const DIRECTORY_MOST: usize = 50;
/// The longest text a directory is searched for, in characters.
const LONGEST_SEARCH: usize = 200;
/// The longest refusal shown from a server, in characters.
const LONGEST_REFUSAL: usize = 300;

/// What a server said when it refused a change (`notUpdated`'s
/// SetError, RFC 8620 §5.3): its description, else its type, kept short.
fn refusal(e: &Value) -> String {
    let text = e["description"]
        .as_str()
        .filter(|d| !d.trim().is_empty())
        .or(e["type"].as_str())
        .unwrap_or(t!("sync-jscal-refused"));
    let mut out: String = text
        .chars()
        .filter(|c| !c.is_control())
        .take(LONGEST_REFUSAL)
        .collect();
    if text.chars().count() > LONGEST_REFUSAL {
        out.push('…');
    }
    out
}

/// An id a server gave, checked before it's sent back or put in a patch
/// path: not empty, no longer than RFC 8620 §1.2 allows, and without
/// control characters.
fn checked_id(id: &str) -> Result<&str> {
    ensure!(
        !id.is_empty() && id.len() <= 255 && !id.chars().any(char::is_control),
        t!("sync-jscal-not-an-id-the-server-gave")
    );
    Ok(id)
}

/// `key` as one part of a patch's JSON Pointer (RFC 6901 §3): `~` and `/`
/// escaped.
fn pointer_part(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// The sign-in's account for what may be shared (calendars, address
/// books), where the server shares (it has a directory, RFC 9670 §3).
///
/// For collection `id`: the account it's in (another's, for one shared
/// with the sign-in, where the server will refuse sharing it on), and its
/// id there.
fn sharing_account<'a>(s: &Session, kind: &str, id: &'a str) -> Result<(String, &'a str)> {
    let (account, cap) = match kind {
        "Calendar" => (s.calendars_account(), CALENDARS),
        "AddressBook" => (s.contacts_account(), CONTACTS),
        // A task list (draft-ietf-jmap-tasks §2: `shareWith`, RFC 9670 §3).
        "TaskList" => (s.tasks_account(), TASKS),
        _ => bail!(t!("sync-jscal-only-calendars-and-address-books-are")),
    };
    let own = account.with_context(|| t!("sync-jscal-this-jmap-server-doesnt-keep-those"))?;
    ensure!(
        s.principals_account().is_some(),
        t!("sync-jscal-this-jmap-server-doesnt-share")
    );
    route(s, cap, own, id)
}

/// Changes one calendar or address book (`Foo/set`'s `update`), failing
/// with what the server said where it refused.
fn update_collection(
    s: &Session,
    kind: &str,
    account: &str,
    id: &str,
    patch: Map<String, Value>,
) -> Result<()> {
    let v = s.call_one(
        &format!("{kind}/set"),
        json!({ "accountId": account, "update": { id: patch } }),
    )?;
    if let Some(e) = v["notUpdated"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-share-it",
            error = refusal(e)
        ));
    }
    Ok(())
}

/// Who a calendar or address book is shared with, and what each may do
/// (`shareWith`, RFC 9670 §3): by principal id, the rights given. Replaces
/// whom it was shared with before.
// Backend-only until the UI calls it: replacing whom a collection is
// shared with at once (`share_one` changes one person's entry).
#[cfg_attr(not(test), allow(dead_code))]
pub fn share_with(s: &Session, kind: &str, id: &str, with: &Map<String, Value>) -> Result<()> {
    let (account, id) = sharing_account(s, kind, id)?;
    let mut patch = Map::new();
    patch.insert("shareWith".into(), Value::Object(with.clone()));
    update_collection(s, kind, &account, checked_id(id)?, patch)
}

/// The rights of a calendar (JMAP for Calendars' CalendarRights) and of an
/// address book (RFC 9610 §2's AddressBookRights) that Picacho's three
/// kinds of access set; others the server keeps stay as they were.
const CALENDAR_RIGHTS: [&str; 6] = [
    "mayReadFreeBusy",
    "mayReadItems",
    "mayWriteAll",
    "mayWriteOwn",
    "mayUpdatePrivate",
    "mayRSVP",
];
const BOOK_RIGHTS: [&str; 2] = ["mayRead", "mayWrite"];
/// A task list's (draft-ietf-jmap-tasks' TaskListRights), as a calendar's
/// without free-busy.
const TASK_LIST_RIGHTS: [&str; 5] = [
    "mayReadItems",
    "mayWriteAll",
    "mayWriteOwn",
    "mayUpdatePrivate",
    "mayRSVP",
];

/// `access` as the rights `shareWith` gives a principal (RFC 9670 §3),
/// over `kept`, the rights they have now. Rights Picacho doesn't show
/// (sharing it on, deleting it) are kept where they read and write, and
/// taken away where they're given less.
pub fn share_rights(kind: &str, access: Access, kept: Option<&Value>) -> Result<Value> {
    // Offered for Tuta alone: never more here than read and write.
    let access = match access {
        Access::Share => Access::ReadWrite,
        a => a,
    };
    let (all, given): (&[&str], &[&str]) = match (kind, access) {
        ("Calendar", Access::FreeBusy) => (&CALENDAR_RIGHTS, &["mayReadFreeBusy"]),
        ("Calendar", Access::Read) => (
            &CALENDAR_RIGHTS,
            &["mayReadFreeBusy", "mayReadItems", "mayUpdatePrivate"],
        ),
        ("Calendar", Access::ReadWrite) => (&CALENDAR_RIGHTS, &CALENDAR_RIGHTS),
        ("AddressBook", Access::Read) => (&BOOK_RIGHTS, &["mayRead"]),
        ("AddressBook", Access::ReadWrite) => (&BOOK_RIGHTS, &BOOK_RIGHTS),
        ("AddressBook", Access::FreeBusy) => {
            bail!(t!("sync-jscal-address-books-have-no-free-busy"))
        }
        ("TaskList", Access::Read) => (&TASK_LIST_RIGHTS, &["mayReadItems", "mayUpdatePrivate"]),
        ("TaskList", Access::ReadWrite) => (&TASK_LIST_RIGHTS, &TASK_LIST_RIGHTS),
        ("TaskList", Access::FreeBusy) => {
            bail!(t!("sync-jscal-task-lists-have-no-free-busy"))
        }
        _ => bail!(t!("sync-jscal-only-calendars-and-address-books-are")),
    };
    let mut rights: Map<String, Value> = kept
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.is_boolean())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    if access != Access::ReadWrite {
        for v in rights.values_mut() {
            *v = Value::Bool(false);
        }
    }
    for right in all {
        rights.insert((*right).to_owned(), Value::Bool(given.contains(right)));
    }
    Ok(Value::Object(rights))
}

/// The access a principal's rights in `shareWith` amount to, if any.
pub fn access_of(kind: &str, rights: &Value) -> Option<Access> {
    let has = |k: &str| rights[k].as_bool() == Some(true);
    match kind {
        "Calendar" if has("mayWriteAll") => Some(Access::ReadWrite),
        "Calendar" if has("mayReadItems") => Some(Access::Read),
        "Calendar" if has("mayReadFreeBusy") => Some(Access::FreeBusy),
        "AddressBook" if has("mayWrite") => Some(Access::ReadWrite),
        "AddressBook" if has("mayRead") => Some(Access::Read),
        "TaskList" if has("mayWriteAll") => Some(Access::ReadWrite),
        "TaskList" if has("mayReadItems") => Some(Access::Read),
        _ => None,
    }
}

/// A calendar's or address book's `shareWith` as the server has it now:
/// `None` where it's shared with no one (null).
fn share_map(
    s: &Session,
    kind: &str,
    account: &str,
    id: &str,
) -> Result<Option<Map<String, Value>>> {
    let v = s.call_one(
        &format!("{kind}/get"),
        json!({ "accountId": account, "ids": [id], "properties": ["id", "shareWith"] }),
    )?;
    let found = v["list"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|c| c["id"] == id)
        .with_context(|| t!("sync-jscal-the-server-no-longer-has-it"))?;
    Ok(found["shareWith"].as_object().cloned())
}

/// Who a calendar or address book (`kind`, `id`) is shared with, with their
/// names and addresses where the directory gives them, by name. The
/// sign-in itself, the owner of another's account it's in, and rights
/// that give nothing Picacho shows, aren't listed.
pub fn shares(s: &Session, kind: &str, id: &str) -> Result<Vec<Share>> {
    let (account, id) = sharing_account(s, kind, id)?;
    let with = share_map(s, kind, &account, checked_id(id)?)?.unwrap_or_default();
    let me = s.current_principal();
    // In another's account, its owner has it as theirs (RFC 9670 §1.5.2).
    let owner = s.owner_of(&account).map(|(_, p)| p);
    let entries: Vec<(String, Access)> = with
        .iter()
        .filter(|(p, _)| Some(p.as_str()) != me && Some(p.as_str()) != owner)
        .filter(|(p, _)| checked_id(p).is_ok())
        .filter_map(|(p, rights)| Some((p.clone(), access_of(kind, rights)?)))
        .take(MOST_SHARES)
        .collect();
    let ids: Vec<String> = entries.iter().map(|(p, _)| p.clone()).collect();
    // Named where the directory says; by id alone where it can't.
    let named: std::collections::HashMap<String, Principal> = if ids.is_empty() {
        Default::default()
    } else {
        principals(s, Some(&ids), Some(NAMING))
            .unwrap_or_default()
            .into_iter()
            .map(|p| (p.id.clone(), p))
            .collect()
    };
    let mut out: Vec<Share> = entries
        .into_iter()
        .map(|(principal, access)| {
            let p = named.get(&principal);
            Share {
                name: p.map(|p| p.name.clone()).unwrap_or_default(),
                addresses: p
                    .map(|p| p.email.clone())
                    .filter(|e| !e.is_empty())
                    .into_iter()
                    .collect(),
                principal,
                access,
            }
        })
        .collect();
    out.sort_by_cached_key(|s| {
        let shown = if s.name.is_empty() {
            s.addresses.first().unwrap_or(&s.principal)
        } else {
            &s.name
        };
        (shown.to_lowercase(), s.principal.clone())
    });
    Ok(out)
}

/// Shares a calendar or address book (`kind`, `id`) with `principal`, with
/// `access`; `None` stops sharing it with them. Only their entry changes
/// (a patch of `shareWith/<id>`, RFC 8620 §5.3), so others' sharing,
/// changed meanwhile elsewhere, stays.
pub fn share_one(
    s: &Session,
    kind: &str,
    id: &str,
    principal: &str,
    access: Option<Access>,
) -> Result<()> {
    let (account, id) = sharing_account(s, kind, id)?;
    let (id, principal) = (checked_id(id)?, checked_id(principal)?);
    ensure!(
        s.current_principal() != Some(principal),
        t!("sync-jscal-its-yours-already")
    );
    let mut patch = Map::new();
    match (share_map(s, kind, &account, id)?, access) {
        // Shared with no one: a patch inside shareWith would be refused
        // (RFC 8620 §5.3: its parts must be there), so the whole of it.
        (None, None) => return Ok(()),
        (None, Some(a)) => {
            let mut with = Map::new();
            with.insert(principal.to_owned(), share_rights(kind, a, None)?);
            let mut patch = Map::new();
            patch.insert("shareWith".into(), Value::Object(with));
            return update_collection(s, kind, &account, id, patch);
        }
        (Some(with), None) if !with.contains_key(principal) => return Ok(()),
        (Some(_), None) => {
            patch.insert(
                format!("shareWith/{}", pointer_part(principal)),
                Value::Null,
            );
        }
        (Some(with), Some(a)) => {
            patch.insert(
                format!("shareWith/{}", pointer_part(principal)),
                share_rights(kind, a, with.get(principal))?,
            );
        }
    }
    update_collection(s, kind, &account, id, patch)
}

/// A principal in the server's directory (RFC 9670 §2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Principal {
    pub id: String,
    /// `individual`, `group`, `resource`, `location` or `other`.
    pub kind: String,
    pub name: String,
    pub email: String,
    /// The accounts it has that the sign-in may reach, by id.
    pub accounts: Vec<String>,
}
impl Principal {
    /// Whether it can be shared with: a person or a group (or another kind
    /// the server names), not a room or a resource.
    pub fn shareable(&self) -> bool {
        !matches!(self.kind.as_str(), "resource" | "location")
    }
}
/// What a principal is named by, asked for where its accounts aren't
/// needed (their capabilities can be large).
const NAMING: &[&str] = &["id", "type", "name", "email"];

/// A directory's address, where it is one: an address, without spaces or
/// control characters, no longer than SMTP allows.
fn address_of(v: &Value) -> String {
    v.as_str()
        .map(str::trim)
        .filter(|e| {
            e.len() <= 254
                && e.split_once('@')
                    .is_some_and(|(local, host)| !local.is_empty() && !host.is_empty())
                && !e.chars().any(|c| c.is_whitespace() || c.is_control())
        })
        .unwrap_or_default()
        .to_owned()
}
fn principal_of(p: &Value) -> Option<Principal> {
    let id = p["id"].as_str().filter(|id| checked_id(id).is_ok())?;
    Some(Principal {
        id: id.to_owned(),
        kind: p["type"].as_str().unwrap_or("individual").to_owned(),
        name: p["name"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_control())
            .take(256)
            .collect(),
        email: address_of(&p["email"]),
        accounts: p["accounts"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k.clone())
            .collect(),
    })
}
/// Principals by id (Principal/get, RFC 9670 §2.1), in pieces the server
/// takes, or all (`None`); with only `properties` where given.
pub fn principals(
    s: &Session,
    ids: Option<&[String]>,
    properties: Option<&[&str]>,
) -> Result<Vec<Principal>> {
    let account = s
        .principals_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-directory"))?
        .to_owned();
    let get = |ids: Option<&[String]>| -> Result<Vec<Principal>> {
        let v = s.call_one(
            "Principal/get",
            json!({ "accountId": account, "ids": ids, "properties": properties }),
        )?;
        Ok(v["list"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(principal_of)
            .collect())
    };
    match ids {
        None => get(None),
        Some(ids) => {
            let mut out = Vec::with_capacity(ids.len());
            for chunk in ids.chunks(s.max_get()) {
                out.extend(get(Some(chunk))?);
            }
            Ok(out)
        }
    }
}

/// People in the server's directory whose name or address has `text`
/// (Principal/query's `text` filter, RFC 9670 §2.3), at most `most`, in
/// the server's order; the sign-in itself isn't one. A server that can't
/// search its directory has it read whole and searched here.
pub fn find_principals(s: &Session, text: &str, most: usize) -> Result<Vec<Principal>> {
    let text: String = text.trim().chars().take(LONGEST_SEARCH).collect();
    ensure!(
        !text.is_empty(),
        t!("sync-caldav-share-type-a-name-or-address")
    );
    let account = s
        .principals_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-directory"))?
        .to_owned();
    let most = most.clamp(1, DIRECTORY_MOST * 4);
    let me = s.current_principal().map(str::to_owned);
    let queried = match s.call_one(
        "Principal/query",
        // One more than wanted: the sign-in may be among them.
        json!({ "accountId": account, "filter": { "text": text }, "limit": most + 1 }),
    ) {
        Ok(v) => Some(
            v["ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.as_str().filter(|i| checked_id(i).is_ok()))
                .filter(|i| me.as_deref() != Some(*i))
                .take(most)
                .map(str::to_owned)
                .collect::<Vec<String>>(),
        ),
        Err(e)
            if refused(&e, "unknownMethod")
                || refused(&e, "unsupportedFilter")
                || refused(&e, "invalidArguments") =>
        {
            None
        }
        Err(e) => return Err(e),
    };
    let mut found = match queried {
        Some(ids) if ids.is_empty() => Vec::new(),
        Some(ids) => {
            let order: std::collections::HashMap<&str, usize> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| (id.as_str(), i))
                .collect();
            let mut list: Vec<Principal> = principals(s, Some(&ids), Some(NAMING))?
                .into_iter()
                .filter(|p| order.contains_key(p.id.as_str()))
                .collect();
            list.sort_by_key(|p| order[p.id.as_str()]);
            list.dedup_by(|a, b| a.id == b.id);
            list
        }
        None => {
            let needle = text.to_lowercase();
            principals(s, None, Some(NAMING))?
                .into_iter()
                .filter(|p| {
                    p.name.to_lowercase().contains(&needle)
                        || p.email.to_lowercase().contains(&needle)
                })
                .collect()
        }
    };
    found.retain(|p| me.as_deref() != Some(p.id.as_str()));
    found.truncate(most);
    Ok(found)
}

/// People to share a calendar or address book with, found in the
/// directory by `text`: as CalDAV's principals are, their id in `href`.
pub fn find_people(s: &Session, text: &str) -> Result<Vec<FoundPrincipal>> {
    Ok(find_principals(s, text, DIRECTORY_MOST)?
        .into_iter()
        .filter(Principal::shareable)
        .map(|p| FoundPrincipal {
            href: p.id,
            addresses: (!p.email.is_empty())
                .then_some(p.email)
                .into_iter()
                .collect(),
            name: p.name,
        })
        .collect())
}

/// Where a card found in a JMAP server's directory says it came from:
/// kept until contacts are next read, never written back.
pub const DIRECTORY_HREF: &str = "jmap-directory:";

/// People and groups in the directory with an address, found by `text`,
/// as cards for the address book (as Microsoft 365's directory is
/// searched).
pub fn directory_cards(s: &Session, text: &str, most: usize) -> Result<Vec<Card>> {
    Ok(find_principals(s, text, most)?
        .into_iter()
        .filter(|p| matches!(p.kind.as_str(), "individual" | "group") && !p.email.is_empty())
        .map(|p| Card {
            uid: format!("jmap-directory-{}", p.id),
            href: format!("{DIRECTORY_HREF}{}", p.id),
            name: p.name,
            emails: vec![p.email],
            ..Default::default()
        })
        .collect())
}

/// An event as kept here, with where it is on the JMAP server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JmapEvent {
    pub id: String,
    pub calendar: String,
    pub event: ical::Event,
    pub overrides: Vec<ical::Event>,
    /// The event's JSON as the server gave it.
    pub json: Value,
}

/// A JSCalendar duration (`PT1H30M`, `P1D`) in seconds.
fn duration(text: &str) -> Option<i64> {
    let text = text.strip_prefix('P')?;
    let (days, time) = match text.split_once('T') {
        Some((d, t)) => (d, t),
        None => (text, ""),
    };
    let mut total = 0i64;
    let mut number = String::new();
    for c in days.chars() {
        if c.is_ascii_digit() {
            number.push(c);
        } else {
            let n: i64 = number.parse().ok()?;
            number.clear();
            total += match c {
                'W' => n * 7 * 86_400,
                'D' => n * 86_400,
                _ => return None,
            };
        }
    }
    for c in time.chars() {
        if c.is_ascii_digit() {
            number.push(c);
        } else {
            let n: i64 = number.parse().ok()?;
            number.clear();
            total += match c {
                'H' => n * 3600,
                'M' => n * 60,
                'S' => n,
                _ => return None,
            };
        }
    }
    Some(total)
}

/// Seconds as a JSCalendar duration.
fn write_duration(seconds: i64) -> String {
    let seconds = seconds.max(0);
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let mut out = String::from("P");
    if days > 0 {
        out.push_str(&format!("{days}D"));
    }
    if rest > 0 || days == 0 {
        out.push('T');
        let (h, m, s) = (rest / 3600, rest % 3600 / 60, rest % 60);
        if h > 0 {
            out.push_str(&format!("{h}H"));
        }
        if m > 0 {
            out.push_str(&format!("{m}M"));
        }
        if s > 0 || (h == 0 && m == 0) {
            out.push_str(&format!("{s}S"));
        }
    }
    out
}

/// A JSCalendar LocalDateTime in `zone` (or UTC, or floating as UTC) as a
/// Unix time.
fn local_to_utc(local: &str, zone: Option<&str>) -> Option<i64> {
    // Fractional seconds are allowed (RFC 8984 §1.4.4); only whole ones
    // matter here.
    let local = local.split('.').next().unwrap_or(local);
    let naive = NaiveDateTime::parse_from_str(local, "%Y-%m-%dT%H:%M:%S").ok()?;
    match zone.and_then(|z| z.parse::<chrono_tz::Tz>().ok()) {
        Some(tz) => tz
            .from_local_datetime(&naive)
            .earliest()
            .map(|t| t.timestamp()),
        None => Some(Utc.from_utc_datetime(&naive).timestamp()),
    }
}

/// A Unix time as a LocalDateTime in `zone` (UTC where there's none).
fn utc_to_local(t: i64, zone: &str) -> String {
    let at = DateTime::from_timestamp(t, 0).unwrap_or_default();
    match zone.parse::<chrono_tz::Tz>() {
        Ok(tz) => at
            .with_timezone(&tz)
            .format("%Y-%m-%dT%H:%M:%S")
            .to_string(),
        Err(_) => at.format("%Y-%m-%dT%H:%M:%S").to_string(),
    }
}

/// JSCalendar's (and iCalendar's) days of the week.
const WEEKDAYS: [&str; 7] = ["mo", "tu", "we", "th", "fr", "sa", "su"];
/// A calendar system's name as RRULE can carry it: a CLDR name (RFC 7529
/// §4.1), so letters, digits and dashes, never `;` or `=`.
fn rule_token(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
/// A BYMONTH value: a month number, a leap month (`5L`, RFC 7529 §4.2).
fn month_token(m: &str) -> bool {
    let digits = m.strip_suffix(['L', 'l']).unwrap_or(m);
    !digits.is_empty() && digits.len() <= 2 && digits.bytes().all(|b| b.is_ascii_digit())
}

/// JSCalendar's recurrence rule (an object) as an RRULE, for the
/// properties the RRULE has.
/// `zone` is the event's: a rule's `until` is a LocalDateTime in it (RFC
/// 8984 §4.3.3), and iCalendar's UNTIL is in UTC.
fn rrule(rule: &Value, zone: Option<&str>) -> Option<String> {
    let freq = rule["frequency"].as_str()?.to_ascii_uppercase();
    let mut parts = Vec::new();
    // RFC 8984 §4.3.3 / RFC 7529: another calendar system, and what a
    // date it lacks becomes; both RRULE parts, SKIP only with RSCALE.
    let rscale = rule["rscale"]
        .as_str()
        .filter(|s| rule_token(s) && !s.eq_ignore_ascii_case("gregorian"));
    let skip = rule["skip"]
        .as_str()
        .filter(|s| ["backward", "forward"].contains(&s.to_ascii_lowercase().as_str()));
    if let Some(scale) = rscale.or(skip.map(|_| "gregorian")) {
        parts.push(format!("RSCALE={}", scale.to_ascii_uppercase()));
    }
    parts.push(format!("FREQ={freq}"));
    if let Some(skip) = skip {
        parts.push(format!("SKIP={}", skip.to_ascii_uppercase()));
    }
    if let Some(day) = rule["firstDayOfWeek"]
        .as_str()
        .map(str::to_ascii_lowercase)
        .filter(|d| WEEKDAYS.contains(&d.as_str()) && d != "mo")
    {
        parts.push(format!("WKST={}", day.to_ascii_uppercase()));
    }
    if let Some(n) = rule["interval"].as_u64().filter(|n| *n > 1) {
        parts.push(format!("INTERVAL={n}"));
    }
    if let Some(n) = rule["count"].as_u64() {
        parts.push(format!("COUNT={n}"));
    }
    if let Some(until) = rule["until"].as_str()
        && let Some(t) = local_to_utc(until, zone)
    {
        parts.push(format!(
            "UNTIL={}",
            DateTime::from_timestamp(t, 0)?.format("%Y%m%dT%H%M%SZ")
        ));
    }
    let days: Vec<String> = rule["byDay"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let day = d["day"].as_str()?.to_ascii_uppercase();
            Some(match d["nthOfPeriod"].as_i64() {
                Some(n) => format!("{n}{day}"),
                None => day,
            })
        })
        .collect();
    if !days.is_empty() {
        parts.push(format!("BYDAY={}", days.join(",")));
    }
    for (key, name) in [
        ("byMonthDay", "BYMONTHDAY"),
        ("byYearDay", "BYYEARDAY"),
        ("byWeekNo", "BYWEEKNO"),
        ("byHour", "BYHOUR"),
        ("byMinute", "BYMINUTE"),
        ("bySecond", "BYSECOND"),
        ("bySetPosition", "BYSETPOS"),
    ] {
        let values: Vec<String> = rule[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n.as_i64().map(|n| n.to_string()))
            .collect();
        if !values.is_empty() {
            parts.push(format!("{name}={}", values.join(",")));
        }
    }
    // Leap months are `5L` (RFC 7529 §4.2); anything else is left out.
    let months: Vec<String> = rule["byMonth"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            m.as_str()
                .filter(|m| month_token(m))
                .map(str::to_ascii_uppercase)
        })
        .collect();
    if !months.is_empty() {
        parts.push(format!("BYMONTH={}", months.join(",")));
    }
    Some(parts.join(";"))
}

/// An RRULE as JSCalendar's recurrence rule.
/// `zone` is the event's: a UTC UNTIL becomes a LocalDateTime in it.
fn write_rrule(text: &str, zone: &str) -> Option<Value> {
    let mut rule = Map::new();
    rule.insert("@type".into(), json!("RecurrenceRule"));
    for part in text.split(';') {
        let (k, v) = part.split_once('=')?;
        match k.to_ascii_uppercase().as_str() {
            "FREQ" => {
                rule.insert("frequency".into(), json!(v.to_ascii_lowercase()));
            }
            "RSCALE" if rule_token(v) => {
                rule.insert("rscale".into(), json!(v.to_ascii_lowercase()));
            }
            "SKIP"
                if ["OMIT", "BACKWARD", "FORWARD"].contains(&v.to_ascii_uppercase().as_str()) =>
            {
                rule.insert("skip".into(), json!(v.to_ascii_lowercase()));
            }
            "WKST" if WEEKDAYS.contains(&v.to_ascii_lowercase().as_str()) => {
                rule.insert("firstDayOfWeek".into(), json!(v.to_ascii_lowercase()));
            }
            "INTERVAL" => {
                rule.insert("interval".into(), json!(v.parse::<u64>().ok()?));
            }
            "COUNT" => {
                rule.insert("count".into(), json!(v.parse::<u64>().ok()?));
            }
            "UNTIL" => {
                let t = NaiveDateTime::parse_from_str(v.trim_end_matches('Z'), "%Y%m%dT%H%M%S")
                    .ok()
                    .or_else(|| {
                        chrono::NaiveDate::parse_from_str(v, "%Y%m%d")
                            .ok()?
                            .and_hms_opt(23, 59, 59)
                    })?;
                // A UTC UNTIL, in the event's own zone.
                let local = if v.ends_with('Z') && !zone.is_empty() {
                    utc_to_local(t.and_utc().timestamp(), zone)
                } else {
                    t.format("%Y-%m-%dT%H:%M:%S").to_string()
                };
                rule.insert("until".into(), json!(local));
            }
            "BYDAY" => {
                let days: Vec<Value> = v
                    .split(',')
                    .filter_map(|d| {
                        // Byte offsets below; a day is two ASCII letters.
                        if !d.is_ascii() {
                            return None;
                        }
                        let split = d.len().checked_sub(2)?;
                        let (n, day) = d.split_at(split);
                        let mut o = json!({ "@type": "NDay", "day": day.to_ascii_lowercase() });
                        if let Ok(n) = n.parse::<i64>() {
                            o["nthOfPeriod"] = json!(n);
                        }
                        Some(o)
                    })
                    .collect();
                rule.insert("byDay".into(), Value::Array(days));
            }
            "BYMONTH" => {
                let months: Vec<String> = v
                    .split(',')
                    .filter(|m| month_token(m))
                    .map(str::to_ascii_uppercase)
                    .collect();
                rule.insert("byMonth".into(), json!(months));
            }
            k => {
                let key = match k {
                    "BYMONTHDAY" => "byMonthDay",
                    "BYYEARDAY" => "byYearDay",
                    "BYWEEKNO" => "byWeekNo",
                    "BYHOUR" => "byHour",
                    "BYMINUTE" => "byMinute",
                    "BYSECOND" => "bySecond",
                    "BYSETPOS" => "bySetPosition",
                    _ => continue,
                };
                let values: Vec<i64> = v.split(',').filter_map(|n| n.parse().ok()).collect();
                rule.insert(key.into(), json!(values));
            }
        }
    }
    Some(Value::Object(rule))
}

/// A JSCalendar participant's address (`sendTo.imip`, a participant
/// identity's `calendarAddress`, `mailto:` stripped).
fn participant_email(p: &Value) -> String {
    p["sendTo"]["imip"]
        .as_str()
        .or(p["calendarAddress"]
            .as_str()
            .filter(|a| a.starts_with("mailto:")))
        .or(p["email"].as_str())
        .unwrap_or_default()
        .trim_start_matches("mailto:")
        .to_owned()
}

/// A JSCalendar Event (RFC 8984) as an event.
pub fn from_jscalendar(v: &Value) -> Option<ical::Event> {
    let zone = v["timeZone"].as_str().filter(|z| !z.is_empty());
    let all_day = v["showWithoutTime"].as_bool().unwrap_or(false);
    let start = local_to_utc(v["start"].as_str()?, if all_day { None } else { zone })?;
    let length = v["duration"]
        .as_str()
        .and_then(duration)
        .unwrap_or(if all_day { 86_400 } else { 0 });
    let mut e = ical::Event {
        uid: v["uid"].as_str().unwrap_or_default().to_owned(),
        summary: v["title"].as_str().unwrap_or_default().to_owned(),
        description: v["description"].as_str().unwrap_or_default().to_owned(),
        start,
        end: start + length,
        all_day,
        sequence: v["sequence"].as_u64().unwrap_or(0) as u32,
        cancelled: v["status"].as_str() == Some("cancelled"),
        tzid: if all_day {
            String::new()
        } else {
            zone.unwrap_or_default().to_owned()
        },
        utc: zone == Some("Etc/UTC") || zone == Some("UTC"),
        ..Default::default()
    };
    e.location = v["locations"]
        .as_object()
        .into_iter()
        .flatten()
        .find_map(|(_, l)| l["name"].as_str().map(str::to_owned))
        .unwrap_or_default();
    if let Some(rule) = v["recurrenceRules"].as_array().and_then(|r| r.first()) {
        e.recurrence = rrule(rule, if all_day { None } else { zone }).unwrap_or_default();
    }
    // RFC 8984 §4.3.4: rules whose times are left out (EXRULE's).
    e.exrules = v["excludedRecurrenceRules"]
        .as_array()
        .into_iter()
        .flatten()
        .take(8)
        .filter_map(|r| rrule(r, if all_day { None } else { zone }))
        .filter(|r| !r.is_empty())
        .collect();
    // RFC 8984 §4.4.2: free or busy, as TRANSP says it.
    match v["freeBusyStatus"].as_str() {
        Some("free") => e.kept.push_str("TRANSP:TRANSPARENT\r\n"),
        Some("busy") => e.kept.push_str("TRANSP:OPAQUE\r\n"),
        _ => {}
    }
    // RFC 8984 §4.5.2: reminders relative to the start, as `alarms` holds
    // them (seconds before; negative after), each with its key and when
    // it was dismissed (RFC 9074's UID and ACKNOWLEDGED). Others (at a
    // time, a snooze, from the end, by email) stay in the JSON, and are
    // read as the VALARMs they are, to show and go off.
    for (key, a) in v["alerts"]
        .as_object()
        .into_iter()
        .flatten()
        .take(MAX_ALERTS)
    {
        if let Some(before) = alert_seconds_before(a) {
            if !e.alarms.contains(&before) {
                e.alarms.push(before);
                e.alarm_states.push(ical::AlarmState {
                    before,
                    uid: key.clone(),
                    acknowledged: alert_acknowledged(a),
                    default: false,
                });
            }
        } else if let Some(block) = alert_valarm(key, a) {
            e.kept.push_str(&block);
        }
    }
    for (_, p) in v["participants"].as_object().into_iter().flatten() {
        let roles = &p["roles"];
        let person = ical::Attendee {
            email: participant_email(p),
            name: p["name"].as_str().unwrap_or_default().to_owned(),
            status: p["participationStatus"].as_str().map(ical::PartStat::parse),
            ..Default::default()
        };
        if person.email.is_empty() {
            continue;
        }
        if roles["owner"].as_bool().unwrap_or(false) {
            e.organizer = Some(ical::Attendee {
                status: None,
                ..person.clone()
            });
        }
        if roles["attendee"].as_bool().unwrap_or(false) {
            e.attendees.push(person);
        }
    }
    Some(e)
}

/// The JSCalendar event's own occurrences changed or left out
/// (`recurrenceOverrides`), as events and excluded start times.
fn overrides(v: &Value, series: &ical::Event) -> (Vec<ical::Event>, Vec<i64>) {
    let zone = if series.tzid.is_empty() {
        None
    } else {
        Some(series.tzid.as_str())
    };
    let mut changed = Vec::new();
    let mut excluded = Vec::new();
    for (at, patch) in v["recurrenceOverrides"].as_object().into_iter().flatten() {
        let Some(when) = local_to_utc(at, zone) else {
            continue;
        };
        if patch["excluded"].as_bool().unwrap_or(false) {
            excluded.push(when);
            continue;
        }
        // The series with the patch's properties.
        let mut whole = v.clone();
        if let (Some(w), Some(p)) = (whole.as_object_mut(), patch.as_object()) {
            w.remove("recurrenceRules");
            w.remove("recurrenceOverrides");
            w.remove("excludedRecurrenceRules");
            for (k, val) in p {
                // Patches name properties by JSON pointer (RFC 8984
                // §4.3.5): top-level ones replace, deeper ones are set in
                // place (`locations/l1/name`).
                apply_patch(w, k, val);
            }
            if !p.contains_key("start") {
                w.insert("start".into(), json!(at));
            }
        }
        if let Some(mut e) = from_jscalendar(&whole) {
            e.recurrence_id = Some(when);
            e.recurrence.clear();
            changed.push(e);
        }
    }
    (changed, excluded)
}

/// Sets `value` at `path` (a JSON pointer without the leading `/`, its
/// `~1` and `~0` escapes undone) in `object`; `null` removes it.
fn apply_patch(object: &mut Map<String, Value>, path: &str, value: &Value) {
    let keys: Vec<String> = path
        .split('/')
        .map(|k| k.replace("~1", "/").replace("~0", "~"))
        .collect();
    let Some((last, parents)) = keys.split_last() else {
        return;
    };
    let mut at = object;
    for key in parents {
        let next = at.entry(key.clone()).or_insert_with(|| json!({}));
        if !next.is_object() {
            *next = json!({});
        }
        at = next.as_object_mut().expect("just made an object");
    }
    if value.is_null() {
        at.remove(last);
    } else {
        at.insert(last.clone(), value.clone());
    }
}

/// What the server sets on an event or task itself, or what says where it
/// is: not carried to a copy made in another account.
const SERVER_SET: [&str; 9] = [
    "id",
    "blobId",
    "calendarIds",
    "taskListIds",
    "created",
    "updated",
    "utcStart",
    "utcEnd",
    "baseEventId",
];
/// What to create in another account for an event or task moved there:
/// the whole of it as it was (`carried`, its JSON where it was, so what
/// Picacho doesn't model comes along), with `changes` (properties, or
/// JSON Pointer patches) over it.
fn carried_over(carried: &Value, changes: Map<String, Value>) -> Map<String, Value> {
    let mut whole: Map<String, Value> = carried
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, _)| !SERVER_SET.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for (k, v) in &changes {
        apply_patch(&mut whole, k, v);
    }
    whole
}

/// An event as JSCalendar properties (those Picacho edits), to create it
/// or to patch the server's copy.
pub fn to_jscalendar(e: &ical::Event, overrides: &[ical::Event]) -> Map<String, Value> {
    let mut p = Map::new();
    p.insert("@type".into(), json!("Event"));
    if !e.uid.is_empty() {
        p.insert("uid".into(), json!(e.uid));
    }
    p.insert("title".into(), json!(e.summary));
    p.insert("description".into(), json!(e.description));
    p.insert("showWithoutTime".into(), json!(e.all_day));
    let zone = if e.all_day || e.tzid.is_empty() {
        if e.utc || !e.all_day { "Etc/UTC" } else { "" }
    } else {
        e.tzid.as_str()
    };
    p.insert("start".into(), json!(utc_to_local(e.start, zone)));
    p.insert(
        "timeZone".into(),
        if zone.is_empty() {
            Value::Null
        } else {
            json!(zone)
        },
    );
    p.insert("duration".into(), json!(write_duration(e.end - e.start)));
    p.insert("sequence".into(), json!(e.sequence));
    // Free or busy where it's said; else the server's stays as it is.
    if let Some(free) = e.transparency() {
        p.insert(
            "freeBusyStatus".into(),
            json!(if free { "free" } else { "busy" }),
        );
    }
    p.insert(
        "status".into(),
        json!(if e.cancelled {
            "cancelled"
        } else {
            "confirmed"
        }),
    );
    p.insert(
        "locations".into(),
        if e.location.is_empty() {
            Value::Null
        } else {
            json!({ "l1": { "@type": "Location", "name": e.location } })
        },
    );
    p.insert(
        "recurrenceRules".into(),
        match write_rrule(&e.recurrence, zone).filter(|_| !e.recurrence.is_empty()) {
            Some(rule) => json!([rule]),
            None => Value::Null,
        },
    );
    let mut people = Map::new();
    let mut add = |key: String, a: &ical::Attendee, owner: bool, attendee: bool| {
        let mut roles = Map::new();
        if owner {
            roles.insert("owner".into(), json!(true));
        }
        if attendee {
            roles.insert("attendee".into(), json!(true));
        }
        let mut o = json!({
            "@type": "Participant",
            "sendTo": { "imip": format!("mailto:{}", a.email) },
            "roles": roles,
            // Picacho emails invitations itself (iMIP): the server mustn't.
            "scheduleAgent": "client",
        });
        if !a.name.is_empty() {
            o["name"] = json!(a.name);
        }
        if let Some(s) = a.status {
            o["participationStatus"] = json!(s.as_str().to_ascii_lowercase());
        }
        people.insert(key, o);
    };
    if let Some(o) = e.organizer.as_ref().filter(|o| !o.email.is_empty()) {
        let also = e
            .attendees
            .iter()
            .any(|a| a.email.eq_ignore_ascii_case(&o.email));
        add("organizer".into(), o, true, also);
    }
    for (i, a) in e.attendees.iter().enumerate() {
        if e.organizer
            .as_ref()
            .is_some_and(|o| o.email.eq_ignore_ascii_case(&a.email))
        {
            continue;
        }
        add(format!("p{i}"), a, false, true);
    }
    p.insert(
        "participants".into(),
        if people.is_empty() {
            Value::Null
        } else {
            Value::Object(people)
        },
    );
    // Changed and left-out repeats.
    let zone_of = if e.tzid.is_empty() {
        "Etc/UTC"
    } else {
        e.tzid.as_str()
    };
    let mut over = Map::new();
    for x in &e.exdates {
        over.insert(utc_to_local(*x, zone_of), json!({ "excluded": true }));
    }
    for o in overrides {
        let Some(at) = o.recurrence_id else { continue };
        let mut patch = Map::new();
        if o.cancelled {
            patch.insert("excluded".into(), json!(true));
        } else {
            patch.insert("start".into(), json!(utc_to_local(o.start, zone_of)));
            patch.insert("duration".into(), json!(write_duration(o.end - o.start)));
            patch.insert("title".into(), json!(o.summary));
            if o.location != e.location {
                patch.insert(
                    "locations".into(),
                    json!({ "l1": { "@type": "Location", "name": o.location } }),
                );
            }
            if o.description != e.description {
                patch.insert("description".into(), json!(o.description));
            }
        }
        over.insert(utc_to_local(at, zone_of), Value::Object(patch));
    }
    p.insert(
        "recurrenceOverrides".into(),
        if over.is_empty() {
            Value::Null
        } else {
            Value::Object(over)
        },
    );
    let alerts: Map<String, Value> = e
        .alarms
        .iter()
        .enumerate()
        .map(|(i, before)| (format!("a{}", i + 1), alert_before(*before)))
        .collect();
    p.insert(
        "alerts".into(),
        if alerts.is_empty() {
            Value::Null
        } else {
            Value::Object(alerts)
        },
    );
    p
}

/// A reminder `before` seconds before the start (negative: after), as a
/// JSCalendar alert (RFC 8984 §4.5.2: an OffsetTrigger's offset is a
/// signed duration from the start).
fn alert_before(before: i64) -> Value {
    let offset = if before >= 0 {
        format!("-{}", write_duration(before))
    } else {
        write_duration(-before)
    };
    json!({ "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": offset }, "action": "display" })
}
/// An alert's seconds before the start, where it is a display reminder
/// relative to the start; others (`AbsoluteTrigger`, relative to the end,
/// email) aren't `alarms`' and stay in the JSON.
fn alert_seconds_before(a: &Value) -> Option<i64> {
    let t = &a["trigger"];
    if t["@type"].as_str().is_some_and(|k| k != "OffsetTrigger")
        || t["relativeTo"].as_str().is_some_and(|r| r != "start")
        || a["action"].as_str().is_some_and(|k| k != "display")
    {
        return None;
    }
    let offset = t["offset"].as_str()?;
    match offset.strip_prefix('-') {
        Some(rest) => duration(rest),
        None => duration(offset.strip_prefix('+').unwrap_or(offset)).map(|s| -s),
    }
}

/// The most alerts read from one event or task.
const MAX_ALERTS: usize = 64;

/// When an alert was last dismissed (`acknowledged`, RFC 8984 §4.5.2).
fn alert_acknowledged(a: &Value) -> Option<i64> {
    a["acknowledged"]
        .as_str()
        .and_then(|w| DateTime::parse_from_rfc3339(w).ok())
        .map(|w| w.timestamp())
}

/// An alert that isn't a plain reminder as the VALARM it is (RFC 9074's
/// UID its key, ACKNOWLEDGED, and RELATED-TO;RELTYPE=SNOOZE for one
/// snoozing another), for `Event::kept`; `None` for a trigger of a kind
/// iCalendar has none of.
fn alert_valarm(key: &str, a: &Value) -> Option<String> {
    let t = &a["trigger"];
    let trigger = match t["@type"].as_str() {
        Some("AbsoluteTrigger") => {
            let when = DateTime::parse_from_rfc3339(t["when"].as_str()?).ok()?;
            format!(
                "TRIGGER;VALUE=DATE-TIME:{}",
                stamp_compact(when.timestamp())
            )
        }
        Some("OffsetTrigger") | None => {
            let offset = t["offset"].as_str()?;
            let seconds = signed_duration(offset)?;
            let value = if seconds < 0 {
                format!("-{}", write_duration(-seconds))
            } else {
                write_duration(seconds)
            };
            if t["relativeTo"].as_str() == Some("end") {
                format!("TRIGGER;RELATED=END:{value}")
            } else {
                format!("TRIGGER:{value}")
            }
        }
        _ => return None,
    };
    let key = key.replace(['\r', '\n'], "");
    let mut lines = vec![
        "BEGIN:VALARM".to_owned(),
        format!("UID:{key}"),
        format!(
            "ACTION:{}",
            match a["action"].as_str() {
                Some("email") => "EMAIL",
                _ => "DISPLAY",
            }
        ),
        format!("DESCRIPTION:{}", ical::escape(t!("sync-ical-reminder"))),
        trigger,
    ];
    if let Some(at) = alert_acknowledged(a) {
        lines.push(format!("ACKNOWLEDGED:{}", stamp_compact(at)));
    }
    for (parent, r) in a["relatedTo"].as_object().into_iter().flatten().take(4) {
        let relation = &r["relation"];
        if relation["parent"] == true || relation["snooze"] == true {
            lines.push(format!(
                "RELATED-TO;RELTYPE=SNOOZE:{}",
                parent.replace(['\r', '\n'], "")
            ));
        }
    }
    lines.push("END:VALARM".to_owned());
    Some(lines.join("\r\n") + "\r\n")
}

/// A Unix time as iCalendar writes one in UTC.
fn stamp_compact(t: i64) -> String {
    DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ")
        .to_string()
}

/// Dismisses, or snoozes until `snooze`'s time, the alert of event (or,
/// with `task`, task) `id` that went off at `fires` for an occurrence
/// starting at `start` (a task's: when it's due), RFC 8984 §4.5.2 and
/// draft-ietf-jmap-tasks §5: `acknowledged` set to `now` on it (on the
/// one it snoozes, for a snooze), a snooze alert taken away, and a
/// snoozed one added as a new alert at that time related to it. `key` is
/// the alert's where known (an event's plain reminder's); otherwise it's
/// the one going off then. `lists` are the task lists, for a task using
/// its lists' defaults. Whether one was found.
#[allow(clippy::too_many_arguments)]
pub fn acknowledge_alert(
    s: &Session,
    task: bool,
    id: &str,
    lists: &[JmapTaskList],
    start: i64,
    fires: i64,
    key: &str,
    now: i64,
    snooze: Option<(i64, String)>,
) -> Result<bool> {
    let (kind, cap, own) = if task {
        (
            "Task",
            TASKS,
            s.tasks_account()
                .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?,
        )
    } else {
        (
            "CalendarEvent",
            CALENDARS,
            s.calendars_account()
                .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?,
        )
    };
    let (account, raw) = route(s, cap, own, id)?;
    let (list, _) = get_all(s, &format!("{kind}/get"), &account, &[raw.to_owned()])?;
    let Some(v) = list.into_iter().next() else {
        return Ok(false);
    };
    // Every alert in effect, with when it goes off: a task's (its lists'
    // defaults too), or an event's.
    let times: Vec<(String, Value, Option<i64>)> = if task {
        task_alert_times(&v, lists, Some(start))
            .into_iter()
            .map(|(k, a, at)| (k, a, Some(at)))
            .collect()
    } else {
        v["alerts"]
            .as_object()
            .into_iter()
            .flatten()
            .take(MAX_ALERTS)
            .map(|(k, a)| {
                let at = match alert_seconds_before(a) {
                    Some(before) => Some(start - before),
                    None => a["trigger"]["when"]
                        .as_str()
                        .and_then(|w| DateTime::parse_from_rfc3339(w).ok())
                        .map(|w| w.timestamp()),
                };
                (k.clone(), a.clone(), at)
            })
            .collect()
    };
    let found = times
        .iter()
        .find(|(k, ..)| !key.is_empty() && k == key)
        .or_else(|| times.iter().find(|(.., at)| *at == Some(fires)));
    let Some((target, alert, _)) = found.cloned() else {
        return Ok(false);
    };
    let mut alerts: Map<String, Value> = v["alerts"].as_object().cloned().unwrap_or_default();
    let snoozed_from = alert["relatedTo"]
        .as_object()
        .into_iter()
        .flatten()
        .find(|(_, r)| r["relation"]["parent"] == true || r["relation"]["snooze"] == true)
        .map(|(k, _)| k.clone());
    let original = match &snoozed_from {
        // A snooze alert: gone once acted on.
        Some(parent) => {
            alerts.remove(&target);
            parent.clone()
        }
        None => target.clone(),
    };
    // A default (a task's list's) is dismissed as an alert of its own
    // with the same key (§5.1).
    let base = alerts.get(&original).cloned().or_else(|| {
        times
            .iter()
            .find(|(k, ..)| *k == original)
            .map(|(_, a, _)| a.clone())
    });
    if let Some(mut a) = base {
        a["acknowledged"] = json!(stamp_utc(now));
        alerts.insert(original.clone(), a);
    }
    if let Some((until, new_key)) = snooze {
        alerts.retain(|_, a| {
            !a["relatedTo"]
                .as_object()
                .is_some_and(|r| r.contains_key(&original))
        });
        let mut relation = json!({ "parent": true });
        if task {
            relation["snooze"] = json!(true);
        }
        alerts.insert(
            new_key,
            json!({
                "@type": "Alert",
                "trigger": { "@type": "AbsoluteTrigger", "when": stamp_utc(until) },
                "action": "display",
                "relatedTo": { original.clone(): { "@type": "Relation", "relation": relation } },
            }),
        );
    }
    let v = s.call_one(
        &format!("{kind}/set"),
        json!({ "accountId": account, "update": { raw: { "alerts": alerts } } }),
    )?;
    if let Some(e) = v["notUpdated"].get(raw) {
        bail!(t!(
            "sync-jscal-the-server-didnt-change-the-event",
            error = e["description"]
                .as_str()
                .or(e["type"].as_str())
                .unwrap_or_default()
        ));
    }
    Ok(true)
}

/// The events of `calendars` (ids) overlapping `from`..`to`, with
/// repeating ones as series (the server's `expandRecurrences` left off).
fn stamp_utc(t: i64) -> String {
    DateTime::from_timestamp(t, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}
/// As `events`, with the CalendarEvent state they were read in, for
/// `event_changes` later.
pub fn events_in(
    s: &Session,
    calendars: &[String],
    from: i64,
    to: i64,
) -> Result<(Vec<JmapEvent>, String)> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let mut out = Vec::new();
    let mut states = std::collections::BTreeMap::new();
    for (account, raw) in by_account(s, CALENDARS, own, calendars) {
        let (events, state) = events_in_account(s, &account, &raw, from, to)?;
        out.extend(events.into_iter().map(|e| requalified(e, &account, own)));
        states.insert(account, state);
    }
    Ok((out, states_text(&states, own)))
}
/// An event read from `account`, with ids as the rest of Picacho has them.
fn requalified(mut e: JmapEvent, account: &str, own: &str) -> JmapEvent {
    e.id = qualified(account, own, &e.id);
    e.calendar = qualified(account, own, &e.calendar);
    e
}
/// `events_in` for the calendars of one account (ids as it gave them).
fn events_in_account(
    s: &Session,
    account: &str,
    calendars: &[String],
    from: i64,
    to: i64,
) -> Result<(Vec<JmapEvent>, String)> {
    let mut out = Vec::new();
    let mut state = String::new();
    for calendar in calendars {
        // Every page of the query, then the events in pieces.
        let ids = query_all(
            s,
            "CalendarEvent/query",
            account,
            json!({ "inCalendar": calendar, "after": stamp_utc(from), "before": stamp_utc(to) }),
        )?;
        let (list, read_in) = get_all(s, "CalendarEvent/get", account, &ids)?;
        if !read_in.is_empty() {
            state = read_in;
        }
        for v in &list {
            if let Some(e) = jmap_event(v, calendar) {
                out.push(e);
            }
        }
    }
    if state.is_empty() {
        // No events: the state now, so changes can be asked for later.
        let v = s.call_one(
            "CalendarEvent/get",
            json!({ "accountId": account, "ids": [] }),
        )?;
        state = v["state"].as_str().unwrap_or_default().to_owned();
    }
    Ok((out, state))
}
/// One event from its JSON, in `calendar`.
fn jmap_event(v: &Value, calendar: &str) -> Option<JmapEvent> {
    let mut event = from_jscalendar(v)?;
    let (changed, excluded) = overrides(v, &event);
    event.exdates = excluded;
    Some(JmapEvent {
        id: v["id"].as_str().unwrap_or_default().to_owned(),
        calendar: calendar.to_owned(),
        event,
        overrides: changed,
        json: v.clone(),
    })
}
/// What changed among the account's events since `since`
/// (CalendarEvent/changes): the events created or changed (in any of
/// `calendars`, whichever they're in now), the ids gone, and the new
/// state. `None` when the server can't say; then read them whole.
pub fn event_changes(
    s: &Session,
    calendars: &[String],
    since: &str,
) -> Result<Option<EventChanges>> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let Some(known) = states_of(since, own) else {
        return Ok(None);
    };
    let groups = by_account(s, CALENDARS, own, calendars);
    let accounts: Vec<String> = groups.iter().map(|(a, _)| a.clone()).collect();
    if !same_accounts(&known, &accounts) {
        return Ok(None);
    }
    let (mut events, mut gone) = (Vec::new(), Vec::new());
    let mut states = std::collections::BTreeMap::new();
    for (account, raw) in groups {
        let Some((e, g, state)) = event_changes_in(s, &account, &raw, &known[&account])? else {
            return Ok(None);
        };
        events.extend(e.into_iter().map(|e| requalified(e, &account, own)));
        gone.extend(g.iter().map(|id| qualified(&account, own, id)));
        states.insert(account, state);
    }
    Ok(Some((events, gone, states_text(&states, own))))
}
/// `event_changes` in one account (calendar ids as it gave them).
fn event_changes_in(
    s: &Session,
    account: &str,
    calendars: &[String],
    since: &str,
) -> Result<Option<EventChanges>> {
    let Some(changed) = changes(s, "CalendarEvent/changes", account, since)? else {
        return Ok(None);
    };
    let (list, _) = get_all(s, "CalendarEvent/get", account, &changed.changed)?;
    let mut events = Vec::new();
    let mut gone = changed.destroyed;
    for v in &list {
        // The first of its calendars that is shown.
        let calendar = v["calendarIds"]
            .as_object()
            .and_then(|ids| ids.keys().find(|k| calendars.contains(k)).cloned());
        match calendar.and_then(|c| jmap_event(v, &c)) {
            Some(e) => events.push(e),
            // Moved out of every shown calendar: gone from here.
            None => gone.extend(v["id"].as_str().map(str::to_owned)),
        }
    }
    Ok(Some((events, gone, changed.state)))
}

/// Who tells an event's participants about a change (JMAP for Calendars:
/// `sendSchedulingMessages`, and each participant's `scheduleAgent`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheduling {
    /// Picacho emails invitations itself (iMIP): the server sends nothing,
    /// and participants are `scheduleAgent: client`.
    #[default]
    ByPicacho,
    /// The server sends them, for an event organized here: participants
    /// are `scheduleAgent: server` and the change is sent with
    /// `sendSchedulingMessages: true`.
    ByServer,
}
impl Scheduling {
    fn agent(self) -> &'static str {
        match self {
            Scheduling::ByPicacho => "client",
            Scheduling::ByServer => "server",
        }
    }
    fn sends(self) -> bool {
        self == Scheduling::ByServer
    }
}

/// Whether the server can send invitations as this sign-in: it names at
/// least one participant identity (JMAP for Calendars: the addresses it
/// schedules as). Without one, there is no one it would send them from.
pub fn server_can_schedule(s: &Session) -> Result<bool> {
    let preferences = CalendarPreferences::default();
    Ok(!participant_identities_given(s, &preferences)?.is_empty())
}

/// Creates or changes an event in `calendar`; returns its id. With
/// `in_state` (its version when read), only if the event is still as it
/// was read: a change made elsewhere meanwhile is reported (`Conflict`)
/// rather than overwritten. `scheduling` says who tells the participants.
pub fn save_event_scheduled(
    s: &Session,
    id: Option<&str>,
    calendar: &str,
    event: &ical::Event,
    overrides: &[ical::Event],
    in_state: Option<&str>,
    scheduling: Scheduling,
) -> Result<String> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let (account, calendar) = route(s, CALENDARS, own, calendar)?;
    let current = id.map(|i| route(s, CALENDARS, own, i)).transpose()?;
    let saved = match current {
        // To a calendar in another account: made there, then removed
        // where it was (an account can't move what's in another).
        Some((from, old)) if from != account => {
            // The whole of it, so what Picacho doesn't model comes along.
            let (was, _) = get_all(s, "CalendarEvent/get", &from, &[old.to_owned()])?;
            let was = was
                .into_iter()
                .next()
                .with_context(|| t!("sync-jscal-the-server-no-longer-has-it"))?;
            if let Some(version) = in_state.filter(|v| !v.is_empty()) {
                ensure!(
                    event_version(&was) == version,
                    Conflict(
                        "This event was changed elsewhere since it was read. Refresh the calendar and make the change again."
                    )
                );
            }
            let new = save_event_in(
                s,
                &account,
                None,
                Some(&was),
                calendar,
                event,
                overrides,
                None,
                scheduling,
            )?;
            delete_event_in(s, &from, old, scheduling)?;
            new
        }
        current => save_event_in(
            s,
            &account,
            current.map(|(_, i)| i),
            None,
            calendar,
            event,
            overrides,
            in_state,
            scheduling,
        )?,
    };
    Ok(qualified(&account, own, &saved))
}
/// `save_event_scheduled` in one account (ids as it gave them); a new
/// event `carried` from another account starts as it was there.
#[allow(clippy::too_many_arguments)]
fn save_event_in(
    s: &Session,
    account: &str,
    id: Option<&str>,
    carried: Option<&Value>,
    calendar: &str,
    event: &ical::Event,
    overrides: &[ical::Event],
    in_state: Option<&str>,
    scheduling: Scheduling,
) -> Result<String> {
    let mut props = to_jscalendar(event, overrides);
    if scheduling != Scheduling::ByPicacho
        && let Some(Value::Object(people)) = props.get_mut("participants")
    {
        for p in people.values_mut() {
            p["scheduleAgent"] = json!(scheduling.agent());
        }
    }
    props.insert("calendarIds".into(), json!({ calendar: true }));
    // An edit keeps what Picacho doesn't model in the server's copy: the
    // other properties of each location and participant (their links,
    // roles, invitedBy…), and the rest of the event isn't sent at all.
    let (current, read_state) = match id {
        Some(id) => get_all(s, "CalendarEvent/get", account, &[id.to_owned()])
            .map(|(list, state)| (list.into_iter().next(), state))
            .unwrap_or_default(),
        None => (carried.cloned(), String::new()),
    };
    if let Some(current) = &current {
        merge_entries(
            &mut props,
            current,
            "participants",
            &[
                "sendTo",
                "roles",
                "name",
                "participationStatus",
                "scheduleAgent",
                "@type",
            ],
        );
        keep_unmodelled(&mut props, current, event);
    }
    if let (None, Some(was)) = (id, carried) {
        props = carried_over(was, props);
    }
    let args = match id {
        Some(id) => {
            // Moving to another calendar replaces the set.
            json!({ "accountId": account, "update": { id: props }, "sendSchedulingMessages": scheduling.sends() })
        }
        None => {
            json!({ "accountId": account, "create": { "e": props }, "sendSchedulingMessages": scheduling.sends() })
        }
    };
    // Only over the version it was read in (`in_state`: the event's
    // version, `event_version`): one changed elsewhere meanwhile isn't
    // overwritten.
    const CHANGED: &str = "This event was changed elsewhere since it was read. Refresh the calendar and make the change again.";
    let v = match (in_state.filter(|s| !s.is_empty()), id, &current) {
        (Some(version), Some(id), Some(current)) => {
            ensure!(event_version(current) == version, Conflict(CHANGED));
            set_if_unchanged(
                s,
                "CalendarEvent",
                account,
                id,
                version,
                &read_state,
                args,
                event_version,
                CHANGED,
            )?
        }
        _ => s.call_one("CalendarEvent/set", args)?,
    };
    if let Some(id) = id {
        if let Some(e) = v["notUpdated"].get(id) {
            bail!(t!(
                "sync-jscal-the-server-didnt-change-the-event",
                error = e["description"]
                    .as_str()
                    .or(e["type"].as_str())
                    .unwrap_or(t!("sync-jscal-refused"))
            ));
        }
        return Ok(id.to_owned());
    }
    if let Some(e) = v["notCreated"].get("e") {
        bail!(t!(
            "sync-jscal-the-server-didnt-add-the-event",
            error = e["description"]
                .as_str()
                .or(e["type"].as_str())
                .unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(v["created"]["e"]["id"]
        .as_str()
        .with_context(|| t!("sync-jscal-the-server-didnt-say-which-event"))?
        .to_owned())
}

/// What of the server's copy of an event (`current`) Picacho doesn't model
/// is kept through an edit (RFC 8984: at minimum, round-tripped unchanged):
///
/// * locations: the first's other fields (coordinates, links…), and the
///   others whole while the location shown is unchanged;
/// * recurrence: rules after the first, and `excludedRecurrenceRules`, are
///   never sent (so stay); the first rule's fields Picacho doesn't write
///   (`rscale`, `skip`, `firstDayOfWeek`…) are kept while it is the same;
/// * occurrence overrides: each one's patch keeps the properties Picacho
///   doesn't write (an override's own alerts, participants…);
/// * alerts: those that aren't a plain reminder before the start (an
///   absolute time, relative to the end, by email…) are kept, and plain
///   reminders that are unchanged keep their entry (`acknowledged`…).
///
/// Everything else (links, virtualLocations, localizations, timeZones,
/// privacy, color, keywords, categories…) isn't sent at all, so the
/// server keeps it as it is; freeBusyStatus only where the event says
/// TRANSP.
fn keep_unmodelled(props: &mut Map<String, Value>, current: &Value, event: &ical::Event) {
    // Locations.
    if let (Some(Value::Object(new)), Some(old)) =
        (props.get_mut("locations"), current["locations"].as_object())
        && let Some((_, mine)) = new.iter_mut().next()
        && let Some((first_key, theirs)) = old.iter().next()
        && let (Some(mine), Some(theirs)) = (mine.as_object_mut(), theirs.as_object())
    {
        let same_place = theirs.get("name") == mine.get("name");
        for (k, v) in theirs {
            mine.entry(k.clone()).or_insert_with(|| v.clone());
        }
        if same_place {
            // The location shown is as it was: every location as it was,
            // under its own key.
            let mut all = old.clone();
            if let Some(first) = all.get_mut(first_key) {
                *first = Value::Object(mine.clone());
            }
            *new = all;
        }
    }
    // The first recurrence rule's own fields, and any after it.
    if let (Some(Value::Array(new)), Some(old)) = (
        props.get_mut("recurrenceRules"),
        current["recurrenceRules"].as_array(),
    ) && let (Some(mine), Some(theirs)) = (new.first_mut(), old.first())
    {
        let zone = current["timeZone"].as_str();
        let same = rrule(theirs, zone).as_deref() == Some(event.recurrence.as_str());
        if same {
            *mine = theirs.clone();
        }
        new.extend(old.iter().skip(1).cloned());
    }
    // Each override's other properties.
    if let (Some(Value::Object(new)), Some(old)) = (
        props.get_mut("recurrenceOverrides"),
        current["recurrenceOverrides"].as_object(),
    ) {
        for (at, mine) in new.iter_mut() {
            let (Some(mine), Some(theirs)) =
                (mine.as_object_mut(), old.get(at).and_then(Value::as_object))
            else {
                continue;
            };
            if mine.get("excluded") == Some(&json!(true)) {
                continue;
            }
            for (k, v) in theirs {
                if k != "excluded" {
                    mine.entry(k.clone()).or_insert_with(|| v.clone());
                }
            }
        }
    }
    // Alerts.
    let old_alerts = current["alerts"].as_object();
    let mut alerts: Map<String, Value> = old_alerts
        .into_iter()
        .flatten()
        .filter(|(_, a)| alert_seconds_before(a).is_none())
        .map(|(k, a)| (k.clone(), a.clone()))
        .collect();
    for (i, before) in event.alarms.iter().enumerate() {
        let kept = old_alerts
            .into_iter()
            .flatten()
            .find(|(k, a)| alert_seconds_before(a) == Some(*before) && !alerts.contains_key(*k));
        match kept {
            Some((k, a)) => {
                alerts.insert(k.clone(), a.clone());
            }
            None => {
                let mut key = format!("a{}", i + 1);
                while alerts.contains_key(&key) {
                    key.push('x');
                }
                alerts.insert(key, alert_before(*before));
            }
        }
    }
    props.insert(
        "alerts".into(),
        if alerts.is_empty() {
            Value::Null
        } else {
            Value::Object(alerts)
        },
    );
}

/// `{kind}/set` with `args`, changing `id` only while it is still at
/// `version` (as `version_of` reads it): sent with `ifInState`, the state
/// it was read in (RFC 8620 §5.3), so nothing changes between the check and
/// the write. The state covers every object of the kind, so a mismatch is
/// read again: where `id` itself is unchanged, the change is tried once
/// more in the new state; where it changed, it is a `Conflict`.
#[allow(clippy::too_many_arguments)]
fn set_if_unchanged(
    s: &Session,
    kind: &str,
    account: &str,
    id: &str,
    version: &str,
    read_state: &str,
    args: Value,
    version_of: fn(&Value) -> String,
    changed: &'static str,
) -> Result<Value> {
    let mut state = read_state.to_owned();
    for _ in 0..2 {
        let mut call = args.clone();
        if !state.is_empty() {
            call["ifInState"] = json!(state);
        }
        match s.call_one(&format!("{kind}/set"), call) {
            Err(e) if refused(&e, "stateMismatch") => {
                let (now, new_state) =
                    get_all(s, &format!("{kind}/get"), account, &[id.to_owned()])?;
                match now.first() {
                    Some(current) if version_of(current) == version => state = new_state,
                    _ => bail!(Conflict(changed)),
                }
            }
            other => return other,
        }
    }
    bail!(Conflict(changed))
}

/// Each entry of `key` in `props` (as Picacho wrote it) takes the other
/// fields of its entry in `current` (the server's): matched by the same
/// address for participants. Fields in `ours` are Picacho's to set.
fn merge_entries(props: &mut Map<String, Value>, current: &Value, key: &str, ours: &[&str]) {
    let (Some(Value::Object(new)), Some(old)) = (props.get_mut(key), current[key].as_object())
    else {
        return;
    };
    let mut merged = Map::new();
    for (k, mine) in new.iter() {
        let email = participant_email(mine).to_ascii_lowercase();
        let theirs = old
            .iter()
            .find(|(_, t)| !email.is_empty() && participant_email(t).eq_ignore_ascii_case(&email));
        match (theirs, mine.as_object()) {
            (Some((their_key, t)), Some(m)) => {
                let mut entry = t.as_object().cloned().unwrap_or_default();
                for field in ours {
                    match m.get(*field) {
                        Some(v) => entry.insert((*field).to_owned(), v.clone()),
                        None => entry.remove(*field),
                    };
                }
                merged.insert(their_key.clone(), Value::Object(entry));
            }
            _ => {
                merged.insert(k.clone(), mine.clone());
            }
        }
    }
    *new = merged;
}

/// Removes an event.
/// `Scheduling::ByServer` has the server tell the participants it is
/// cancelled.
pub fn delete_event_scheduled(s: &Session, id: &str, scheduling: Scheduling) -> Result<()> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let (account, id) = route(s, CALENDARS, own, id)?;
    delete_event_in(s, &account, id, scheduling)
}
/// Removes event `id` (as `account` gave it) from `account`.
fn delete_event_in(s: &Session, account: &str, id: &str, scheduling: Scheduling) -> Result<()> {
    let v = s.call_one(
        "CalendarEvent/set",
        json!({ "accountId": account, "destroy": [id], "sendSchedulingMessages": scheduling.sends() }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!("sync-jscal-the-server-didnt-remove-the-event"));
    }
    Ok(())
}

/// Makes a calendar named `name`, returning its id.
pub fn create_calendar(s: &Session, name: &str, color: &str) -> Result<String> {
    let account = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let mut props = json!({ "name": name });
    if !color.is_empty() {
        props["color"] = json!(color);
    }
    let v = s.call_one(
        "Calendar/set",
        json!({ "accountId": account, "create": { "c": props } }),
    )?;
    if let Some(e) = v["notCreated"].get("c") {
        bail!(t!(
            "sync-jscal-the-server-didnt-make-the-calendar",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(v["created"]["c"]["id"]
        .as_str()
        .with_context(|| t!("sync-jscal-no-calendar-id"))?
        .to_owned())
}

// Contacts.

/// An address book on a JMAP server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JmapBook {
    pub id: String,
    pub name: String,
    pub writable: bool,
}

/// The address books of the sign-in's contacts account, then those others
/// share with it (named with their owner's name; those it unsubscribed
/// from left out).
pub fn address_books(s: &Session) -> Result<Vec<JmapBook>> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let mut out = Vec::new();
    for (account, owner) in accounts_for(s, CONTACTS, own) {
        let v = match s.call_one(
            "AddressBook/get",
            json!({ "accountId": account, "ids": null }),
        ) {
            Ok(v) => v,
            // Another's account that stopped sharing meanwhile.
            Err(_) if owner.is_some() => continue,
            Err(e) => return Err(e),
        };
        out.extend(
            v["list"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|b| owner.is_none() || b["isSubscribed"].as_bool() != Some(false))
                .filter_map(|b| {
                    Some(JmapBook {
                        id: qualified(&account, own, b["id"].as_str()?),
                        name: shown_name(
                            b["name"].as_str().unwrap_or("Contacts"),
                            owner.as_deref(),
                        ),
                        writable: b["myRights"]["mayWrite"].as_bool().unwrap_or(true),
                    })
                }),
        );
    }
    Ok(out)
}
/// `jmap:<id>` with the id as the rest of Picacho has it.
fn card_href(account: &str, own: &str, href: &str) -> String {
    let id = href.strip_prefix("jmap:").unwrap_or(href);
    format!("jmap:{}", qualified(account, own, id))
}
/// Whether a card read from another's account is in one of the address
/// books shown from it (`books`: their ids there): those unsubscribed
/// from aren't read.
fn in_books(card: &Card, books: &[String]) -> bool {
    serde_json::from_str::<Value>(&card.vcard)
        .ok()
        .and_then(|v| {
            v["addressBookIds"]
                .as_object()
                .map(|ids| ids.keys().any(|k| books.contains(k)))
        })
        .unwrap_or(false)
}
/// The cards of `known` read from `account` with a photo kept as a blob,
/// for reusing those photos (`fill_photos`): a blob id names data within
/// its account only (RFC 8620 §6), so one from another account isn't the
/// same photo even where the ids read the same.
fn known_in(known: &[Card], account: &str, own: &str) -> Vec<Card> {
    known
        .iter()
        .filter(|c| !c.photo_blob.is_empty())
        .filter(|c| {
            let id = c.href.strip_prefix("jmap:").unwrap_or(&c.href);
            match id.split_once(ACCOUNT_SEP) {
                Some((a, _)) => a == account,
                None => account == own,
            }
        })
        .cloned()
        .collect()
}
/// The ids (as `account` gave them) of the address books shown from it.
fn books_in(books: &[JmapBook], account: &str) -> Vec<String> {
    let prefix = format!("{account}{ACCOUNT_SEP}");
    books
        .iter()
        .filter_map(|b| b.id.strip_prefix(&prefix).map(str::to_owned))
        .collect()
}

/// A JSContact card's name: `name.full`, else its components.
fn card_name(v: &Value) -> String {
    if let Some(full) = v["name"]["full"].as_str().filter(|f| !f.is_empty()) {
        return full.to_owned();
    }
    let parts: Vec<&str> = v["name"]["components"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| {
            matches!(
                c["kind"].as_str(),
                Some("given" | "given2" | "surname" | "surname2")
            )
        })
        .filter_map(|c| c["value"].as_str())
        .collect();
    parts.join(" ")
}

/// A JSContact address as one line: its `full`, else its components.
fn address_line_of(a: &Value) -> Option<String> {
    if let Some(full) = a["full"].as_str().filter(|f| !f.is_empty()) {
        return Some(full.replace('\n', ", "));
    }
    let parts: Vec<&str> = a["components"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["kind"].as_str() != Some("separator"))
        .filter_map(|c| c["value"].as_str())
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// A JSContact Card (RFC 9553) as a card.
pub fn from_jscontact(v: &Value) -> Card {
    let mut card = card_core(v);
    card_fields::read(v, &mut card, address_line_of);
    card
}

/// `from_jscontact`'s properties but its further ones.
fn card_core(v: &Value) -> Card {
    let values = |key: &str, field: &str| -> Vec<String> {
        let mut entries: Vec<(i64, String)> = v[key]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(_, e)| {
                let value = e[field]
                    .as_str()?
                    .trim()
                    .trim_start_matches("tel:")
                    .to_owned();
                Some((e["pref"].as_i64().unwrap_or(100), value))
            })
            .filter(|(_, v)| !v.is_empty())
            .collect();
        entries.sort_by_key(|(pref, _)| *pref);
        entries.into_iter().map(|(_, v)| v).collect()
    };
    let org = v["organizations"]
        .as_object()
        .into_iter()
        .flatten()
        .find_map(|(_, o)| {
            let mut parts = vec![o["name"].as_str().unwrap_or_default().to_owned()];
            parts.extend(
                o["units"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|u| u["name"].as_str().map(str::to_owned)),
            );
            let parts: Vec<String> = parts.into_iter().filter(|p| !p.is_empty()).collect();
            (!parts.is_empty()).then(|| parts.join(", "))
        })
        .unwrap_or_default();
    let note = v["notes"]
        .as_object()
        .into_iter()
        .flatten()
        .find_map(|(_, n)| n["note"].as_str().map(str::to_owned))
        .unwrap_or_default();
    let emails = values("emails", "address");
    let addresses = v["addresses"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, a)| address_line_of(a))
        .collect();
    let birthday = v["anniversaries"]
        .as_object()
        .into_iter()
        .flatten()
        .find(|(_, a)| a["kind"].as_str() == Some("birth"))
        .and_then(|(_, a)| {
            let d = &a["date"];
            if let Some(s) = d.as_str() {
                return Some(s.split('T').next().unwrap_or(s).to_owned());
            }
            let (m, day) = (d["month"].as_u64()?, d["day"].as_u64()?);
            Some(match d["year"].as_u64() {
                Some(y) => format!("{y:04}-{m:02}-{day:02}"),
                None => format!("--{m:02}-{day:02}"),
            })
        })
        .unwrap_or_default();
    let photo = v["media"]
        .as_object()
        .into_iter()
        .flatten()
        .find(|(_, m)| m["kind"].as_str() == Some("photo"))
        .and_then(|(_, m)| m["uri"].as_str().map(str::to_owned))
        .unwrap_or_default();
    let group = v["kind"].as_str() == Some("group");
    // Members by their uid as written: `urn:uuid:` ones without it (as
    // vCard's MEMBER has them), others (`mailto:`…) whole.
    let members = v["members"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, on)| on.as_bool().unwrap_or(false))
        .map(|(m, _)| m.strip_prefix("urn:uuid:").unwrap_or(m).to_owned())
        .collect();
    let speak = &v["speakToAs"];
    let mut pronouns: Vec<(i64, String)> = speak["pronouns"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, p)| {
            Some((
                p["pref"].as_i64().unwrap_or(100),
                p["pronouns"].as_str()?.trim().to_owned(),
            ))
        })
        .filter(|(_, p)| !p.is_empty())
        .collect();
    pronouns.sort_by_key(|(pref, _)| *pref);
    let social = v["onlineServices"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, o)| {
            let value = o["uri"].as_str().or(o["user"].as_str())?.trim().to_owned();
            Some((o["service"].as_str().unwrap_or_default().to_owned(), value))
        })
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let anniversary = |kind: &str| {
        v["anniversaries"]
            .as_object()
            .into_iter()
            .flatten()
            .find(|(_, a)| a["kind"].as_str() == Some(kind))
            .map(|(_, a)| a.clone())
    };
    let place = |kind: &str| {
        anniversary(kind)
            .and_then(|a| a["place"]["full"].as_str().map(|p| p.trim().to_owned()))
            .unwrap_or_default()
    };
    let death_date = anniversary("death")
        .and_then(|a| {
            let d = &a["date"];
            if let Some(s) = d.as_str() {
                return Some(s.split('T').next().unwrap_or(s).to_owned());
            }
            let (m, day) = (d["month"].as_u64()?, d["day"].as_u64()?);
            Some(match d["year"].as_u64() {
                Some(y) => format!("{y:04}-{m:02}-{day:02}"),
                None => format!("--{m:02}-{day:02}"),
            })
        })
        .unwrap_or_default();
    let contact_uris = v["links"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, l)| l["kind"].as_str() == Some("contact"))
        .filter_map(|(_, l)| l["uri"].as_str().map(str::to_owned))
        .collect();
    Card {
        pronouns: pronouns.into_iter().map(|(_, p)| p).collect(),
        gram_gender: speak["grammaticalGender"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        language: v["language"].as_str().unwrap_or_default().to_owned(),
        social,
        created: v["created"].as_str().unwrap_or_default().to_owned(),
        birth_place: place("birth"),
        death_place: place("death"),
        death_date,
        contact_uris,
        addresses,
        birthday,
        photo,
        group,
        members,
        uid: v["uid"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| emails.join(",").to_lowercase()),
        name: card_name(v),
        emails,
        phones: values("phones", "number"),
        org,
        note,
        ..Default::default()
    }
}

/// The properties of a card Picacho edits as JSContact, keeping each
/// unchanged address's and number's entry (its labels) from `before`.
pub fn to_jscontact(card: &Card, before: Option<&Value>) -> Map<String, Value> {
    let mut p = Map::new();
    p.insert("@type".into(), json!("Card"));
    // RFC 9553 §2.1.2: the version a card was written in is the card's;
    // an edit doesn't claim another.
    if before.is_none_or(|b| b["version"].is_null()) {
        p.insert("version".into(), json!("1.0"));
    }
    if !card.uid.is_empty() {
        p.insert("uid".into(), json!(card.uid));
    }
    let old_name = before.map(card_name).unwrap_or_default();
    if old_name != card.name {
        let (given, surname) = match card.name.trim().rsplit_once(' ') {
            Some((g, s)) => (g.to_owned(), s.to_owned()),
            None => (card.name.trim().to_owned(), String::new()),
        };
        let mut components = vec![json!({ "kind": "given", "value": given })];
        if !surname.is_empty() {
            components.push(json!({ "kind": "surname", "value": surname }));
        }
        p.insert(
            "name".into(),
            json!({ "@type": "Name", "full": card.name, "components": components }),
        );
    }
    // An entry kept is relabelled where its labels changed; a new one
    // gets its labels.
    let keep = |key: &str,
                field: &str,
                list: &[String],
                make: &dyn Fn(&str) -> Value,
                types: &dyn Fn(&str) -> String| {
        let mut out = Map::new();
        let old = before.and_then(|b| b[key].as_object());
        for (i, value) in list.iter().enumerate() {
            let same = old.and_then(|o| {
                o.iter().find(|(_, e)| {
                    e[field].as_str().is_some_and(|v| {
                        v.trim()
                            .trim_start_matches("tel:")
                            .eq_ignore_ascii_case(value)
                    })
                })
            });
            let wanted = types(value);
            match same {
                Some((k, e)) if card_fields::labels_of(e) == wanted => {
                    out.insert(k.clone(), e.clone());
                }
                Some((k, e)) => {
                    out.insert(k.clone(), card_fields::with_labels(e.clone(), &wanted));
                }
                None => {
                    out.insert(
                        format!("{key}{}", i + 1),
                        card_fields::with_labels(make(value), &wanted),
                    );
                }
            }
        }
        if out.is_empty() {
            Value::Null
        } else {
            Value::Object(out)
        }
    };
    // Unchanged lists aren't sent, so the server's copy (its order, and
    // entries Picacho reads as the same) stays as it is.
    let old = before.map(from_jscontact).unwrap_or_default();
    let labels_changed =
        |values: &[String], was: &dyn Fn(&str) -> String, is: &dyn Fn(&str) -> String| {
            values.iter().any(|v| was(v) != is(v))
        };
    if before.is_none()
        || old.emails != card.emails
        || labels_changed(&card.emails, &|e| old.email_types_of(e).to_owned(), &|e| {
            card.email_types_of(e).to_owned()
        })
    {
        p.insert(
            "emails".into(),
            keep(
                "emails",
                "address",
                &card.emails,
                &|e| json!({ "@type": "EmailAddress", "address": e }),
                &|e| card.email_types_of(e).to_owned(),
            ),
        );
    }
    if before.is_none()
        || old.phones != card.phones
        || labels_changed(&card.phones, &|n| old.phone_types_of(n).to_owned(), &|n| {
            card.phone_types_of(n).to_owned()
        })
    {
        p.insert(
            "phones".into(),
            keep(
                "phones",
                "number",
                &card.phones,
                &|n| json!({ "@type": "Phone", "number": n }),
                &|n| card.phone_types_of(n).to_owned(),
            ),
        );
    }
    let old_org = before.map(|b| from_jscontact(b).org).unwrap_or_default();
    if old_org != card.org {
        p.insert(
            "organizations".into(),
            if card.org.is_empty() {
                Value::Null
            } else {
                // The first organization changed; others stay.
                let mut all: Map<String, Value> = before
                    .and_then(|b| b["organizations"].as_object().cloned())
                    .unwrap_or_default();
                let first = all.keys().next().cloned().unwrap_or_else(|| "o1".into());
                all.insert(first, json!({ "@type": "Organization", "name": card.org }));
                Value::Object(all)
            },
        );
    }
    let address_labels_changed = labels_changed(
        &card.addresses,
        &|a| old.address_types_of(a).to_owned(),
        &|a| card.address_types_of(a).to_owned(),
    );
    if old.addresses != card.addresses || address_labels_changed {
        // Each address that is as it was keeps its entry (its parts,
        // labels and coordinates); new ones are written in full.
        let old_entries: Vec<(String, Value, String)> = before
            .and_then(|b| b["addresses"].as_object())
            .into_iter()
            .flatten()
            .map(|(k, e)| {
                let one = from_jscontact(&json!({ "addresses": { k.clone(): e.clone() } }));
                (
                    k.clone(),
                    e.clone(),
                    one.addresses.first().cloned().unwrap_or_default(),
                )
            })
            .collect();
        let list: Map<String, Value> = card
            .addresses
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let wanted = card.address_types_of(a);
                match old_entries.iter().find(|(_, _, line)| line == a) {
                    Some((k, e, _)) if card_fields::labels_of(e) == wanted => {
                        (k.clone(), e.clone())
                    }
                    Some((k, e, _)) => (k.clone(), card_fields::with_labels(e.clone(), wanted)),
                    None => (
                        format!("a{}", i + 1),
                        card_fields::with_labels(json!({ "@type": "Address", "full": a }), wanted),
                    ),
                }
            })
            .collect();
        // Entries holding only a position or zone (`card_fields`) stay.
        let mut list = list;
        for (k, e, line) in &old_entries {
            if line.is_empty() && !list.contains_key(k) {
                list.insert(k.clone(), e.clone());
            }
        }
        p.insert(
            "addresses".into(),
            if list.is_empty() {
                Value::Null
            } else {
                Value::Object(list)
            },
        );
    }
    if old.birthday != card.birthday {
        let date = match card.birthday.strip_prefix("--") {
            Some(md) => {
                let (m, d) = md.split_once('-').unwrap_or((md, ""));
                json!({ "@type": "PartialDate", "month": m.parse::<u64>().unwrap_or(1), "day": d.parse::<u64>().unwrap_or(1) })
            }
            None => {
                let mut it = card
                    .birthday
                    .split('-')
                    .map(|n| n.parse::<u64>().unwrap_or(1));
                json!({ "@type": "PartialDate", "year": it.next(), "month": it.next(), "day": it.next() })
            }
        };
        p.insert("anniversaries".into(), {
            // Only the birthday changes; weddings and other dates stay.
            let mut all: Map<String, Value> = before
                .and_then(|b| b["anniversaries"].as_object().cloned())
                .unwrap_or_default();
            let birth = all
                .iter()
                .find(|(_, a)| a["kind"].as_str() == Some("birth"))
                .map(|(k, _)| k.clone());
            match (card.birthday.is_empty(), birth) {
                (true, Some(k)) => {
                    all.remove(&k);
                }
                (true, None) => {}
                (false, k) => {
                    all.insert(
                        k.unwrap_or_else(|| "b".into()),
                        json!({ "@type": "Anniversary", "kind": "birth", "date": date }),
                    );
                }
            }
            if all.is_empty() {
                Value::Null
            } else {
                Value::Object(all)
            }
        });
    }
    // A photo kept as a blob and shown inlined is unchanged.
    let unchanged_blob = !card.photo_blob.is_empty() && card.photo == card.photo_read;
    if old.photo != card.photo && !unchanged_blob {
        p.insert("media".into(), {
            // Only the photo changes; logos and sounds stay.
            let mut all: Map<String, Value> = before
                .and_then(|b| b["media"].as_object().cloned())
                .unwrap_or_default();
            all.retain(|_, m| m["kind"].as_str() != Some("photo"));
            if !card.photo.is_empty() {
                all.insert(
                    "p".into(),
                    json!({ "@type": "Media", "kind": "photo", "uri": card.photo }),
                );
            }
            if all.is_empty() {
                Value::Null
            } else {
                Value::Object(all)
            }
        });
    }
    if card.group {
        p.insert("kind".into(), json!("group"));
        // A uid that isn't a bare UUID (a `mailto:` or other URI) is kept
        // as it is (RFC 9553 §2.1.6: members are by uid).
        let members: Map<String, Value> = card
            .members
            .iter()
            .map(|m| {
                let uri = if m.contains(':') {
                    m.clone()
                } else {
                    format!("urn:uuid:{m}")
                };
                (uri, json!(true))
            })
            .collect();
        p.insert("members".into(), Value::Object(members));
    }
    // RFC 9553 §2.2.4 `speakToAs`: pronouns and grammatical gender (RFC
    // 9555 maps vCard's PRONOUNS and GRAMGENDER to them).
    if old.pronouns != card.pronouns || old.gram_gender != card.gram_gender {
        let mut speak = before
            .and_then(|b| b["speakToAs"].as_object().cloned())
            .unwrap_or_default();
        speak.insert("@type".into(), json!("SpeakToAs"));
        if card.gram_gender.is_empty() {
            speak.remove("grammaticalGender");
        } else {
            speak.insert("grammaticalGender".into(), json!(card.gram_gender));
        }
        if card.pronouns.is_empty() {
            speak.remove("pronouns");
        } else {
            let list: Map<String, Value> = card
                .pronouns
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    (
                        format!("p{}", i + 1),
                        json!({ "@type": "Pronouns", "pronouns": p, "pref": i + 1 }),
                    )
                })
                .collect();
            speak.insert("pronouns".into(), Value::Object(list));
        }
        let only_type = speak.len() == 1;
        p.insert(
            "speakToAs".into(),
            if only_type {
                Value::Null
            } else {
                Value::Object(speak)
            },
        );
    }
    if old.language != card.language {
        p.insert(
            "language".into(),
            if card.language.is_empty() {
                Value::Null
            } else {
                json!(card.language)
            },
        );
    }
    if old.social != card.social {
        // Chat addresses Picacho doesn't model as social profiles stay.
        let list: Map<String, Value> = card
            .social
            .iter()
            .enumerate()
            .map(|(i, (service, value))| {
                let mut o = json!({ "@type": "OnlineService" });
                if !service.is_empty() {
                    o["service"] = json!(service);
                }
                if value.contains(':') {
                    o["uri"] = json!(value);
                } else {
                    o["user"] = json!(value);
                }
                (format!("s{}", i + 1), o)
            })
            .collect();
        p.insert(
            "onlineServices".into(),
            if list.is_empty() {
                Value::Null
            } else {
                Value::Object(list)
            },
        );
    }
    if before.is_none() && !card.created.is_empty() {
        p.insert("created".into(), json!(card.created));
    }
    if old.contact_uris != card.contact_uris {
        let mut links: Map<String, Value> = before
            .and_then(|b| b["links"].as_object().cloned())
            .unwrap_or_default();
        links.retain(|_, l| l["kind"].as_str() != Some("contact"));
        for (i, u) in card.contact_uris.iter().enumerate() {
            links.insert(
                format!("c{}", i + 1),
                json!({ "@type": "Link", "kind": "contact", "uri": u, "pref": i + 1 }),
            );
        }
        p.insert(
            "links".into(),
            if links.is_empty() {
                Value::Null
            } else {
                Value::Object(links)
            },
        );
    }
    if old.death_date != card.death_date
        || old.death_place != card.death_place
        || old.birth_place != card.birth_place
    {
        // RFC 9553 §2.8.1: places of birth and death are their
        // anniversaries' `place`.
        let mut all: Map<String, Value> = p
            .get("anniversaries")
            .and_then(|a| a.as_object().cloned())
            .or_else(|| before.and_then(|b| b["anniversaries"].as_object().cloned()))
            .unwrap_or_default();
        let date_of = |text: &str| match text.strip_prefix("--") {
            Some(md) => {
                let (m, d) = md.split_once('-').unwrap_or((md, ""));
                json!({ "@type": "PartialDate", "month": m.parse::<u64>().unwrap_or(1), "day": d.parse::<u64>().unwrap_or(1) })
            }
            None => {
                let mut it = text.split('-').map(|n| n.parse::<u64>().unwrap_or(1));
                json!({ "@type": "PartialDate", "year": it.next(), "month": it.next(), "day": it.next() })
            }
        };
        let mut set_place = |kind: &str, place: &str, date: Option<&str>| {
            let key = all
                .iter()
                .find(|(_, a)| a["kind"].as_str() == Some(kind))
                .map(|(k, _)| k.clone());
            let mut entry = key
                .as_ref()
                .and_then(|k| all.get(k).cloned())
                .unwrap_or_else(|| json!({ "@type": "Anniversary", "kind": kind }));
            if let Some(d) = date {
                if d.is_empty() {
                    if let Some(o) = entry.as_object_mut() {
                        o.remove("date");
                    }
                } else {
                    entry["date"] = date_of(d);
                }
            }
            if place.is_empty() {
                if let Some(o) = entry.as_object_mut() {
                    o.remove("place");
                }
            } else {
                entry["place"] = json!({ "@type": "Address", "full": place });
            }
            let empty = entry.get("date").is_none() && entry.get("place").is_none();
            let key = key.unwrap_or_else(|| kind.chars().take(1).collect());
            if empty {
                all.remove(&key);
            } else {
                all.insert(key, entry);
            }
        };
        set_place("birth", &card.birth_place, None);
        set_place("death", &card.death_place, Some(&card.death_date));
        p.insert(
            "anniversaries".into(),
            if all.is_empty() {
                Value::Null
            } else {
                Value::Object(all)
            },
        );
    }
    let old_note = before.map(|b| from_jscontact(b).note).unwrap_or_default();
    if old_note != card.note {
        p.insert(
            "notes".into(),
            if card.note.is_empty() {
                Value::Null
            } else {
                // The first note changed, keeping its author and date
                // fields; others stay.
                let mut all: Map<String, Value> = before
                    .and_then(|b| b["notes"].as_object().cloned())
                    .unwrap_or_default();
                let first = all.keys().next().cloned().unwrap_or_else(|| "n1".into());
                let mut entry = all
                    .get(&first)
                    .cloned()
                    .unwrap_or_else(|| json!({ "@type": "Note" }));
                entry["note"] = json!(card.note);
                all.insert(first, entry);
                Value::Object(all)
            },
        );
    }
    // RFC 9553 §2.7.1: `localizations` patch the card by path, per
    // language. A property replaced here may no longer have what a patch
    // names, so its patches go; the others (and the rest) stay.
    if let Some(local) = before.and_then(|b| b["localizations"].as_object()) {
        let replaced: Vec<&String> = p
            .keys()
            .filter(|k| !["@type", "version", "uid"].contains(&k.as_str()))
            .collect();
        let mut kept = Map::new();
        let mut changed = false;
        for (lang, patch) in local {
            let Some(patch) = patch.as_object() else {
                continue;
            };
            let still: Map<String, Value> = patch
                .iter()
                .filter(|(path, _)| {
                    let top = path.split('/').next().unwrap_or_default();
                    !replaced.iter().any(|r| r.as_str() == top)
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            changed |= still.len() != patch.len();
            if !still.is_empty() {
                kept.insert(lang.clone(), Value::Object(still));
            }
        }
        if changed {
            p.insert(
                "localizations".into(),
                if kept.is_empty() {
                    Value::Null
                } else {
                    Value::Object(kept)
                },
            );
        }
    }
    card_fields::write(card, &old, before, &mut p);
    p
}

/// Every card in the account's address books, each with its id (in
/// `href`, as `jmap:<id>`) and its own version (`etag`). Read in pieces
/// the server takes (`maxObjectsInGet`). Returns the cards, the book new
/// cards go to, and the ContactCard state they were read in. Photos kept
/// as blobs are reused from `known` (the cards as last read) where the
/// blob is the same.
pub fn cards_in(s: &Session, known: &[Card]) -> Result<(Vec<Card>, String, String)> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let books = address_books(s)?;
    let mut out = Vec::new();
    let mut states = std::collections::BTreeMap::new();
    for (account, owner) in accounts_for(s, CONTACTS, own) {
        let (cards, state) = match cards_in_account(s, &account, &known_in(known, &account, own)) {
            Ok(read) => read,
            Err(_) if owner.is_some() => continue,
            Err(e) => return Err(e),
        };
        let shown = owner.is_some().then(|| books_in(&books, &account));
        out.extend(
            cards
                .into_iter()
                .filter(|c| shown.as_ref().is_none_or(|b| in_books(c, b)))
                .map(|mut c| {
                    c.href = card_href(&account, own, &c.href);
                    c
                }),
        );
        states.insert(account, state);
    }
    let book = books
        .iter()
        .find(|b| b.writable)
        .map(|b| format!("jmap:{}", b.id))
        .unwrap_or_default();
    Ok((out, book, states_text(&states, own)))
}
/// Every card of one account and the ContactCard state they were read in
/// (hrefs with ids as it gave them).
fn cards_in_account(s: &Session, account: &str, known: &[Card]) -> Result<(Vec<Card>, String)> {
    // Every id by query, then the cards in pieces; a server without
    // ContactCard/query is asked for them all at once, as before.
    let (list, mut state) = match query_all(s, "ContactCard/query", account, json!({})) {
        Ok(ids) => get_all(s, "ContactCard/get", account, &ids)?,
        Err(e) if refused(&e, "unknownMethod") => {
            let v = s.call_one(
                "ContactCard/get",
                json!({ "accountId": account, "ids": null }),
            )?;
            (
                v["list"].as_array().cloned().unwrap_or_default(),
                v["state"].as_str().unwrap_or_default().to_owned(),
            )
        }
        Err(e) => return Err(e),
    };
    if state.is_empty() {
        let v = s.call_one(
            "ContactCard/get",
            json!({ "accountId": account, "ids": [] }),
        )?;
        state = v["state"].as_str().unwrap_or_default().to_owned();
    }
    let mut out: Vec<Card> = list.iter().map(jmap_card).collect();
    fill_photos(s, account, &mut out, &list, known);
    Ok((out, state))
}
/// The most photos downloaded in one read; the rest come on later reads.
const PHOTOS_PER_READ: usize = 200;
/// A card's photo kept as a blob (RFC 9610 §2.2: `media`'s `blobId`):
/// the blob id and its media type.
fn photo_blob(raw: &Value) -> Option<(String, String)> {
    raw["media"]
        .as_object()
        .into_iter()
        .flatten()
        .find_map(|(_, m)| {
            (m["kind"].as_str() == Some("photo"))
                .then(|| {
                    Some((
                        m["blobId"].as_str()?.to_owned(),
                        m["mediaType"].as_str().unwrap_or("image/jpeg").to_owned(),
                    ))
                })
                .flatten()
        })
}
/// Inlines the photos the server keeps as blobs, as the vCard path has
/// them. A photo already read from the same blob is reused from `known`
/// (RFC 8620 §6: a blob id names data that never changes); the others are
/// downloaded several at once, up to `PHOTOS_PER_READ`.
fn fill_photos(s: &Session, account: &str, cards: &mut [Card], raw: &[Value], known: &[Card]) {
    use base64::Engine as _;
    let cached: std::collections::HashMap<&str, &Card> = known
        .iter()
        .filter(|k| !k.photo_blob.is_empty() && !k.photo_read.is_empty())
        .map(|k| (k.photo_blob.as_str(), k))
        .collect();
    let mut wanted: Vec<(usize, String, String)> = Vec::new();
    for (i, (card, raw)) in cards.iter_mut().zip(raw).enumerate() {
        if !card.photo.is_empty() {
            continue;
        }
        let Some((blob, kind)) = photo_blob(raw) else {
            continue;
        };
        if let Some(k) = cached.get(blob.as_str()) {
            // What was read from the blob, not a local edit of it.
            card.photo = k.photo_read.clone();
            card.photo_read = card.photo.clone();
            card.photo_blob = blob;
        } else if wanted.len() < PHOTOS_PER_READ {
            wanted.push((i, blob, kind));
        }
    }
    let downloaded = s.in_parallel(&wanted, |(_, blob, kind)| {
        s.download_in(account, blob, "photo", kind, 1 << 20).ok()
    });
    for ((i, blob, kind), bytes) in wanted.into_iter().zip(downloaded) {
        let Some(bytes) = bytes else { continue };
        let card = &mut cards[i];
        card.photo = format!(
            "data:{kind};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        );
        // Not a change of the photo: the card still came with a blob.
        card.photo_blob = blob;
        card.photo_read = card.photo.clone();
    }
}
fn jmap_card(c: &Value) -> Card {
    let mut card = from_jscontact(c);
    card.href = format!("jmap:{}", c["id"].as_str().unwrap_or_default());
    // The JSON as it came, so an edit keeps what Picacho doesn't show.
    card.vcard = c.to_string();
    card.etag = card_version(c);
    card
}
/// What changed among the cards since `since` (ContactCard/changes): the
/// cards created or changed, the hrefs (`jmap:<id>`) of those gone, and the
/// new state. `None` when the server can't say. Photos are as `cards_in`
/// reads them.
pub fn card_changes(s: &Session, since: &str, known: &[Card]) -> Result<Option<CardChanges>> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let Some(states_known) = states_of(since, own) else {
        return Ok(None);
    };
    let accounts = accounts_for(s, CONTACTS, own);
    let ids: Vec<String> = accounts.iter().map(|(a, _)| a.clone()).collect();
    if !same_accounts(&states_known, &ids) {
        return Ok(None);
    }
    let books = if accounts.len() > 1 {
        address_books(s)?
    } else {
        Vec::new()
    };
    let (mut cards, mut gone) = (Vec::new(), Vec::new());
    let mut states = std::collections::BTreeMap::new();
    for (account, owner) in accounts {
        let Some((c, g, state)) = card_changes_in(
            s,
            &account,
            &states_known[&account],
            &known_in(known, &account, own),
        )?
        else {
            return Ok(None);
        };
        let shown = owner.is_some().then(|| books_in(&books, &account));
        for mut card in c {
            card.href = card_href(&account, own, &card.href);
            // Out of every address book shown from it: gone from here.
            if shown.as_ref().is_none_or(|b| in_books(&card, b)) {
                cards.push(card);
            } else {
                gone.push(card.href);
            }
        }
        gone.extend(g.iter().map(|h| card_href(&account, own, h)));
        states.insert(account, state);
    }
    Ok(Some((cards, gone, states_text(&states, own))))
}
/// `card_changes` in one account (hrefs with ids as it gave them).
fn card_changes_in(
    s: &Session,
    account: &str,
    since: &str,
    known: &[Card],
) -> Result<Option<CardChanges>> {
    let Some(changed) = changes(s, "ContactCard/changes", account, since)? else {
        return Ok(None);
    };
    let (list, _) = get_all(s, "ContactCard/get", account, &changed.changed)?;
    let gone = changed
        .destroyed
        .iter()
        .map(|id| format!("jmap:{id}"))
        .collect();
    let mut cards: Vec<Card> = list.iter().map(jmap_card).collect();
    fill_photos(s, account, &mut cards, &list, known);
    Ok(Some((cards, gone, changed.state)))
}

/// Creates or changes a card; returns it as saved.
pub fn save_card(s: &Session, card: &Card, book: &str) -> Result<Card> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    // In the account it's in, or (a new one) its address book's.
    let at = card
        .href
        .strip_prefix("jmap:")
        .filter(|i| !i.is_empty())
        .or(book.strip_prefix("jmap:"))
        .unwrap_or_default();
    let (account, _) = route(s, CONTACTS, own, at)?;
    let raw = |href: &str| -> Result<String> {
        Ok(match href.strip_prefix("jmap:").filter(|i| !i.is_empty()) {
            Some(id) => format!("jmap:{}", route(s, CONTACTS, own, id)?.1),
            None => href.to_owned(),
        })
    };
    let there = Card {
        href: raw(&card.href)?,
        ..card.clone()
    };
    // The address book matters only to a new card.
    let book = if there.href.trim_start_matches("jmap:").is_empty() {
        raw(book)?
    } else {
        String::new()
    };
    let mut saved = save_card_in(s, &account, &there, &book)?;
    saved.href = card_href(&account, own, &saved.href);
    Ok(saved)
}
/// `save_card` in one account (hrefs with ids as it gave them).
fn save_card_in(s: &Session, account: &str, card: &Card, book: &str) -> Result<Card> {
    let before: Option<Value> = serde_json::from_str(&card.vcard)
        .ok()
        .filter(|v: &Value| v.is_object());
    let mut props = to_jscontact(card, before.as_ref());
    photo_as_blob(s, account, &mut props);
    let existing = card.href.strip_prefix("jmap:").filter(|i| !i.is_empty());
    let mut saved = card.clone();
    match existing {
        Some(id) => {
            // Only over the version it was read in: a card changed
            // elsewhere meanwhile isn't overwritten.
            const CHANGED: &str = "This contact was changed elsewhere since it was read. Refresh contacts and make the change again.";
            let args = json!({ "accountId": account, "update": { id: props } });
            let v = if card.etag.is_empty() {
                s.call_one("ContactCard/set", args)?
            } else {
                let (now, state) = get_all(s, "ContactCard/get", account, &[id.to_owned()])?;
                if let Some(current) = now.first() {
                    ensure!(card_version(current) == card.etag, Conflict(CHANGED));
                }
                set_if_unchanged(
                    s,
                    "ContactCard",
                    account,
                    id,
                    &card.etag,
                    &state,
                    args,
                    card_version,
                    CHANGED,
                )?
            };
            if let Some(e) = v["notUpdated"].get(id) {
                bail!(t!(
                    "sync-jscal-the-server-didnt-change-the-contact",
                    error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
                ));
            }
        }
        None => {
            let book = book.strip_prefix("jmap:").filter(|b| !b.is_empty());
            let book = book.with_context(|| t!("sync-jscal-no-address-book-on-the-server"))?;
            props.insert("addressBookIds".into(), json!({ book: true }));
            let v = s.call_one(
                "ContactCard/set",
                json!({ "accountId": account, "create": { "c": props } }),
            )?;
            if let Some(e) = v["notCreated"].get("c") {
                bail!(t!(
                    "sync-jscal-the-server-didnt-add-the-contact",
                    error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
                ));
            }
            let id = v["created"]["c"]["id"]
                .as_str()
                .with_context(|| t!("sync-jscal-no-contact-id"))?;
            saved.href = format!("jmap:{id}");
        }
    }
    // What the server keeps now, for the next edit.
    let id = saved.href.trim_start_matches("jmap:").to_owned();
    let v = s.call_one(
        "ContactCard/get",
        json!({ "accountId": account, "ids": [id] }),
    )?;
    if let Some(c) = v["list"].as_array().and_then(|l| l.first()) {
        saved.vcard = c.to_string();
        saved.etag = card_version(c);
    }
    Ok(saved)
}

/// The largest photo uploaded as a blob, in bytes; one larger stays as it
/// was given (a `data:` URI), for the server to take or refuse.
const MAX_PHOTO_UPLOAD: usize = 8 << 20;
/// A card's new photo uploaded (RFC 9610 §2.2: `media` with a `blobId`)
/// rather than written into the card as a `data:` URI, which every read of
/// the card would carry. A server that takes no uploads keeps the URI.
fn photo_as_blob(s: &Session, account: &str, props: &mut Map<String, Value>) {
    let Some(media) = props.get_mut("media").and_then(Value::as_object_mut) else {
        return;
    };
    for m in media.values_mut() {
        if m["kind"].as_str() != Some("photo") {
            continue;
        }
        let Some((kind, bytes)) = m["uri"].as_str().and_then(data_uri) else {
            continue;
        };
        if bytes.len() > MAX_PHOTO_UPLOAD {
            continue;
        }
        if let Ok(blob) = s.upload_in(account, &bytes, &kind) {
            *m = json!({ "@type": "Media", "kind": "photo", "blobId": blob, "mediaType": kind });
        }
    }
}
/// A `data:` URI's media type (an image's, else none) and bytes, where it
/// holds base64.
fn data_uri(uri: &str) -> Option<(String, Vec<u8>)> {
    let (head, _) = uri.strip_prefix("data:")?.split_once(";base64,")?;
    let kind = head.split(';').next().unwrap_or_default().trim();
    let fits = kind.len() <= 64
        && kind.starts_with("image/")
        && kind[6..]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
        && kind.len() > 6;
    let bytes = crate::sync::carddav::photo_data(uri)?;
    Some((
        if fits {
            kind.to_ascii_lowercase()
        } else {
            "application/octet-stream".into()
        },
        bytes,
    ))
}

/// Removes a card.
pub fn delete_card(s: &Session, card: &Card) -> Result<()> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let id = card
        .href
        .strip_prefix("jmap:")
        .with_context(|| t!("sync-jscal-this-contact-isnt-on-the-jmap"))?;
    let (account, id) = route(s, CONTACTS, own, id)?;
    let v = s.call_one(
        "ContactCard/set",
        json!({ "accountId": account, "destroy": [id] }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!("sync-jscal-the-server-didnt-remove-the-contact"));
    }
    Ok(())
}

/// Makes an address book named `name`, returning its id.
pub fn create_address_book(s: &Session, name: &str) -> Result<String> {
    let account = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let v = s.call_one(
        "AddressBook/set",
        json!({ "accountId": account, "create": { "b": { "name": name } } }),
    )?;
    if let Some(e) = v["notCreated"].get("b") {
        bail!(t!(
            "sync-jscal-the-server-didnt-make-the-address",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(v["created"]["b"]["id"]
        .as_str()
        .with_context(|| t!("sync-jscal-no-address-book-id"))?
        .to_owned())
}

/// When `attendees` are busy over `from..to`, from the server's directory
/// of people (JMAP Principals, RFC 9670): each attendee's principal is
/// found by address (`Principal/query`), and its busy times asked
/// (`Principal/getAvailability`). People the server doesn't know are left
/// out.
pub fn free_busy(
    s: &Session,
    attendees: &[String],
    from: i64,
    to: i64,
) -> Result<Vec<ical::FreeBusy>> {
    ensure!(
        s.has(crate::sync::jmap::PRINCIPALS),
        t!("sync-jscal-your-calendar-server-cant-say-when")
    );
    let account = s
        .principals_account()
        .or_else(|| s.calendars_account())
        .with_context(|| t!("sync-jscal-your-calendar-server-cant-say-when"))?
        .to_owned();
    let mut out = Vec::new();
    for email in attendees {
        let v = s.call_one(
            "Principal/query",
            json!({ "accountId": account, "filter": { "email": email }, "limit": 1 }),
        )?;
        let Some(id) = v["ids"]
            .as_array()
            .and_then(|i| i.first())
            .and_then(|i| i.as_str())
        else {
            continue;
        };
        let v = match s.call_one(
            "Principal/getAvailability",
            json!({ "accountId": account, "id": id, "utcStart": stamp_utc(from), "utcEnd": stamp_utc(to) }),
        ) {
            Ok(v) => v,
            // One person's calendar not shared: the others still show.
            Err(e) if refused(&e, "forbidden") || refused(&e, "notFound") => continue,
            Err(e) => return Err(e),
        };
        let parse = |t: &Value| {
            t.as_str()
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .map(|t| t.timestamp())
        };
        // "confirmed" and "tentative" are busy; "unavailable" is outside
        // their working hours (JMAP Calendars' BusyPeriod).
        let (away, busy): (Vec<_>, Vec<_>) = v["list"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|b| {
                let away = b["busyStatus"].as_str() == Some("unavailable");
                Some((away, (parse(&b["utcStart"])?, parse(&b["utcEnd"])?)))
            })
            .partition(|(away, _)| *away);
        out.push(ical::FreeBusy {
            attendee: email.clone(),
            busy: busy.into_iter().map(|(_, p)| p).collect(),
            away: away.into_iter().map(|(_, p)| p).collect(),
        });
    }
    Ok(out)
}

/// Who the sign-in is in events (JMAP Calendars §3, ParticipantIdentity):
/// an address invitations are sent and answered as.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ParticipantIdentity {
    pub id: String,
    pub name: String,
    /// The address, `mailto:` taken off.
    pub address: String,
    /// The one used where nothing says which (`isDefault`, or the
    /// CalendarPreferences' `defaultParticipantIdentityId`).
    #[serde(default)]
    pub is_default: bool,
}
/// The most participant identities read: a person has a few addresses.
const MAX_PARTICIPANT_IDENTITIES: usize = 200;
/// The longest name or address kept of one, in bytes.
const MAX_IDENTITY_FIELD: usize = 512;
/// The sign-in's participant identities in its calendar account, the
/// default first; empty where the server has none. An event's organizer
/// or guest at one of their addresses is the sign-in.
pub fn participant_identity_list(s: &Session) -> Result<Vec<ParticipantIdentity>> {
    let preferences = calendar_preferences(s).unwrap_or_default();
    participant_identities_given(s, &preferences)
}
/// `participant_identity_list`, the defaults read already.
pub fn participant_identities_given(
    s: &Session,
    preferences: &CalendarPreferences,
) -> Result<Vec<ParticipantIdentity>> {
    let Some(account) = s.calendars_account() else {
        return Ok(Vec::new());
    };
    let v = match s.call_one(
        "ParticipantIdentity/get",
        json!({ "accountId": account, "ids": null }),
    ) {
        Ok(v) => v,
        Err(e) if refused(&e, "unknownMethod") => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let preferred = preferences.default_identity.clone();
    let clip = |t: &str| -> String {
        let t: String = t.chars().filter(|c| !c.is_control()).collect();
        let mut end = t.len().min(MAX_IDENTITY_FIELD);
        while !t.is_char_boundary(end) {
            end -= 1;
        }
        t[..end].trim().to_owned()
    };
    let mut out: Vec<ParticipantIdentity> = v["list"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_PARTICIPANT_IDENTITIES)
        .filter_map(|p| {
            let id = p["id"].as_str().filter(|i| checked_id(i).is_ok())?;
            let address = clip(&participant_email(p));
            (!address.is_empty()).then(|| ParticipantIdentity {
                id: id.to_owned(),
                name: clip(p["name"].as_str().unwrap_or_default()),
                is_default: match &preferred {
                    Some(d) => d == id,
                    None => p["isDefault"].as_bool().unwrap_or(false),
                },
                address,
            })
        })
        .collect();
    out.sort_by_key(|p| !p.is_default);
    Ok(out)
}
/// How the server's identities name their address: `calendarAddress`
/// (the current draft), or `sendTo` (earlier ones), as the ones it lists
/// do; `None` where it lists none to tell by.
fn identity_address_style(s: &Session, account: &str) -> Option<bool> {
    let v = s
        .call_one(
            "ParticipantIdentity/get",
            json!({ "accountId": account, "ids": null }),
        )
        .ok()?;
    let list = v["list"].as_array()?;
    list.iter().find_map(|p| {
        if p["calendarAddress"].is_string() {
            Some(true)
        } else if p["sendTo"].is_object() {
            Some(false)
        } else {
            None
        }
    })
}
/// A plain address for a participant identity, or why it can't be one.
fn identity_address(address: &str) -> Result<String> {
    let address = address.trim().trim_start_matches("mailto:");
    ensure!(
        address.len() <= MAX_IDENTITY_FIELD
            && !address.contains(char::is_whitespace)
            && !address.contains(char::is_control)
            && address
                .split_once('@')
                .is_some_and(|(l, d)| !l.is_empty() && d.contains('.') && !d.contains('@')),
        t!("sync-jscal-enter-an-email-address")
    );
    Ok(address.to_owned())
}
/// Adds an address the sign-in is known by in events; returns its id.
pub fn create_participant_identity(s: &Session, name: &str, address: &str) -> Result<String> {
    let account = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let address = identity_address(address)?;
    let name: String = name.chars().filter(|c| !c.is_control()).take(256).collect();
    let current = identity_address_style(s, account).unwrap_or(true);
    // Where the server takes only the other form, it says so
    // (`invalidProperties`): that one is tried once.
    let mut last = None;
    for calendar_address in [current, !current] {
        let mut object = json!({ "name": name.trim() });
        if calendar_address {
            object["calendarAddress"] = json!(format!("mailto:{address}"));
        } else {
            object["sendTo"] = json!({ "imip": format!("mailto:{address}") });
        }
        let v = s.call_one(
            "ParticipantIdentity/set",
            json!({ "accountId": account, "create": { "p": object } }),
        )?;
        if let Some(id) = v["created"]["p"]["id"].as_str() {
            return Ok(id.to_owned());
        }
        let e = v["notCreated"]["p"].clone();
        let again = e["type"].as_str() == Some("invalidProperties");
        last = Some(e);
        if !again {
            break;
        }
    }
    bail!(t!(
        "sync-jscal-the-server-didnt-add-the-invitation-address",
        error = refusal(&last.unwrap_or(Value::Null))
    ))
}
/// Renames a participant identity.
pub fn rename_participant_identity(s: &Session, id: &str, name: &str) -> Result<()> {
    let account = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let id = checked_id(id)?;
    let name: String = name.chars().filter(|c| !c.is_control()).take(256).collect();
    let v = s.call_one(
        "ParticipantIdentity/set",
        json!({ "accountId": account, "update": { id: { "name": name.trim() } } }),
    )?;
    if let Some(e) = v["notUpdated"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-change-the-invitation-address",
            error = refusal(e)
        ));
    }
    Ok(())
}
/// Removes a participant identity.
pub fn destroy_participant_identity(s: &Session, id: &str) -> Result<()> {
    let account = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let id = checked_id(id)?;
    let v = s.call_one(
        "ParticipantIdentity/set",
        json!({ "accountId": account, "destroy": [id] }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-remove-the-invitation-address",
            error = refusal(e)
        ));
    }
    Ok(())
}

/// What the server keeps as the sign-in's defaults for calendars: where
/// new events go and who the sign-in is in them (CalendarPreferences,
/// or the calendars' and identities' `isDefault`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CalendarPreferences {
    pub default_calendar: Option<String>,
    pub default_identity: Option<String>,
}
/// The sign-in's calendar defaults: `CalendarPreferences/get`'s singleton
/// where the server has it, else the calendar and participant identity
/// marked `isDefault` (JMAP Calendars §3, §4).
pub fn calendar_preferences(s: &Session) -> Result<CalendarPreferences> {
    let account = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let id_of = |v: &Value| {
        v.as_str()
            .filter(|i| checked_id(i).is_ok())
            .map(str::to_owned)
    };
    match s.call_one(
        "CalendarPreferences/get",
        json!({ "accountId": account, "ids": ["singleton"] }),
    ) {
        Ok(v) => {
            let p = &v["list"][0];
            return Ok(CalendarPreferences {
                default_calendar: id_of(&p["defaultCalendarId"]),
                default_identity: id_of(&p["defaultParticipantIdentityId"]),
            });
        }
        Err(e) if refused(&e, "unknownMethod") => {}
        Err(e) => return Err(e),
    }
    // A server of an earlier draft, without `isDefault`, may refuse the
    // property: then there's no default to tell.
    let marked = |method: &str| -> Option<String> {
        let v = s
            .call_one(
                method,
                json!({ "accountId": account, "ids": null, "properties": ["id", "isDefault"] }),
            )
            .ok()?;
        v["list"]
            .as_array()?
            .iter()
            .find(|c| c["isDefault"].as_bool() == Some(true))
            .and_then(|c| id_of(&c["id"]))
    };
    Ok(CalendarPreferences {
        default_calendar: marked("Calendar/get"),
        default_identity: marked("ParticipantIdentity/get"),
    })
}
/// Makes one of the sign-in's own calendars (`calendar`) or participant
/// identities (`identity`) the default at the server: CalendarPreferences/set
/// where it has it, else the object's /set with `onSuccessSetIsDefault`.
/// Calendars shared by others can't be anyone's default here.
pub fn set_calendar_default(
    s: &Session,
    calendar: Option<&str>,
    identity: Option<&str>,
) -> Result<()> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let calendar = match calendar {
        Some(id) => {
            let (account, id) = route(s, CALENDARS, own, id)?;
            ensure!(
                account == own,
                t!("sync-jscal-a-shared-calendar-cant-be-the-default")
            );
            Some(checked_id(id)?.to_owned())
        }
        None => None,
    };
    let identity = identity.map(checked_id).transpose()?;
    let mut patch = Map::new();
    if let Some(c) = &calendar {
        patch.insert("defaultCalendarId".into(), json!(c));
    }
    if let Some(i) = identity {
        patch.insert("defaultParticipantIdentityId".into(), json!(i));
    }
    if patch.is_empty() {
        return Ok(());
    }
    match s.call_one(
        "CalendarPreferences/set",
        json!({ "accountId": own, "update": { "singleton": patch } }),
    ) {
        Ok(v) => {
            if let Some(e) = v["notUpdated"].get("singleton") {
                bail!(t!(
                    "sync-jscal-the-server-didnt-keep-the-default",
                    error = refusal(e)
                ));
            }
            return Ok(());
        }
        Err(e) if refused(&e, "unknownMethod") => {}
        Err(e) => return Err(e),
    }
    // JMAP Calendars §3.3, §4: the default as each object's /set's
    // `onSuccessSetIsDefault`, which a server may ignore for policy.
    for (method, id) in [
        ("Calendar/set", calendar.as_deref()),
        ("ParticipantIdentity/set", identity),
    ] {
        if let Some(id) = id {
            s.call_one(
                method,
                json!({ "accountId": own, "onSuccessSetIsDefault": id }),
            )?;
        }
    }
    Ok(())
}

/// What happened to shared calendars and events, as the server tells
/// (CalendarEventNotification and ShareNotification, RFC 9670 and JMAP for
/// Calendars): one line each, for showing, and their ids to dismiss.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    /// "CalendarEventNotification" or "ShareNotification".
    pub kind: String,
    pub text: String,
}
/// The most notices of each kind read at once: the newest, where the
/// server can sort them; the rest come once these are dismissed.
pub const MAX_NOTICES: usize = 100;
/// A server's notices of `kind` (`CalendarEventNotification`…) in
/// `account`, newest first where it can say: `/query` sorted by `created`
/// (JMAP Calendars §7.4) and `/get` of those, else `/get` of them all.
/// At most `MAX_NOTICES`; `None` where the server hasn't the kind.
fn notices_of(s: &Session, kind: &str, account: &str) -> Result<Option<Vec<Value>>> {
    let get = format!("{kind}/get");
    if kind == "CalendarEventNotification" {
        let query = format!("{kind}/query");
        let answers = s.call(&[
            (
                query.as_str(),
                json!({
                    "accountId": account,
                    "sort": [{ "property": "created", "isAscending": false }],
                    "limit": MAX_NOTICES,
                }),
            ),
            (
                get.as_str(),
                json!({
                    "accountId": account,
                    "#ids": { "resultOf": "c0", "name": query, "path": "/ids" },
                }),
            ),
        ])?;
        let queried = answers.first().map(|a| a.value().map(drop));
        match (queried, answers.get(1)) {
            (Some(Ok(())), Some(found)) => {
                return match found.value() {
                    Ok(v) => Ok(Some(bounded_list(v))),
                    Err(e) if refused(&e, "unknownMethod") => Ok(None),
                    Err(e) => Err(e),
                };
            }
            // A server without the query, or that can't sort: as before.
            (Some(Err(e)), _)
                if !(refused(&e, "unknownMethod")
                    || refused(&e, "unsupportedSort")
                    || refused(&e, "invalidArguments")) =>
            {
                return Err(e);
            }
            _ => {}
        }
    }
    match s.call_one(&get, json!({ "accountId": account, "ids": null })) {
        Ok(v) => Ok(Some(bounded_list(&v))),
        Err(e) if refused(&e, "unknownMethod") => Ok(None),
        Err(e) => Err(e),
    }
}
/// A /get's `list`, at most `MAX_NOTICES` of it.
fn bounded_list(v: &Value) -> Vec<Value> {
    v["list"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_NOTICES)
        .cloned()
        .collect()
}
pub fn notices(s: &Session) -> Result<Vec<Notice>> {
    let mut out = Vec::new();
    let account = s.calendars_account().map(str::to_owned);
    let principals = s.principals_account().map(str::to_owned);
    let tasks = s.tasks_account().map(str::to_owned);
    for (kind, account) in [
        ("CalendarEventNotification", account.as_deref()),
        ("ShareNotification", principals.as_deref()),
        // draft-ietf-jmap-tasks-07 §6: tasks changed by others.
        ("TaskNotification", tasks.as_deref()),
    ] {
        let Some(account) = account else { continue };
        let Some(list) = notices_of(s, kind, account)? else {
            continue;
        };
        for n in &list {
            let who = n["changedBy"]["name"]
                .as_str()
                .or(n["changedBy"]["email"].as_str())
                .filter(|w| !w.is_empty())
                .unwrap_or(t!("sync-jscal-someone"));
            let text = if kind == "ShareNotification" {
                let name = n["name"].as_str().unwrap_or(t!("sync-jscal-a-calendar"));
                if n["newRights"].is_null() {
                    t!(
                        "sync-jscal-stopped-sharing-with-you",
                        who = who,
                        name = name
                    )
                } else if n["oldRights"].is_null() {
                    t!("sync-jscal-shared-with-you", who = who, name = name)
                } else {
                    t!(
                        "sync-jscal-changed-what-you-may-do-with",
                        who = who,
                        name = name
                    )
                }
            } else {
                let title = if kind == "TaskNotification" {
                    n["task"]["title"]
                        .as_str()
                        .or(n["taskPatch"]["title"].as_str())
                        .unwrap_or(t!("sync-jscal-a-task"))
                } else {
                    n["event"]["title"]
                        .as_str()
                        .or(n["eventPatch"]["title"].as_str())
                        .unwrap_or(t!("sync-jscal-an-event"))
                };
                match n["type"].as_str() {
                    Some("created") => t!("sync-jscal-added", who = who, title = title),
                    Some("destroyed") => t!("sync-jscal-removed", who = who, title = title),
                    _ => t!("sync-jscal-changed", who = who, title = title),
                }
            };
            out.push(Notice {
                id: n["id"].as_str().unwrap_or_default().to_owned(),
                kind: kind.to_owned(),
                text,
            });
        }
    }
    Ok(out)
}
/// Dismisses notices once shown (`Foo/set destroy`).
pub fn dismiss_notices(s: &Session, notices: &[Notice]) -> Result<()> {
    for (kind, account) in [
        ("CalendarEventNotification", s.calendars_account()),
        ("ShareNotification", s.principals_account()),
        ("TaskNotification", s.tasks_account()),
    ] {
        let ids: Vec<&str> = notices
            .iter()
            .filter(|n| n.kind == kind)
            .map(|n| n.id.as_str())
            .collect();
        let Some(account) = account else { continue };
        // RFC 8620 §5.3: at most `maxObjectsInSet` in one /set.
        for chunk in ids.chunks(s.max_set()) {
            s.call_one(
                &format!("{kind}/set"),
                json!({ "accountId": account, "destroy": chunk }),
            )?;
        }
    }
    Ok(())
}

/// Renames a calendar (and changes its colour; empty: as it is).
///
/// Another's calendar keeps its name (it's the owner's to change); its
/// colour is the sign-in's own (JMAP Sharing: seen by no one else).
pub fn update_calendar(s: &Session, id: &str, name: &str, color: &str) -> Result<()> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let (account, id) = route(s, CALENDARS, own, id)?;
    let mut patch = if account == own {
        json!({ "name": name })
    } else {
        json!({})
    };
    if !color.is_empty() {
        patch["color"] = json!(color);
    }
    if patch.as_object().is_some_and(Map::is_empty) {
        return Ok(());
    }
    let v = s.call_one(
        "Calendar/set",
        json!({ "accountId": account, "update": { id: patch } }),
    )?;
    if let Some(e) = v["notUpdated"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-rename-the-calendar",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}
/// Deletes a calendar with its events (`onDestroyRemoveEvents`).
pub fn delete_calendar(s: &Session, id: &str) -> Result<()> {
    let own = s
        .calendars_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-calendars"))?;
    let (account, id) = route(s, CALENDARS, own, id)?;
    let v = s.call_one(
        "Calendar/set",
        json!({ "accountId": account, "destroy": [id], "onDestroyRemoveEvents": true }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!(
            "sync-jscal-the-server-didnt-delete-the-calendar",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}
/// Renames an address book.
pub fn rename_address_book(s: &Session, id: &str, name: &str) -> Result<()> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let (account, id) = route(s, CONTACTS, own, id)?;
    let v = s.call_one(
        "AddressBook/set",
        json!({ "accountId": account, "update": { id: { "name": name } } }),
    )?;
    if let Some(e) = v["notUpdated"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-rename-the-address",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}
/// Deletes an address book with its cards (`onDestroyRemoveContents`).
pub fn delete_address_book(s: &Session, id: &str) -> Result<()> {
    let own = s
        .contacts_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-contacts"))?;
    let (account, id) = route(s, CONTACTS, own, id)?;
    let v = s.call_one(
        "AddressBook/set",
        json!({ "accountId": account, "destroy": [id], "onDestroyRemoveContents": true }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!(
            "sync-jscal-the-server-didnt-delete-the-address",
            error = e["type"].as_str().unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}

// Tasks (JMAP for Task Lists, draft-ietf-jmap-tasks-07).

/// A task list on a JMAP server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JmapTaskList {
    pub id: String,
    pub name: String,
    pub color: String,
    /// `myRights.mayWrite`: tasks may be added to it and changed.
    pub writable: bool,
    /// The list to use when there's nothing else to choose by
    /// (`isDefault`, §3).
    pub default: bool,
    /// Subscribed to and not hidden (`isSubscribed`, `isVisible`, §3):
    /// its tasks are shown.
    pub shown: bool,
    pub sort_order: u64,
    /// The alerts of its tasks that use the defaults (§5.1): for those
    /// with a time of day, and those without.
    pub alerts_with_time: Value,
    pub alerts_without_time: Value,
}
/// Every task list of the sign-in's tasks account, then those others share
/// with it (named with their owner's name); none where the server keeps
/// no tasks.
pub fn task_lists(s: &Session) -> Result<Vec<JmapTaskList>> {
    let Some(own) = s.tasks_account() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (account, owner) in accounts_for(s, TASKS, own) {
        let v = match s.call_one("TaskList/get", json!({ "accountId": account, "ids": null })) {
            Ok(v) => v,
            // Another's account that stopped sharing meanwhile.
            Err(_) if owner.is_some() => continue,
            Err(e) => return Err(e),
        };
        out.extend(task_lists_in(&v, &account, own, owner.as_deref()));
    }
    Ok(out)
}
/// The task lists in a `TaskList/get` answer from `account`.
fn task_lists_in(v: &Value, account: &str, own: &str, owner: Option<&str>) -> Vec<JmapTaskList> {
    v["list"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            Some(JmapTaskList {
                id: qualified(account, own, l["id"].as_str()?),
                name: shown_name(l["name"].as_str().unwrap_or("Tasks"), owner),
                color: l["color"].as_str().unwrap_or_default().to_owned(),
                // Without rights listed, assume it can be written.
                writable: !l["myRights"].is_object()
                    || l["myRights"]["mayWrite"].as_bool().unwrap_or(false),
                default: l["isDefault"].as_bool().unwrap_or(false),
                // isVisible is ignored for a list not subscribed to.
                shown: l["isSubscribed"].as_bool().unwrap_or(true)
                    && l["isVisible"].as_bool().unwrap_or(true),
                sort_order: l["sortOrder"].as_u64().unwrap_or(0),
                alerts_with_time: l["defaultAlertsWithTime"].clone(),
                alerts_without_time: l["defaultAlertsWithoutTime"].clone(),
            })
        })
        .collect()
}
/// `lists` by the account they're from, with ids as it gave them: the own
/// account first (always), then others' with any.
fn lists_by_account(
    s: &Session,
    own: &str,
    lists: &[JmapTaskList],
) -> Vec<(String, Vec<JmapTaskList>)> {
    let mut out: Vec<(String, Vec<JmapTaskList>)> = vec![(own.to_owned(), Vec::new())];
    for l in lists {
        let Ok((account, raw)) = route(s, TASKS, own, &l.id) else {
            continue;
        };
        let l = JmapTaskList {
            id: raw.to_owned(),
            ..l.clone()
        };
        match out.iter_mut().find(|(a, _)| *a == account) {
            Some((_, v)) => v.push(l),
            None => out.push((account, vec![l])),
        }
    }
    out
}
/// A task read from `account`, with ids as the rest of Picacho has them.
fn task_requalified(mut t: JmapTask, account: &str, own: &str) -> JmapTask {
    t.id = qualified(account, own, &t.id);
    t.list = qualified(account, own, &t.list);
    t
}
/// Makes a task list named `name`, returning its id: for an account with
/// none that new tasks could go to, where the account allows it
/// (`mayCreateTaskList`).
pub fn create_task_list(s: &Session, name: &str) -> Result<String> {
    let account = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    ensure!(
        s.may_create_task_list(),
        t!("sync-jscal-you-may-not-make-task-lists")
    );
    let v = s.call_one(
        "TaskList/set",
        json!({ "accountId": account, "create": { "l": { "name": name } } }),
    )?;
    if let Some(e) = v["notCreated"].get("l") {
        bail!(t!(
            "sync-jscal-the-server-didnt-make-the-task-list",
            error = e["description"]
                .as_str()
                .or(e["type"].as_str())
                .unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(v["created"]["l"]["id"]
        .as_str()
        .with_context(|| t!("sync-jscal-no-task-list-id"))?
        .to_owned())
}
/// Renames task list `id`.
pub fn rename_task_list(s: &Session, id: &str, name: &str) -> Result<()> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let (account, id) = route(s, TASKS, own, id)?;
    let v = s.call_one(
        "TaskList/set",
        json!({ "accountId": account, "update": { id: { "name": name } } }),
    )?;
    if let Some(e) = v["notUpdated"].get(id) {
        bail!(t!(
            "sync-jscal-the-server-didnt-rename-the-task-list",
            error = e["description"]
                .as_str()
                .or(e["type"].as_str())
                .unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}
/// Deletes task list `id` with its tasks (`onDestroyRemoveTasks`); one
/// already gone is fine.
pub fn delete_task_list(s: &Session, id: &str) -> Result<()> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let (account, id) = route(s, TASKS, own, id)?;
    let v = s.call_one(
        "TaskList/set",
        json!({ "accountId": account, "destroy": [id], "onDestroyRemoveTasks": true }),
    )?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!(
            "sync-jscal-the-server-didnt-delete-the-task-list",
            error = e["description"]
                .as_str()
                .or(e["type"].as_str())
                .unwrap_or(t!("sync-jscal-refused"))
        ));
    }
    Ok(())
}
/// A task read from a JMAP server.
pub struct JmapTask {
    pub id: String,
    /// The first of its lists that is shown.
    pub list: String,
    /// The task; for a repeating one, the occurrence to do now
    /// (`next_occurrence`), with `recurrence_id` its start and
    /// `recurrence` the series' rule.
    pub event: ical::Event,
    /// Its version, for `Stored::etag` (as an event's).
    pub version: String,
}
/// The lists a task is in (`taskListIds`, §4).
fn task_lists_of(v: &Value) -> Vec<String> {
    v["taskListIds"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, on)| on.as_bool() == Some(true))
        .map(|(id, _)| id.clone())
        .collect()
}
/// Whether a task's `progress` says it's no longer to do.
fn finished(progress: &str) -> bool {
    matches!(progress, "completed" | "failed" | "cancelled")
}
/// A task's LocalDateTime as a Unix time: in `zone`, or for a floating
/// task (no zone), the reader's own, as a floating iCalendar time is read.
fn task_time(local: &str, zone: Option<&str>) -> Option<i64> {
    if zone.is_some() {
        return local_to_utc(local, zone);
    }
    let local = local.split('.').next().unwrap_or(local);
    let naive = NaiveDateTime::parse_from_str(local, "%Y-%m-%dT%H:%M:%S").ok()?;
    chrono::Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|t| t.timestamp())
}
/// How a task's times are written: a date alone (all day), in its zone,
/// or floating in the reader's.
#[derive(Clone, Copy)]
enum TaskClock<'a> {
    Date,
    Zone(&'a str),
    Floating,
}
impl<'a> TaskClock<'a> {
    fn of(v: &'a Value) -> Self {
        if v["showWithoutTime"].as_bool() == Some(true) {
            TaskClock::Date
        } else {
            match v["timeZone"].as_str().filter(|z| !z.is_empty()) {
                Some(z) => TaskClock::Zone(z),
                None => TaskClock::Floating,
            }
        }
    }
    fn read(self, local: &str) -> Option<i64> {
        match self {
            // A date alone: midnight UTC of it, as all-day events are kept.
            TaskClock::Date => local_to_utc(local, None),
            TaskClock::Zone(z) => task_time(local, Some(z)),
            TaskClock::Floating => task_time(local, None),
        }
    }
    fn write(self, t: i64) -> String {
        match self {
            TaskClock::Date => utc_to_local(t, ""),
            TaskClock::Zone(z) => utc_to_local(t, z),
            TaskClock::Floating => DateTime::from_timestamp(t, 0)
                .unwrap_or_default()
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%dT%H:%M:%S")
                .to_string(),
        }
    }
}
/// A JSCalendar Task as a task: `start` is when it's due (0: no due
/// date), as for a VTODO.
pub fn from_jstask(v: &Value) -> Option<ical::Event> {
    let zone = v["timeZone"].as_str().filter(|z| !z.is_empty());
    let clock = TaskClock::of(v);
    let all_day = matches!(clock, TaskClock::Date);
    let due = v["due"].as_str().and_then(|d| clock.read(d));
    let progress = v["progress"].as_str().unwrap_or("needs-action");
    // Waiting on others: still to do, as Picacho marks it (`WAITING_ON`).
    let status = if progress == "needs-action" && v[WAITING_ON] == true {
        ical::WAITING.to_owned()
    } else {
        progress.to_ascii_uppercase()
    };
    Some(ical::Event {
        uid: v["uid"].as_str().unwrap_or_default().to_owned(),
        summary: v["title"].as_str().unwrap_or_default().to_owned(),
        description: v["description"].as_str().unwrap_or_default().to_owned(),
        start: due.unwrap_or(0),
        end: due.unwrap_or(0),
        all_day: all_day && due.is_some(),
        sequence: v["sequence"].as_u64().unwrap_or(0) as u32,
        task: true,
        completed: progress == "completed",
        cancelled: progress == "cancelled",
        status,
        tzid: if all_day {
            String::new()
        } else {
            zone.unwrap_or_default().to_owned()
        },
        utc: zone == Some("Etc/UTC") || zone == Some("UTC"),
        floating: matches!(clock, TaskClock::Floating) && due.is_some(),
        priority: v["priority"].as_u64().unwrap_or(0).min(9) as u8,
        categories: task_keywords(v),
        parent: task_parent(v).unwrap_or_default(),
        url: task_link(v).map(|(_, href)| href).unwrap_or_default(),
        ..Default::default()
    })
}
/// A Task's keywords (§4.2.10), as tags, in order.
fn task_keywords(v: &Value) -> Vec<String> {
    v["keywords"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, on)| on.as_bool() == Some(true))
        .map(|(k, _)| k.clone())
        .collect()
}
/// The UID of the task a Task is part of (`relatedTo` with the `parent`
/// relation, §1.4.10).
fn task_parent(v: &Value) -> Option<String> {
    v["relatedTo"]
        .as_object()?
        .iter()
        .find(|(_, r)| r["relation"]["parent"] == true)
        .map(|(uid, _)| uid.clone())
}
/// Where Picacho keeps a task's link in its `links` (§4.2.7).
const TASK_LINK: &str = "picacho";
/// A Task's link: (its key, its address); Picacho's own first, else the
/// first by key.
fn task_link(v: &Value) -> Option<(String, String)> {
    let links = v["links"].as_object()?;
    let href = |l: &Value| {
        l["href"]
            .as_str()
            .filter(|h| !h.is_empty())
            .map(str::to_owned)
    };
    if let Some(h) = links.get(TASK_LINK).and_then(href) {
        return Some((TASK_LINK.to_owned(), h));
    }
    let mut keys: Vec<&String> = links.keys().collect();
    keys.sort();
    keys.into_iter()
        .find_map(|k| href(&links[k]).map(|h| (k.clone(), h)))
}
/// The patch for a task's priority, tags, parent and link, where they
/// differ from the server's copy (`current`; a new task: where it has them).
fn task_extras(e: &ical::Event, current: Option<&Value>, p: &mut Map<String, Value>) {
    let none = Value::Null;
    let c = current.unwrap_or(&none);
    let was_priority = c["priority"].as_u64().unwrap_or(0) as u8;
    if e.priority != was_priority {
        p.insert("priority".into(), json!(e.priority.min(9)));
    }
    if e.categories != task_keywords(c) {
        p.insert(
            "keywords".into(),
            if e.categories.is_empty() && current.is_some() {
                Value::Null
            } else {
                Value::Object(
                    e.categories
                        .iter()
                        .map(|k| (k.clone(), json!(true)))
                        .collect(),
                )
            },
        );
    }
    if task_parent(c).unwrap_or_default() != e.parent {
        // Its other relations stay.
        let mut related: Map<String, Value> = c["relatedTo"]
            .as_object()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, r)| r["relation"]["parent"] != true)
            .collect();
        if !e.parent.is_empty() {
            related.insert(
                e.parent.clone(),
                json!({ "@type": "Relation", "relation": { "parent": true } }),
            );
        }
        if !related.is_empty() || current.is_some() {
            p.insert(
                "relatedTo".into(),
                if related.is_empty() {
                    Value::Null
                } else {
                    Value::Object(related)
                },
            );
        }
    }
    let was_link = task_link(c);
    if was_link
        .as_ref()
        .map(|(_, h)| h.as_str())
        .unwrap_or_default()
        != e.url
    {
        let link = json!({ "@type": "Link", "href": e.url });
        match (&was_link, c["links"].is_object()) {
            (Some((key, _)), _) if e.url.is_empty() => {
                p.insert(format!("links/{}", pointer_key(key)), Value::Null);
            }
            (_, true) => {
                let key = was_link
                    .map(|(k, _)| k)
                    .unwrap_or_else(|| TASK_LINK.to_owned());
                p.insert(format!("links/{}", pointer_key(&key)), link);
            }
            _ => {
                p.insert("links".into(), json!({ TASK_LINK: link }));
            }
        }
    }
}
/// A JSON pointer's escapes (RFC 6901 §3), for a patch path's key.
fn pointer_key(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}
/// Whether an alert is relative to the task's start (`relativeTo` start,
/// the default) or its due time (`end`, §5): one that needs a property the
/// task won't have makes the server refuse the change.
fn alert_needs(a: &Value, start: bool, due: bool) -> bool {
    let t = &a["trigger"];
    if t["@type"].as_str() != Some("OffsetTrigger") {
        return false;
    }
    match t["relativeTo"].as_str().unwrap_or("start") {
        "end" => !due,
        _ => !start,
    }
}
/// A JSCalendar signed duration (`-PT1H`, `PT5M`) in seconds.
fn signed_duration(text: &str) -> Option<i64> {
    match text.strip_prefix('-') {
        Some(rest) => duration(rest).map(|s| -s),
        None => duration(text.strip_prefix('+').unwrap_or(text)),
    }
}
/// A task's reminders, as `ical::Event::alarms` holds them: seconds before
/// it's due. Only display alerts (§5: email ones are the server's), those
/// of its lists where it uses the defaults (§5.1), and not those already
/// dismissed (`acknowledged` at or after the time it fires, §5.2) or
/// relative to a time the task doesn't have.
fn task_alarms(v: &Value, lists: &[JmapTaskList], due: Option<i64>) -> Vec<i64> {
    let Some(due) = due else { return Vec::new() };
    let own = v["alerts"].as_object();
    let mut out = Vec::new();
    for (id, a, at) in task_alert_times(v, lists, Some(due)) {
        // Dismissed: on the alert, or for a default, on the task's own
        // alert of the same id.
        let acknowledged = alert_acknowledged(&a)
            .or_else(|| own.and_then(|o| o.get(&id)).and_then(alert_acknowledged));
        if acknowledged.is_some_and(|ack| ack >= at) {
            continue;
        }
        let before = due - at;
        if !out.contains(&before) {
            out.push(before);
        }
    }
    out
}
/// A task's display alerts in effect (its own, or its lists' defaults
/// with the snoozes of them, §5.1), each with its key and when it goes
/// off, for a task due at `due`.
fn task_alert_times(
    v: &Value,
    lists: &[JmapTaskList],
    due: Option<i64>,
) -> Vec<(String, Value, i64)> {
    let Some(due) = due else { return Vec::new() };
    let start = v["start"].as_str().and_then(|s| TaskClock::of(v).read(s));
    let own = v["alerts"].as_object();
    let mut alerts: Vec<(String, Value)> = Vec::new();
    if v["useDefaultAlerts"].as_bool() == Some(true) {
        let key = if v["showWithoutTime"].as_bool() == Some(true) {
            "without"
        } else {
            "with"
        };
        let ids = task_lists_of(v);
        for l in lists.iter().filter(|l| ids.contains(&l.id)) {
            let defaults = if key == "with" {
                &l.alerts_with_time
            } else {
                &l.alerts_without_time
            };
            alerts.extend(
                defaults
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, a)| (k.clone(), a.clone())),
            );
        }
        // Snoozed defaults (§5.1): their own alerts that say so.
        alerts.extend(
            own.into_iter()
                .flatten()
                .filter(|(_, a)| {
                    a["relatedTo"]
                        .as_object()
                        .is_some_and(|r| r.values().any(|x| x["relation"]["snooze"] == true))
                })
                .map(|(k, a)| (k.clone(), a.clone())),
        );
    } else {
        alerts.extend(
            own.into_iter()
                .flatten()
                .map(|(k, a)| (k.clone(), a.clone())),
        );
    }
    let mut out = Vec::new();
    for (id, a) in alerts.into_iter().take(MAX_ALERTS) {
        if a["action"].as_str().is_some_and(|k| k != "display") {
            continue;
        }
        let t = &a["trigger"];
        let at = match t["@type"].as_str() {
            Some("AbsoluteTrigger") => t["when"]
                .as_str()
                .and_then(|w| DateTime::parse_from_rfc3339(w).ok())
                .map(|w| w.timestamp()),
            Some("OffsetTrigger") => {
                let base = if t["relativeTo"].as_str() == Some("end") {
                    Some(due)
                } else {
                    start
                };
                base.zip(t["offset"].as_str().and_then(signed_duration))
                    .map(|(b, o)| b + o)
            }
            _ => None,
        };
        if let Some(at) = at {
            out.push((id, a, at));
        }
    }
    out
}
/// A task as JSCalendar Task properties (those Picacho edits: title,
/// notes, due date and whether it's done), to create it or to patch the
/// server's copy (`current`), whose other properties stay as they are.
pub fn to_jstask(e: &ical::Event, current: Option<&Value>) -> Map<String, Value> {
    let mut p = Map::new();
    if current.is_none() {
        p.insert("@type".into(), json!("Task"));
        if !e.uid.is_empty() {
            p.insert("uid".into(), json!(e.uid));
        }
    }
    p.insert("title".into(), json!(e.summary));
    if current.is_some() || !e.description.is_empty() {
        p.insert("description".into(), json!(e.description));
    }
    p.insert("sequence".into(), json!(e.sequence));
    let current_zone = current
        .and_then(|c| c["timeZone"].as_str())
        .filter(|z| !z.is_empty());
    let shown_without_time = current.is_some_and(|c| c["showWithoutTime"].as_bool() == Some(true));
    if e.start == 0 {
        if let Some(c) = current.filter(|c| c["due"].is_string()) {
            p.insert("due".into(), Value::Null);
            // §4.6: a zone or "without time" needs a due or start time,
            // and §5: an alert needs the time it's relative to.
            let has_start = c["start"].is_string();
            if !has_start {
                if current_zone.is_some() {
                    p.insert("timeZone".into(), Value::Null);
                }
                if shown_without_time {
                    p.insert("showWithoutTime".into(), json!(false));
                }
            }
            for (id, a) in c["alerts"].as_object().into_iter().flatten() {
                if alert_needs(a, has_start, false) {
                    p.insert(format!("alerts/{}", pointer_key(id)), Value::Null);
                }
            }
        }
    } else if e.all_day {
        // A date: the same day wherever the reader is.
        p.insert("due".into(), json!(TaskClock::Date.write(e.start)));
        if !shown_without_time {
            p.insert("showWithoutTime".into(), json!(true));
        }
    } else {
        // In the zone the task already has, so its start keeps its
        // meaning; a floating task stays floating; a new one is in the
        // zone it was given, floating, or in UTC.
        let floating = match current {
            Some(_) => current_zone.is_none(),
            None => e.floating && e.tzid.is_empty(),
        };
        let clock = if floating {
            TaskClock::Floating
        } else {
            let zone = current_zone.unwrap_or(if e.tzid.is_empty() {
                "Etc/UTC"
            } else {
                e.tzid.as_str()
            });
            if current.is_none() {
                p.insert("timeZone".into(), json!(zone));
            }
            TaskClock::Zone(zone)
        };
        p.insert("due".into(), json!(clock.write(e.start)));
        if shown_without_time {
            p.insert("showWithoutTime".into(), json!(false));
        }
    }
    let was = current
        .and_then(|c| c["progress"].as_str())
        .unwrap_or("needs-action");
    if e.completed {
        // §7.2: percentComplete isn't implied by progress.
        if was != "completed" {
            p.insert("progress".into(), json!("completed"));
            p.insert("percentComplete".into(), json!(100));
        }
    } else {
        // Open: under way (`in-process`), or to do (waiting on others
        // too, which JSCalendar's progress doesn't say).
        let open = if e.status == "IN-PROCESS" {
            "in-process"
        } else {
            "needs-action"
        };
        if was != open && (current.is_some() || open != "needs-action") {
            p.insert("progress".into(), json!(open));
            if current.is_some() && finished(was) {
                p.insert("percentComplete".into(), Value::Null);
            }
        }
    }
    // §3.3: a vendor property for what JSCalendar has no word for.
    let waiting = !e.completed && e.status == ical::WAITING;
    let was_waiting = current.is_some_and(|c| c[WAITING_ON] == true);
    if waiting != was_waiting {
        p.insert(
            WAITING_ON.into(),
            if waiting { json!(true) } else { Value::Null },
        );
    }
    task_extras(e, current, &mut p);
    p
}
/// The vendor property (RFC 8984 §3.3) on a Task that waits on others
/// (`ical::WAITING`): its progress stays `needs-action`, which other apps
/// read as still to do.
const WAITING_ON: &str = "pinal.tech:waiting";
/// A repeating task's rule (`recurrenceRule`; RFC 8984's
/// `recurrenceRules`, its first, from servers that keep that), where it
/// has the start every repeating task must (§4.3).
fn task_rule(v: &Value) -> Option<&Value> {
    v["start"].as_str()?;
    v.get("recurrenceRule")
        .filter(|r| r.is_object())
        .or_else(|| v["recurrenceRules"].as_array().and_then(|r| r.first()))
}
/// The furthest ahead a repeating task's occurrences are looked for.
const OCCURRENCES_AHEAD: i64 = 2 * 366 * 86_400;
/// One occurrence of a repeating task (`at`: its start, by its recurrence
/// id, as written in the task's clock), as a task of its own: the series
/// with its start and due moved there and that occurrence's own changes
/// (`recurrenceOverrides`) applied.
fn occurrence_view(v: &Value, at: &str) -> Value {
    let clock = TaskClock::of(v);
    let mut whole = v.clone();
    let Some(w) = whole.as_object_mut() else {
        return whole;
    };
    for k in [
        "recurrenceRule",
        "recurrenceRules",
        "recurrenceOverrides",
        "excludedRecurrenceRules",
    ] {
        w.remove(k);
    }
    // The due time as far after the start as the series'.
    if let (Some(start), Some(due), Some(here)) = (
        v["start"].as_str().and_then(|s| clock.read(s)),
        v["due"].as_str().and_then(|d| clock.read(d)),
        clock.read(at),
    ) {
        w.insert("due".into(), json!(clock.write(here + (due - start))));
    }
    w.insert("start".into(), json!(at));
    w.insert("recurrenceId".into(), json!(at));
    if let Some(patch) = v["recurrenceOverrides"][at].as_object() {
        for (k, val) in patch {
            apply_patch(w, k, val);
        }
    }
    whole
}
/// The occurrence of a repeating task to do now: of those after the last
/// one finished (done, failed or cancelled) and not left out, the latest
/// already due, else the next. Occurrences missed before it aren't listed
/// one by one. Its start, as written, and its view; `None` when every
/// occurrence is finished.
fn next_occurrence(v: &Value, now: i64) -> Option<(String, Value)> {
    let rule = task_rule(v)?;
    let clock = TaskClock::of(v);
    let zone = match clock {
        TaskClock::Zone(z) => Some(z),
        _ => None,
    };
    let start = clock.read(v["start"].as_str()?)?;
    let series = ical::Event {
        start,
        end: start,
        all_day: matches!(clock, TaskClock::Date),
        tzid: zone.unwrap_or_default().to_owned(),
        floating: matches!(clock, TaskClock::Floating),
        recurrence: rrule(rule, zone)?,
        ..Default::default()
    };
    let overrides = v["recurrenceOverrides"].as_object();
    let patch_of = |key: &str| overrides.and_then(|o| o.get(key));
    let mut starts: Vec<i64> =
        ical::occurrences(&series, &[], start, now.max(start) + OCCURRENCES_AHEAD)
            .into_iter()
            .map(|o| o.start)
            .collect();
    // Occurrences added on their own (an override not of the rule's).
    starts.extend(
        overrides
            .into_iter()
            .flatten()
            .filter_map(|(k, _)| clock.read(k)),
    );
    starts.sort();
    starts.dedup();
    let left_out = |t: i64| patch_of(&clock.write(t)).is_some_and(|p| p["excluded"] == true);
    let done = |t: i64| {
        let p = patch_of(&clock.write(t)).and_then(|p| p["progress"].as_str());
        finished(p.or(v["progress"].as_str()).unwrap_or_default())
    };
    let last_done = starts
        .iter()
        .rev()
        .find(|t| !left_out(**t) && done(**t))
        .copied();
    let open: Vec<i64> = starts
        .into_iter()
        .filter(|t| last_done.is_none_or(|d| *t > d) && !left_out(*t) && !done(*t))
        .collect();
    let due_of = |t: i64| {
        let view = occurrence_view(v, &clock.write(t));
        view["due"]
            .as_str()
            .and_then(|d| clock.read(d))
            .unwrap_or(t)
    };
    let at = open
        .iter()
        .rev()
        .find(|t| due_of(**t) <= now)
        .or(open.first())
        .copied()?;
    let key = clock.write(at);
    let view = occurrence_view(v, &key);
    Some((key, view))
}
/// One task from its JSON, in the first of the lists shown it is in, as
/// it is to do at `now`.
fn jmap_task(v: &Value, lists: &[JmapTaskList], now: i64) -> Option<JmapTask> {
    let id = v["id"].as_str()?.to_owned();
    let ids = task_lists_of(v);
    let list = lists
        .iter()
        .find(|l| l.shown && ids.contains(&l.id))?
        .id
        .clone();
    let (view, occurrence) = match task_rule(v) {
        Some(rule) => {
            let (_, view) = next_occurrence(v, now)?;
            let zone = match TaskClock::of(v) {
                TaskClock::Zone(z) => Some(z),
                _ => None,
            };
            let at = view["start"]
                .as_str()
                .and_then(|s| TaskClock::of(v).read(s));
            (view, Some((rrule(rule, zone).unwrap_or_default(), at)))
        }
        None => (v.clone(), None),
    };
    let mut event = from_jstask(&view)?;
    if finished(view["progress"].as_str().unwrap_or_default()) {
        return None;
    }
    if let Some((rule, at)) = occurrence {
        event.recurrence = rule;
        event.recurrence_id = at;
    }
    // Tasks are told apart by UID here; one without is its id.
    if event.uid.is_empty() {
        event.uid = id.clone();
    }
    let due = (event.start != 0).then_some(event.start);
    event.alarms = task_alarms(&view, lists, due);
    Some(JmapTask {
        list,
        event,
        version: event_version(v),
        id,
    })
}
/// The tasks still to do in the lists shown, as at `now`: those needing
/// action or under way (§4.8.1 `progress`), and the Task state they were
/// read in, for `task_changes` later.
pub fn open_tasks(
    s: &Session,
    lists: &[JmapTaskList],
    now: i64,
) -> Result<(Vec<JmapTask>, String)> {
    let Some(own) = s.tasks_account() else {
        return Ok((Vec::new(), String::new()));
    };
    let mut out = Vec::new();
    let mut states = std::collections::BTreeMap::new();
    for (account, raw) in lists_by_account(s, own, lists) {
        let (tasks, state) = open_tasks_in(s, &account, &raw, now)?;
        out.extend(
            tasks
                .into_iter()
                .map(|t| task_requalified(t, &account, own)),
        );
        states.insert(account, state);
    }
    Ok((out, states_text(&states, own)))
}
/// `open_tasks` in one account (list ids as it gave them).
fn open_tasks_in(
    s: &Session,
    account: &str,
    lists: &[JmapTaskList],
    now: i64,
) -> Result<(Vec<JmapTask>, String)> {
    let ids = match query_all(
        s,
        "Task/query",
        account,
        json!({ "progress": ["needs-action", "in-process"] }),
    ) {
        // A server that can't filter by progress: every task, sorted here.
        Err(e) if refused(&e, "unsupportedFilter") || refused(&e, "invalidArguments") => {
            query_all(s, "Task/query", account, Value::Null)?
        }
        other => other?,
    };
    let (found, mut state) = get_all(s, "Task/get", account, &ids)?;
    if state.is_empty() {
        // No tasks: the state now, so changes can be asked for later.
        let v = s.call_one("Task/get", json!({ "accountId": account, "ids": [] }))?;
        state = v["state"].as_str().unwrap_or_default().to_owned();
    }
    Ok((
        found
            .iter()
            .filter_map(|v| jmap_task(v, lists, now))
            .collect(),
        state,
    ))
}
/// Tasks still to do that changed, ids gone, and the new Task state.
pub type TaskChanges = (Vec<JmapTask>, Vec<String>, String);
/// The most finished tasks asked for at once, newest first.
const MOST_DONE: usize = 300;
/// The tasks done (`progress` completed) in the lists shown since `since`,
/// by when they were last changed (`updated`, the time they were done
/// where nothing changed since), newest first. Repeating ones aren't: one
/// occurrence done isn't the task done.
pub fn completed_tasks(s: &Session, lists: &[JmapTaskList], since: i64) -> Result<Vec<JmapTask>> {
    let Some(own) = s.tasks_account() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (account, raw) in lists_by_account(s, own, lists) {
        if account != own && raw.is_empty() {
            continue;
        }
        let done = completed_tasks_in(s, &account, &raw, since)?;
        out.extend(done.into_iter().map(|t| task_requalified(t, &account, own)));
    }
    out.sort_by_key(|t| std::cmp::Reverse(t.event.completed_at));
    out.truncate(MOST_DONE);
    Ok(out)
}
/// `completed_tasks` in one account (list ids as it gave them).
fn completed_tasks_in(
    s: &Session,
    account: &str,
    lists: &[JmapTaskList],
    since: i64,
) -> Result<Vec<JmapTask>> {
    let query = |sorted: bool| {
        let mut args = json!({ "accountId": account, "filter": { "progress": ["completed"] }, "limit": MOST_DONE });
        if sorted {
            args["sort"] = json!([{ "property": "updated", "isAscending": false }]);
        }
        s.call_one("Task/query", args)
    };
    let v = match query(true) {
        Err(e) if refused(&e, "unsupportedSort") || refused(&e, "invalidArguments") => {
            query(false)?
        }
        other => other?,
    };
    let ids: Vec<String> = v["ids"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| i.as_str().map(str::to_owned))
        .collect();
    let (found, _) = get_all(s, "Task/get", account, &ids)?;
    let mut out = Vec::new();
    for v in &found {
        let Some(id) = v["id"].as_str() else { continue };
        let task_ids = task_lists_of(v);
        let Some(list) = lists.iter().find(|l| l.shown && task_ids.contains(&l.id)) else {
            continue;
        };
        if task_rule(v).is_some() {
            continue;
        }
        let Some(mut event) = from_jstask(v) else {
            continue;
        };
        event.completed_at = v["updated"]
            .as_str()
            .and_then(|u| DateTime::parse_from_rfc3339(u).ok())
            .map_or(0, |u| u.timestamp());
        if !event.completed || event.completed_at < since {
            continue;
        }
        if event.uid.is_empty() {
            event.uid = id.to_owned();
        }
        out.push(JmapTask {
            list: list.id.clone(),
            event,
            version: event_version(v),
            id: id.to_owned(),
        });
    }
    out.sort_by_key(|t| std::cmp::Reverse(t.event.completed_at));
    Ok(out)
}
/// Tasks changed or gone since `since` (Task/changes, §4.5), with `again`
/// (ids) read anew too, as a repeating task's occurrence to do moves on
/// with time: those still to do in the lists shown, the ids of the others,
/// and the new state. `None` when the server can't say; then read all.
pub fn task_changes(
    s: &Session,
    lists: &[JmapTaskList],
    since: &str,
    again: &[String],
    now: i64,
) -> Result<Option<TaskChanges>> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let Some(known) = states_of(since, own) else {
        return Ok(None);
    };
    let groups = lists_by_account(s, own, lists);
    let accounts: Vec<String> = groups.iter().map(|(a, _)| a.clone()).collect();
    if !same_accounts(&known, &accounts) {
        return Ok(None);
    }
    let again = by_account(s, TASKS, own, again);
    let (mut open, mut gone) = (Vec::new(), Vec::new());
    let mut states = std::collections::BTreeMap::new();
    for (account, raw) in groups {
        let anew: Vec<String> = again
            .iter()
            .find(|(a, _)| *a == account)
            .map(|(_, ids)| ids.clone())
            .unwrap_or_default();
        let Some((o, g, state)) = task_changes_in(s, &account, &raw, &known[&account], &anew, now)?
        else {
            return Ok(None);
        };
        open.extend(o.into_iter().map(|t| task_requalified(t, &account, own)));
        gone.extend(g.iter().map(|id| qualified(&account, own, id)));
        states.insert(account, state);
    }
    Ok(Some((open, gone, states_text(&states, own))))
}
/// `task_changes` in one account (ids as it gave them).
fn task_changes_in(
    s: &Session,
    account: &str,
    lists: &[JmapTaskList],
    since: &str,
    again: &[String],
    now: i64,
) -> Result<Option<TaskChanges>> {
    let Some(changed) = changes(s, "Task/changes", account, since)? else {
        return Ok(None);
    };
    let mut ids = changed.changed;
    ids.extend(
        again
            .iter()
            .filter(|i| !changed.destroyed.contains(i))
            .cloned(),
    );
    ids.sort();
    ids.dedup();
    let (found, _) = get_all(s, "Task/get", account, &ids)?;
    let mut open = Vec::new();
    let mut gone = changed.destroyed;
    for v in &found {
        match jmap_task(v, lists, now) {
            Some(t) => open.push(t),
            // Done, or out of every list shown: gone from here.
            None => gone.extend(v["id"].as_str().map(str::to_owned)),
        }
    }
    // Asked for but no longer there.
    gone.extend(
        ids.into_iter()
            .filter(|i| !found.iter().any(|v| v["id"] == i.as_str())),
    );
    Ok(Some((open, gone, changed.state)))
}
/// A task's version on the server now (as an event's), by id.
pub fn task_version_of(s: &Session, id: &str) -> Result<String> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let (account, id) = route(s, TASKS, own, id)?;
    let (list, _) = get_all(s, "Task/get", &account, &[id.to_owned()])?;
    Ok(list.first().map(event_version).unwrap_or_default())
}
/// The patch changing one occurrence of a repeating task (`current`, the
/// series) as `task` says: title and notes for the whole series, and its
/// due date and whether it's done for that occurrence alone, in its
/// recurrence override (§4.6.1: the whole override, so properties are
/// added to it, not patched into one that may not be there).
fn occurrence_patch(task: &ical::Event, current: &Value, at: i64) -> Map<String, Value> {
    let clock = TaskClock::of(current);
    let key = clock.write(at);
    let view = occurrence_view(current, &key);
    let mut series = Map::new();
    let changes = to_jstask(task, Some(&view));
    let mut own: Map<String, Value> = current["recurrenceOverrides"][&key]
        .as_object()
        .cloned()
        .unwrap_or_default();
    for (k, val) in changes {
        match k.as_str() {
            // The series': the same in every occurrence, so taken out of
            // this one's override.
            _ if matches!(
                k.as_str(),
                "title" | "description" | "priority" | "keywords" | "relatedTo" | "links"
            ) || k.starts_with("links/") =>
            {
                if current[&k] != val {
                    series.insert(k.clone(), val);
                }
                own.remove(&k);
            }
            "sequence" => {
                series.insert(k, val);
            }
            // What the occurrence has from the series already isn't
            // copied into its override.
            _ if !own.contains_key(&k) && view.get(&k) == Some(&val) => {}
            _ => {
                own.insert(k, val);
            }
        }
    }
    if current["recurrenceOverrides"].is_object() {
        series.insert(
            format!("recurrenceOverrides/{}", pointer_key(&key)),
            Value::Object(own),
        );
    } else {
        series.insert("recurrenceOverrides".into(), json!({ key: own }));
    }
    series
}
/// Creates or changes a task in `list`; returns its id. With `in_state`
/// (its version when read), only if the task is still as it was read: a
/// change made elsewhere meanwhile is a `Conflict`, not overwritten. A
/// repeating task's occurrence (`recurrence_id`) changes as
/// `occurrence_patch` says.
pub fn save_task(
    s: &Session,
    id: Option<&str>,
    list: &str,
    task: &ical::Event,
    in_state: Option<&str>,
) -> Result<String> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let (account, list) = route(s, TASKS, own, list)?;
    let current = id.map(|i| route(s, TASKS, own, i)).transpose()?;
    let saved = match current {
        // To a list in another account: made there, then removed where it
        // was (an account can't move what's in another).
        Some((from, old)) if from != account => {
            // The whole of it, so what Picacho doesn't model comes along.
            let (was, _) = get_all(s, "Task/get", &from, &[old.to_owned()])?;
            let was = was
                .into_iter()
                .next()
                .with_context(|| t!("sync-jscal-the-server-no-longer-has-it"))?;
            if let Some(version) = in_state.filter(|v| !v.is_empty()) {
                ensure!(
                    event_version(&was) == version,
                    Conflict(
                        "This task was changed elsewhere since it was read. Read your tasks again and make the change again."
                    )
                );
            }
            let new = save_task_in(s, &account, None, Some(&was), list, task, None)?;
            delete_task_in(s, &from, old)?;
            new
        }
        current => save_task_in(
            s,
            &account,
            current.map(|(_, i)| i),
            None,
            list,
            task,
            in_state,
        )?,
    };
    Ok(qualified(&account, own, &saved))
}
/// `save_task` in one account (ids as it gave them); a new task `carried`
/// from another account starts as it was there.
fn save_task_in(
    s: &Session,
    account: &str,
    id: Option<&str>,
    carried: Option<&Value>,
    list: &str,
    task: &ical::Event,
    in_state: Option<&str>,
) -> Result<String> {
    let (current, read_state) = match id {
        Some(id) => get_all(s, "Task/get", account, &[id.to_owned()])
            .map(|(list, state)| (list.into_iter().next(), state))
            .unwrap_or_default(),
        None => (carried.cloned(), String::new()),
    };
    let mut props = match (&current, task.recurrence_id) {
        (Some(c), Some(at)) if task_rule(c).is_some() => occurrence_patch(task, c, at),
        _ => to_jstask(task, current.as_ref()),
    };
    // Already in the list: its other lists stay. Else moved to it alone;
    // one carried from another account always (its lists' ids there
    // aren't this account's, even where they read the same).
    if carried.is_some()
        || !current
            .as_ref()
            .is_some_and(|c| task_lists_of(c).iter().any(|l| l == list))
    {
        props.insert("taskListIds".into(), json!({ list: true }));
    }
    if let (None, Some(was)) = (id, carried) {
        props = carried_over(was, props);
    }
    let args = match id {
        Some(id) => json!({ "accountId": account, "update": { id: props } }),
        None => json!({ "accountId": account, "create": { "t": props } }),
    };
    const CHANGED: &str = "This task was changed elsewhere since it was read. Read your tasks again and make the change again.";
    let v = match (in_state.filter(|s| !s.is_empty()), id, &current) {
        (Some(version), Some(id), Some(current)) => {
            ensure!(event_version(current) == version, Conflict(CHANGED));
            set_if_unchanged(
                s,
                "Task",
                account,
                id,
                version,
                &read_state,
                args,
                event_version,
                CHANGED,
            )?
        }
        _ => s.call_one("Task/set", args)?,
    };
    let error = |e: &Value| {
        e["description"]
            .as_str()
            .or(e["type"].as_str())
            .unwrap_or(t!("sync-jscal-refused"))
            .to_owned()
    };
    if let Some(id) = id {
        if let Some(e) = v["notUpdated"].get(id) {
            bail!(t!(
                "sync-jscal-the-server-didnt-change-the-task",
                error = error(e)
            ));
        }
        return Ok(id.to_owned());
    }
    if let Some(e) = v["notCreated"].get("t") {
        bail!(t!(
            "sync-jscal-the-server-didnt-add-the-task",
            error = error(e)
        ));
    }
    Ok(v["created"]["t"]["id"]
        .as_str()
        .with_context(|| t!("sync-jscal-the-server-didnt-say-which-task"))?
        .to_owned())
}
/// Removes a task (a repeating one: the whole series).
pub fn delete_task(s: &Session, id: &str) -> Result<()> {
    let own = s
        .tasks_account()
        .with_context(|| t!("sync-jscal-this-jmap-server-has-no-tasks"))?;
    let (account, id) = route(s, TASKS, own, id)?;
    delete_task_in(s, &account, id)
}
/// Removes task `id` (as `account` gave it) from `account`.
fn delete_task_in(s: &Session, account: &str, id: &str) -> Result<()> {
    let v = s.call_one("Task/set", json!({ "accountId": account, "destroy": [id] }))?;
    if let Some(e) = v["notDestroyed"].get(id)
        && e["type"] != "notFound"
    {
        bail!(t!("sync-jscal-the-server-didnt-remove-the-task"));
    }
    Ok(())
}

/// Whether a session can be used for calendars or contacts at all.
pub fn ensure_calendars(s: &Session) -> Result<()> {
    ensure!(
        s.calendars_account().is_some(),
        t!("sync-jscal-this-jmap-server-doesnt-offer-calendars")
    );
    Ok(())
}
pub fn ensure_contacts(s: &Session) -> Result<()> {
    ensure!(
        s.contacts_account().is_some(),
        t!("sync-jscal-this-jmap-server-doesnt-offer-contacts")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_is_given_as_rights_and_read_back() -> Result<()> {
        for kind in ["Calendar", "AddressBook"] {
            for access in [Access::FreeBusy, Access::Read, Access::ReadWrite] {
                if kind == "AddressBook" && access == Access::FreeBusy {
                    assert!(share_rights(kind, access, None).is_err());
                    continue;
                }
                let rights = share_rights(kind, access, None)?;
                assert_eq!(access_of(kind, &rights), Some(access), "{kind} {access:?}");
            }
        }
        assert!(share_rights("Mailbox", Access::Read, None).is_err());
        // Read and write keeps rights not shown; less takes them away.
        let kept = json!({ "mayShare": true, "mayReadItems": true, "odd": "x" });
        let more = share_rights("Calendar", Access::ReadWrite, Some(&kept))?;
        assert_eq!(more["mayShare"], true);
        assert_eq!(more["mayRSVP"], true);
        assert!(
            more.get("odd").is_none(),
            "only rights, which are true or false"
        );
        let less = share_rights("Calendar", Access::FreeBusy, Some(&kept))?;
        assert_eq!(less["mayShare"], false);
        assert_eq!(less["mayReadItems"], false);
        assert_eq!(less["mayReadFreeBusy"], true);
        // Rights that give nothing shown: no access.
        assert_eq!(access_of("Calendar", &json!({ "mayRSVP": true })), None);
        assert_eq!(access_of("AddressBook", &json!({ "mayRead": "yes" })), None);
        Ok(())
    }

    #[test]
    fn ids_refusals_and_directory_entries_are_checked() {
        assert_eq!(pointer_part("a/b~c"), "a~1b~0c");
        assert!(checked_id("P1").is_ok());
        assert!(checked_id("").is_err());
        assert!(checked_id("a\u{0}b").is_err());
        assert!(checked_id(&"x".repeat(256)).is_err());
        assert_eq!(
            refusal(&json!({ "type": "forbidden", "description": "" })),
            "forbidden"
        );
        let long = refusal(&json!({ "description": "no\n".repeat(500) }));
        assert!(long.chars().count() <= LONGEST_REFUSAL + 1 && !long.contains('\n'));
        assert_eq!(address_of(&json!(" bo@example.se ")), "bo@example.se");
        for bad in [
            json!("bo"),
            json!("@x"),
            json!("a b@c"),
            json!(7),
            Value::Null,
        ] {
            assert_eq!(address_of(&bad), "", "{bad}");
        }
        let p =
            principal_of(&json!({ "id": "P9", "type": "location", "name": "Room\u{7}" })).unwrap();
        assert_eq!(p.name, "Room");
        assert!(!p.shareable());
        assert!(principal_of(&json!({ "id": "" })).is_none());
    }

    /// A day that isn't ASCII is left out, not cut inside a character.
    #[test]
    fn non_ascii_days_do_not_panic() {
        let _ = write_rrule("FREQ=WEEKLY;BYDAY=€,MO", "");
        let _ = write_rrule("FREQ=WEEKLY;BYDAY=1€", "");
    }

    #[test]
    fn photos_in_data_uris_are_read_for_uploading() {
        let (kind, bytes) = data_uri("data:image/png;base64,aGk=").unwrap();
        assert_eq!((kind.as_str(), bytes.as_slice()), ("image/png", &b"hi"[..]));
        // A type that isn't an image's, or a strange one, goes as bytes.
        let (kind, _) = data_uri("data:text/html;base64,aGk=").unwrap();
        assert_eq!(kind, "application/octet-stream");
        let (kind, _) = data_uri("data:image/x\r\nX: y;base64,aGk=").unwrap();
        assert_eq!(kind, "application/octet-stream");
        assert!(data_uri("https://example.com/p.png").is_none());
        assert!(data_uri("data:image/png,plain").is_none());
    }

    /// RFC 7529's calendar systems and SKIP, and the week's first day,
    /// go both ways: the series repeats as the server means it.
    #[test]
    fn rscale_skip_and_week_start_are_read_and_written() {
        let rule = json!({
            "@type": "RecurrenceRule", "frequency": "yearly", "rscale": "hebrew",
            "skip": "forward", "firstDayOfWeek": "su", "byMonth": ["5l"], "byMonthDay": [8],
        });
        let text = rrule(&rule, None).unwrap();
        assert_eq!(
            text,
            "RSCALE=HEBREW;FREQ=YEARLY;SKIP=FORWARD;WKST=SU;BYMONTHDAY=8;BYMONTH=5L"
        );
        let back = write_rrule(&text, "").unwrap();
        assert_eq!(back["rscale"], "hebrew");
        assert_eq!(back["skip"], "forward");
        assert_eq!(back["firstDayOfWeek"], "su");
        assert_eq!(back["byMonth"], json!(["5L"]));
        // Defaults say nothing; SKIP alone means Gregorian's.
        let plain = json!({ "frequency": "weekly", "rscale": "gregorian", "skip": "omit", "firstDayOfWeek": "mo" });
        assert_eq!(rrule(&plain, None).unwrap(), "FREQ=WEEKLY");
        let skipping = json!({ "frequency": "yearly", "skip": "backward" });
        assert_eq!(
            rrule(&skipping, None).unwrap(),
            "RSCALE=GREGORIAN;FREQ=YEARLY;SKIP=BACKWARD"
        );
        // What would break the RRULE apart is left out.
        let odd = json!({ "frequency": "daily", "rscale": "x;FREQ=SECONDLY", "firstDayOfWeek": "xx", "byMonth": ["1;x"] });
        assert_eq!(rrule(&odd, None).unwrap(), "FREQ=DAILY");
        // An event repeating so is expanded in its calendar.
        let v = json!({
            "@type": "Event", "uid": "u", "title": "Purim", "start": "2013-02-24T00:00:00",
            "showWithoutTime": true, "duration": "P1D",
            "recurrenceRules": [{ "@type": "RecurrenceRule", "frequency": "yearly", "rscale": "hebrew", "skip": "forward" }],
        });
        let e = from_jscalendar(&v).unwrap();
        assert!(
            e.recurrence.starts_with("RSCALE=HEBREW;"),
            "{}",
            e.recurrence
        );
        let written = to_jscalendar(&e, &[]);
        assert_eq!(written["recurrenceRules"][0]["rscale"], "hebrew");
        assert_eq!(written["recurrenceRules"][0]["skip"], "forward");
    }

    #[test]
    fn durations_both_ways() {
        assert_eq!(duration("PT1H30M"), Some(5400));
        assert_eq!(duration("P1DT2H"), Some(93_600));
        assert_eq!(duration("P2W"), Some(1_209_600));
        assert_eq!(write_duration(5400), "PT1H30M");
        assert_eq!(write_duration(86_400), "P1D");
        assert_eq!(write_duration(0), "PT0S");
    }

    #[test]
    fn jscalendar_events_read_and_write() {
        let v = json!({
            "@type": "Event",
            "id": "e1",
            "uid": "abc@x",
            "title": "Planning",
            "start": "2026-11-24T10:00:00",
            "timeZone": "Europe/Berlin",
            "duration": "PT1H",
            "locations": { "a": { "@type": "Location", "name": "Room 4" } },
            "recurrenceRules": [{ "@type": "RecurrenceRule", "frequency": "weekly", "byDay": [{ "day": "tu" }], "count": 5 }],
            "recurrenceOverrides": { "2026-12-01T10:00:00": { "excluded": true } },
            "participants": {
                "a": { "@type": "Participant", "name": "Ana", "sendTo": { "imip": "mailto:ana@example.org" }, "roles": { "owner": true, "attendee": true }, "participationStatus": "accepted" },
                "b": { "@type": "Participant", "sendTo": { "imip": "mailto:bo@example.se" }, "roles": { "attendee": true }, "participationStatus": "needs-action" }
            }
        });
        let mut e = from_jscalendar(&v).unwrap();
        let (changed, excluded) = overrides(&v, &e);
        e.exdates = excluded;
        assert!(changed.is_empty());
        assert_eq!(e.summary, "Planning");
        assert_eq!(e.location, "Room 4");
        assert_eq!(e.tzid, "Europe/Berlin");
        // 10:00 in Berlin in November is 09:00 UTC.
        assert_eq!(e.start % 86_400, 9 * 3600);
        assert_eq!(e.end - e.start, 3600);
        assert_eq!(e.recurrence, "FREQ=WEEKLY;COUNT=5;BYDAY=TU");
        assert_eq!(e.organizer.as_ref().unwrap().email, "ana@example.org");
        assert_eq!(e.attendees.len(), 2);
        assert_eq!(e.attendees[1].status, Some(ical::PartStat::NeedsAction));
        assert_eq!(e.exdates.len(), 1);
        // Written back, it reads the same.
        let back = from_jscalendar(&Value::Object(to_jscalendar(&e, &[]))).unwrap();
        assert_eq!(
            (back.start, back.end, &back.tzid),
            (e.start, e.end, &e.tzid)
        );
        assert_eq!(back.recurrence, e.recurrence);
        assert_eq!(back.location, e.location);
        assert_eq!(back.attendees.len(), 2);
        let written = Value::Object(to_jscalendar(&e, &[]));
        assert_eq!(written["participants"]["p1"]["scheduleAgent"], "client");
        assert_eq!(written["recurrenceOverrides"].as_object().unwrap().len(), 1);
    }

    /// JSCalendar Tasks read as tasks (JMAP for Task Lists), and only what
    /// Picacho edits is written back.
    #[test]
    fn jscalendar_tasks_read_and_write() {
        let list = |id: &str, shown: bool| JmapTaskList {
            id: id.into(),
            shown,
            ..Default::default()
        };
        let lists = [list("hidden", false), list("l1", true), list("l2", true)];
        let v = json!({
            "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "hidden": true, "l1": true }, "title": "Taxes",
            "description": "Forms", "due": "2026-11-30T17:00:00", "start": "2026-11-01T09:00:00",
            "timeZone": "Europe/Berlin", "progress": "in-process", "priority": 1, "sequence": 2,
        });
        let t = jmap_task(&v, &lists, 0).unwrap();
        assert_eq!(
            (t.id.as_str(), t.list.as_str()),
            ("T1", "l1"),
            "the list shown"
        );
        assert!(
            jmap_task(&v, &[list("l1", false)], 0).is_none(),
            "in no list shown"
        );
        let e = &t.event;
        assert!(e.task && !e.completed && !e.floating);
        assert_eq!(
            (e.summary.as_str(), e.description.as_str(), e.sequence),
            ("Taxes", "Forms", 2)
        );
        // 17:00 in Berlin in November is 16:00 UTC: the due time, not the start.
        assert_eq!(e.start % 86_400, 16 * 3600);
        assert_eq!(e.start, e.end);
        assert_eq!(
            (e.tzid.as_str(), e.status.as_str()),
            ("Europe/Berlin", "IN-PROCESS")
        );
        // An edit: due in the task's own zone; its zone, start, priority
        // and lists left alone, and still under way.
        let mut edited = e.clone();
        edited.start += 3600;
        let patch = to_jstask(&edited, Some(&v));
        assert_eq!(patch["due"], "2026-11-30T18:00:00");
        for kept in [
            "timeZone",
            "start",
            "priority",
            "progress",
            "uid",
            "@type",
            "showWithoutTime",
            "taskListIds",
        ] {
            assert!(!patch.contains_key(kept), "{kept} isn't sent");
        }
        // No due date: the start keeps the zone valid (§4.6).
        edited.start = 0;
        let patch = to_jstask(&edited, Some(&v));
        assert_eq!(patch["due"], Value::Null);
        assert!(!patch.contains_key("timeZone"));
        // Done (§7.2: with percentComplete), then open again.
        edited.completed = true;
        let done = to_jstask(&edited, Some(&v));
        assert_eq!(
            (&done["progress"], &done["percentComplete"]),
            (&json!("completed"), &json!(100))
        );
        let finished = json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "progress": "completed", "percentComplete": 100 });
        edited.completed = false;
        edited.status = "NEEDS-ACTION".into();
        let reopened = to_jstask(&edited, Some(&finished));
        assert_eq!(
            (&reopened["progress"], &reopened["percentComplete"]),
            (&json!("needs-action"), &Value::Null)
        );
        // Opened again under way (moved on the Board from Completed).
        edited.status = "IN-PROCESS".into();
        let reopened = to_jstask(&edited, Some(&finished));
        assert_eq!(
            (&reopened["progress"], &reopened["percentComplete"]),
            (&json!("in-process"), &Value::Null)
        );
        assert!(!reopened.contains_key(WAITING_ON));
        // Waiting on others: still to do, with Picacho's vendor property
        // (RFC 8984 §3.3), read back so; taken off when it's started.
        edited.status = ical::WAITING.into();
        let open = json!({ "@type": "Task", "id": "T1", "uid": "taxes@x", "taskListIds": { "l1": true }, "progress": "in-process" });
        let waiting = to_jstask(&edited, Some(&open));
        assert_eq!(
            (&waiting["progress"], &waiting[WAITING_ON]),
            (&json!("needs-action"), &json!(true))
        );
        let mut read = open.clone();
        read["progress"] = json!("needs-action");
        read[WAITING_ON] = json!(true);
        let back = from_jstask(&read).unwrap();
        assert_eq!(back.status, ical::WAITING);
        assert!(!to_jstask(&back, Some(&read)).contains_key(WAITING_ON));
        let started = to_jstask(
            &ical::Event {
                status: "IN-PROCESS".into(),
                ..back.clone()
            },
            Some(&read),
        );
        assert_eq!(
            (&started["progress"], &started[WAITING_ON]),
            (&json!("in-process"), &Value::Null)
        );
        // Another app finished it: done, whatever the mark says.
        read["progress"] = json!("completed");
        assert!(from_jstask(&read).unwrap().completed);
        // A new waiting task says so as it's made; a new plain one says
        // nothing of its progress.
        let made = to_jstask(&back, None);
        assert_eq!(made[WAITING_ON], json!(true));
        assert!(!made.contains_key("progress"));
        let plain = to_jstask(
            &ical::Event {
                status: String::new(),
                ..back
            },
            None,
        );
        assert!(!plain.contains_key("progress") && !plain.contains_key(WAITING_ON));
        // A due date removed with neither start nor any other time: the
        // zone and the alerts needing a time go too (§4.6, §5).
        let due_only = json!({ "@type": "Task", "id": "T4", "uid": "d@x", "taskListIds": { "l1": true }, "due": "2026-11-30T17:00:00",
            "timeZone": "Europe/Berlin", "alerts": {
                "before/due": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT1H", "relativeTo": "end" } },
                "at": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2026-11-30T08:00:00Z" } },
            } });
        let mut none = from_jstask(&due_only).unwrap();
        none.start = 0;
        let patch = to_jstask(&none, Some(&due_only));
        assert_eq!(
            (&patch["due"], &patch["timeZone"]),
            (&Value::Null, &Value::Null)
        );
        assert_eq!(patch.get("alerts/before~1due"), Some(&Value::Null));
        assert!(
            !patch.keys().any(|k| k == "alerts/at"),
            "an absolute alert stays"
        );
        // No due date; a date alone.
        let v = json!({ "@type": "Task", "id": "T2", "taskListIds": { "l2": true }, "title": "Someday" });
        let t = jmap_task(&v, &lists, 0).unwrap();
        assert_eq!(
            (t.event.start, t.event.uid.as_str(), t.list.as_str()),
            (0, "T2", "l2")
        );
        assert!(
            !to_jstask(&t.event, Some(&v)).contains_key("due"),
            "nothing to remove"
        );
        let v = json!({ "@type": "Task", "id": "T3", "uid": "d@x", "taskListIds": { "l1": true }, "due": "2026-12-24T00:00:00", "showWithoutTime": true });
        let t = jmap_task(&v, &lists, 0).unwrap();
        assert!(t.event.all_day);
        assert_eq!(t.event.start % 86_400, 0);
        assert_eq!(to_jstask(&t.event, Some(&v))["due"], "2026-12-24T00:00:00");
        // Floating: the reader's own wall time, written back without a zone.
        let v = json!({ "@type": "Task", "id": "T5", "uid": "f@x", "taskListIds": { "l1": true }, "due": "2026-12-01T09:00:00" });
        let t = jmap_task(&v, &lists, 0).unwrap();
        assert!(t.event.floating);
        let local = DateTime::from_timestamp(t.event.start, 0)
            .unwrap()
            .with_timezone(&chrono::Local);
        assert_eq!(
            local.format("%Y-%m-%dT%H:%M:%S").to_string(),
            "2026-12-01T09:00:00"
        );
        let patch = to_jstask(&t.event, Some(&v));
        assert_eq!(patch["due"], "2026-12-01T09:00:00");
        assert!(!patch.contains_key("timeZone"));
        // New: due in UTC; nothing the server sets itself.
        let new = ical::Event {
            uid: "n@x".into(),
            summary: "New".into(),
            start: 4_100_000_000,
            end: 4_100_000_000,
            task: true,
            utc: true,
            ..Default::default()
        };
        let made = to_jstask(&new, None);
        assert_eq!(
            (&made["@type"], &made["timeZone"]),
            (&json!("Task"), &json!("Etc/UTC"))
        );
        for absent in ["progress", "description", "showWithoutTime"] {
            assert!(!made.contains_key(absent), "{absent}");
        }
        assert_eq!(from_jstask(&Value::Object(made)).unwrap().start, new.start);
    }

    /// A repeating task (§4.3) is the occurrence to do: after the last one
    /// done, the latest already due, else the next; done, only that one is.
    #[test]
    fn repeating_tasks_are_done_one_occurrence_at_a_time() {
        let at = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().timestamp();
        let lists = [JmapTaskList {
            id: "l1".into(),
            shown: true,
            ..Default::default()
        }];
        let mut v = json!({
            "@type": "Task", "id": "T1", "uid": "bins@x", "taskListIds": { "l1": true }, "title": "Bins",
            "start": "2026-11-02T09:00:00", "due": "2026-11-02T17:00:00", "timeZone": "Etc/UTC",
            "recurrenceRule": { "@type": "RecurrenceRule", "frequency": "weekly" },
        });
        // None done: the latest due by now (16th), not the first missed.
        let t = jmap_task(&v, &lists, at("2026-11-20T12:00:00Z")).unwrap();
        assert_eq!(t.event.recurrence_id, Some(at("2026-11-16T09:00:00Z")));
        assert_eq!(
            t.event.start,
            at("2026-11-16T17:00:00Z"),
            "due as long after its start as the series'"
        );
        assert_eq!(t.event.recurrence, "FREQ=WEEKLY");
        // Done: only that occurrence, in an override of its own.
        let mut done = t.event.clone();
        done.completed = true;
        let patch = occurrence_patch(&done, &v, t.event.recurrence_id.unwrap());
        assert_eq!(
            patch["recurrenceOverrides"],
            json!({ "2026-11-16T09:00:00": { "progress": "completed", "percentComplete": 100 } })
        );
        assert!(
            !patch.contains_key("title") && !patch.contains_key("progress"),
            "{patch:?}"
        );
        v["recurrenceOverrides"] = patch["recurrenceOverrides"].clone();
        // Then the next, though not yet due; one left out is skipped.
        v["recurrenceOverrides"]["2026-11-23T09:00:00"] = json!({ "excluded": true });
        let t = jmap_task(&v, &lists, at("2026-11-20T12:00:00Z")).unwrap();
        assert_eq!(t.event.recurrence_id, Some(at("2026-11-30T09:00:00Z")));
        // Another occurrence changed: patched into the overrides there,
        // the new title for the series, its due date for it alone.
        let mut moved = t.event.clone();
        moved.summary = "Recycling".into();
        moved.start += 3600;
        let patch = occurrence_patch(&moved, &v, t.event.recurrence_id.unwrap());
        assert_eq!(patch["title"], "Recycling");
        assert_eq!(
            patch["recurrenceOverrides/2026-11-30T09:00:00"],
            json!({ "due": "2026-11-30T18:00:00" })
        );
        // An occurrence's own title is shown.
        v["recurrenceOverrides"]["2026-11-30T09:00:00"] = json!({ "title": "Bins and glass" });
        assert_eq!(
            jmap_task(&v, &lists, at("2026-11-20T12:00:00Z"))
                .unwrap()
                .event
                .summary,
            "Bins and glass"
        );
        // Every occurrence done (a count of two): none to do.
        v["recurrenceRule"]["count"] = json!(2);
        v["recurrenceOverrides"] = json!({ "2026-11-09T09:00:00": { "progress": "completed" } });
        assert!(jmap_task(&v, &lists, at("2026-11-20T12:00:00Z")).is_none());
    }

    /// A task's alerts (§5) are reminders before it's due: relative to its
    /// due time or start, or at a time; not email ones, nor those already
    /// dismissed; its lists' where it uses the defaults (§5.1).
    #[test]
    fn task_alerts_are_reminders() {
        let mut v = json!({
            "@type": "Task", "id": "T1", "uid": "a@x", "taskListIds": { "l1": true },
            "start": "2026-11-30T09:00:00", "due": "2026-11-30T17:00:00", "timeZone": "Etc/UTC",
            "alerts": {
                "due": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT1H", "relativeTo": "end" } },
                "start": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "PT0S" } },
                "at": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2026-11-30T16:30:00Z" } },
                "mail": { "@type": "Alert", "action": "email", "trigger": { "@type": "OffsetTrigger", "offset": "-PT2H", "relativeTo": "end" } },
                "seen": { "@type": "Alert", "acknowledged": "2026-11-30T15:00:00Z", "trigger": { "@type": "OffsetTrigger", "offset": "-PT3H", "relativeTo": "end" } },
            },
        });
        let lists = [JmapTaskList {
            id: "l1".into(),
            shown: true,
            alerts_with_time: json!({ "d1": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT15M", "relativeTo": "end" } } }),
            ..Default::default()
        }];
        let mut alarms = jmap_task(&v, &lists, 0).unwrap().event.alarms;
        alarms.sort();
        assert_eq!(alarms, [1800, 3600, 8 * 3600]);
        v["useDefaultAlerts"] = json!(true);
        assert_eq!(jmap_task(&v, &lists, 0).unwrap().event.alarms, [900]);
        // A default dismissed on the task's own alert of its id.
        v["alerts"] = json!({ "d1": { "@type": "Alert", "acknowledged": "2026-11-30T16:50:00Z", "trigger": { "@type": "OffsetTrigger", "offset": "-PT15M", "relativeTo": "end" } } });
        assert!(jmap_task(&v, &lists, 0).unwrap().event.alarms.is_empty());
    }

    /// Reminders read and write as JSCalendar alerts (RFC 8984 §4.5.2).
    #[test]
    fn jscalendar_alerts_are_reminders() {
        let v = json!({
            "@type": "Event", "uid": "a@x", "start": "2026-11-24T10:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
            "alerts": {
                "ten": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT10M" } },
                "after": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "PT5M" } },
                "end": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT5M", "relativeTo": "end" } },
                "at": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2026-11-24T08:00:00Z" } },
            },
        });
        let mut e = from_jscalendar(&v).unwrap();
        e.alarms.sort();
        assert_eq!(e.alarms, [-300, 600]);
        let written = Value::Object(to_jscalendar(&e, &[]));
        let mut offsets: Vec<&str> = written["alerts"]
            .as_object()
            .unwrap()
            .values()
            .map(|a| a["trigger"]["offset"].as_str().unwrap())
            .collect();
        offsets.sort();
        assert_eq!(offsets, ["-PT10M", "PT5M"]);
    }

    /// RFC 9074 as JSCalendar has it: an alert's key is its UID, its
    /// `acknowledged` when it was dismissed, and alerts that aren't plain
    /// reminders (at a time, a snooze of another) are VALARMs that go off.
    #[test]
    fn alerts_keep_their_keys_dismissals_and_snoozes() {
        let v = json!({
            "@type": "Event", "uid": "a@x", "start": "2026-11-24T10:00:00", "timeZone": "Etc/UTC", "duration": "PT1H",
            "alerts": {
                "ten": { "@type": "Alert", "acknowledged": "2026-11-24T09:51:00Z", "trigger": { "@type": "OffsetTrigger", "offset": "-PT10M" } },
                "later": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2026-11-24T09:55:00Z" },
                    "relatedTo": { "ten": { "@type": "Relation", "relation": { "parent": true } } } },
            },
        });
        let e = from_jscalendar(&v).unwrap();
        let state = e.alarm_state(600).unwrap();
        assert_eq!(state.uid, "ten");
        assert!(state.acknowledged.is_some());
        let snooze = e
            .reminders()
            .into_iter()
            .find(|a| a.uid == "later")
            .unwrap();
        assert_eq!(snooze.snooze_of, "ten");
        let fires: Vec<i64> = e.firings(&e.kept).iter().map(|f| f.at).collect();
        assert_eq!(fires, [e.start - 300]);
    }

    /// An edit keeps what Picacho doesn't model (RFC 8984): other alerts,
    /// later recurrence rules and the first rule's own fields, other
    /// locations and their details, and overrides' other properties.
    #[test]
    fn jscalendar_edits_keep_what_is_not_modelled() {
        let current = json!({
            "@type": "Event", "uid": "a@x", "title": "Planning", "start": "2026-11-24T10:00:00", "timeZone": "Europe/Berlin", "duration": "PT1H",
            "locations": {
                "room": { "@type": "Location", "name": "Room 4", "coordinates": "geo:52.5,13.4" },
                "parking": { "@type": "Location", "name": "Garage" },
            },
            "recurrenceRules": [
                { "@type": "RecurrenceRule", "frequency": "weekly", "byDay": [{ "day": "tu" }], "firstDayOfWeek": "mo", "rscale": "gregorian" },
                { "@type": "RecurrenceRule", "frequency": "monthly", "byMonthDay": [1] },
            ],
            "recurrenceOverrides": {
                "2026-12-01T10:00:00": { "title": "Planning (moved)", "alerts": { "x": { "@type": "Alert", "trigger": { "@type": "AbsoluteTrigger", "when": "2026-12-01T08:00:00Z" } } } },
            },
            "alerts": {
                "mine": { "@type": "Alert", "trigger": { "@type": "OffsetTrigger", "offset": "-PT10M" }, "acknowledged": "2026-11-24T08:50:00Z" },
                "mail": { "@type": "Alert", "action": "email", "trigger": { "@type": "OffsetTrigger", "offset": "-P1D" } },
            },
            "virtualLocations": { "v": { "@type": "VirtualLocation", "uri": "https://meet.example/x" } },
            "privacy": "private", "color": "red", "keywords": { "work": true },
        });
        let mut e = from_jscalendar(&current).unwrap();
        let (changed, excluded) = overrides(&current, &e);
        e.exdates = excluded;
        e.summary = "Planning, renamed".into();
        let mut props = to_jscalendar(&e, &changed);
        keep_unmodelled(&mut props, &current, &e);
        let p = Value::Object(props);
        assert_eq!(p["title"], "Planning, renamed");
        // Locations, with their details.
        assert_eq!(p["locations"]["room"]["coordinates"], "geo:52.5,13.4");
        assert_eq!(p["locations"]["parking"]["name"], "Garage");
        // Rules: the first's own fields and the second rule.
        assert_eq!(p["recurrenceRules"][0]["rscale"], "gregorian");
        assert_eq!(p["recurrenceRules"][0]["firstDayOfWeek"], "mo");
        assert_eq!(p["recurrenceRules"][1]["frequency"], "monthly");
        // The override's own alert.
        assert_eq!(
            p["recurrenceOverrides"]["2026-12-01T10:00:00"]["alerts"]["x"]["trigger"]["@type"],
            "AbsoluteTrigger"
        );
        // The email alert stays; the reminder keeps its entry.
        assert_eq!(p["alerts"]["mail"]["action"], "email");
        assert_eq!(p["alerts"]["mine"]["acknowledged"], "2026-11-24T08:50:00Z");
        // Not modelled at all: not sent, so the server keeps them.
        for k in [
            "virtualLocations",
            "privacy",
            "color",
            "keywords",
            "links",
            "localizations",
            "timeZones",
        ] {
            assert!(p.get(k).is_none(), "{k} isn't sent");
        }
        // A reminder removed goes; the email one stays.
        e.alarms.clear();
        let mut props = to_jscalendar(&e, &changed);
        keep_unmodelled(&mut props, &current, &e);
        let alerts = props["alerts"].as_object().unwrap();
        assert_eq!(alerts.keys().collect::<Vec<_>>(), ["mail"]);
    }

    /// An edit keeps what it doesn't change (RFC 9553): unknown and
    /// unmodelled properties aren't sent, unchanged lists stay as they are,
    /// and localizations go only for what was replaced.
    #[test]
    fn jscontact_edits_keep_what_is_not_modelled() {
        let v = json!({
            "@type": "Card", "version": "2.0", "uid": "u1",
            "name": { "full": "Sophie Chen" },
            "emails": { "b": { "@type": "EmailAddress", "address": "b@example.com" }, "a": { "@type": "EmailAddress", "address": "a@example.com" } },
            "notes": { "n": { "@type": "Note", "note": "Met in Lyon" } },
            "localizations": {
                "fr": { "name/full": "Sophie Chen (fr)", "titles/t/name": "Chercheuse" },
                "jp": { "name/full": "陳ソフィー" },
            },
            "titles": { "t": { "@type": "Title", "name": "Researcher" } },
            "nicknames": { "k": { "@type": "Nickname", "name": "Soph" } },
            "example.com:custom": { "x": 1 },
        });
        let card = from_jscontact(&v);
        // Only the note changes.
        let mut edited = card.clone();
        edited.note = "Met in Paris".into();
        let patch = to_jscontact(&edited, Some(&v));
        assert_eq!(patch["notes"]["n"]["note"], "Met in Paris");
        for k in [
            "version",
            "emails",
            "phones",
            "name",
            "titles",
            "nicknames",
            "example.com:custom",
            "localizations",
        ] {
            assert!(!patch.contains_key(k), "{k} isn't sent: {patch:?}");
        }
        // The name changes: its localizations go, the title's stay.
        let mut renamed = card.clone();
        renamed.name = "Sophie Martin".into();
        let patch = to_jscontact(&renamed, Some(&v));
        assert_eq!(
            patch["localizations"],
            json!({ "fr": { "titles/t/name": "Chercheuse" } })
        );
        // A new card says its version.
        assert_eq!(to_jscontact(&card, None)["version"], "1.0");
    }

    #[test]
    fn jscontact_cards_keep_their_labels() {
        let v = json!({
            "@type": "Card", "version": "1.0", "uid": "u1",
            "name": { "components": [{ "kind": "given", "value": "Sophie" }, { "kind": "surname", "value": "Chen" }] },
            "emails": {
                "work": { "@type": "EmailAddress", "address": "s.chen@work.example", "contexts": { "work": true }, "pref": 2 },
                "home": { "@type": "EmailAddress", "address": "sophie@example.com", "pref": 1 }
            },
            "phones": { "m": { "@type": "Phone", "number": "tel:+1 555 0100", "features": { "mobile": true } } },
            "organizations": { "o": { "name": "Acme", "units": [{ "name": "Research" }] } }
        });
        let card = from_jscontact(&v);
        assert_eq!(card.name, "Sophie Chen");
        assert_eq!(card.emails, ["sophie@example.com", "s.chen@work.example"]);
        assert_eq!(card.phones, ["+1 555 0100"]);
        assert_eq!(card.org, "Acme, Research");
        let mut edited = card.clone();
        edited.emails.push("new@example.com".into());
        let patch = to_jscontact(&edited, Some(&v));
        // The work address keeps its key and contexts; the name is unchanged.
        assert_eq!(patch["emails"]["work"]["contexts"]["work"], true);
        assert_eq!(patch["emails"]["emails3"]["address"], "new@example.com");
        assert!(!patch.contains_key("name") && !patch.contains_key("organizations"));
        // The phones didn't change: not sent, so the server keeps them.
        assert!(!patch.contains_key("phones"));
        let mut phoned = card.clone();
        phoned.phones.push("+1 555 0199".into());
        let patch = to_jscontact(&phoned, Some(&v));
        assert_eq!(patch["phones"]["m"]["features"]["mobile"], true);
    }

    /// A Task's priority, keywords, parent and link are read as a task's,
    /// and only those changed are sent; other relations and links stay.
    #[test]
    fn task_priority_tags_parent_and_link() {
        let v = json!({
            "@type": "Task", "id": "T9", "uid": "sub@x", "taskListIds": { "l1": true }, "title": "Forms",
            "priority": 3, "keywords": { "home": true, "money": true },
            "relatedTo": { "taxes@x": { "@type": "Relation", "relation": { "parent": true } }, "s@x": { "@type": "Relation", "relation": { "next": true } } },
            "links": { "k1": { "@type": "Link", "href": "https://example.org/a" } },
        });
        let e = from_jstask(&v).unwrap();
        assert_eq!(
            (e.priority, e.parent.as_str(), e.url.as_str()),
            (3, "taxes@x", "https://example.org/a")
        );
        assert_eq!(e.categories, ["home", "money"]);
        // Unchanged: none of them is sent.
        let same = to_jstask(&e, Some(&v));
        for k in ["priority", "keywords", "relatedTo", "links"] {
            assert!(
                !same.keys().any(|p| p.starts_with(k)),
                "{k} isn't sent: {same:?}"
            );
        }
        // Changed: priority and tags as they are now; the parent gone, the
        // other relation kept; the link changed where it is.
        let changed = ical::Event {
            priority: 0,
            categories: vec!["work".into()],
            parent: String::new(),
            url: "mid:m@x".into(),
            ..e.clone()
        };
        let p = to_jstask(&changed, Some(&v));
        assert_eq!(p["priority"], json!(0));
        assert_eq!(p["keywords"], json!({ "work": true }));
        assert_eq!(
            p["relatedTo"],
            json!({ "s@x": { "@type": "Relation", "relation": { "next": true } } })
        );
        assert_eq!(p["links/k1"], json!({ "@type": "Link", "href": "mid:m@x" }));
        // A new task with them: whole.
        let new = ical::Event {
            uid: "n@x".into(),
            summary: "Call".into(),
            task: true,
            priority: 1,
            parent: "p@x".into(),
            url: "mid:m@x".into(),
            categories: vec!["a".into()],
            ..Default::default()
        };
        let p = to_jstask(&new, None);
        assert_eq!(p["priority"], json!(1));
        assert_eq!(p["keywords"], json!({ "a": true }));
        assert_eq!(p["relatedTo"]["p@x"]["relation"]["parent"], json!(true));
        assert_eq!(p["links"]["picacho"]["href"], json!("mid:m@x"));
        let back = from_jstask(&Value::Object(p)).unwrap();
        assert_eq!(
            (back.priority, back.parent.as_str(), back.url.as_str()),
            (1, "p@x", "mid:m@x")
        );
        // A link taken off: gone from its place.
        let unlinked = to_jstask(
            &ical::Event {
                url: String::new(),
                ..e.clone()
            },
            Some(&v),
        );
        assert_eq!(unlinked["links/k1"], Value::Null);
    }

    #[test]
    fn newer_card_properties_go_both_ways() {
        let v = json!({
            "@type": "Card", "version": "1.0", "uid": "u1",
            "name": { "full": "Ana Ek" },
            "language": "de-AT",
            "created": "2022-07-05T09:34:12Z",
            "speakToAs": { "grammaticalGender": "feminine", "pronouns": { "a": { "pronouns": "she/her", "pref": 1 } } },
            "onlineServices": { "x": { "service": "Mastodon", "uri": "https://example.com/@ana" }, "y": { "service": "SomeSite", "user": "ana94" } },
            "anniversaries": {
                "b": { "kind": "birth", "date": { "year": 1990, "month": 1, "day": 2 }, "place": { "full": "Lund" } },
                "d": { "kind": "death", "date": { "year": 2099, "month": 3, "day": 4 } }
            },
            "links": { "c": { "kind": "contact", "uri": "mailto:contact@example.com" } }
        });
        let card = from_jscontact(&v);
        assert_eq!(card.pronouns, vec!["she/her".to_owned()]);
        assert_eq!(card.gram_gender, "feminine");
        assert_eq!(card.language, "de-AT");
        assert_eq!(card.social.len(), 2);
        assert_eq!(card.social[1], ("SomeSite".to_owned(), "ana94".to_owned()));
        assert_eq!(card.created, "2022-07-05T09:34:12Z");
        assert_eq!(
            (card.birth_place.as_str(), card.death_date.as_str()),
            ("Lund", "2099-03-04")
        );
        assert_eq!(
            card.contact_uris,
            vec!["mailto:contact@example.com".to_owned()]
        );
        // Unchanged: none of these are sent.
        let same = to_jscontact(&card, Some(&v));
        for key in [
            "speakToAs",
            "onlineServices",
            "language",
            "links",
            "anniversaries",
        ] {
            assert!(!same.contains_key(key), "{key}: {same:?}");
        }
        let mut edited = card.clone();
        edited.pronouns = vec!["they/them".into()];
        edited.death_place = "Malmö".into();
        edited.contact_uris.clear();
        let p = to_jscontact(&edited, Some(&v));
        assert_eq!(p["speakToAs"]["pronouns"]["p1"]["pronouns"], "they/them");
        assert_eq!(p["speakToAs"]["grammaticalGender"], "feminine");
        assert_eq!(p["anniversaries"]["d"]["place"]["full"], "Malmö");
        assert_eq!(p["anniversaries"]["b"]["place"]["full"], "Lund");
        assert_eq!(p["links"], Value::Null);
    }

    #[test]
    fn ids_and_states_over_several_accounts() {
        // Ids: the own account's as the server gave them, others' qualified.
        assert_eq!(qualified("u1", "u1", "c1"), "c1");
        assert_eq!(qualified("u4", "u1", "c1"), "u4:c1");
        assert_eq!(shown_name("Team", Some("Bo")), "Team (Bo)");
        assert_eq!(shown_name("Team", None), "Team");
        // States: the own account's alone is plain, as before anything
        // was shared; a plain one read back is the own account's.
        let one: std::collections::BTreeMap<String, String> =
            [("u1".to_owned(), "e5".to_owned())].into_iter().collect();
        assert_eq!(states_text(&one, "u1"), "e5");
        assert_eq!(states_of("e5", "u1"), Some(one.clone()));
        let two: std::collections::BTreeMap<String, String> = [
            ("u1".to_owned(), "e5".to_owned()),
            ("u4".to_owned(), "7.2".to_owned()),
        ]
        .into_iter()
        .collect();
        let text = states_text(&two, "u1");
        assert!(text.starts_with(STATES), "{text}");
        assert_eq!(states_of(&text, "u1"), Some(two.clone()));
        // Another account's alone isn't plain (it isn't the own account's).
        let theirs: std::collections::BTreeMap<String, String> =
            [("u4".to_owned(), "1".to_owned())].into_iter().collect();
        assert!(states_text(&theirs, "u1").starts_with(STATES));
        // Unreadable or overlong: read everything again.
        assert_eq!(states_of(&format!("{STATES}not json"), "u1"), None);
        assert_eq!(
            states_of(&format!("{STATES}{}", "x".repeat(MAX_STATES_TEXT)), "u1"),
            None
        );
        // The same accounts, or not.
        assert!(same_accounts(&two, &["u1".to_owned(), "u4".to_owned()]));
        assert!(!same_accounts(&two, &["u1".to_owned()]));
        assert!(!same_accounts(&one, &["u1".to_owned(), "u4".to_owned()]));
    }

    #[test]
    fn photos_are_reused_within_their_account_only() {
        let card = |href: &str, blob: &str| Card {
            href: href.into(),
            photo_blob: blob.into(),
            photo_read: "data:image/png;base64,AA".into(),
            ..Default::default()
        };
        let known = vec![
            card("jmap:K1", "B1"),
            card("jmap:u4:K1", "B1"),
            card("jmap:u5:K9", "B9"),
            card("jmap:K2", ""),
        ];
        let hrefs = |v: Vec<Card>| v.into_iter().map(|c| c.href).collect::<Vec<_>>();
        // The same blob id in Bo's account isn't the sign-in's photo.
        assert_eq!(hrefs(known_in(&known, "u1", "u1")), ["jmap:K1"]);
        assert_eq!(hrefs(known_in(&known, "u4", "u1")), ["jmap:u4:K1"]);
        assert!(known_in(&known, "u6", "u1").is_empty());
    }

    /// RFC 8984: freeBusyStatus is TRANSP, excludedRecurrenceRules are
    /// EXRULEs; an event's TRANSP is sent as freeBusyStatus.
    #[test]
    fn free_busy_status_and_excluded_rules_are_read() {
        let v = json!({
            "@type": "Event",
            "uid": "x",
            "start": "2026-12-01T09:00:00",
            "timeZone": "Europe/Berlin",
            "duration": "PT1H",
            "freeBusyStatus": "free",
            "recurrenceRules": [{"@type": "RecurrenceRule", "frequency": "daily"}],
            "excludedRecurrenceRules": [{"@type": "RecurrenceRule", "frequency": "weekly", "byDay": [{"@type": "NDay", "day": "sa"}]}],
        });
        let e = from_jscalendar(&v).unwrap();
        assert_eq!(e.transparency(), Some(true));
        assert_eq!(e.exrules.len(), 1);
        assert!(e.exrules[0].contains("FREQ=WEEKLY"));
        let p = to_jscalendar(&e, &[]);
        assert_eq!(p["freeBusyStatus"], "free");
        let plain =
            from_jscalendar(&json!({"@type": "Event", "uid": "y", "start": "2026-12-01T09:00:00"}))
                .unwrap();
        assert!(!to_jscalendar(&plain, &[]).contains_key("freeBusyStatus"));
    }
}
