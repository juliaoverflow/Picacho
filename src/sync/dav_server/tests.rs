// The DAV server's protocol against a repository in memory, and its HTTP
// side on loopback: discovery as clients walk it, items read and written
// conditionally, reports, sync tokens, and who may ask.
use super::http::{Gate, basic, loopback_host, serve};
use super::*;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(super) struct Memory {
    /// collection → name → (etag, text)
    pub items: BTreeMap<String, BTreeMap<String, (String, String)>>,
    version: u64,
    /// Snapshots by token: name → etag.
    tokens: BTreeMap<String, BTreeMap<String, String>>,
    pub read_only: bool,
    made: Vec<Collection>,
    /// (collection, name or "") → dead properties.
    pub dead: BTreeMap<(String, String), Vec<DeadProp>>,
    /// collection → (name, colour) given by PROPPATCH.
    pub titles: BTreeMap<String, (Option<String>, Option<String>)>,
    /// (collection, name) → the (collection, name) it's bound to.
    pub bindings: BTreeMap<(String, String), (String, String)>,
    /// The other apps, whether they may be shared with, and what's shared.
    pub apps: Vec<Principal>,
    pub sharing: bool,
    pub shares: BTreeMap<(String, String), Access>,
    pub addresses: Vec<String>,
    /// address → busy periods.
    pub busy: BTreeMap<String, Vec<(i64, i64)>>,
    pub files: BTreeMap<String, Attachment>,
    /// What's written is scheduled; the messages sent, and the addresses
    /// they can't reach.
    pub scheduling: bool,
    pub sent: Vec<Outgoing>,
    pub unreachable: Vec<String>,
    /// The calendar user's availability, as `calendar-availability`.
    pub availability: Option<String>,
}

/// A repository in memory: what it holds, the server's locks, and the app
/// asking.
#[derive(Default, Clone)]
pub(super) struct Repo(pub Arc<Mutex<Memory>>, pub Arc<locks::Locks>, pub String);

impl Repo {
    /// The same repository, asked by app `user`.
    pub(super) fn as_app(&self, user: &str) -> Self {
        Repo(self.0.clone(), self.1.clone(), user.to_owned())
    }
    /// Where a name in a collection is: what it's bound to, else itself.
    fn resolve(&self, collection: &str, name: &str) -> (String, String) {
        self.0
            .lock()
            .unwrap()
            .bindings
            .get(&(collection.to_owned(), name.to_owned()))
            .cloned()
            .unwrap_or_else(|| (collection.to_owned(), name.to_owned()))
    }
    pub(super) fn with(items: &[(&str, &str, &str)]) -> Self {
        let r = Repo::default();
        {
            let mut m = r.0.lock().unwrap();
            m.items.insert("cal1".into(), BTreeMap::new());
            m.items.insert("book1".into(), BTreeMap::new());
            for (c, n, t) in items {
                m.version += 1;
                let etag = format!("\"v{}\"", m.version);
                m.items
                    .get_mut(*c)
                    .unwrap()
                    .insert((*n).into(), (etag, (*t).into()));
            }
        }
        r
    }
}

