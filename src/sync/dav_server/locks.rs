//! WebDAV write locks (RFC 4918 §6, §9.10, §9.11) and the `If` header
//! (§10.4): exclusive and shared, depth 0 or infinity, on items and
//! collections, kept by the running server (`Locks`) and, where it's given
//! somewhere to (`Locks::kept`), across restarts, each held by the app
//! that took it. A lock on a name not taken yet holds it (as
//! RFC 2518's lock-null resources did): nothing is made, as an item can't
//! be empty, and another app can't write there until it's let go.
//!
//! Every change (PUT, DELETE, PROPPATCH, COPY and MOVE, the bindings, ACL,
//! POST) goes through `guard`: the `If` header must hold, then every lock
//! on what changes must have its token submitted by the app holding it.
use super::*;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Now, in milliseconds since the epoch: locks outlast the process.
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// The most locks held at once, by every app, and by one.
pub const MAX_LOCKS: usize = 1_000;
pub const MAX_LOCKS_PER_APP: usize = 100;
/// The longest a lock is given before it must be refreshed, in seconds.
pub const MAX_LOCK_SECONDS: u64 = 3_600;
/// What a lock is given where `Timeout` doesn't say.
const DEFAULT_LOCK_SECONDS: u64 = 600;
/// The longest `owner` kept, as XML.
pub const MAX_OWNER: usize = 1_024;
/// The longest `If` header read, and the most conditions in it.
pub const MAX_IF: usize = 8 * 1024;
const MAX_CONDITIONS: usize = 64;

const TOKEN_PREFIX: &str = "opaquelocktoken:";

/// A lock taken.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Lock {
    pub token: String,
    /// The path it was taken on (a collection's ends with `/`).
    pub root: String,
    /// Depth infinity: a collection's members too.
    pub deep: bool,
    pub exclusive: bool,
    /// `owner` as the app gave it (XML).
    pub owner: String,
    /// The app holding it (`Repository::me`).
    pub holder: String,
    /// When it ends, in milliseconds since the epoch.
    expires: u64,
}

impl Lock {
    /// Whether it's on `path`: taken there, or on a collection above it at
    /// depth infinity.
    fn covers(&self, path: &str) -> bool {
        self.root == path || self.deep && self.root.ends_with('/') && path.starts_with(&self.root)
    }
    fn conflicts(&self, exclusive: bool) -> bool {
        self.exclusive || exclusive
    }
    fn xml(&self) -> String {
        let left = self.expires.saturating_sub(now_ms()).div_ceil(1000);
        format!(
            "<d:activelock><d:locktype><d:write/></d:locktype><d:lockscope>{}</d:lockscope><d:depth>{}</d:depth>{}<d:timeout>Second-{left}</d:timeout><d:locktoken><d:href>{}</d:href></d:locktoken><d:lockroot><d:href>{}</d:href></d:lockroot></d:activelock>",
            if self.exclusive {
                "<d:exclusive/>"
            } else {
                "<d:shared/>"
            },
            if self.deep { "infinity" } else { "0" },
            if self.owner.is_empty() {
                String::new()
            } else {
                format!("<d:owner>{}</d:owner>", self.owner)
            },
            escape(&self.token),
            href(&self.root),
        )
    }
}

/// Where locks are kept between runs: given them after every change.
pub type Keeper = Box<dyn Fn(&[Lock]) + Send + Sync>;

/// The locks of a running server.
#[derive(Default)]
pub struct Locks {
    held: Mutex<Vec<Lock>>,
    keeper: Option<Keeper>,
}

impl std::fmt::Debug for Locks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Locks").field(&self.held).finish()
    }
}

/// The locks held, changed by a request: kept (`Locks::kept`) when let go.
struct Held<'a> {
    guard: std::sync::MutexGuard<'a, Vec<Lock>>,
    keeper: Option<&'a Keeper>,
    before: usize,
    changed: bool,
}

