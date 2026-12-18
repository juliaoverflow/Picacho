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
//!   one item each;
//! - `/dav/principals/`: the apps as principals (RFC 3744), and Picacho's
//!   user owning every collection (`OWNER`);
//! - `/dav/inbox/`, `/dav/outbox/`: the scheduling inbox (always empty)
//!   and outbox (free/busy, RFC 6638 §5);
//! - `/dav/attachments/<id>/<file>`: files kept for items (RFC 8607).
//!
//! Methods: OPTIONS, PROPFIND (depth 0 and 1, `prop`, `allprop` and
//! `propname`), REPORT (`calendar-query` and `addressbook-query` with
//! their filters, the multigets, `sync-collection`, RFC 6578, each with
//! its `limit`; `free-busy-query`, `busy`; RFC 3744's principal reports),
//! GET/HEAD, PUT and DELETE with `If-Match`/`If-None-Match`, `If` and
//! `If-Schedule-Tag-Match`, MKCALENDAR and extended MKCOL, PROPPATCH
//! (`props`), COPY, MOVE, BIND, UNBIND and REBIND (`moves`), LOCK and
//! UNLOCK (`locks`), ACL and resource sharing (`acl`), POST for
//! `add-member`, free/busy and managed attachments (`post`). Items are
//! given and taken as jCal, xCal, jCard and xCard too, and `Prefer` is
//! read (`negotiate`); what apps write is scheduled (`schedule`, RFC
//! 6638) where the repository sends invitations. Everything a request
//! carries is bounded (`MAX_*`).
use anyhow::Result;
use std::fmt::Write as _;

mod acl;
mod busy;
mod filter;
pub mod http;
pub mod locks;
mod moves;
mod negotiate;
mod post;
mod props;
pub mod schedule;
#[cfg(test)]
mod tests;

pub use post::{managed_ids, new_attachment_id};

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
/// The longest sync token read from a request.
pub const MAX_TOKEN: usize = 2048;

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
    /// Where Picacho lists it, served as Apple's `calendar-order` so
    /// apps list calendars alike.
    pub order: Option<u32>,
    /// What it's for (`calendar-description`, `addressbook-description`);
    /// empty where nothing says.
    pub description: String,
    /// A calendar's time zone, an IANA name (`calendar-timezone`); empty
    /// where it has none.
    pub timezone: String,
    /// A calendar left out of its owner's free/busy (RFC 6638 §9.1
    /// `schedule-calendar-transp`).
    pub transparent: bool,
}

/// How much room a collection's items take and how much more there is
/// (RFC 4331), in octets; `available` None where it isn't known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quota {
    pub used: u64,
    pub available: Option<u64>,
}

/// A scheduling message an app's change sends (RFC 6638 §3.2): its iTIP
/// method (REQUEST, CANCEL, REPLY), the calendar user it's from (one of
/// `addresses`), whom it's to (addresses, `mailto:` left out), and its
/// iCalendar text, METHOD in it (RFC 5546).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outgoing {
    pub method: String,
    pub from: String,
    pub to: Vec<String>,
    pub text: String,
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

/// A change refused for want of room: more properties, bindings or files
/// than are kept (507).
#[derive(Debug)]
pub struct Full(pub String);
impl std::fmt::Display for Full {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Full {}

/// A property an app set that's kept as it gave it (RFC 4918 §4).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DeadProp {
    pub ns: String,
    pub name: String,
    /// Its content as XML, each element declaring its own namespace.
    pub value: String,
}

/// What another app may do in a collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    ReadWrite,
}

/// An app, as a principal (`/dav/principals/<user>/`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Principal {
    pub user: String,
    pub name: String,
}

/// Another app's access to a collection; None: none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub user: String,
    pub access: Option<Access>,
}

/// Where an item is bound (RFC 5842): what it is, whichever path it's
/// reached by, and every collection and name it's at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    pub resource_id: String,
    pub parents: Vec<(String, String)>,
}

/// A file kept for an item of `collection` (RFC 8607).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub collection: String,
    pub file: String,
    pub media_type: String,
    pub data: Vec<u8>,
}