impl Repository for Repo {
    fn collections(&self) -> Result<Vec<Collection>> {
        let m = self.0.lock().unwrap();
        let titled = |mut c: Collection| {
            if let Some((name, color)) = m.titles.get(&c.id) {
                c.name = name.clone().unwrap_or(c.name);
                c.color = color.clone().unwrap_or(c.color);
            }
            c
        };
        Ok(vec![
            Collection {
                id: "cal1".into(),
                kind: Kind::Calendar,
                name: "Work & play".into(),
                color: "#336699".into(),
                components: vec!["VEVENT".into(), "VTODO".into()],
                writable: !m.read_only,
                order: Some(3),
                description: "Plans & errands".into(),
                timezone: "Europe/Berlin".into(),
                transparent: false,
            },
            Collection {
                id: "book1".into(),
                kind: Kind::AddressBook,
                name: "Contacts".into(),
                color: String::new(),
                components: Vec::new(),
                writable: !m.read_only,
                order: None,
                description: String::new(),
                timezone: String::new(),
                transparent: false,
            },
        ]
        .into_iter()
        .chain(m.made.iter().cloned())
        .map(titled)
        .collect())
    }
    fn make(&self, kind: Kind, id: &str, name: &str, components: &[String]) -> Result<()> {
        let mut m = self.0.lock().unwrap();
        m.items.insert(id.into(), BTreeMap::new());
        m.made.push(Collection {
            id: id.into(),
            kind,
            name: name.into(),
            color: String::new(),
            components: components.to_vec(),
            writable: true,
            order: None,
            description: String::new(),
            timezone: String::new(),
            transparent: false,
        });
        Ok(())
    }
    fn items(&self, collection: &str) -> Result<Vec<Listed>> {
        let m = self.0.lock().unwrap();
        let mut out: Vec<Listed> = m.items[collection]
            .iter()
            .map(|(n, (e, _))| Listed {
                name: n.clone(),
                etag: e.clone(),
            })
            .collect();
        for ((c, n), (from, from_name)) in &m.bindings {
            if c == collection
                && let Some((e, _)) = m.items[from].get(from_name)
            {
                out.push(Listed {
                    name: n.clone(),
                    etag: e.clone(),
                });
            }
        }
        Ok(out)
    }
    fn read(&self, collection: &str, name: &str) -> Result<Option<(String, String)>> {
        let (collection, name) = self.resolve(collection, name);
        Ok(self.0.lock().unwrap().items[&collection]
            .get(&name)
            .cloned())
    }
    fn write(&self, collection: &str, name: &str, text: &str, when: &Condition) -> Result<String> {
        let (collection, name) = self.resolve(collection, name);
        let mut m = self.0.lock().unwrap();
        if m.read_only {
            return Err(Forbidden("read only".into()).into());
        }
        let now = m.items[&collection].get(&name).map(|(e, _)| e.clone());
        match (when, &now) {
            (Condition::Match(e), Some(n)) if e != n => return Err(Precondition.into()),
            (Condition::Match(_), None) => return Err(Precondition.into()),
            (Condition::New, Some(_)) => return Err(Precondition.into()),
            _ => {}
        }
        m.version += 1;
        let etag = format!("\"v{}\"", m.version);
        m.items
            .get_mut(&collection)
            .unwrap()
            .insert(name, (etag.clone(), text.into()));
        Ok(etag)
    }
    fn remove(&self, collection: &str, name: &str, if_match: Option<&str>) -> Result<()> {
        let mut m = self.0.lock().unwrap();
        let key = (collection.to_owned(), name.to_owned());
        if m.bindings.remove(&key).is_some() {
            return Ok(());
        }
        let now = m.items[collection].get(name).map(|(e, _)| e.clone());
        if if_match.is_some_and(|e| now.as_deref() != Some(e)) {
            return Err(Precondition.into());
        }
        m.items.get_mut(collection).unwrap().remove(name);
        m.dead.remove(&key);
        Ok(())
    }
    fn sync_token(&self, collection: &str) -> Result<String> {
        let mut m = self.0.lock().unwrap();
        let snapshot: BTreeMap<String, String> = m.items[collection]
            .iter()
            .map(|(n, (e, _))| (n.clone(), e.clone()))
            .collect();
        let token = format!("tok-{collection}-{}", m.version);
        m.tokens.insert(token.clone(), snapshot);
        Ok(token)
    }
    fn changes(&self, collection: &str, token: &str) -> Result<Option<Changes>> {
        let before = match self.0.lock().unwrap().tokens.get(token) {
            Some(b) => b.clone(),
            None => return Ok(None),
        };
        let now = self.sync_token(collection)?;
        let m = self.0.lock().unwrap();
        let current = &m.items[collection];
        let changed = current
            .iter()
            .filter(|(n, (e, _))| before.get(*n) != Some(e))
            .map(|(n, _)| n.clone())
            .collect();
        let removed = before
            .keys()
            .filter(|n| !current.contains_key(*n))
            .cloned()
            .collect();
        Ok(Some(Changes {
            token: now,
            changed,
            removed,
        }))
    }
    fn locks(&self) -> &locks::Locks {
        &self.1
    }
    fn me(&self) -> &str {
        &self.2
    }
    fn retitle(&self, collection: &str, name: Option<&str>, color: Option<&str>) -> Result<()> {
        if name == Some("Refused") {
            return Err(Forbidden("not here".into()).into());
        }
        let mut m = self.0.lock().unwrap();
        let t = m.titles.entry(collection.to_owned()).or_default();
        if let Some(n) = name {
            t.0 = Some(n.to_owned());
        }
        if let Some(c) = color {
            t.1 = Some(c.to_owned());
        }
        Ok(())
    }
    fn dead_props(&self, collection: &str, name: Option<&str>) -> Result<Vec<DeadProp>> {
        let key = (collection.to_owned(), name.unwrap_or_default().to_owned());
        Ok(self
            .0
            .lock()
            .unwrap()
            .dead
            .get(&key)
            .cloned()
            .unwrap_or_default())
    }
    fn set_dead_props(
        &self,
        collection: &str,
        name: Option<&str>,
        props: Vec<DeadProp>,
    ) -> Result<()> {
        let key = (collection.to_owned(), name.unwrap_or_default().to_owned());
        let mut m = self.0.lock().unwrap();
        if props.is_empty() {
            m.dead.remove(&key);
        } else {
            m.dead.insert(key, props);
        }
        Ok(())
    }
    fn bind(&self, collection: &str, name: &str, from: &str, from_name: &str) -> Result<()> {
        let origin = self.resolve(from, from_name);
        self.0
            .lock()
            .unwrap()
            .bindings
            .insert((collection.to_owned(), name.to_owned()), origin);
        Ok(())
    }
    fn bound(&self, collection: &str, name: &str) -> Result<Option<Bound>> {
        let origin = self.resolve(collection, name);
        let m = self.0.lock().unwrap();
        let mut parents = vec![origin.clone()];
        parents.extend(
            m.bindings
                .iter()
                .filter(|(_, o)| **o == origin)
                .map(|(at, _)| at.clone()),
        );
        Ok(Some(Bound {
            resource_id: format!("urn:test:{}/{}", origin.0, origin.1),
            parents,
        }))
    }
    fn principals(&self) -> Result<Vec<Principal>> {
        let m = self.0.lock().unwrap();
        Ok(m.apps
            .iter()
            .filter(|p| p.user != self.2)
            .cloned()
            .collect())
    }
    fn may_share(&self) -> bool {
        self.0.lock().unwrap().sharing
    }
    fn grants(&self, collection: &str) -> Result<Vec<Grant>> {
        let m = self.0.lock().unwrap();
        Ok(m.apps
            .iter()
            .filter(|p| p.user != self.2)
            .map(|p| Grant {
                user: p.user.clone(),
                access: m
                    .shares
                    .get(&(collection.to_owned(), p.user.clone()))
                    .copied(),
            })
            .collect())
    }
    fn grant(&self, collection: &str, grants: &[Grant]) -> Result<()> {
        let mut m = self.0.lock().unwrap();
        for g in grants {
            let key = (collection.to_owned(), g.user.clone());
            match g.access {
                Some(a) => m.shares.insert(key, a),
                None => m.shares.remove(&key),
            };
        }
        Ok(())
    }
    fn addresses(&self) -> Vec<String> {
        self.0.lock().unwrap().addresses.clone()
    }
    fn free_busy(
        &self,
        _organizer: &str,
        attendees: &[String],
        _from: i64,
        _to: i64,
    ) -> Result<Vec<Busy>> {
        let m = self.0.lock().unwrap();
        Ok(attendees
            .iter()
            .map(|a| Busy {
                attendee: a.clone(),
                busy: m.busy.get(a).cloned(),
                away: Vec::new(),
            })
            .collect())
    }
    fn put_attachment(
        &self,
        collection: &str,
        _name: &str,
        file: &str,
        media_type: &str,
        data: &[u8],
    ) -> Result<String> {
        let id = post::new_attachment_id();
        self.0.lock().unwrap().files.insert(
            id.clone(),
            Attachment {
                collection: collection.to_owned(),
                file: file.to_owned(),
                media_type: media_type.to_owned(),
                data: data.to_vec(),
            },
        );
        Ok(id)
    }
    fn attachment(&self, id: &str) -> Result<Option<Attachment>> {
        Ok(self.0.lock().unwrap().files.get(id).cloned())
    }
    fn drop_attachment(&self, id: &str) -> Result<()> {
        self.0.lock().unwrap().files.remove(id);
        Ok(())
    }
    fn quota(&self, collection: &str) -> Result<Option<Quota>> {
        let m = self.0.lock().unwrap();
        let used = m.items[collection]
            .values()
            .map(|(_, t)| t.len() as u64)
            .sum();
        Ok(Some(Quota {
            used,
            available: (!m.read_only).then_some(1_000_000),
        }))
    }
    fn schedules(&self) -> bool {
        self.0.lock().unwrap().scheduling
    }
    fn availability(&self) -> Option<String> {
        self.0.lock().unwrap().availability.clone()
    }
    fn deliver(&self, _collection: &str, message: &Outgoing) -> Result<Vec<(String, String)>> {
        let mut m = self.0.lock().unwrap();
        m.sent.push(message.clone());
        Ok(message
            .to
            .iter()
            .map(|t| {
                let status = if m.unreachable.contains(t) {
                    schedule::FAILED
                } else {
                    schedule::SENT
                };
                (t.clone(), status.to_owned())
            })
            .collect())
    }
}

