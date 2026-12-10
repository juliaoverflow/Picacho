//! A CalDAV (RFC 4791) and CardDAV (RFC 6352) server for apps on this
//! device, as etesync-dav and Proton Bridge serve theirs: Thunderbird,
//! Evolution and GNOME, KDE's Akonadi, macOS Calendar and Contacts, DAVx⁵,
//! jtx Board. What it serves comes from a `Repository` (manage's
//! `dav_server.rs`, every source's calendars, task lists, notebooks and
//! address books chosen to be served); this is the protocol alone:
//! requests read and answered, no database.
//!
//! The layout, every path under `/dav/`:
//!
//! - `/.well-known/caldav`, `/.well-known/carddav`: moved to `/dav/` (RFC
//!   6764 §5);
//! - `/dav/`, `/dav/principal/`: the one principal (RFC 5397's
//!   `current-user-principal`), with its calendar and address book homes;
//! - `/dav/calendars/` and `/dav/addressbooks/`: the homes, listing the
//!   collections;
//! - `/dav/calendars/<id>/<name>.ics`, `/dav/addressbooks/<id>/<name>.vcf`:
//!   one item each.
//!
//! Methods: OPTIONS, PROPFIND (depth 0 and 1), REPORT (`calendar-query`
//! and `addressbook-query` by component, the multigets, `sync-collection`,
//! RFC 6578), GET/HEAD, PUT and DELETE with `If-Match`/`If-None-Match`.
//! No scheduling (RFC 6638): invitations go out through Picacho's iMIP.
//! Everything a request carries is bounded (`MAX_*`).
use anyhow::Result;
use std::fmt::Write as _;

pub mod http;
#[cfg(test)]
mod tests;

pub const DAV: &str = "DAV:";
pub const CALDAV: &str = "urn:ietf:params:xml:ns:caldav";
pub const CARDDAV: &str = "urn:ietf:params:xml:ns:carddav";
/// CalendarServer's (`getctag`).
pub const CS: &str = "http://calendarserver.org/ns/";
/// Apple's iCal namespace (`calendar-color`, `calendar-order`).
pub const ICAL: &str = "http://apple.com/ns/ical/";

/// The largest request body read, in octets.
pub const MAX_BODY: usize = 4 * 1024 * 1024;
/// The most hrefs a multiget names, and properties a PROPFIND asks for.
pub const MAX_HREFS: usize = 2_000;
pub const MAX_PROPS: usize = 100;
/// The longest item name taken (before its extension).
pub const MAX_NAME: usize = 200;

/// A calendar (events, tasks or notes) or an address book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Calendar,
    AddressBook,
}

impl Kind {
    fn home(self) -> &'static str {
        match self {
            Kind::Calendar => "/dav/calendars/",
            Kind::AddressBook => "/dav/addressbooks/",
        }
    }
    /// An item's extension and media type.
    pub fn extension(self) -> &'static str {
        match self {
            Kind::Calendar => ".ics",
            Kind::AddressBook => ".vcf",
        }
    }
    fn media_type(self) -> &'static str {
        match self {
            Kind::Calendar => "text/calendar; charset=utf-8",
            Kind::AddressBook => "text/vcard; charset=utf-8",
        }
    }
}

/// A collection served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collection {
    /// Its path segment: a stable id the repository gives it.
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// `#RRGGBB` where it has one.
    pub color: String,
    /// What a calendar takes: `VEVENT`, `VTODO`, `VJOURNAL`.
    pub components: Vec<String>,
    /// Whether this app may change what's in it.
    pub writable: bool,
}

/// An item listed: its name in the collection and its ETag (quoted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub etag: String,
}

/// What a write is conditional on (RFC 7232).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// `If-Match`: only over this version.
    Match(String),
    /// `If-None-Match: *`: only where nothing has the name.
    New,
    None,
}

/// A change refused because the item isn't the version asked for (412).
#[derive(Debug)]
pub struct Precondition;
impl std::fmt::Display for Precondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("precondition failed")
    }
}
impl std::error::Error for Precondition {}