/// When one attendee is busy; `busy` None where that isn't known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Busy {
    pub attendee: String,
    pub busy: Option<Vec<(i64, i64)>>,
    pub away: Vec<(i64, i64)>,
}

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
    /// Every item of `collection` with its text, as `items` and `read`
    /// give them.
    fn contents(&self, collection: &str) -> Result<Vec<(Listed, String)>> {
        let mut out = Vec::new();
        for item in self.items(collection)? {
            if let Some((etag, text)) = self.read(collection, &item.name)? {
                out.push((
                    Listed {
                        name: item.name,
                        etag,
                    },
                    text,
                ));
            }
        }
        Ok(out)
    }
    /// The room `collection` takes and has left, where it's known.
    fn quota(&self, collection: &str) -> Result<Option<Quota>> {
        let _ = collection;
        Ok(None)
    }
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
    /// The locks taken (LOCK), shared by every request to the server.
    fn locks(&self) -> &locks::Locks;
    /// Who's asking: the app's user name, its principal's segment.
    fn me(&self) -> &str {
        ""
    }
    /// Renames collection `collection` and changes its colour (PROPPATCH
    /// of `displayname`, `calendar-color`), each where given.
    fn retitle(&self, collection: &str, name: Option<&str>, color: Option<&str>) -> Result<()> {
        let _ = (collection, name, color);
        Err(Forbidden(t!("sync-dav-server-collections-made-elsewhere").to_owned()).into())
    }
    /// The dead properties of a collection (`name` None) or an item.
    fn dead_props(&self, collection: &str, name: Option<&str>) -> Result<Vec<DeadProp>> {
        let _ = (collection, name);
        Ok(Vec::new())
    }
    /// Replaces them; refused with `Forbidden` or `Full`.
    fn set_dead_props(
        &self,
        collection: &str,
        name: Option<&str>,
        props: Vec<DeadProp>,
    ) -> Result<()> {
        let _ = (collection, name);
        if props.is_empty() {
            return Ok(());
        }
        Err(Forbidden(t!("sync-dav-server-not-kept").to_owned()).into())
    }
    /// Writes `text`, a copy of an item of collection `from` (COPY), as
    /// `write` does; a copy that can't keep its UID where it goes is given
    /// one of its own.
    fn write_copy(
        &self,
        from: &str,
        collection: &str,
        name: &str,
        text: &str,
        when: &Condition,
    ) -> Result<String> {
        let _ = from;
        self.write(collection, name, text, when)
    }
    /// Moves item `from_name` of `from` to `name` in `collection` (MOVE,
    /// REBIND): its new ETag.
    fn relocate(
        &self,
        from: &str,
        from_name: &str,
        collection: &str,
        name: &str,
        when: &Condition,
    ) -> Result<String> {
        let (etag, text) = self
            .read(from, from_name)?
            .ok_or_else(|| Invalid(t!("sync-dav-server-gone").to_owned()))?;
        let made = self.write(collection, name, &text, when)?;
        self.remove(from, from_name, Some(&etag))?;
        Ok(made)
    }
    /// Binds item `from_name` of `from` into `collection` as `name` too
    /// (RFC 5842 BIND). Refused with `Forbidden` or `Full`.
    fn bind(&self, collection: &str, name: &str, from: &str, from_name: &str) -> Result<()> {
        let _ = (collection, name, from, from_name);
        Err(Forbidden(t!("sync-dav-server-not-bound").to_owned()).into())
    }
    /// Where an item is bound, where the repository keeps bindings.
    fn bound(&self, collection: &str, name: &str) -> Result<Option<Bound>> {
        let _ = (collection, name);
        Ok(None)
    }
    /// The other apps, as principals; none where they aren't shown.
    fn principals(&self) -> Result<Vec<Principal>> {
        Ok(Vec::new())
    }
    /// Whether this app may share collections with other apps.
    fn may_share(&self) -> bool {
        false
    }
    /// The other apps that may see collection `collection`, and how.
    fn grants(&self, collection: &str) -> Result<Vec<Grant>> {
        let _ = collection;
        Ok(Vec::new())
    }
    /// Gives each app named its access to `collection` (None: none).
    fn grant(&self, collection: &str, grants: &[Grant]) -> Result<()> {
        let _ = (collection, grants);
        Err(Forbidden(t!("sync-dav-server-sharing-off").to_owned()).into())
    }
    /// The calendar user's addresses (`mailto:` left out).
    fn addresses(&self) -> Vec<String> {
        Vec::new()
    }
    /// The calendar user's availability (RFC 7953 VAVAILABILITY), as a
    /// VCALENDAR: `calendar-availability`, counted in their free/busy.
    fn availability(&self) -> Option<String> {
        None
    }
    /// Whether what apps write is scheduled: invitations, cancellations
    /// and answers sent with `deliver` (RFC 6638 implicit scheduling).
    fn schedules(&self) -> bool {
        false
    }
    /// Sends `message`, about an item of `collection`: each recipient's
    /// SCHEDULE-STATUS code (`schedule::SENT`, `FAILED`, `INVALID`).
    fn deliver(&self, collection: &str, message: &Outgoing) -> Result<Vec<(String, String)>> {
        let _ = (collection, message);
        Ok(Vec::new())
    }
    /// When `attendees` are busy from `from` to `to`, asked as `organizer`
    /// (one of `addresses`).
    fn free_busy(
        &self,
        organizer: &str,
        attendees: &[String],
        from: i64,
        to: i64,
    ) -> Result<Vec<Busy>> {
        let _ = (organizer, attendees, from, to);
        Err(Forbidden(t!("sync-dav-server-no-free-busy").to_owned()).into())
    }
    /// Keeps a file for item `name` of `collection`: its id (a MANAGED-ID).
    /// Refused with `Forbidden` or `Full`.
    fn put_attachment(
        &self,
        collection: &str,
        name: &str,
        file: &str,
        media_type: &str,
        data: &[u8],
    ) -> Result<String> {
        let _ = (collection, name, file, media_type, data);
        Err(Forbidden(t!("sync-dav-server-no-attachments").to_owned()).into())
    }
    /// A file kept, if this app sees its collection.
    fn attachment(&self, id: &str) -> Result<Option<Attachment>> {
        let _ = id;
        Ok(None)
    }
    /// Forgets a file kept.
    fn drop_attachment(&self, id: &str) -> Result<()> {
        let _ = id;
        Ok(())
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
    /// The query, as sent (`action=attachment-add&rid=…`, `add-member`).
    pub query: String,
    /// `Host`, for absolute URLs (managed attachments').
    pub host: Option<String>,
    pub content_type: Option<String>,
    pub content_disposition: Option<String>,
    /// `Destination` (COPY, MOVE): a URL or a path, as sent.
    pub destination: Option<String>,
    /// `Overwrite` (`T` where not said).
    pub overwrite: Option<String>,
    /// `If` (RFC 4918 §10.4).
    pub if_header: Option<String>,
    pub lock_token: Option<String>,
    pub timeout: Option<String>,
    /// `Accept`, for an item's form (`negotiate`).
    pub accept: Option<String>,
    /// `Prefer` (RFC 8144), every one sent, and `Brief`.
    pub prefer: Option<String>,
    pub brief: Option<String>,
    /// `Schedule-Reply` and `If-Schedule-Tag-Match` (RFC 6638 §8).
    pub schedule_reply: Option<String>,
    pub if_schedule_tag_match: Option<String>,
}