impl std::ops::Deref for Held<'_> {
    type Target = Vec<Lock>;
    fn deref(&self) -> &Vec<Lock> {
        &self.guard
    }
}
impl std::ops::DerefMut for Held<'_> {
    fn deref_mut(&mut self) -> &mut Vec<Lock> {
        self.changed = true;
        &mut self.guard
    }
}
impl Drop for Held<'_> {
    fn drop(&mut self) {
        if let Some(keep) = self.keeper
            && (self.changed || self.guard.len() != self.before)
        {
            keep(&self.guard);
        }
    }
}

impl Locks {
    /// Locks kept between runs: `held` as kept last (those past their time
    /// are let go), and `keeper` given them after every change.
    pub fn kept(held: Vec<Lock>, keeper: Keeper) -> Self {
        let now = now_ms();
        let held: Vec<Lock> = held
            .into_iter()
            .filter(|l| l.expires > now && l.expires <= now + MAX_LOCK_SECONDS * 1000)
            .take(MAX_LOCKS)
            .collect();
        Self {
            held: Mutex::new(held),
            keeper: Some(keeper),
        }
    }
    fn live(&self) -> Held<'_> {
        let mut guard = self.held.lock().unwrap_or_else(|e| e.into_inner());
        let before = guard.len();
        let now = now_ms();
        guard.retain(|l| l.expires > now);
        Held {
            guard,
            keeper: self.keeper.as_ref(),
            before,
            changed: false,
        }
    }
    /// The locks on `path`.
    pub fn on(&self, path: &str) -> Vec<Lock> {
        self.live()
            .iter()
            .filter(|l| l.covers(path))
            .cloned()
            .collect()
    }
    /// The locks taken on `path` itself (a collection's guard what's in it).
    fn rooted_at(&self, path: &str) -> Vec<Lock> {
        self.live()
            .iter()
            .filter(|l| l.root == path)
            .cloned()
            .collect()
    }
    /// Takes `lock`, unless one held conflicts with it: then that one's
    /// root, or None where there are too many.
    fn take(&self, lock: Lock) -> Result<Lock, Option<String>> {
        let mut held = self.live();
        if let Some(c) = held
            .iter()
            .find(|l| l.conflicts(lock.exclusive) && (l.covers(&lock.root) || lock.covers(&l.root)))
        {
            return Err(Some(c.root.clone()));
        }
        if held.len() >= MAX_LOCKS
            || held.iter().filter(|l| l.holder == lock.holder).count() >= MAX_LOCKS_PER_APP
        {
            return Err(None);
        }
        held.push(lock.clone());
        Ok(lock)
    }
    /// Gives lock `token` (`holder`'s, on `path`) `seconds` more.
    fn refresh(&self, token: &str, path: &str, holder: &str, seconds: u64) -> Option<Lock> {
        let mut held = self.live();
        let l = held
            .iter_mut()
            .find(|l| l.token == token && l.holder == holder && l.covers(path))?;
        l.expires = now_ms() + seconds * 1000;
        Some(l.clone())
    }
    /// Lets go of the locks on what was at `path` and below (deleted or
    /// moved away, RFC 4918 §9.6.1, §9.9.1).
    pub fn release_under(&self, path: &str) {
        let collection = path.ends_with('/');
        self.live()
            .retain(|l| !(l.root == path || collection && l.root.starts_with(path)));
    }
}

/// What a request changes, for the locks it must show it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Change {
    /// The resource at this path.
    Resource(String),
    /// A member of the collection at the first path: the second, added or
    /// taken away; the collection's own locks guard that too.
    Member(String, String),
}

/// One condition of an `If` header's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Condition {
    Token(String),
    ETag(String),
}

/// A list of an `If` header: the resource it's of (None: the request's),
/// and its conditions, each maybe negated (`Not`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct IfList {
    pub resource: Option<String>,
    pub conditions: Vec<(bool, Condition)>,
}