pub(super) const EVENT: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e1\r\nSUMMARY:Lunch <& talk>\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
pub(super) const TODO: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:Stamps\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
pub(super) const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:c1\r\nFN:Amy\r\nEND:VCARD\r\n";

pub(super) fn ask(
    repo: &Repo,
    method: &str,
    path: &str,
    depth: Option<u8>,
    body: &str,
) -> Response {
    handle(
        repo,
        &Request {
            method: method.into(),
            path: path.into(),
            depth,
            body: body.as_bytes().to_vec(),
            ..Default::default()
        },
    )
}

pub(super) fn body(r: &Response) -> String {
    String::from_utf8(r.body.clone()).unwrap()
}

#[test]
fn clients_find_the_principal_homes_and_collections() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    // Discovery's PROPFIND is answered there, as at /dav/.
    let r = ask(&repo, "PROPFIND", "/.well-known/carddav", Some(0), "");
    assert_eq!(r.status, 207);
    assert!(body(&r).contains("/dav/principal/"));
    let r = ask(&repo, "GET", "/.well-known/caldav", None, "");
    assert_eq!(r.status, 301);
    assert!(
        r.headers
            .iter()
            .any(|(n, v)| *n == "Location" && v == "/dav/")
    );

    let asked = r#"<?xml version="1.0"?><d:propfind xmlns:d="DAV:"><d:prop><d:current-user-principal/></d:prop></d:propfind>"#;
    let r = ask(&repo, "PROPFIND", "/dav/", Some(0), asked);
    assert_eq!(r.status, 207);
    assert!(body(&r).contains("<d:current-user-principal><d:href>/dav/principal/</d:href>"));

    let homes = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><c:calendar-home-set/><card:addressbook-home-set/><x:unknown xmlns:x="urn:x"/></d:prop></d:propfind>"#;
    let b = body(&ask(&repo, "PROPFIND", "/dav/principal/", Some(0), homes));
    assert!(b.contains("<c:calendar-home-set><d:href>/dav/calendars/</d:href>"));
    assert!(b.contains("<card:addressbook-home-set><d:href>/dav/addressbooks/</d:href>"));
    assert!(b.contains("<x0:unknown xmlns:x0=\"urn:x\"/>") && b.contains("404 Not Found"));

    let list = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:cs="http://calendarserver.org/ns/" xmlns:ic="http://apple.com/ns/ical/"><d:prop><d:resourcetype/><d:displayname/><c:supported-calendar-component-set/><cs:getctag/><d:sync-token/><ic:calendar-color/><ic:calendar-order/><d:current-user-privilege-set/></d:prop></d:propfind>"#;
    let b = body(&ask(&repo, "PROPFIND", "/dav/calendars/", Some(1), list));
    assert!(b.contains("<d:href>/dav/calendars/cal1/</d:href>"));
    assert!(b.contains("<c:calendar/>"));
    assert!(b.contains("<d:displayname>Work &amp; play</d:displayname>"));
    assert!(b.contains("<c:comp name=\"VEVENT\"/><c:comp name=\"VTODO\"/>"));
    assert!(b.contains("<cs:getctag>tok-cal1-1</cs:getctag>"));
    assert!(b.contains("<ic:calendar-color>#336699</ic:calendar-color>"));
    assert!(
        b.contains("<ic:calendar-order>3</ic:calendar-order>"),
        "{b}"
    );
    assert!(b.contains("<d:write/>"));
    assert!(!b.contains("book1"), "address books are in their own home");

    let items = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:getcontenttype/></d:prop></d:propfind>"#;
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(1),
        items,
    ));
    assert!(b.contains("<d:href>/dav/calendars/cal1/e1.ics</d:href>"));
    assert!(b.contains("<d:getetag>&quot;v1&quot;</d:getetag>"));
    assert_eq!(
        ask(&repo, "PROPFIND", "/dav/calendars/nope/", Some(0), "").status,
        404
    );
    assert_eq!(
        ask(&repo, "PROPFIND", "/elsewhere", Some(0), "").status,
        404
    );
}