impl Request {
    /// Whether `Overwrite` lets a change replace what's at its destination.
    fn overwrites(&self) -> bool {
        !self
            .overwrite
            .as_deref()
            .is_some_and(|o| o.trim().eq_ignore_ascii_case("F"))
    }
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
    /// `/dav/principals/`, and one principal in it.
    Principals,
    PrincipalOf(&'a str),
    Inbox,
    Outbox,
    /// A file kept, by id.
    Attachment(&'a str),
    Nowhere,
}

impl Target<'_> {
    /// Its path as the server writes it, for those that are resources.
    fn path(&self) -> Option<String> {
        Some(match *self {
            Target::Root => "/dav/".into(),
            Target::Principal => PRINCIPAL.into(),
            Target::Home(kind) => kind.home().into(),
            Target::Collection(kind, id) => collection_path(kind, id),
            Target::Item(kind, id, name) => item_path(kind, id, name),
            Target::Principals => PRINCIPALS.into(),
            Target::PrincipalOf(user) => format!("{PRINCIPALS}{user}/"),
            Target::Inbox => INBOX.into(),
            Target::Outbox => OUTBOX.into(),
            Target::Attachment(_) | Target::WellKnown | Target::Nowhere => return None,
        })
    }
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
        ["principals"] => Target::Principals,
        ["principals", user] if acl::user_ok(user) => Target::PrincipalOf(user),
        ["inbox"] => Target::Inbox,
        ["outbox"] => Target::Outbox,
        ["attachments", id, file] if post::attachment_id_ok(id) && !file.is_empty() => {
            Target::Attachment(id)
        }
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
    if let Some(f) = e.downcast_ref::<Full>() {
        return Response::text(507, &f.0);
    }
    Response::text(500, &format!("{e:#}"))
}

/// An error body (RFC 4918 §16): `inner`, the precondition's element.
fn refused(status: u16, inner: &str) -> Response {
    Response::xml(
        status,
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:error {NAMESPACES}>{inner}</d:error>"
        ),
    )
}

/// The methods the server answers. A collection already there isn't made
/// again: `ALLOW_MADE` is said where MKCALENDAR or MKCOL is refused so.
const ALLOW: &str = "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, PROPPATCH, REPORT, MKCALENDAR, MKCOL, COPY, MOVE, LOCK, UNLOCK, BIND, UNBIND, REBIND, ACL, POST";
const ALLOW_MADE: &str = "OPTIONS, GET, HEAD, PUT, DELETE, PROPFIND, PROPPATCH, REPORT, COPY, MOVE, LOCK, UNLOCK, BIND, UNBIND, REBIND, ACL, POST";
/// The compliance classes (RFC 4918 §18, RFC 3744 §7.2, RFC 4791 §5.1,
/// RFC 6352 §6.1, RFC 5689 §3, RFC 5842 §8.1, RFC 8607 §3.1,
/// draft-pot-webdav-resource-sharing §5.1, CalendarServer's and
/// Nextcloud's sharing).
const DAV_CLASSES: &str = "1, 2, 3, access-control, calendar-access, addressbook, extended-mkcol, bind, calendar-managed-attachments, resource-sharing, calendarserver-sharing, oc-resource-sharing";
/// Said besides where what apps write is scheduled (RFC 6638 §2).
const AUTO_SCHEDULE: &str = "calendar-auto-schedule";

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
        "OPTIONS" => Ok(Response::status(200).header("Allow", ALLOW).header(
            "DAV",
            if repo.schedules() {
                format!("{DAV_CLASSES}, {AUTO_SCHEDULE}")
            } else {
                DAV_CLASSES.to_owned()
            },
        )),
        "PROPFIND" => propfind(repo, r, &t),
        "PROPPATCH" => props::proppatch(repo, r, &t),
        "REPORT" => report(repo, r, &t),
        "GET" | "HEAD" if matches!(t, Target::Attachment(_)) => post::download(repo, r, &t),
        "GET" | "HEAD" => get(repo, r, &t),
        "PUT" => put(repo, r, &t),
        "DELETE" => delete(repo, r, &t),
        "MKCALENDAR" | "MKCOL" => make(repo, r, &t),
        "COPY" | "MOVE" => moves::copy_or_move(repo, r, &t),
        "BIND" => moves::bind(repo, r, &t),
        "UNBIND" => moves::unbind(repo, r, &t),
        "REBIND" => moves::rebind(repo, r, &t),
        "LOCK" => locks::lock(repo, r, &t),
        "UNLOCK" => locks::unlock(repo, r, &t),
        "ACL" => acl::acl(repo, r, &t),
        "POST" => post::post(repo, r, &t),
        _ => Ok(Response::status(405).header("Allow", ALLOW)),
    }
}

/// The body as UTF-8 XML, or the 400 it's answered with.
fn xml_body(r: &Request) -> Result<roxmltree::Document<'_>, Response> {
    let text = std::str::from_utf8(&r.body).map_err(|_| Response::status(400))?;
    // roxmltree refuses DTDs (and so entities) unless told otherwise.
    roxmltree::Document::parse(text).map_err(|_| Response::status(400))
}

/// The path of an href (a URL of this server's, or a path), decoded.
fn path_of(href: &str) -> String {
    let href = href.trim();
    let path = href
        .split_once("://")
        .map(|(_, rest)| rest.find('/').map_or("/", |at| &rest[at..]))
        .unwrap_or(href);
    let path = path.split(['?', '#']).next().unwrap_or_default();
    percent_encoding::percent_decode_str(path)
        .decode_utf8_lossy()
        .into_owned()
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
        return Ok(Response::status(405).header("Allow", ALLOW_MADE));
    };
    if !segment_ok(id) {
        return Ok(Response::status(403));
    }
    if collection(repo, kind, id)?.is_some() {
        return Ok(Response::status(405).header("Allow", ALLOW_MADE));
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
    let tag = scheduling_tag(repo, kind, &text);
    let form = negotiate::accepted(r.accept.as_deref(), kind);
    let (form, body) = match form.write(kind, &text) {
        Ok(b) => (form, b),
        Err(_) => (negotiate::Wanted::TEXT, text),
    };
    let mut response = Response {
        status: 200,
        headers: vec![
            ("Content-Type", form.content_type(kind)),
            ("ETag", etag),
            ("Vary", "Accept".into()),
        ],
        body: if r.method == "HEAD" {
            Vec::new()
        } else {
            body.into_bytes()
        },
    };
    if let Some(tag) = tag {
        response = response.header("Schedule-Tag", tag);
    }
    Ok(response)
}