/// An `If` header's lists; None where it can't be read.
pub(super) fn parse_if(header: &str) -> Option<Vec<IfList>> {
    if header.len() > MAX_IF {
        return None;
    }
    let mut lists = Vec::new();
    let mut tag: Option<String> = None;
    let mut rest = header.trim_start();
    let mut count = 0;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('<') {
            let (url, after) = r.split_once('>')?;
            tag = Some(path_of(url));
            rest = after.trim_start();
            continue;
        }
        let mut list = rest.strip_prefix('(')?.trim_start();
        let mut conditions = Vec::new();
        loop {
            if let Some(after) = list.strip_prefix(')') {
                rest = after.trim_start();
                break;
            }
            let not = list.len() >= 3 && list[..3].eq_ignore_ascii_case("not");
            if not {
                list = list[3..].trim_start();
            }
            if let Some(r) = list.strip_prefix('<') {
                let (token, after) = r.split_once('>')?;
                conditions.push((not, Condition::Token(token.trim().to_owned())));
                list = after.trim_start();
            } else {
                let (etag, after) = list.strip_prefix('[')?.split_once(']')?;
                conditions.push((not, Condition::ETag(etag.trim().to_owned())));
                list = after.trim_start();
            }
            count += 1;
            if count > MAX_CONDITIONS {
                return None;
            }
        }
        if conditions.is_empty() {
            return None;
        }
        lists.push(IfList {
            resource: tag.clone(),
            conditions,
        });
    }
    (!lists.is_empty()).then_some(lists)
}

/// Two entity tags, compared weakly (RFC 7232 §2.3.2).
fn same_etag(a: &str, b: &str) -> bool {
    let bare = |e: &str| e.trim().trim_start_matches("W/").to_owned();
    bare(a) == bare(b)
}

/// The ETag of the item at `path`, where there's one the app sees.
fn etag_at(repo: &dyn Repository, path: &str) -> Result<Option<String>> {
    let Target::Item(kind, id, name) = target(path) else {
        return Ok(None);
    };
    if collection(repo, kind, id)?.is_none() {
        return Ok(None);
    }
    Ok(repo.read(id, name)?.map(|(etag, _)| etag))
}

/// The request's own path, as locks name it.
fn own_path(t: &Target) -> String {
    t.path().unwrap_or_default()
}

/// Whether the `If` header holds (none does), and the lock tokens it
/// submits; Err where it can't be read.
fn evaluate(
    repo: &dyn Repository,
    r: &Request,
    t: &Target,
) -> Result<Result<(bool, Vec<String>), ()>> {
    let Some(header) = r.if_header.as_deref().filter(|h| !h.trim().is_empty()) else {
        return Ok(Ok((true, Vec::new())));
    };
    let Some(lists) = parse_if(header) else {
        return Ok(Err(()));
    };
    let request_path = own_path(t);
    let submitted: Vec<String> = lists
        .iter()
        .flat_map(|l| &l.conditions)
        .filter_map(|(_, c)| match c {
            Condition::Token(t) => Some(t.clone()),
            Condition::ETag(_) => None,
        })
        .collect();
    let locks = repo.locks();
    let mut holds = false;
    for list in &lists {
        let path = list
            .resource
            .clone()
            .unwrap_or_else(|| request_path.clone());
        let path = canonical(&path).unwrap_or(path);
        let mut etag: Option<Option<String>> = None;
        let mut all = true;
        for (not, c) in &list.conditions {
            let true_now = match c {
                Condition::Token(token) => locks.on(&path).iter().any(|l| l.token == *token),
                Condition::ETag(e) => {
                    if etag.is_none() {
                        etag = Some(etag_at(repo, &path)?);
                    }
                    etag.as_ref()
                        .and_then(Option::as_deref)
                        .is_some_and(|now| same_etag(now, e))
                }
            };
            if true_now == *not {
                all = false;
                break;
            }
        }
        if all {
            holds = true;
            break;
        }
    }
    Ok(Ok((holds, submitted)))
}

/// A path as the server writes it (a collection's with its `/`).
fn canonical(path: &str) -> Option<String> {
    target(path).path()
}