#[test]
fn items_are_read_written_and_removed_conditionally() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT)]);
    let r = ask(&repo, "GET", "/dav/calendars/cal1/e1.ics", None, "");
    assert_eq!(r.status, 200);
    assert_eq!(body(&r), EVENT);
    assert!(r.headers.iter().any(|(n, v)| *n == "ETag" && v == "\"v1\""));
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/none.ics", None, "").status,
        404
    );
    // Names outside what's taken aren't items.
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/../x.ics", None, "").status,
        404
    );
    assert_eq!(
        ask(&repo, "GET", "/dav/calendars/cal1/.hidden.ics", None, "").status,
        404
    );

    let put = |path: &str, text: &str, if_match: Option<&str>, if_none: Option<&str>| {
        handle(
            &repo,
            &Request {
                method: "PUT".into(),
                path: path.into(),
                if_match: if_match.map(str::to_owned),
                if_none_match: if_none.map(str::to_owned),
                body: text.as_bytes().to_vec(),
                ..Default::default()
            },
        )
    };
    let made = put("/dav/calendars/cal1/t1.ics", TODO, None, Some("*"));
    assert_eq!(made.status, 201);
    assert_eq!(
        put("/dav/calendars/cal1/t1.ics", TODO, None, Some("*")).status,
        412
    );
    assert_eq!(
        put("/dav/calendars/cal1/e1.ics", EVENT, Some("\"old\""), None).status,
        412
    );
    assert_eq!(
        put("/dav/calendars/cal1/e1.ics", EVENT, Some("\"v1\""), None).status,
        204
    );
    assert_eq!(
        put("/dav/calendars/cal1/x.ics", EVENT, Some("*"), None).status,
        412
    );
    // A card in a calendar, or not text at all, isn't taken.
    assert_eq!(
        put("/dav/calendars/cal1/c.ics", CARD, None, None).status,
        415
    );
    assert_eq!(
        put("/dav/addressbooks/book1/c1.vcf", CARD, None, None).status,
        201
    );
    assert_eq!(
        put("/dav/addressbooks/nope/c1.vcf", CARD, None, None).status,
        409
    );

    let del = |path: &str, if_match: Option<&str>| {
        handle(
            &repo,
            &Request {
                method: "DELETE".into(),
                path: path.into(),
                if_match: if_match.map(str::to_owned),
                ..Default::default()
            },
        )
    };
    assert_eq!(
        del("/dav/calendars/cal1/t1.ics", Some("\"old\"")).status,
        412
    );
    assert_eq!(del("/dav/calendars/cal1/t1.ics", None).status, 204);
    assert_eq!(del("/dav/calendars/cal1/t1.ics", None).status, 404);
    assert_eq!(del("/dav/calendars/cal1/", None).status, 403);
    // A calendar already there isn't made again.
    assert_eq!(
        ask(&repo, "MKCALENDAR", "/dav/calendars/cal1/", None, "").status,
        405
    );

    // Read-only for this app: nothing is changed.
    repo.0.lock().unwrap().read_only = true;
    assert_eq!(
        put("/dav/calendars/cal1/e1.ics", EVENT, None, None).status,
        403
    );
    assert_eq!(del("/dav/calendars/cal1/e1.ics", None).status, 403);
    let b = body(&ask(
        &repo,
        "PROPFIND",
        "/dav/calendars/cal1/",
        Some(0),
        r#"<d:propfind xmlns:d="DAV:"><d:prop><d:current-user-privilege-set/></d:prop></d:propfind>"#,
    ));
    assert!(b.contains("<d:read/>") && !b.contains("<d:write/>"));
}