/// A change refused as not allowed (403), with why.
#[derive(Debug)]
pub struct Forbidden(pub String);
impl std::fmt::Display for Forbidden {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Forbidden {}

/// An item that can't be taken as given (415 for a wrong kind, 400 else).
#[derive(Debug)]
pub struct Invalid(pub String);
impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Invalid {}

/// What the changes since a sync token were: the new token, the names
/// changed or added, and those removed.
pub struct Changes {
    pub token: String,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

/// What's served, as one app may see and change it.
pub trait Repository {
    /// The collections this app sees.
    fn collections(&self) -> Result<Vec<Collection>>;
    /// The items in `collection` (its id), each with its ETag.
    fn items(&self, collection: &str) -> Result<Vec<Listed>>;
    /// An item's ETag and text; None where there's none of that name.
    fn read(&self, collection: &str, name: &str) -> Result<Option<(String, String)>>;
    /// Writes an item (new, or in place of the one of that name, or of its
    /// UID): its new ETag. Refused with `Precondition`, `Forbidden` or
    /// `Invalid`.
    fn write(&self, collection: &str, name: &str, text: &str, when: &Condition) -> Result<String>;
    /// Removes an item, `if_match` its version where given.
    fn remove(&self, collection: &str, name: &str, if_match: Option<&str>) -> Result<()>;
    /// The collection's sync token now (and its ctag).
    fn sync_token(&self, collection: &str) -> Result<String>;
    /// The changes since `token`; None where it isn't known (any longer).
    fn changes(&self, collection: &str, token: &str) -> Result<Option<Changes>>;
    /// Makes a collection of `kind` at path segment `id` (MKCALENDAR,
    /// extended MKCOL), named `name`, a calendar taking `components`.
    /// Refused with `Forbidden` where it can't be made.
    fn make(&self, kind: Kind, id: &str, name: &str, components: &[String]) -> Result<()> {
        let _ = (kind, id, name, components);
        Err(Forbidden(t!("sync-dav-server-collections-made-elsewhere").to_owned()).into())
    }
}

/// A request as the HTTP side read it.
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub method: String,
    /// The path, percent-decoded, without its query.
    pub path: String,
    /// `Depth`: 0, 1 or infinity (`None`: not said).
    pub depth: Option<u8>,
    pub if_match: Option<String>,
    pub if_none_match: Option<String>,
    pub body: Vec<u8>,
}

/// An answer: status, headers, body.
#[derive(Clone, Debug, Default)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Response {
    fn status(status: u16) -> Self {
        Self {
            status,
            ..Default::default()
        }
    }
    fn text(status: u16, text: &str) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "text/plain; charset=utf-8".into())],
            body: text.as_bytes().to_vec(),
        }
    }
    fn xml(status: u16, xml: String) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "application/xml; charset=utf-8".into())],
            body: xml.into_bytes(),
        }
    }
    fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }
}

/// Where a path points.
#[derive(Debug, PartialEq, Eq)]
enum Target<'a> {
    WellKnown,
    Root,
    Principal,
    Home(Kind),
    Collection(Kind, &'a str),
    Item(Kind, &'a str, &'a str),
    Nowhere,
}

/// Whether `name` is an item name taken: letters, digits and `._@-+~`, not
/// starting with a dot, bounded, with the kind's extension.
pub fn item_name_ok(name: &str, kind: Kind) -> bool {
    let Some(stem) = name.strip_suffix(kind.extension()) else {
        return false;
    };
    !stem.is_empty()
        && stem.len() <= MAX_NAME
        && !stem.starts_with('.')
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._@-+~".contains(c))
}

fn target(path: &str) -> Target<'_> {
    if matches!(
        path.trim_end_matches('/'),
        "/.well-known/caldav" | "/.well-known/carddav" | ""
    ) {
        return Target::WellKnown;
    }
    let Some(rest) = path.strip_prefix("/dav") else {
        return Target::Nowhere;
    };
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    let kind = |s: &str| match s {
        "calendars" => Some(Kind::Calendar),
        "addressbooks" => Some(Kind::AddressBook),
        _ => None,
    };
    match parts.as_slice() {
        [] => Target::Root,
        ["principal"] => Target::Principal,
        [home] => kind(home).map_or(Target::Nowhere, Target::Home),
        [home, id] => kind(home).map_or(Target::Nowhere, |k| Target::Collection(k, id)),
        [home, id, name] => match kind(home) {
            Some(k) if item_name_ok(name, k) => Target::Item(k, id, name),
            _ => Target::Nowhere,
        },
        _ => Target::Nowhere,
    }
}