/// What refuses a request changing `changes`: its `If` header failing
/// (412, 400 unread), or a lock on what it changes whose token it didn't
/// submit as the app holding it (423). None: it may go ahead.
pub(super) fn guard(
    repo: &dyn Repository,
    r: &Request,
    t: &Target,
    changes: &[Change],
) -> Result<Option<Response>> {
    let (holds, submitted) = match evaluate(repo, r, t)? {
        Ok(v) => v,
        Err(()) => return Ok(Some(Response::status(400))),
    };
    if !holds {
        return Ok(Some(Response::status(412)));
    }
    let locks = repo.locks();
    let mut needed: Vec<Lock> = Vec::new();
    for c in changes {
        match c {
            Change::Resource(path) => needed.extend(locks.on(path)),
            Change::Member(collection, member) => {
                needed.extend(locks.on(member));
                needed.extend(locks.rooted_at(collection));
            }
        }
    }
    needed.sort_by(|a, b| a.token.cmp(&b.token));
    needed.dedup_by(|a, b| a.token == b.token);
    let missing: Vec<&Lock> = needed
        .iter()
        .filter(|l| !(l.holder == repo.me() && submitted.contains(&l.token)))
        .collect();
    if missing.is_empty() {
        return Ok(None);
    }
    let mut roots = String::new();
    for l in missing {
        let _ = write!(roots, "<d:href>{}</d:href>", href(&l.root));
    }
    Ok(Some(refused(
        423,
        &format!("<d:lock-token-submitted>{roots}</d:lock-token-submitted>"),
    )))
}

/// `Timeout`'s first time read (RFC 4918 §10.7), within `MAX_LOCK_SECONDS`.
fn seconds(timeout: Option<&str>) -> u64 {
    let Some(t) = timeout else {
        return DEFAULT_LOCK_SECONDS;
    };
    for part in t.split(',').take(8) {
        let part = part.trim();
        if part.eq_ignore_ascii_case("infinite") {
            return MAX_LOCK_SECONDS;
        }
        if let Some(n) = part
            .get(..7)
            .filter(|p| p.eq_ignore_ascii_case("second-"))
            .and_then(|_| part[7..].parse::<u64>().ok())
        {
            return n.clamp(1, MAX_LOCK_SECONDS);
        }
    }
    DEFAULT_LOCK_SECONDS
}

fn discovery(lock: &Lock) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:prop {NAMESPACES}><d:lockdiscovery>{}</d:lockdiscovery></d:prop>",
        lock.xml()
    )
}