/// An item's Schedule-Tag (RFC 6638 §3.2.10), where it's a scheduling
/// object and what apps write is scheduled.
fn scheduling_tag(repo: &dyn Repository, kind: Kind, text: &str) -> Option<String> {
    (kind == Kind::Calendar && repo.schedules())
        .then(|| schedule::tag(text))
        .flatten()
}

/// The text a PUT's body gives, in the form its `Content-Type` says; Err:
/// the answer refusing it.
fn put_text(r: &Request, kind: Kind) -> Result<String, Response> {
    let Ok(raw) = std::str::from_utf8(&r.body) else {
        return Err(Response::text(415, t!("sync-dav-server-utf8")));
    };
    let other = match kind {
        Kind::Calendar => Kind::AddressBook,
        Kind::AddressBook => Kind::Calendar,
    };
    let form = match r.content_type.as_deref() {
        Some(ct) => match negotiate::Form::of(ct, kind) {
            Some(f) => f,
            None if negotiate::Form::of(ct, other).is_some() => {
                return Err(Response::text(415, t!("sync-dav-server-wrong-kind")));
            }
            // Other types (`application/octet-stream`): as text, which must
            // then begin as the kind's.
            None => negotiate::Form::Text,
        },
        None => negotiate::Form::Text,
    };
    form.read(kind, raw).map_err(|_| match kind {
        Kind::Calendar => refused(400, "<c:valid-calendar-data/>"),
        Kind::AddressBook => refused(400, "<card:valid-address-data/>"),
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
    let text = match put_text(r, kind) {
        Ok(t) => t,
        Err(refusal) => return Ok(refusal),
    };
    let text = text.as_str();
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
    let before = repo.read(id, name)?;
    let existed = before.is_some();
    // `If-Match: *`: only over one there.
    if r.if_match.as_deref().map(str::trim) == Some("*") && !existed {
        return Ok(Response::status(412));
    }
    let before_text = before.map(|(_, t)| t);
    if !schedule::tag_matches(repo, r, before_text.as_deref()) {
        return Ok(Response::status(412));
    }
    if kind == Kind::Calendar
        && let Some(b) = &before_text
        && !schedule::attendee_may_write(repo, b, text)
    {
        return Ok(refused(
            403,
            "<c:allowed-attendee-scheduling-object-change/>",
        ));
    }
    let change = if existed {
        locks::Change::Resource(item_path(kind, id, name))
    } else {
        locks::Change::Member(collection_path(kind, id), item_path(kind, id, name))
    };
    if let Some(refusal) = locks::guard(repo, r, t, &[change])? {
        return Ok(refusal);
    }
    let (plan, kept) = if kind == Kind::Calendar {
        match schedule::before_write(repo, before_text.as_deref(), text) {
            Ok(p) => p,
            Err(refusal) => return Ok(refusal),
        }
    } else {
        (None, text.to_owned())
    };
    let mut etag = repo.write(id, name, &kept, &when)?;
    if let Some(plan) = &plan {
        etag = schedule::send(repo, id, name, plan, text, etag)?;
    }
    let prefer = negotiate::Prefer::of(r);
    // What was kept is read back where it's asked for, or its
    // Schedule-Tag is due (RFC 6638 §8.3).
    let stored = if prefer.representation || scheduling_tag(repo, kind, &kept).is_some() {
        repo.read(id, name)?
            .filter(|(e, _)| *e == etag)
            .map(|(_, t)| t)
    } else {
        None
    };
    let mut response =
        Response::status(if existed { 204 } else { 201 }).header("ETag", etag.clone());
    if let Some(tag) = stored
        .as_deref()
        .and_then(|s| scheduling_tag(repo, kind, s))
    {
        response = response.header("Schedule-Tag", tag);
    }
    if let Some(stored) = stored.filter(|_| prefer.representation) {
        // RFC 8144 §2.2: the item as kept, in the form asked for, else
        // the one it was given in.
        let form = match (&r.accept, &r.content_type) {
            (Some(a), _) => negotiate::accepted(Some(a), kind),
            (None, Some(ct)) => negotiate::accepted(Some(ct), kind),
            (None, None) => negotiate::Wanted::TEXT,
        };
        let (form, body) = match form.write(kind, &stored) {
            Ok(b) => (form, b),
            Err(_) => (negotiate::Wanted::TEXT, stored),
        };
        response.status = if existed { 200 } else { 201 };
        response.body = body.into_bytes();
        response = response
            .header("Content-Type", form.content_type(kind))
            .header("Content-Location", item_path(kind, id, name));
        response = negotiate::Prefer::applied(response, &["return=representation"]);
    }
    Ok(response)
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
    let Some((_, text)) = repo.read(id, name)? else {
        return Ok(Response::status(404));
    };
    if !schedule::tag_matches(repo, r, Some(&text)) {
        return Ok(Response::status(412));
    }
    let path = item_path(kind, id, name);
    let change = locks::Change::Member(collection_path(kind, id), path.clone());
    if let Some(refusal) = locks::guard(repo, r, t, &[change])? {
        return Ok(refusal);
    }
    // A binding taken away leaves the item where it's bound besides.
    let scheduled = kind == Kind::Calendar && repo.schedules();
    let bound_elsewhere = scheduled && repo.bound(id, name)?.is_some_and(|b| b.parents.len() > 1);
    let if_match = r.if_match.as_deref().map(str::trim).filter(|m| *m != "*");
    repo.remove(id, name, if_match)?;
    repo.locks().release_under(&path);
    // Told once it's gone: a removal refused tells no one.
    if scheduled && !bound_elsewhere {
        schedule::on_delete(repo, Some(r), id, &text)?;
    }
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

/// What a PROPFIND asks for (RFC 4918 §9.1).
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    /// `allprop` (and no body at all), with those its `include` names.
    All(Vec<Prop>),
    /// `propname`: which properties there are, without their values.
    Names,
    Props(Vec<Prop>),
}

/// What a PROPFIND body asks for, and the forms its `calendar-data` and
/// `address-data` ask items in.
fn asked(body: &[u8]) -> Result<(Asked, negotiate::Wanted, negotiate::Wanted), Response> {
    use negotiate::Wanted;
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok((Asked::All(Vec::new()), Wanted::TEXT, Wanted::TEXT));
    }
    let text = std::str::from_utf8(body).map_err(|_| Response::status(400))?;
    let doc = roxmltree::Document::parse(text).map_err(|_| Response::status(400))?;
    let root = doc.root_element();
    if root.children().any(|n| n.has_tag_name((DAV, "propname"))) {
        return Ok((Asked::Names, Wanted::TEXT, Wanted::TEXT));
    }
    if root.children().any(|n| n.has_tag_name((DAV, "allprop"))) {
        let include = root
            .children()
            .find(|n| n.has_tag_name((DAV, "include")))
            .map(|n| {
                n.children()
                    .filter(|c| c.is_element())
                    .take(MAX_PROPS)
                    .map(|c| Prop::new(c.tag_name().namespace().unwrap_or(""), c.tag_name().name()))
                    .collect()
            })
            .unwrap_or_default();
        return Ok((Asked::All(include), Wanted::TEXT, Wanted::TEXT));
    }
    let calendar = negotiate::asked_form(
        negotiate::data_element(root, Kind::Calendar),
        Kind::Calendar,
    )?;
    let card = negotiate::asked_form(
        negotiate::data_element(root, Kind::AddressBook),
        Kind::AddressBook,
    )?;
    Ok((Asked::Props(props_of(root)), calendar, card))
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

/// Every property the server works out somewhere, for `propname`: each
/// resource names those it has. `calendar-data` and `address-data` aren't
/// properties (RFC 4791 §9.6, RFC 6352 §10.4), so they're left out.
const KNOWN: &[(&str, &str)] = &[
    (DAV, "resourcetype"),
    (DAV, "displayname"),
    (DAV, "getetag"),
    (DAV, "getcontenttype"),
    (DAV, "current-user-principal"),
    (DAV, "principal-URL"),
    (DAV, "current-user-privilege-set"),
    (DAV, "supported-report-set"),
    (DAV, "sync-token"),
    (DAV, "add-member"),
    (DAV, "lockdiscovery"),
    (DAV, "supportedlock"),
    (DAV, "owner"),
    (DAV, "acl"),
    (DAV, "acl-restrictions"),
    (DAV, "inherited-acl-set"),
    (DAV, "supported-privilege-set"),
    (DAV, "principal-collection-set"),
    (DAV, "alternate-URI-set"),
    (DAV, "group-membership"),
    (DAV, "invite"),
    (DAV, "share-access"),
    (DAV, "share-resource-uri"),
    (DAV, "resource-id"),
    (DAV, "parent-set"),
    (DAV, "quota-available-bytes"),
    (DAV, "quota-used-bytes"),
    (CS, "getctag"),
    (ICAL, "calendar-color"),
    (ICAL, "calendar-order"),
    (CALDAV, "calendar-home-set"),
    (CALDAV, "calendar-description"),
    (CALDAV, "calendar-timezone"),
    (CALDAV, "calendar-timezone-id"),
    (CALDAV, "supported-calendar-component-set"),
    (CALDAV, "supported-calendar-data"),
    (CALDAV, "max-resource-size"),
    (CALDAV, "schedule-inbox-URL"),
    (CALDAV, "schedule-outbox-URL"),
    (CALDAV, "schedule-default-calendar-URL"),
    (CALDAV, "schedule-calendar-transp"),
    (CALDAV, "calendar-availability"),
    (CALDAV, "schedule-tag"),
    (CALDAV, "calendar-user-address-set"),
    (CALDAV, "calendar-user-type"),
    (CALDAV, "managed-attachments-server-URL"),
    (CALDAV, "max-attachment-size"),
    (CALDAV, "max-attachments-per-resource"),
    (CARDDAV, "addressbook-home-set"),
    (CARDDAV, "addressbook-description"),
    (CARDDAV, "supported-address-data"),
    (CARDDAV, "max-resource-size"),
];

/// A property's name alone, as `propname` and not-found propstats give it.
fn empty_element(i: usize, p: &Prop) -> String {
    format!("<x{i}:{} xmlns:x{i}=\"{}\"/>", p.name, escape(&p.ns))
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
        // A response needs a propstat: with nothing found and the rest
        // left out (`return=minimal`), an empty one (RFC 8144 §2.1).
        if !self.found.is_empty() || self.missing.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for f in &self.found {
                out.push_str(f);
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>");
        }
        if !self.missing.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for (i, p) in self.missing.iter().enumerate() {
                out.push_str(&empty_element(i, p));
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
    Principals,
    /// Another app's principal.
    Other(Principal),
    /// Picacho's user, who owns every collection.
    Owner,
    Inbox,
    Outbox,
}

/// Whom properties are asked for; whether `allprop` asked (dead
/// properties are given then too), or `propname` (names alone); and
/// whether those not found are left out (`return=minimal`).
struct Asking<'a> {
    repo: &'a dyn Repository,
    all: bool,
    names: bool,
    minimal: bool,
}

impl<'a> Asking<'a> {
    fn new(repo: &'a dyn Repository, minimal: bool) -> Self {
        Asking {
            repo,
            all: false,
            names: false,
            minimal,
        }
    }
}

/// `props` of `resource` at `path`, sorted into found and not.
fn properties(asking: &Asking, path: &str, resource: &Resource, props: &[Prop]) -> Answer {
    let mut found = Vec::new();
    let mut missing = Vec::new();
    let mut dead: Option<Vec<DeadProp>> = None;
    let mut dead_of = || -> Vec<DeadProp> {
        dead.get_or_insert_with(|| props::dead_at(asking.repo, path))
            .clone()
    };
    let known: Vec<Prop>;
    let props = if asking.names {
        known = KNOWN.iter().map(|(ns, n)| Prop::new(ns, n)).collect();
        &known
    } else {
        props
    };
    for p in props {
        // What an app set wins over what's worked out where it may be set
        // (`calendar-order`, an item's `displayname`).
        let given = extra(asking.repo, path, resource, p).or_else(|| {
            (!props::protected(p))
                .then(|| {
                    dead_of()
                        .iter()
                        .find(|d| d.ns == p.ns && d.name == p.name)
                        .map(props::dead_xml)
                })
                .flatten()
        });
        match given.or_else(|| value(resource, p)) {
            Some(_) if asking.names => found.push(empty_element(found.len(), p)),
            Some(v) => found.push(v),
            None if asking.names || asking.minimal => {}
            None => missing.push(p.clone()),
        }
    }
    if asking.all || asking.names {
        for d in dead_of() {
            if props.iter().any(|p| p.is(&d.ns, &d.name)) {
                continue;
            }
            if asking.names {
                found.push(empty_element(found.len(), &Prop::new(&d.ns, &d.name)));
            } else {
                found.push(props::dead_xml(&d));
            }
        }
    }
    Answer {
        href: path.to_owned(),
        found,
        missing,
    }
}

/// Properties of what the method modules add: locks, access, bindings,
/// scheduling and attachments. Asked before `value`, so they can answer
/// in its place.
fn extra(repo: &dyn Repository, path: &str, resource: &Resource, p: &Prop) -> Option<String> {
    locks::value(repo, path, resource, p)
        .or_else(|| acl::value(repo, path, resource, p))
        .or_else(|| moves::value(repo, path, resource, p))
        .or_else(|| post::value(repo, path, resource, p))
        .or_else(|| schedule::value(repo, path, resource, p))
        .or_else(|| quota_value(repo, path, resource, p))
}

/// RFC 4331's `quota-used-bytes` and `quota-available-bytes` of a
/// collection, where the repository knows them; of a home, its
/// collections' put together (the room left is the same device's).
fn quota_value(repo: &dyn Repository, path: &str, resource: &Resource, p: &Prop) -> Option<String> {
    if p.ns != DAV
        || !matches!(
            p.name.as_str(),
            "quota-used-bytes" | "quota-available-bytes"
        )
    {
        return None;
    }
    let q = match resource {
        Resource::Collection(c, _) => repo.quota(&c.id).ok()??,
        Resource::Home => {
            let Target::Home(kind) = target(path) else {
                return None;
            };
            let mut total = Quota {
                used: 0,
                available: None,
            };
            let mut known = false;
            for c in repo.collections().ok()?.iter().filter(|c| c.kind == kind) {
                let Ok(Some(q)) = repo.quota(&c.id) else {
                    continue;
                };
                known = true;
                total.used = total.used.saturating_add(q.used);
                total.available = total.available.max(q.available);
            }
            if !known {
                return None;
            }
            total
        }
        _ => return None,
    };
    let n = if p.name == "quota-used-bytes" {
        q.used
    } else {
        q.available?
    };
    Some(format!("<d:{0}>{n}</d:{0}>", p.name))
}

const PRINCIPAL: &str = "/dav/principal/";
const PRINCIPALS: &str = "/dav/principals/";
const INBOX: &str = "/dav/inbox/";
const OUTBOX: &str = "/dav/outbox/";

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
    if p.is(DAV, "principal-URL")
        && !matches!(
            resource,
            Resource::Item(..) | Resource::Other(_) | Resource::Owner | Resource::Principals
        )
    {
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
        Resource::Principals
        | Resource::Other(_)
        | Resource::Owner
        | Resource::Inbox
        | Resource::Outbox => None,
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
    if calendar
        && p.is(ICAL, "calendar-order")
        && let Some(order) = c.order
    {
        return Some(format!("<ic:calendar-order>{order}</ic:calendar-order>"));
    }
    if calendar && p.is(CALDAV, "supported-calendar-data")
        || !calendar && p.is(CARDDAV, "supported-address-data")
    {
        return Some(negotiate::supported(c.kind));
    }
    if !c.description.is_empty()
        && (calendar && p.is(CALDAV, "calendar-description")
            || !calendar && p.is(CARDDAV, "addressbook-description"))
    {
        let (prefix, name) = if calendar {
            ("c", "calendar-description")
        } else {
            ("card", "addressbook-description")
        };
        return Some(format!(
            "<{prefix}:{name}>{}</{prefix}:{name}>",
            escape(&c.description)
        ));
    }
    if calendar && !c.timezone.is_empty() {
        if p.is(CALDAV, "calendar-timezone-id") {
            return Some(format!(
                "<c:calendar-timezone-id>{}</c:calendar-timezone-id>",
                escape(&c.timezone)
            ));
        }
        if p.is(CALDAV, "calendar-timezone") {
            return calendar_timezone(&c.timezone).map(|text| {
                format!(
                    "<c:calendar-timezone>{}</c:calendar-timezone>",
                    escape(&text)
                )
            });
        }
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

/// The years a calendar's VTIMEZONE spells out past this one: later years
/// go on by the last one's rules (yearly RRULEs).
const ZONE_YEARS: i32 = 1;

/// `calendar-timezone` (RFC 4791 §5.2.2): a VCALENDAR holding zone
/// `tzid`'s VTIMEZONE, from last year on.
fn calendar_timezone(tzid: &str) -> Option<String> {
    use chrono::Datelike;
    let year = chrono::Utc::now().year();
    let zone = crate::sync::ical::vtimezone(tzid, year - 1..=year + ZONE_YEARS)?;
    let zone = zone.trim_end_matches(['\r', '\n']);
    Some(format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Pinal Technologies//Picacho//EN\r\n{zone}\r\nEND:VCALENDAR\r\n"
    ))
}

fn item_path(kind: Kind, id: &str, name: &str) -> String {
    format!("{}{id}/{name}", kind.home())
}
fn collection_path(kind: Kind, id: &str) -> String {
    format!("{}{id}/", kind.home())
}

/// Whether `props` asks for an item's data: `calendar-data` or
/// `address-data`.
fn wants_data(props: &[Prop]) -> bool {
    props
        .iter()
        .any(|p| p.is(CALDAV, "calendar-data") || p.is(CARDDAV, "address-data"))
}

/// Item text `text` of `kind` in `form`, as `calendar-data` or
/// `address-data` gives it; as kept where it can't be turned into that.
fn data_in(form: negotiate::Wanted, kind: Kind, text: String) -> String {
    if form == negotiate::Wanted::TEXT {
        return text;
    }
    form.write(kind, &text).unwrap_or(text)
}

fn propfind(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let (asked, calendar_form, card_form) = match asked(&r.body) {
        Ok(a) => a,
        Err(response) => return Ok(response),
    };
    let prefer = negotiate::Prefer::of(r);
    let mut asking = Asking::new(repo, prefer.minimal);
    let props = match asked {
        Asked::All(include) => {
            asking.all = true;
            let mut all = all_props();
            all.extend(include.into_iter().filter(|p| !all_props().contains(p)));
            all
        }
        Asked::Names => {
            asking.names = true;
            Vec::new()
        }
        Asked::Props(p) => p,
    };
    let form = |kind: Kind| match kind {
        Kind::Calendar => calendar_form,
        Kind::AddressBook => card_form,
    };
    let data = !asking.names && wants_data(&props);
    let properties = |path: &str, resource: &Resource, props: &[Prop]| {
        properties(&asking, path, resource, props)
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
        Target::Principals => {
            answers.push(properties(PRINCIPALS, &Resource::Principals, &props));
            if deep {
                answers.push(properties(&acl::owner_path(), &Resource::Owner, &props));
                for p in repo.principals()? {
                    let path = acl::principal_path(&p.user);
                    answers.push(properties(&path, &Resource::Other(p), &props));
                }
            }
        }
        Target::PrincipalOf(user) => {
            let path = acl::principal_path(user);
            if user == acl::OWNER {
                answers.push(properties(&path, &Resource::Owner, &props));
            } else if user == repo.me() {
                answers.push(properties(&path, &Resource::Principal, &props));
            } else {
                let Some(p) = repo.principals()?.into_iter().find(|p| p.user == user) else {
                    return Ok(Response::status(404));
                };
                answers.push(properties(&path, &Resource::Other(p), &props));
            }
        }
        Target::Inbox => answers.push(properties(INBOX, &Resource::Inbox, &props)),
        Target::Outbox => answers.push(properties(OUTBOX, &Resource::Outbox, &props)),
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
            if deep && data {
                // Each item with its data (RFC 4791 §5.3.4's depth 1
                // listing, as clients that don't REPORT ask it).
                for (item, text) in repo.contents(id)? {
                    let data = data_in(form(kind), kind, text);
                    answers.push(properties(
                        &item_path(kind, id, &item.name),
                        &Resource::Item(kind, item.etag, Some(data)),
                        &props,
                    ));
                }
            } else if deep {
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
            let Some((etag, text)) = repo.read(id, name)? else {
                return Ok(Response::status(404));
            };
            let data = data.then(|| data_in(form(kind), kind, text));
            answers.push(properties(
                &item_path(kind, id, name),
                &Resource::Item(kind, etag, data),
                &props,
            ));
        }
        Target::Attachment(_) => return Ok(Response::status(405).header("Allow", "GET, HEAD")),
        Target::WellKnown | Target::Nowhere => return Ok(Response::status(404)),
    }
    let mut applied = Vec::new();
    if prefer.minimal && !asking.names {
        applied.push("return=minimal");
    }
    // `depth-noroot` (RFC 8144 §3.3): what's in a collection, without it.
    let listing = matches!(
        *t,
        Target::Principals | Target::Home(_) | Target::Collection(..)
    );
    if prefer.noroot && deep && listing && !answers.is_empty() {
        answers.remove(0);
        applied.push("depth-noroot");
    }
    Ok(negotiate::Prefer::applied(
        multistatus(&answers, ""),
        &applied,
    ))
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

fn report(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Ok(text) = std::str::from_utf8(&r.body) else {
        return Ok(Response::status(400));
    };
    let Ok(doc) = roxmltree::Document::parse(text) else {
        return Ok(Response::status(400));
    };
    let root = doc.root_element();
    let prefer = negotiate::Prefer::of(r);
    let minimal: &[&str] = if prefer.minimal {
        &["return=minimal"]
    } else {
        &[]
    };
    let asking = Asking::new(repo, prefer.minimal);
    if let Some(answered) = acl::report(&asking, root, t)? {
        return Ok(negotiate::Prefer::applied(answered, minimal));
    }
    let properties = |path: &str, resource: &Resource, props: &[Prop]| {
        properties(&asking, path, resource, props)
    };
    let (kind, id) = match *t {
        Target::Collection(kind, id) => (kind, id),
        _ => {
            return Ok(Response::text(
                403,
                t!("sync-dav-server-report-of-collection"),
            ));
        }
    };
    let Some(served) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    if root.has_tag_name((CALDAV, "free-busy-query")) && kind == Kind::Calendar {
        return busy::free_busy_query(repo, r, root, id, &served.timezone);
    }
    let mut props = props_of(root);
    if props.is_empty() {
        props.push(Prop::new(DAV, "getetag"));
    }
    let wants_data = wants_data(&props);
    let form = match negotiate::asked_form(negotiate::data_element(root, kind), kind) {
        Ok(f) => f,
        Err(refusal) => return Ok(refusal),
    };
    let data = |text: String| wants_data.then(|| data_in(form, kind, text));
    let one = |name: &str| -> Result<Option<Answer>> {
        Ok(repo.read(id, name)?.map(|(etag, text)| {
            properties(
                &item_path(kind, id, name),
                &Resource::Item(kind, etag, data(text)),
                &props,
            )
        }))
    };
    let tag = (
        root.tag_name().namespace().unwrap_or(""),
        root.tag_name().name(),
    );
    let answered = match tag {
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
        (CALDAV, "calendar-query") if kind == Kind::Calendar => {
            let filter = match filter::calendar(root) {
                Ok(f) => f,
                Err(refusal) => return Ok(refusal.response(true)),
            };
            let clock = match filter::Clock::of_query(root, &served.timezone) {
                Ok(c) => c,
                Err(refusal) => return Ok(refusal.response(true)),
            };
            let mut answers = Vec::new();
            for (item, text) in repo.contents(id)? {
                if filter
                    .as_ref()
                    .is_none_or(|f| filter::calendar_matches(f, &text, &clock))
                {
                    answers.push(properties(
                        &item_path(kind, id, &item.name),
                        &Resource::Item(kind, item.etag, data(text)),
                        &props,
                    ));
                }
            }
            Ok(multistatus(&answers, ""))
        }
        (CARDDAV, "addressbook-query") if kind == Kind::AddressBook => {
            let filter = match filter::card(root) {
                Ok(f) => f,
                Err(refusal) => return Ok(refusal.response(false)),
            };
            let limit = match filter::limit(root, CARDDAV) {
                Ok(l) => l.unwrap_or(usize::MAX),
                Err(response) => return Ok(response),
            };
            let mut answers = Vec::new();
            let mut tail = String::new();
            for (item, text) in repo.contents(id)? {
                if filter
                    .as_ref()
                    .is_none_or(|f| filter::card_matches(f, &text))
                {
                    // One past the limit says there were more (RFC 6352
                    // §8.6.1); nothing more is read.
                    if answers.len() == limit {
                        tail = filter::cut_short(&collection_path(kind, id));
                        break;
                    }
                    answers.push(properties(
                        &item_path(kind, id, &item.name),
                        &Resource::Item(kind, item.etag, data(text)),
                        &props,
                    ));
                }
            }
            Ok(multistatus(&answers, &tail))
        }
        (DAV, "sync-collection") => {
            let limit = match filter::limit(root, DAV) {
                Ok(l) => l,
                Err(response) => return Ok(response),
            };
            let token = root
                .children()
                .find(|n| n.has_tag_name((DAV, "sync-token")))
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim();
            let invalid = || {
                Response::xml(
                    403,
                    format!(
                        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:error {NAMESPACES}><d:valid-sync-token/></d:error>"
                    ),
                )
            };
            if token.len() > MAX_TOKEN {
                return Ok(invalid());
            }
            let resume = match Resume::read(token, kind) {
                Some(r) => r,
                None if token.starts_with(RESUME_PREFIX) => return Ok(invalid()),
                None => Resume {
                    since: token.to_owned(),
                    until: None,
                    after: None,
                },
            };
            // Every name since the token, changed or removed (true).
            let (mut names, now): (Vec<(String, bool)>, String) = if resume.since.is_empty() {
                // The token first: what changes while listing is given
                // again next time, never missed.
                let now = repo.sync_token(id)?;
                let names = repo
                    .items(id)?
                    .into_iter()
                    .map(|i| (i.name, false))
                    .collect();
                (names, now)
            } else {
                let Some(changes) = repo.changes(id, &resume.since)? else {
                    return Ok(invalid());
                };
                let names = changes
                    .changed
                    .into_iter()
                    .map(|n| (n, false))
                    .chain(changes.removed.into_iter().map(|n| (n, true)))
                    .collect();
                (names, changes.token)
            };
            names.sort_unstable();
            names.dedup_by(|a, b| a.0 == b.0);
            if let Some(after) = &resume.after {
                names.retain(|(n, _)| n > after);
            }
            let until = resume.until.clone().unwrap_or(now);
            let cut = limit.is_some_and(|l| names.len() > l);
            if let Some(l) = limit {
                names.truncate(l);
            }
            let mut answers = Vec::new();
            let mut removed = String::new();
            for (name, gone) in &names {
                if *gone {
                    let _ = write!(
                        removed,
                        "<d:response><d:href>{}</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>",
                        href(&item_path(kind, id, name))
                    );
                } else if let Some(a) = one(name)? {
                    answers.push(a);
                }
            }
            // Cut short (RFC 6578 §3.6): the token says where to go on.
            let next = match names.last() {
                Some((last, _)) if cut => {
                    removed.push_str(&filter::cut_short(&collection_path(kind, id)));
                    Resume {
                        since: resume.since,
                        until: Some(until),
                        after: Some(last.clone()),
                    }
                    .write()
                }
                _ => until,
            };
            let tail = format!("{removed}<d:sync-token>{}</d:sync-token>", escape(&next));
            Ok(multistatus(&answers, &tail))
        }
        _ => {
            return Ok(Response::text(
                403,
                t!("sync-dav-server-report-not-offered"),
            ));
        }
    };
    answered.map(|a| negotiate::Prefer::applied(a, minimal))
}

/// Where a `sync-collection` cut short by its limit goes on: the token it
/// was asked from, the token the whole answer ends at (taken when it
/// began), and the last name given. Each part answers again what changed
/// since `since` past `after`, until none is left; then `until` is given,
/// and what changed while the parts were asked is given again from it.
#[derive(Debug, PartialEq, Eq)]
struct Resume {
    since: String,
    until: Option<String>,
    after: Option<String>,
}

const RESUME_PREFIX: &str = "urn:picacho:part:";

impl Resume {
    fn write(&self) -> String {
        let text = format!(
            "{}\n{}\n{}",
            self.since,
            self.until.as_deref().unwrap_or_default(),
            self.after.as_deref().unwrap_or_default()
        );
        format!(
            "{RESUME_PREFIX}{}",
            base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, text)
        )
    }
    /// A token `write` made, for a collection of `kind`.
    fn read(token: &str, kind: Kind) -> Option<Self> {
        let encoded = token.strip_prefix(RESUME_PREFIX)?;
        if encoded.len() > MAX_TOKEN {
            return None;
        }
        let bytes =
            base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, encoded)
                .ok()?;
        let text = String::from_utf8(bytes).ok()?;
        let mut parts = text.splitn(3, '\n');
        let (since, until, after) = (parts.next()?, parts.next()?, parts.next()?);
        let printable = |s: &str| !s.chars().any(char::is_control);
        if until.is_empty()
            || since.starts_with(RESUME_PREFIX)
            || !printable(since)
            || !printable(until)
            || !item_name_ok(after, kind)
        {
            return None;
        }
        Some(Self {
            since: since.to_owned(),
            until: Some(until.to_owned()),
            after: Some(after.to_owned()),
        })
    }
}