#[test]
fn reports_give_items_by_href_by_kind_and_since_a_token() {
    let repo = Repo::with(&[("cal1", "e1.ics", EVENT), ("cal1", "t1.ics", TODO)]);
    let multiget = r#"<c:calendar-multiget xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop><d:href>/dav/calendars/cal1/e1.ics</d:href><d:href>http://127.0.0.1:5232/dav/calendars/cal1/t1.ics</d:href><d:href>/dav/calendars/cal1/gone.ics</d:href></c:calendar-multiget>"#;
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/calendars/cal1/",
        Some(1),
        multiget,
    ));
    assert!(b.contains("SUMMARY:Lunch &lt;&amp; talk&gt;"));
    assert!(b.contains("SUMMARY:Stamps"));
    assert!(b.contains("<d:href>/dav/calendars/cal1/gone.ics</d:href><d:status>HTTP/1.1 404"));

    let query = r#"<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VTODO"/></c:comp-filter></c:filter></c:calendar-query>"#;
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/calendars/cal1/",
        Some(1),
        query,
    ));
    assert!(b.contains("t1.ics") && !b.contains("e1.ics"));
    assert!(!b.contains("calendar-data"), "only what was asked for");

    let sync = |token: &str| {
        let report = format!(
            r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token>{token}</d:sync-token><d:sync-level>1</d:sync-level><d:prop><d:getetag/></d:prop></d:sync-collection>"#
        );
        ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(0), &report)
    };
    let first = body(&sync(""));
    assert!(first.contains("e1.ics") && first.contains("t1.ics"));
    let token = first
        .split("<d:sync-token>")
        .nth(1)
        .unwrap()
        .split('<')
        .next()
        .unwrap()
        .to_owned();
    // Nothing changed: nothing listed.
    let again = body(&sync(&token));
    assert!(!again.contains(".ics"));
    // One changed, one removed.
    repo.write("cal1", "e1.ics", EVENT, &Condition::None)
        .unwrap();
    repo.remove("cal1", "t1.ics", None).unwrap();
    let changed = body(&sync(&token));
    assert!(changed.contains("<d:href>/dav/calendars/cal1/e1.ics</d:href><d:propstat>"));
    assert!(changed.contains("<d:href>/dav/calendars/cal1/t1.ics</d:href><d:status>HTTP/1.1 404"));
    // A token not known: the client reads it whole again.
    let unknown = sync("forgotten");
    assert_eq!(unknown.status, 403);
    assert!(body(&unknown).contains("valid-sync-token"));
    assert_eq!(
        ask(&repo, "REPORT", "/dav/calendars/", Some(0), multiget).status,
        403
    );
}

#[test]
fn hosts_and_basic_credentials_are_read_strictly() {
    assert!(loopback_host("127.0.0.1:5232", 5232));
    assert!(loopback_host("localhost", 5232));
    assert!(loopback_host("[::1]:5232", 5232));
    assert!(!loopback_host("127.0.0.1:80", 5232));
    assert!(!loopback_host("evil.example:5232", 5232));
    assert!(!loopback_host("127.0.0.1.evil.example", 5232));
    let header = format!(
        "Basic {}",
        base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            "thunderbird:pa:ss"
        )
    );
    assert_eq!(basic(&header), Some(("thunderbird".into(), "pa:ss".into())));
    assert_eq!(basic("Bearer x"), None);
    assert!(item_name_ok("abc-1_2.ics", Kind::Calendar));
    assert!(!item_name_ok("abc.vcf", Kind::Calendar));
    assert!(!item_name_ok("a b.ics", Kind::Calendar));
}

struct TestGate {
    repo: Repo,
    locked: Mutex<bool>,
}

impl Gate for TestGate {
    fn open(&self, user: &str, password: &str) -> Option<Box<dyn Repository>> {
        (user == "app" && password == "secret")
            .then(|| Box::new(self.repo.clone()) as Box<dyn Repository>)
    }
    fn refusal(&self) -> Option<String> {
        self.locked
            .lock()
            .unwrap()
            .then(|| "Picacho is locked.".into())
    }
}

/// One request over a connection of its own: the status line and body.
fn http(port: u16, request: &str) -> (String, String) {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let status = out.lines().next().unwrap_or_default().to_owned();
    let body = out
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_owned())
        .unwrap_or_default();
    (status, body)
}