/// LOCK (RFC 4918 §9.10): a new lock, or one refreshed (no body, its token
/// in `If`).
pub(super) fn lock(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let (path, change) = match *t {
        Target::Collection(kind, id) => {
            let Some(c) = collection(repo, kind, id)? else {
                return Ok(Response::status(404));
            };
            if !c.writable {
                return Ok(Response::text(403, t!("sync-dav-server-read-only")));
            }
            let path = collection_path(kind, id);
            (path.clone(), Change::Resource(path))
        }
        Target::Item(kind, id, name) => {
            let Some(c) = collection(repo, kind, id)? else {
                return Ok(Response::status(409));
            };
            if !c.writable {
                return Ok(Response::text(403, t!("sync-dav-server-read-only")));
            }
            let path = item_path(kind, id, name);
            (
                path.clone(),
                Change::Member(collection_path(kind, id), path),
            )
        }
        _ => return Ok(Response::status(405).header("Allow", "OPTIONS, PROPFIND, REPORT")),
    };
    let seconds = seconds(r.timeout.as_deref());
    if r.body.iter().all(u8::is_ascii_whitespace) {
        // A refresh: the lock's token in `If`, by the app holding it.
        let Some(Ok(lists)) = r.if_header.as_deref().map(|h| parse_if(h).ok_or(())) else {
            return Ok(Response::status(400));
        };
        let refreshed = lists
            .iter()
            .flat_map(|l| &l.conditions)
            .find_map(|(not, c)| match c {
                Condition::Token(token) if !not => {
                    repo.locks().refresh(token, &path, repo.me(), seconds)
                }
                _ => None,
            });
        return Ok(match refreshed {
            Some(l) => Response::xml(200, discovery(&l)),
            None => Response::status(412),
        });
    }
    let doc = match xml_body(r) {
        Ok(d) => d,
        Err(refusal) => return Ok(refusal),
    };
    let info = doc.root_element();
    if !info.has_tag_name((DAV, "lockinfo")) {
        return Ok(Response::status(400));
    }
    let child = |name: &str| info.children().find(|n| n.has_tag_name((DAV, name)));
    let exclusive = match child("lockscope").and_then(|s| s.children().find(|n| n.is_element())) {
        Some(s) if s.has_tag_name((DAV, "exclusive")) => true,
        Some(s) if s.has_tag_name((DAV, "shared")) => false,
        _ => return Ok(Response::status(400)),
    };
    let write = child("locktype")
        .and_then(|s| s.children().find(|n| n.is_element()))
        .is_some_and(|n| n.has_tag_name((DAV, "write")));
    if !write {
        return Ok(Response::status(400));
    }
    let owner = match child("owner") {
        Some(o) => match props::inner_xml(o, MAX_OWNER) {
            Some(x) => x,
            None => return Ok(Response::status(400)),
        },
        None => String::new(),
    };
    let deep = match r.depth {
        Some(0) => false,
        Some(1) => return Ok(Response::status(400)),
        _ => path.ends_with('/'),
    };
    if let Some(refusal) = guard(repo, r, t, std::slice::from_ref(&change))? {
        // A lock held by this app is no reason to refuse another shared
        // one; it's the conflict check below that decides.
        if refusal.status != 423 {
            return Ok(refusal);
        }
    }
    let taken = repo.locks().take(Lock {
        token: format!("{TOKEN_PREFIX}{}", uuid::Uuid::new_v4()),
        root: path,
        deep,
        exclusive,
        owner,
        holder: repo.me().to_owned(),
        expires: now_ms() + seconds * 1000,
    });
    Ok(match taken {
        Ok(l) => Response::xml(200, discovery(&l)).header("Lock-Token", format!("<{}>", l.token)),
        Err(Some(root)) => refused(
            423,
            &format!(
                "<d:no-conflicting-lock><d:href>{}</d:href></d:no-conflicting-lock>",
                href(&root)
            ),
        ),
        Err(None) => Response::status(503),
    })
}

/// UNLOCK (RFC 4918 §9.11): the lock named by `Lock-Token`, by the app
/// holding it.
pub(super) fn unlock(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Some(token) = r
        .lock_token
        .as_deref()
        .map(|t| {
            t.trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .trim()
        })
        .filter(|t| !t.is_empty())
    else {
        return Ok(Response::status(400));
    };
    let path = own_path(t);
    let locks = repo.locks();
    let Some(lock) = locks.on(&path).into_iter().find(|l| l.token == token) else {
        return Ok(refused(409, "<d:lock-token-matches-request-uri/>"));
    };
    if lock.holder != repo.me() {
        return Ok(refused(403, "<d:need-privileges/>"));
    }
    locks.live().retain(|l| l.token != token);
    Ok(Response::status(204))
}

/// `lockdiscovery` and `supportedlock` of collections and items.
pub(super) fn value(
    repo: &dyn Repository,
    path: &str,
    resource: &Resource,
    p: &Prop,
) -> Option<String> {
    if !matches!(resource, Resource::Collection(..) | Resource::Item(..)) {
        return None;
    }
    if p.is(DAV, "lockdiscovery") {
        let mut out = String::from("<d:lockdiscovery>");
        for l in repo.locks().on(path) {
            out.push_str(&l.xml());
        }
        out.push_str("</d:lockdiscovery>");
        return Some(out);
    }
    if p.is(DAV, "supportedlock") {
        return Some("<d:supportedlock><d:lockentry><d:lockscope><d:exclusive/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockentry><d:lockentry><d:lockscope><d:shared/></d:lockscope><d:locktype><d:write/></d:locktype></d:lockentry></d:supportedlock>".into());
    }
    None
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