/// Answers `request` from `repo`. Failures of the repository's are 500s
/// (or their own statuses), said in a line of text.
pub fn handle(repo: &dyn Repository, request: &Request) -> Response {
    match answer(repo, request) {
        Ok(r) => r,
        Err(e) => failure(&e),
    }
}

/// A failure as its status.
fn failure(e: &anyhow::Error) -> Response {
    if e.downcast_ref::<Precondition>().is_some() {
        return Response::status(412);
    }
    if let Some(f) = e.downcast_ref::<Forbidden>() {
        return Response::text(403, &f.0);
    }
    if let Some(i) = e.downcast_ref::<Invalid>() {
        return Response::text(400, &i.0);
    }
    Response::text(500, &format!("{e:#}"))
}

/// The methods every resource answers.
const ALLOW: &str = "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, REPORT";

fn answer(repo: &dyn Repository, r: &Request) -> Result<Response> {
    let mut t = target(&r.path);
    // Discovery's PROPFIND is answered where it's asked (RFC 6764 §6:
    // clients don't all follow a redirect for it); anything else moves.
    if t == Target::WellKnown {
        if r.method != "PROPFIND" {
            return Ok(Response::status(301).header("Location", "/dav/"));
        }
        t = Target::Root;
    }
    if t == Target::Nowhere {
        return Ok(Response::status(404));
    }
    match r.method.as_str() {
        "OPTIONS" => Ok(Response::status(200)
            .header("Allow", ALLOW)
            .header("DAV", "1, 3, calendar-access, addressbook")),
        "PROPFIND" => propfind(repo, r, &t),
        "REPORT" => report(repo, r, &t),
        "GET" | "HEAD" => get(repo, r, &t),
        "PUT" => put(repo, r, &t),
        "DELETE" => delete(repo, r, &t),
        "MKCALENDAR" | "MKCOL" => make(repo, r, &t),
        _ => Ok(Response::status(405).header("Allow", ALLOW)),
    }
}

/// The collection `id` of `kind`, if this app sees it.
fn collection(repo: &dyn Repository, kind: Kind, id: &str) -> Result<Option<Collection>> {
    Ok(repo
        .collections()?
        .into_iter()
        .find(|c| c.kind == kind && c.id == id))
}

/// Whether a path segment can name a collection made by an app.
pub fn segment_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-@+~".contains(c))
}