#[test]
fn only_this_devices_apps_with_their_password_are_answered() {
    let gate = Arc::new(TestGate {
        repo: Repo::with(&[("cal1", "e1.ics", EVENT)]),
        locked: Mutex::new(false),
    });
    let server = serve(0, gate.clone()).unwrap();
    let port = server.port();
    let auth = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, "app:secret");
    let get = |host: &str, extra: &str| {
        http(
            port,
            &format!(
                "GET /dav/calendars/cal1/e1.ics HTTP/1.1\r\nHost: {host}\r\n{extra}Connection: close\r\n\r\n"
            ),
        )
    };
    let here = format!("127.0.0.1:{port}");
    let (status, body) = get(&here, &format!("Authorization: Basic {auth}\r\n"));
    assert!(status.contains("200"), "{status}");
    assert_eq!(body, EVENT);
    assert!(get(&here, "").0.contains("401"));
    let wrong = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, "app:guess");
    assert!(
        get(&here, &format!("Authorization: Basic {wrong}\r\n"))
            .0
            .contains("401")
    );
    // DNS rebinding and web pages: refused before anything is read.
    assert!(
        get(
            "attacker.example",
            &format!("Authorization: Basic {auth}\r\n")
        )
        .0
        .contains("403")
    );
    assert!(
        get(
            &here,
            &format!("Authorization: Basic {auth}\r\nOrigin: http://attacker.example\r\n")
        )
        .0
        .contains("403")
    );
    *gate.locked.lock().unwrap() = true;
    assert!(
        get(&here, &format!("Authorization: Basic {auth}\r\n"))
            .0
            .contains("503")
    );
    *gate.locked.lock().unwrap() = false;
    // A body past the bound isn't read.
    let big = format!(
        "PUT /dav/calendars/cal1/big.ics HTTP/1.1\r\nHost: {here}\r\nAuthorization: Basic {auth}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        MAX_BODY + 1
    );
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(big.as_bytes()).unwrap();
    let _ = s.write_all(&vec![b'x'; MAX_BODY + 1]);
    let mut out = String::new();
    let _ = s.read_to_string(&mut out);
    assert!(
        out.starts_with("HTTP/1.1 413"),
        "{}",
        out.lines().next().unwrap_or_default()
    );
    drop(server);
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[test]
fn apps_make_calendars_and_address_books_where_they_ask() {
    let repo = Repo::default();
    repo.0
        .lock()
        .unwrap()
        .items
        .insert("cal1".into(), BTreeMap::new());
    repo.0
        .lock()
        .unwrap()
        .items
        .insert("book1".into(), BTreeMap::new());
    let mk = r#"<c:mkcalendar xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop><d:displayname>Chores</d:displayname><c:supported-calendar-component-set><c:comp name="VTODO"/></c:supported-calendar-component-set></d:prop></d:set></c:mkcalendar>"#;
    assert_eq!(
        ask(&repo, "MKCALENDAR", "/dav/calendars/chores/", None, mk).status,
        201
    );
    {
        let m = repo.0.lock().unwrap();
        let made = m.made.iter().find(|c| c.id == "chores").unwrap();
        assert_eq!(made.name, "Chores");
        assert_eq!(made.components, ["VTODO"]);
    }
    // There already: not made again.
    assert_eq!(
        ask(&repo, "MKCALENDAR", "/dav/calendars/chores/", None, mk).status,
        405
    );
    assert_eq!(
        ask(&repo, "MKCALENDAR", "/dav/calendars/.x/", None, mk).status,
        403
    );
    // An extended MKCOL saying it's an address book, in the address book home.
    let book = r#"<d:mkcol xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:set><d:prop><d:resourcetype><d:collection/><card:addressbook/></d:resourcetype><d:displayname>Team</d:displayname></d:prop></d:set></d:mkcol>"#;
    assert_eq!(
        ask(&repo, "MKCOL", "/dav/addressbooks/team/", None, book).status,
        201
    );
    // One that doesn't say, or says another kind, isn't.
    assert_eq!(
        ask(&repo, "MKCOL", "/dav/calendars/team2/", None, book).status,
        403
    );
    assert_eq!(
        ask(&repo, "MKCOL", "/dav/addressbooks/plain/", None, "").status,
        403
    );
    // Nameless and kindless: named by its path, taking events and tasks.
    assert_eq!(
        ask(&repo, "MKCALENDAR", "/dav/calendars/bare/", None, "").status,
        201
    );
    let m = repo.0.lock().unwrap();
    let bare = m.made.iter().find(|c| c.id == "bare").unwrap();
    assert_eq!(bare.name, "bare");
    assert_eq!(bare.components, ["VEVENT", "VTODO"]);
}

#[test]
fn queries_keep_to_the_time_range_asked_never_giving_less() {
    let in_dec = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART:20261210T100000Z\r\nDTEND:20261210T110000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let in_jan = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:b\r\nDTSTART:20270110T100000Z\r\nDTEND:20270110T110000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let weekly = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:c\r\nDTSTART:20250101T100000Z\r\nDTEND:20250101T110000Z\r\nRRULE:FREQ=WEEKLY\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    let repo = Repo::with(&[
        ("cal1", "a.ics", in_dec),
        ("cal1", "b.ics", in_jan),
        ("cal1", "c.ics", weekly),
        ("cal1", "t1.ics", TODO),
    ]);
    let query = r#"<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"><c:time-range start="20261201T000000Z" end="20270101T000000Z"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>"#;
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/calendars/cal1/",
        Some(1),
        query,
    ));
    assert!(b.contains("a.ics"), "within the range");
    assert!(!b.contains("b.ics"), "after it");
    assert!(b.contains("c.ics"), "a repeating event may fall in it");
    assert!(!b.contains("t1.ics"), "not an event");
    // A repeating event whose repeats ended before the range is left out.
    let ended = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:d\r\nDTSTART:20250101T100000Z\r\nDTEND:20250101T110000Z\r\nRRULE:FREQ=DAILY;COUNT=2\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    repo.write("cal1", "d.ics", ended, &Condition::None)
        .unwrap();
    let b = body(&ask(
        &repo,
        "REPORT",
        "/dav/calendars/cal1/",
        Some(1),
        query,
    ));
    assert!(!b.contains("d.ics"), "{b}");
    // A filter not read is refused with its precondition.
    let bad = query.replace("20270101T000000Z", "later");
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), &bad);
    assert_eq!(r.status, 403);
    assert!(body(&r).contains("<c:valid-filter/>"));
    // A zone not known is refused with RFC 7809's precondition.
    let zoned = query.replace(
        "<c:filter>",
        "<c:timezone-id>Mars/Olympus</c:timezone-id><c:filter>",
    );
    let r = ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(1), &zoned);
    assert_eq!(r.status, 403);
    assert!(body(&r).contains("<c:valid-timezone/>"));
    // Each query in its own kind of collection.
    assert_eq!(
        ask(&repo, "REPORT", "/dav/addressbooks/book1/", Some(1), query).status,
        403
    );
}