/// MKCALENDAR (RFC 4791 §5.3.1) and extended MKCOL (RFC 5689): a calendar
/// or address book made where the app asks, named as it says.
fn make(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Collection(kind, id) = *t else {
        return Ok(Response::status(405).header("Allow", ALLOW));
    };
    if !segment_ok(id) {
        return Ok(Response::status(403));
    }
    if collection(repo, kind, id)?.is_some() {
        return Ok(Response::status(405).header("Allow", ALLOW));
    }
    let text = std::str::from_utf8(&r.body).unwrap_or_default();
    let doc = if text.trim().is_empty() {
        None
    } else {
        match roxmltree::Document::parse(text) {
            Ok(d) => Some(d),
            Err(_) => return Ok(Response::status(400)),
        }
    };
    let find = |ns: &str, name: &str| {
        doc.as_ref()
            .and_then(|d| d.descendants().find(|n| n.has_tag_name((ns, name))))
    };
    let name = find(DAV, "displayname")
        .and_then(|n| n.text())
        .map(|t| {
            t.trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(255)
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| id.to_owned());
    // An extended MKCOL says what it makes; it must be this home's kind.
    if r.method == "MKCOL" {
        let says = match kind {
            Kind::Calendar => find(CALDAV, "calendar").is_some(),
            Kind::AddressBook => find(CARDDAV, "addressbook").is_some(),
        };
        if !says {
            return Ok(Response::text(403, t!("sync-dav-server-wrong-kind")));
        }
    } else if kind != Kind::Calendar {
        return Ok(Response::status(403));
    }
    let mut components: Vec<String> = doc
        .as_ref()
        .map(|d| {
            d.descendants()
                .filter(|n| n.has_tag_name((CALDAV, "comp")))
                .filter_map(|n| n.attribute("name"))
                .map(str::to_ascii_uppercase)
                .filter(|c| matches!(c.as_str(), "VEVENT" | "VTODO" | "VJOURNAL"))
                .collect()
        })
        .unwrap_or_default();
    if kind == Kind::Calendar && components.is_empty() {
        components = vec!["VEVENT".into(), "VTODO".into()];
    }
    components.dedup();
    repo.make(kind, id, &name, &components)?;
    Ok(Response::status(201))
}

fn get(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Item(kind, id, name) = *t else {
        return Ok(Response::status(405).header("Allow", "OPTIONS, PROPFIND, REPORT"));
    };
    if collection(repo, kind, id)?.is_none() {
        return Ok(Response::status(404));
    }
    let Some((etag, text)) = repo.read(id, name)? else {
        return Ok(Response::status(404));
    };
    Ok(Response {
        status: 200,
        headers: vec![("Content-Type", kind.media_type().into()), ("ETag", etag)],
        body: if r.method == "HEAD" {
            Vec::new()
        } else {
            text.into_bytes()
        },
    })
}

fn put(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Item(kind, id, name) = *t else {
        return Ok(Response::status(405).header("Allow", ALLOW));
    };
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(409));
    };
    if !c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    let Ok(text) = std::str::from_utf8(&r.body) else {
        return Ok(Response::text(415, t!("sync-dav-server-utf8")));
    };
    let begins = match kind {
        Kind::Calendar => "BEGIN:VCALENDAR",
        Kind::AddressBook => "BEGIN:VCARD",
    };
    if !text
        .trim_start()
        .get(..begins.len())
        .is_some_and(|b| b.eq_ignore_ascii_case(begins))
    {
        return Ok(Response::text(415, t!("sync-dav-server-wrong-kind")));
    }
    let when = match (&r.if_match, &r.if_none_match) {
        (Some(m), _) if m.trim() != "*" => Condition::Match(m.trim().to_owned()),
        (_, Some(n)) if n.trim() == "*" => Condition::New,
        _ => Condition::None,
    };
    let existed = repo.read(id, name)?.is_some();
    // `If-Match: *`: only over one there.
    if r.if_match.as_deref().map(str::trim) == Some("*") && !existed {
        return Ok(Response::status(412));
    }
    let etag = repo.write(id, name, text, &when)?;
    Ok(Response::status(if existed { 204 } else { 201 }).header("ETag", etag))
}

fn delete(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Item(kind, id, name) = *t else {
        return Ok(Response::text(
            403,
            t!("sync-dav-server-collections-deleted-elsewhere"),
        ));
    };
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    if !c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    if repo.read(id, name)?.is_none() {
        return Ok(Response::status(404));
    }
    let if_match = r.if_match.as_deref().map(str::trim).filter(|m| *m != "*");
    repo.remove(id, name, if_match)?;
    Ok(Response::status(204))
}

// XML.

/// A property asked for: its namespace and name.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Prop {
    ns: String,
    name: String,
}

impl Prop {
    fn new(ns: &str, name: &str) -> Self {
        Self {
            ns: ns.to_owned(),
            name: name.to_owned(),
        }
    }
    fn is(&self, ns: &str, name: &str) -> bool {
        self.ns == ns && self.name == name
    }
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Characters XML 1.0 can't carry.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

/// A path's segments percent-encoded as hrefs carry them (the names taken
/// need none; ids are the repository's).
fn href(path: &str) -> String {
    escape(path)
}

/// The properties a body asks for (`prop`'s children), or None for
/// `allprop` (and no body at all).
fn asked_props(body: &[u8]) -> Result<Option<Vec<Prop>>, Response> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    let text = std::str::from_utf8(body).map_err(|_| Response::status(400))?;
    let doc = roxmltree::Document::parse(text).map_err(|_| Response::status(400))?;
    let root = doc.root_element();
    if root.descendants().any(|n| n.has_tag_name((DAV, "allprop"))) {
        return Ok(None);
    }
    Ok(Some(props_of(root)))
}

/// The properties named in the first `prop` element under `node`.
fn props_of(node: roxmltree::Node) -> Vec<Prop> {
    node.children()
        .find(|n| n.has_tag_name((DAV, "prop")))
        .map(|p| {
            p.children()
                .filter(|n| n.is_element())
                .take(MAX_PROPS)
                .map(|n| Prop::new(n.tag_name().namespace().unwrap_or(""), n.tag_name().name()))
                .collect()
        })
        .unwrap_or_default()
}

/// What `allprop` gives: the live properties clients look for first.
fn all_props() -> Vec<Prop> {
    [
        (DAV, "resourcetype"),
        (DAV, "displayname"),
        (DAV, "getetag"),
        (DAV, "getcontenttype"),
        (DAV, "current-user-principal"),
    ]
    .iter()
    .map(|(ns, n)| Prop::new(ns, n))
    .collect()
}

const NAMESPACES: &str = "xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:card=\"urn:ietf:params:xml:ns:carddav\" xmlns:cs=\"http://calendarserver.org/ns/\" xmlns:ic=\"http://apple.com/ns/ical/\"";

/// One `response`: the found properties' values (already XML) and those
/// not found.
struct Answer {
    href: String,
    found: Vec<String>,
    missing: Vec<Prop>,
}

impl Answer {
    fn write(&self, out: &mut String) {
        let _ = write!(out, "<d:response><d:href>{}</d:href>", href(&self.href));
        if !self.found.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for f in &self.found {
                out.push_str(f);
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>");
        }
        if !self.missing.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for (i, p) in self.missing.iter().enumerate() {
                let _ = write!(out, "<x{i}:{} xmlns:x{i}=\"{}\"/>", p.name, escape(&p.ns));
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>");
        }
        out.push_str("</d:response>");
    }
}

fn multistatus(answers: &[Answer], tail: &str) -> Response {
    let mut out = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus {NAMESPACES}>");
    for a in answers {
        a.write(&mut out);
    }
    out.push_str(tail);
    out.push_str("</d:multistatus>");
    Response::xml(207, out)
}

/// What a resource is, for its properties.
enum Resource<'a> {
    Root,
    Principal,
    Home,
    Collection(&'a Collection, String),
    Item(Kind, String, Option<String>),
}

/// `props` of `resource` at `path`, sorted into found and not.
fn properties(path: &str, resource: &Resource, props: &[Prop]) -> Answer {
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for p in props {
        match value(resource, p) {
            Some(v) => found.push(v),
            None => missing.push(p.clone()),
        }
    }
    Answer {
        href: path.to_owned(),
        found,
        missing,
    }
}

const PRINCIPAL: &str = "/dav/principal/";

fn privileges(writable: bool) -> String {
    if writable {
        "<d:current-user-privilege-set><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege><d:privilege><d:write-content/></d:privilege><d:privilege><d:bind/></d:privilege><d:privilege><d:unbind/></d:privilege></d:current-user-privilege-set>".into()
    } else {
        "<d:current-user-privilege-set><d:privilege><d:read/></d:privilege></d:current-user-privilege-set>".into()
    }
}

/// One property's value as XML, where the resource has it.
fn value(resource: &Resource, p: &Prop) -> Option<String> {
    let principal = || format!("<d:href>{PRINCIPAL}</d:href>");
    if p.is(DAV, "current-user-principal") {
        return Some(format!(
            "<d:current-user-principal>{}</d:current-user-principal>",
            principal()
        ));
    }
    if p.is(DAV, "principal-URL") && !matches!(resource, Resource::Item(..)) {
        return Some(format!(
            "<d:principal-URL>{}</d:principal-URL>",
            principal()
        ));
    }
    if p.is(CALDAV, "calendar-home-set") && matches!(resource, Resource::Principal | Resource::Root)
    {
        return Some(
            "<c:calendar-home-set><d:href>/dav/calendars/</d:href></c:calendar-home-set>".into(),
        );
    }
    if p.is(CARDDAV, "addressbook-home-set")
        && matches!(resource, Resource::Principal | Resource::Root)
    {
        return Some("<card:addressbook-home-set><d:href>/dav/addressbooks/</d:href></card:addressbook-home-set>".into());
    }
    match resource {
        Resource::Root | Resource::Principal | Resource::Home => {
            if p.is(DAV, "resourcetype") {
                return Some(match resource {
                    Resource::Principal => {
                        "<d:resourcetype><d:collection/><d:principal/></d:resourcetype>".into()
                    }
                    _ => "<d:resourcetype><d:collection/></d:resourcetype>".into(),
                });
            }
            if p.is(DAV, "displayname") {
                return Some("<d:displayname>Picacho</d:displayname>".into());
            }
            if p.is(DAV, "current-user-privilege-set") {
                return Some(privileges(false));
            }
            None
        }
        Resource::Collection(c, token) => collection_value(c, token, p),
        Resource::Item(kind, etag, data) => {
            if p.is(DAV, "getetag") {
                return Some(format!("<d:getetag>{}</d:getetag>", escape(etag)));
            }
            if p.is(DAV, "getcontenttype") {
                return Some(format!(
                    "<d:getcontenttype>{}</d:getcontenttype>",
                    kind.media_type()
                ));
            }
            if p.is(DAV, "resourcetype") {
                return Some("<d:resourcetype/>".into());
            }
            match (kind, data) {
                (Kind::Calendar, Some(d)) if p.is(CALDAV, "calendar-data") => {
                    Some(format!("<c:calendar-data>{}</c:calendar-data>", escape(d)))
                }
                (Kind::AddressBook, Some(d)) if p.is(CARDDAV, "address-data") => Some(format!(
                    "<card:address-data>{}</card:address-data>",
                    escape(d)
                )),
                _ => None,
            }
        }
    }
}