#[test]
fn options_say_what_the_server_does() {
    let repo = Repo::with(&[]);
    for path in ["/dav/", "/dav/calendars/", "/dav/calendars/cal1/"] {
        let r = ask(&repo, "OPTIONS", path, None, "");
        let header = |name: &str| {
            r.headers
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert!(header("Allow").contains("MKCALENDAR, MKCOL"), "{path}");
        assert!(header("DAV").contains("extended-mkcol"), "{path}");
        assert!(
            header("DAV").contains("calendar-access, addressbook"),
            "{path}"
        );
    }
}

const QUERY_CARDS: &str = r#"<card:addressbook-query xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav"><d:prop><d:getetag/></d:prop><card:filter><card:prop-filter name="EMAIL"><card:text-match match-type="ends-with">@example.com</card:text-match></card:prop-filter></card:filter>LIMIT</card:addressbook-query>"#;

#[test]
fn address_book_queries_keep_to_their_filter_and_limit() {
    let card = |uid: &str, email: &str| {
        format!(
            "BEGIN:VCARD\r\nVERSION:4.0\r\nUID:{uid}\r\nFN:{uid}\r\nEMAIL:{email}\r\nEND:VCARD\r\n"
        )
    };
    let (a, b, c) = (
        card("a", "a@example.com"),
        card("b", "b@elsewhere.org"),
        card("c", "c@example.com"),
    );
    let repo = Repo::with(&[
        ("book1", "a.vcf", &a),
        ("book1", "b.vcf", &b),
        ("book1", "c.vcf", &c),
    ]);
    let all = body(&ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        &QUERY_CARDS.replace("LIMIT", ""),
    ));
    assert!(all.contains("a.vcf") && all.contains("c.vcf") && !all.contains("b.vcf"));
    assert!(!all.contains("507"));
    let one = body(&ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        &QUERY_CARDS.replace(
            "LIMIT",
            "<card:limit><card:nresults>1</card:nresults></card:limit>",
        ),
    ));
    assert!(one.contains("a.vcf") && !one.contains("c.vcf"), "{one}");
    assert!(one.contains(
        "<d:href>/dav/addressbooks/book1/</d:href><d:status>HTTP/1.1 507 Insufficient Storage</d:status><d:error><d:number-of-matches-within-limits/></d:error>"
    ));
    // Just enough: not cut short.
    let two = body(&ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        &QUERY_CARDS.replace(
            "LIMIT",
            "<card:limit><card:nresults>2</card:nresults></card:limit>",
        ),
    ));
    assert!(two.contains("c.vcf") && !two.contains("507"));
    let r = ask(
        &repo,
        "REPORT",
        "/dav/addressbooks/book1/",
        Some(1),
        &QUERY_CARDS
            .replace("i;", "")
            .replace("match-type=\"ends-with\"", "collation=\"i;klingon\""),
    );
    assert_eq!(r.status, 403);
    assert!(body(&r).contains("<card:supported-collation/>"));
}

/// The hrefs answered (found or removed), and the sync token given.
fn synced(text: &str) -> (Vec<String>, String) {
    let hrefs = text
        .split("<d:href>")
        .skip(1)
        .filter_map(|p| p.split("</d:href>").next())
        .filter(|h| h.ends_with(".ics"))
        .map(|h| h.rsplit('/').next().unwrap().to_owned())
        .collect();
    let token = text
        .split("<d:sync-token>")
        .nth(1)
        .and_then(|p| p.split('<').next())
        .unwrap_or_default()
        .to_owned();
    (hrefs, token)
}

#[test]
fn sync_collection_answers_in_parts_as_limited() {
    let names = ["a.ics", "b.ics", "c.ics", "d.ics", "e.ics"];
    let seed: Vec<(&str, &str, &str)> = names.iter().map(|n| ("cal1", *n, EVENT)).collect();
    let repo = Repo::with(&seed);
    let sync = |token: &str, limit: usize| {
        let report = format!(
            r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token>{token}</d:sync-token><d:sync-level>1</d:sync-level><d:limit><d:nresults>{limit}</d:nresults></d:limit><d:prop><d:getetag/></d:prop></d:sync-collection>"#
        );
        ask(&repo, "REPORT", "/dav/calendars/cal1/", Some(0), &report)
    };
    // The first sync, two at a time; a change while it goes on.
    let first = body(&sync("", 2));
    assert!(first.contains("507 Insufficient Storage"));
    let (got, token) = synced(&first);
    assert_eq!(got, ["a.ics", "b.ics"]);
    repo.write("cal1", "a.ics", EVENT, &Condition::None)
        .unwrap();
    repo.remove("cal1", "d.ics", None).unwrap();
    // The last part: just enough left, not cut short, and the token the
    // parts began at.
    let last = body(&sync(&token, 2));
    let (got, token) = synced(&last);
    assert_eq!(got, ["c.ics", "e.ics"]);
    assert!(!last.contains("507"), "{last}");
    assert_eq!(token, "tok-cal1-5");
    // From the token the parts ended at, what changed meanwhile.
    let after = body(&sync(&token, 10));
    let (got, _) = synced(&after);
    assert_eq!(got, ["a.ics", "d.ics"]);
    assert!(after.contains("<d:href>/dav/calendars/cal1/d.ics</d:href><d:status>HTTP/1.1 404"));
    // Changes since a token, one at a time.
    let (_, now) = synced(&after);
    repo.write("cal1", "b.ics", EVENT, &Condition::None)
        .unwrap();
    repo.remove("cal1", "c.ics", None).unwrap();
    let (got, part) = synced(&body(&sync(&now, 1)));
    assert_eq!(got, ["b.ics"]);
    let (got, end) = synced(&body(&sync(&part, 1)));
    assert_eq!(got, ["c.ics"]);
    let (got, _) = synced(&body(&sync(&end, 1)));
    assert!(got.is_empty());
    // Tokens not made here, or made for nothing, aren't taken.
    for forged in [
        "urn:picacho:part:!!".to_owned(),
        format!("urn:picacho:part:{}", "A".repeat(MAX_TOKEN)),
        Resume {
            since: String::new(),
            until: Some("tok".into()),
            after: Some("../x".into()),
        }
        .write(),
    ] {
        let r = sync(&forged, 2);
        assert_eq!(r.status, 403, "{forged}");
        assert!(body(&r).contains("valid-sync-token"));
    }
    assert_eq!(sync("", 0).status, 403);
}