fn collection_value(c: &Collection, token: &str, p: &Prop) -> Option<String> {
    let calendar = c.kind == Kind::Calendar;
    if p.is(DAV, "resourcetype") {
        return Some(if calendar {
            "<d:resourcetype><d:collection/><c:calendar/></d:resourcetype>".into()
        } else {
            "<d:resourcetype><d:collection/><card:addressbook/></d:resourcetype>".into()
        });
    }
    if p.is(DAV, "displayname") {
        return Some(format!(
            "<d:displayname>{}</d:displayname>",
            escape(&c.name)
        ));
    }
    if p.is(DAV, "sync-token") {
        return Some(format!("<d:sync-token>{}</d:sync-token>", escape(token)));
    }
    if p.is(CS, "getctag") {
        return Some(format!("<cs:getctag>{}</cs:getctag>", escape(token)));
    }
    if p.is(DAV, "current-user-privilege-set") {
        return Some(privileges(c.writable));
    }
    if p.is(DAV, "supported-report-set") {
        let reports = if calendar {
            [
                "c:calendar-query",
                "c:calendar-multiget",
                "d:sync-collection",
            ]
        } else {
            [
                "card:addressbook-query",
                "card:addressbook-multiget",
                "d:sync-collection",
            ]
        };
        let mut out = String::from("<d:supported-report-set>");
        for r in reports {
            let _ = write!(
                out,
                "<d:supported-report><d:report><{r}/></d:report></d:supported-report>"
            );
        }
        out.push_str("</d:supported-report-set>");
        return Some(out);
    }
    if calendar && p.is(CALDAV, "supported-calendar-component-set") {
        let mut out = String::from("<c:supported-calendar-component-set>");
        for comp in &c.components {
            let _ = write!(out, "<c:comp name=\"{}\"/>", escape(comp));
        }
        out.push_str("</c:supported-calendar-component-set>");
        return Some(out);
    }
    if calendar && p.is(ICAL, "calendar-color") && !c.color.is_empty() {
        return Some(format!(
            "<ic:calendar-color>{}</ic:calendar-color>",
            escape(&c.color)
        ));
    }
    if calendar && p.is(CALDAV, "supported-calendar-data") {
        return Some("<c:supported-calendar-data><c:calendar-data content-type=\"text/calendar\" version=\"2.0\"/></c:supported-calendar-data>".into());
    }
    if !calendar && p.is(CARDDAV, "supported-address-data") {
        return Some("<card:supported-address-data><card:address-data-type content-type=\"text/vcard\" version=\"3.0\"/><card:address-data-type content-type=\"text/vcard\" version=\"4.0\"/></card:supported-address-data>".into());
    }
    if p.is(CALDAV, "max-resource-size") && calendar
        || p.is(CARDDAV, "max-resource-size") && !calendar
    {
        let prefix = if calendar { "c" } else { "card" };
        return Some(format!(
            "<{prefix}:max-resource-size>{MAX_BODY}</{prefix}:max-resource-size>"
        ));
    }
    None
}

fn item_path(kind: Kind, id: &str, name: &str) -> String {
    format!("{}{id}/{name}", kind.home())
}
fn collection_path(kind: Kind, id: &str) -> String {
    format!("{}{id}/", kind.home())
}