/// The `(href, ETag)` pairs of a multistatus answer, and its sync tokens
/// and collection tags, in order, ETags unescaped as headers carry them.
fn answered_tags(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let between = |s: &str, open: &str, close: &str| -> Option<String> {
        let start = s.find(open)? + open.len();
        let end = s[start..].find(close)? + start;
        Some(s[start..end].replace("&quot;", "\""))
    };
    let mut pairs = Vec::new();
    for part in text.split("<d:response>").skip(1) {
        if let (Some(href), Some(etag)) = (
            between(part, "<d:href>", "</d:href>"),
            between(part, "<d:getetag>", "</d:getetag>"),
        ) {
            pairs.push((href, etag));
        }
    }
    let mut tokens = Vec::new();
    for (open, close) in [
        ("<d:sync-token>", "</d:sync-token>"),
        ("<cs:getctag>", "</cs:getctag>"),
    ] {
        let mut rest = text;
        while let Some(at) = rest.find(open) {
            rest = &rest[at..];
            if let Some(t) = between(rest, open, close) {
                tokens.push(t);
            }
            rest = &rest[open.len()..];
        }
    }
    (pairs, tokens)
}

/// What real apps asked Picacho's server, recorded with
/// `scripts/dav/record.py` and made fixtures by `scripts/dav/fixture.py`
/// (`tests/fixtures/dav/`), asked again of the repository in memory, in
/// order: each request gets the status the app got then. ETags and sync
/// tokens differ from the recording's; the replay learns which stands for
/// which from the answers, and asks with its own.
#[test]
fn recorded_apps_get_the_answers_they_got() {
    for (app, json) in [(
        "DAVx⁵",
        include_str!("../../../tests/fixtures/dav/davx5.json"),
    )] {
        let fixture: serde_json::Value = serde_json::from_str(json).unwrap();
        let seed: Vec<(String, String, String)> = fixture["seed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let text = |k: &str| s[k].as_str().unwrap().to_owned();
                (text("collection"), text("name"), text("text"))
            })
            .collect();
        let refs: Vec<(&str, &str, &str)> = seed
            .iter()
            .map(|(c, n, t)| (c.as_str(), n.as_str(), t.as_str()))
            .collect();
        let repo = Repo::with(&refs);
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        for (i, x) in fixture["exchanges"].as_array().unwrap().iter().enumerate() {
            let swap = |s: &str| -> String {
                seen.iter()
                    .fold(s.to_owned(), |out, (was, now)| out.replace(was, now))
            };
            let raw = x["path"].as_str().unwrap();
            let path = percent_encoding::percent_decode_str(raw.split('?').next().unwrap())
                .decode_utf8_lossy()
                .into_owned();
            let request = Request {
                method: x["method"].as_str().unwrap().to_owned(),
                path: path.clone(),
                depth: x["depth"].as_str().map(|d| match d.trim() {
                    "0" => 0,
                    "1" => 1,
                    _ => u8::MAX,
                }),
                if_match: x["if_match"].as_str().map(swap),
                if_none_match: x["if_none_match"].as_str().map(swap),
                body: swap(x["body"].as_str().unwrap()).into_bytes(),
                ..Default::default()
            };
            let answer = handle(&repo, &request);
            let body = String::from_utf8_lossy(&answer.body).into_owned();
            assert_eq!(
                u64::from(answer.status),
                x["status"].as_u64().unwrap(),
                "{app} #{i}: {} {path}\n{body}",
                request.method
            );
            // What the app got then stands for what was answered now.
            let (was_pairs, was_tokens) = answered_tags(x["answer"].as_str().unwrap());
            let (now_pairs, now_tokens) = answered_tags(&body);
            for (href, etag) in was_pairs {
                if let Some((_, now)) = now_pairs.iter().find(|(h, _)| *h == href)
                    && *now != etag
                {
                    seen.insert(etag, now.clone());
                }
            }
            for (was, now) in was_tokens.into_iter().zip(now_tokens) {
                if was != now {
                    seen.insert(was, now);
                }
            }
            if let (Some(was), Some((_, now))) = (
                x["etag"].as_str(),
                answer
                    .headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("etag")),
            ) {
                seen.insert(was.to_owned(), now.clone());
            }
        }
    }
}