fn propfind(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let props = match asked_props(&r.body) {
        Ok(p) => p.unwrap_or_else(all_props),
        Err(response) => return Ok(response),
    };
    // Infinity isn't offered (RFC 4918 §9.1): 1 at most.
    let deep = r.depth.unwrap_or(1) >= 1;
    let mut answers = Vec::new();
    match *t {
        Target::Root | Target::Principal => {
            let (path, res) = if *t == Target::Root {
                ("/dav/", Resource::Root)
            } else {
                (PRINCIPAL, Resource::Principal)
            };
            answers.push(properties(path, &res, &props));
        }
        Target::Home(kind) => {
            answers.push(properties(kind.home(), &Resource::Home, &props));
            if deep {
                for c in repo.collections()?.iter().filter(|c| c.kind == kind) {
                    let token = repo.sync_token(&c.id)?;
                    answers.push(properties(
                        &collection_path(kind, &c.id),
                        &Resource::Collection(c, token),
                        &props,
                    ));
                }
            }
        }
        Target::Collection(kind, id) => {
            let Some(c) = collection(repo, kind, id)? else {
                return Ok(Response::status(404));
            };
            let token = repo.sync_token(id)?;
            answers.push(properties(
                &collection_path(kind, id),
                &Resource::Collection(&c, token),
                &props,
            ));
            if deep {
                for item in repo.items(id)? {
                    answers.push(properties(
                        &item_path(kind, id, &item.name),
                        &Resource::Item(kind, item.etag, None),
                        &props,
                    ));
                }
            }
        }
        Target::Item(kind, id, name) => {
            if collection(repo, kind, id)?.is_none() {
                return Ok(Response::status(404));
            }
            let Some((etag, data)) = repo.read(id, name)? else {
                return Ok(Response::status(404));
            };
            answers.push(properties(
                &item_path(kind, id, name),
                &Resource::Item(kind, etag, Some(data)),
                &props,
            ));
        }
        Target::WellKnown | Target::Nowhere => return Ok(Response::status(404)),
    }
    Ok(multistatus(&answers, ""))
}

/// The item name of an href in collection `id` of `kind`, if it is one.
fn name_in<'a>(href: &'a str, kind: Kind, id: &str) -> Option<&'a str> {
    let path = href
        .split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..]))
        .unwrap_or(href);
    let name = path
        .strip_prefix(kind.home())?
        .strip_prefix(id)?
        .strip_prefix('/')?;
    item_name_ok(name, kind).then_some(name)
}

/// A time as CalDAV's `time-range` writes it (`20261201T000000Z`).
fn utc(text: &str) -> Option<i64> {
    chrono::NaiveDateTime::parse_from_str(text.trim(), "%Y%m%dT%H%M%SZ")
        .ok()
        .map(|t| t.and_utc().timestamp())
}

/// Whether item text `text` may fall within `[start, end)`: an event that
/// does (or repeats, or has no start), and everything else (tasks, notes),
/// whose dates the query rules read in more ways than are worth telling
/// apart here. Never less than asked for.
fn within(text: &str, start: Option<i64>, end: Option<i64>) -> bool {
    if start.is_none() && end.is_none() {
        return true;
    }
    let has = |comp: &str| {
        text.lines()
            .any(|l| l.trim_end().eq_ignore_ascii_case(&format!("BEGIN:{comp}")))
    };
    if !has("VEVENT") {
        return true;
    }
    let events = crate::sync::ical::parse(text).events;
    if events.is_empty() {
        return true;
    }
    let (from, to) = (start.unwrap_or(i64::MIN), end.unwrap_or(i64::MAX));
    events.iter().any(|e| {
        let last = if e.all_day {
            e.end.max(e.start + 86_400)
        } else {
            e.end.max(e.start)
        };
        e.start == 0
            || !e.recurrence.is_empty()
            || !e.rdates.is_empty()
            || (e.start < to && (last > from || (last == e.start && e.start >= from)))
    })
}

/// Whether item text `text` holds a component the query's filter asks for
/// (`VCALENDAR`'s first `comp-filter` within, if any): time ranges and
/// other filters aren't applied, so an app may get more than it asked for,
/// never less.
fn passes(filter: Option<&str>, text: &str) -> bool {
    match filter {
        None => true,
        Some(comp) => text
            .lines()
            .any(|l| l.trim_end().eq_ignore_ascii_case(&format!("BEGIN:{comp}"))),
    }
}

fn report(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Ok(text) = std::str::from_utf8(&r.body) else {
        return Ok(Response::status(400));
    };
    let Ok(doc) = roxmltree::Document::parse(text) else {
        return Ok(Response::status(400));
    };
    let root = doc.root_element();
    let (kind, id) = match *t {
        Target::Collection(kind, id) => (kind, id),
        _ => {
            return Ok(Response::text(
                403,
                t!("sync-dav-server-report-of-collection"),
            ));
        }
    };
    if collection(repo, kind, id)?.is_none() {
        return Ok(Response::status(404));
    }
    let mut props = props_of(root);
    if props.is_empty() {
        props.push(Prop::new(DAV, "getetag"));
    }
    let wants_data = props
        .iter()
        .any(|p| p.is(CALDAV, "calendar-data") || p.is(CARDDAV, "address-data"));
    let one = |name: &str| -> Result<Option<Answer>> {
        Ok(repo.read(id, name)?.map(|(etag, data)| {
            properties(
                &item_path(kind, id, name),
                &Resource::Item(kind, etag, wants_data.then_some(data)),
                &props,
            )
        }))
    };
    let tag = (
        root.tag_name().namespace().unwrap_or(""),
        root.tag_name().name(),
    );
    match tag {
        (CALDAV, "calendar-multiget") | (CARDDAV, "addressbook-multiget") => {
            let mut answers = Vec::new();
            let mut gone = String::new();
            for h in root
                .children()
                .filter(|n| n.has_tag_name((DAV, "href")))
                .take(MAX_HREFS)
            {
                let raw = h.text().unwrap_or_default().trim();
                let decoded = percent_encoding::percent_decode_str(raw).decode_utf8_lossy();
                match name_in(&decoded, kind, id).map(one).transpose()?.flatten() {
                    Some(a) => answers.push(a),
                    None => {
                        let _ = write!(
                            gone,
                            "<d:response><d:href>{}</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>",
                            escape(raw)
                        );
                    }
                }
            }
            Ok(multistatus(&answers, &gone))
        }
        (CALDAV, "calendar-query") | (CARDDAV, "addressbook-query") => {
            // The component asked for, inside VCALENDAR's filter.
            let comp = root
                .descendants()
                .filter(|n| n.has_tag_name((CALDAV, "comp-filter")))
                .filter_map(|n| n.attribute("name"))
                .find(|n| !n.eq_ignore_ascii_case("VCALENDAR"))
                .map(str::to_ascii_uppercase);
            // The time range asked for, if any (RFC 4791 §9.9).
            let range = root
                .descendants()
                .find(|n| n.has_tag_name((CALDAV, "time-range")));
            let start = range.and_then(|n| n.attribute("start")).and_then(utc);
            let end = range.and_then(|n| n.attribute("end")).and_then(utc);
            let mut answers = Vec::new();
            for item in repo.items(id)? {
                if let Some((etag, data)) = repo.read(id, &item.name)?
                    && passes(comp.as_deref(), &data)
                    && within(&data, start, end)
                {
                    answers.push(properties(
                        &item_path(kind, id, &item.name),
                        &Resource::Item(kind, etag, wants_data.then_some(data)),
                        &props,
                    ));
                }
            }
            Ok(multistatus(&answers, ""))
        }
        (DAV, "sync-collection") => {
            let token = root
                .children()
                .find(|n| n.has_tag_name((DAV, "sync-token")))
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_owned();
            let mut answers = Vec::new();
            let mut removed = String::new();
            let now = if token.is_empty() {
                for item in repo.items(id)? {
                    if let Some(a) = one(&item.name)? {
                        answers.push(a);
                    }
                }
                repo.sync_token(id)?
            } else {
                let Some(changes) = repo.changes(id, &token)? else {
                    return Ok(Response::xml(
                        403,
                        format!(
                            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:error {NAMESPACES}><d:valid-sync-token/></d:error>"
                        ),
                    ));
                };
                for name in &changes.changed {
                    if let Some(a) = one(name)? {
                        answers.push(a);
                    }
                }
                for name in &changes.removed {
                    let _ = write!(
                        removed,
                        "<d:response><d:href>{}</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>",
                        href(&item_path(kind, id, name))
                    );
                }
                changes.token
            };
            let tail = format!("{removed}<d:sync-token>{}</d:sync-token>", escape(&now));
            Ok(multistatus(&answers, &tail))
        }
        _ => Ok(Response::text(
            403,
            t!("sync-dav-server-report-not-offered"),
        )),
    }
}
