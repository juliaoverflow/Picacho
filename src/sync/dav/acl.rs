//! WebDAV Access Control (RFC 3744): who may do what with a calendar or
//! address book. A resource's `DAV:acl` lists access control entries,
//! each granting (or denying) privileges to a principal; the ACL method
//! writes the list back. Sharing a calendar with someone is an entry
//! granting their principal `DAV:read`, and `DAV:write` to let them edit;
//! CalDAV adds `read-free-busy` (RFC 4791 §6.1.1) for seeing only when
//! the owner is busy.
//!
//! People are found among the server's principals by a
//! principal-property-search (§9.4) over their names and addresses: a
//! calendar server's by CalDAV's `calendar-user-address-set` (RFC 6638
//! §2.4.1), a contacts server's by the address properties principals have
//! there (`PrincipalKind`), as a CardDAV-only server knows nothing of
//! CalDAV's.
use super::{
    Answered, CALDAV, CARDDAV, Client, DAV, Forbidden, parse, responses, same_site, xml_escape,
};
use anyhow::{Result, bail};

/// A privilege: its namespace and name (`DAV:` `read`, CalDAV's
/// `read-free-busy`…).
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Privilege {
    pub namespace: String,
    pub name: String,
}
impl Privilege {
    pub fn dav(name: &str) -> Self {
        Self {
            namespace: DAV.into(),
            name: name.into(),
        }
    }
    pub fn caldav(name: &str) -> Self {
        Self {
            namespace: CALDAV.into(),
            name: name.into(),
        }
    }
    fn is_dav(&self, name: &str) -> bool {
        self.namespace == DAV && self.name == name
    }
}

/// Whom an entry is about (RFC 3744 §5.5.1).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AcePrincipal {
    /// One principal, by its URL (as the server wrote it).
    Href(String),
    /// Everyone, signed in or not.
    All,
    /// Everyone signed in.
    Authenticated,
    /// Everyone not signed in.
    Unauthenticated,
    /// The principal a property of the resource names (`owner`, `group`).
    Property(String),
    /// The resource itself, where it is a principal.
    Itself,
}

/// One access control entry (RFC 3744 §5.5).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ace {
    pub principal: AcePrincipal,
    /// The entry applies to every principal but this one (`invert`).
    pub invert: bool,
    /// Privileges granted, and denied (an entry does one or the other).
    pub grant: Vec<Privilege>,
    pub deny: Vec<Privilege>,
    /// The server won't let it be changed (§5.5.3).
    pub protected: bool,
    /// Inherited from the resource named here (§5.5.4): changed there, not
    /// here.
    pub inherited: Option<String>,
}

/// How much of a calendar or address book someone is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Access {
    /// Only when the owner is busy (CalDAV `read-free-busy`).
    FreeBusy,
    /// Reading it.
    Read,
    /// Reading and changing it.
    ReadWrite,
    /// Reading, changing and sharing it with others (Tuta's invite
    /// capability); WebDAV has no such grant, so it's granted as
    /// `ReadWrite` there.
    Share,
}
impl Access {
    /// The privileges this access is granted as.
    pub fn privileges(self) -> Vec<Privilege> {
        match self {
            Self::FreeBusy => vec![Privilege::caldav("read-free-busy")],
            Self::Read => vec![Privilege::dav("read")],
            Self::ReadWrite | Self::Share => {
                vec![Privilege::dav("read"), Privilege::dav("write")]
            }
        }
    }
    /// The access a set of granted privileges amounts to, if any.
    pub fn of(grant: &[Privilege]) -> Option<Self> {
        let has = |n: &str| grant.iter().any(|p| p.is_dav(n));
        if has("all") || (has("read") && (has("write") || has("write-content") || has("bind"))) {
            Some(Self::ReadWrite)
        } else if has("read") {
            Some(Self::Read)
        } else if grant
            .iter()
            .any(|p| p.namespace == CALDAV && p.name == "read-free-busy")
        {
            Some(Self::FreeBusy)
        } else {
            None
        }
    }
}

/// A principal found on the server: where it is, its name and its
/// addresses (`mailto:` taken off).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FoundPrincipal {
    pub href: String,
    pub name: String,
    pub addresses: Vec<String>,
}

/// Which server's principals are asked about: a calendar server's, whose
/// addresses are CalDAV's `calendar-user-address-set`, or a contacts
/// server's, which may serve no CalDAV at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrincipalKind {
    Calendars,
    Contacts,
}

/// SabreDAV's (Nextcloud, Baïkal) principal address, a property it
/// searches by.
const SABRE: &str = "http://sabredav.org/ns";
/// Apple's CalendarServer's principal addresses (`email-address-set`).
const CALENDARSERVER: &str = "http://calendarserver.org/ns/";
/// The most principals read from one answer: a search narrowed by a few
/// letters lists far fewer.
const MAX_PRINCIPALS: usize = 500;
/// The most addresses kept for one principal.
const MAX_ADDRESSES: usize = 32;

impl PrincipalKind {
    /// The namespaces a request declares, and the properties its answer
    /// lists for each principal (name and addresses).
    fn namespaces(self) -> String {
        match self {
            Self::Calendars => format!("xmlns:d=\"DAV:\" xmlns:c=\"{CALDAV}\""),
            Self::Contacts => {
                format!("xmlns:d=\"DAV:\" xmlns:s=\"{SABRE}\" xmlns:cs=\"{CALENDARSERVER}\"")
            }
        }
    }
    fn listed(self) -> &'static str {
        match self {
            Self::Calendars => "<d:displayname/><c:calendar-user-address-set/>",
            Self::Contacts => "<d:displayname/><s:email-address/><cs:email-address-set/>",
        }
    }
    /// The address property searched besides the name, where there is one
    /// to search by.
    fn searched_address(self) -> &'static str {
        match self {
            Self::Calendars => "<c:calendar-user-address-set/>",
            Self::Contacts => "<s:email-address/>",
        }
    }
}

/// The longest address shared with (RFC 5321 §4.5.3.1.3's path, less its
/// brackets).
const MOST_ADDRESS: usize = 254;

/// `text` as an address to share with, where it is one: a local part and
/// a domain, without spaces, controls or anything an API or SOAP body
/// would read as more than an address. Services that share by address
/// (Google, Microsoft 365, Exchange) are given only such text.
pub fn plain_address(text: &str) -> Option<String> {
    let t = text.trim().trim_start_matches("mailto:");
    let (local, domain) = t.rsplit_once('@')?;
    let fine = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| {
                !c.is_whitespace()
                    && !c.is_control()
                    && !matches!(c, '<' | '>' | '"' | ',' | ';' | '/' | '\\' | '@')
            })
    };
    (t.len() <= MOST_ADDRESS
        && fine(local)
        && fine(domain)
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains(".."))
    .then(|| t.to_owned())
}

fn in_dav(node: &roxmltree::Node, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(DAV)
}

/// The privileges inside a `grant` or `deny` element.
fn privileges_in(node: roxmltree::Node) -> Vec<Privilege> {
    node.children()
        .filter(|c| in_dav(c, "privilege"))
        .flat_map(|p| p.children().filter(|c| c.is_element()))
        .map(|p| Privilege {
            namespace: p.tag_name().namespace().unwrap_or_default().to_owned(),
            name: p.tag_name().name().to_owned(),
        })
        .collect()
}

/// The entries of the first `DAV:acl` element in `text`.
pub(crate) fn parse_acl(text: &str) -> Result<Vec<Ace>> {
    let doc = parse(text)?;
    let Some(acl) = doc.descendants().find(|n| in_dav(n, "acl")) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for ace in acl.children().filter(|n| in_dav(n, "ace")) {
        let (principal_node, invert) = match ace.children().find(|c| in_dav(c, "invert")) {
            Some(inv) => (inv.children().find(|c| in_dav(c, "principal")), true),
            None => (ace.children().find(|c| in_dav(c, "principal")), false),
        };
        let Some(principal_node) = principal_node else {
            continue;
        };
        let Some(which) = principal_node.children().find(|c| c.is_element()) else {
            continue;
        };
        let principal = match which.tag_name().name() {
            "href" => AcePrincipal::Href(which.text().unwrap_or_default().trim().to_owned()),
            "all" => AcePrincipal::All,
            "authenticated" => AcePrincipal::Authenticated,
            "unauthenticated" => AcePrincipal::Unauthenticated,
            "self" => AcePrincipal::Itself,
            "property" => AcePrincipal::Property(
                which
                    .children()
                    .find(|c| c.is_element())
                    .map(|c| c.tag_name().name().to_owned())
                    .unwrap_or_default(),
            ),
            _ => continue,
        };
        out.push(Ace {
            principal,
            invert,
            grant: ace
                .children()
                .find(|c| in_dav(c, "grant"))
                .map(privileges_in)
                .unwrap_or_default(),
            deny: ace
                .children()
                .find(|c| in_dav(c, "deny"))
                .map(privileges_in)
                .unwrap_or_default(),
            protected: ace.children().any(|c| in_dav(&c, "protected")),
            inherited: ace
                .children()
                .find(|c| in_dav(c, "inherited"))
                .and_then(|i| i.children().find(|c| in_dav(c, "href")))
                .and_then(|h| h.text())
                .map(|h| h.trim().to_owned()),
        });
    }
    Ok(out)
}

/// An element name with the prefix its namespace is declared as in
/// `write_acl`'s body.
fn qualified(p: &Privilege, extra: &mut Vec<String>) -> String {
    let prefix = match p.namespace.as_str() {
        DAV => "d".to_owned(),
        CALDAV => "c".to_owned(),
        CARDDAV => "r".to_owned(),
        other => {
            let i = match extra.iter().position(|n| n == other) {
                Some(i) => i,
                None => {
                    extra.push(other.to_owned());
                    extra.len() - 1
                }
            };
            format!("x{i}")
        }
    };
    format!("{prefix}:{}", p.name)
}

/// An ACL request body (RFC 3744 §8.1) with the entries that may be
/// written: protected and inherited ones are the server's (§8.1.1: they
/// are left out, and kept as they are).
pub(crate) fn write_acl(aces: &[Ace]) -> String {
    let mut extra = Vec::new();
    let mut body = String::new();
    for ace in aces
        .iter()
        .filter(|a| !a.protected && a.inherited.is_none())
    {
        let who = match &ace.principal {
            AcePrincipal::Href(h) => format!("<d:href>{}</d:href>", xml_escape(h)),
            AcePrincipal::All => "<d:all/>".into(),
            AcePrincipal::Authenticated => "<d:authenticated/>".into(),
            AcePrincipal::Unauthenticated => "<d:unauthenticated/>".into(),
            AcePrincipal::Itself => "<d:self/>".into(),
            AcePrincipal::Property(p) => format!("<d:property><d:{p}/></d:property>"),
        };
        let principal = format!("<d:principal>{who}</d:principal>");
        let principal = if ace.invert {
            format!("<d:invert>{principal}</d:invert>")
        } else {
            principal
        };
        let list = |ps: &[Privilege], extra: &mut Vec<String>| -> String {
            ps.iter()
                .map(|p| format!("<d:privilege><{}/></d:privilege>", qualified(p, extra)))
                .collect()
        };
        let mut what = String::new();
        if !ace.grant.is_empty() {
            what.push_str(&format!(
                "<d:grant>{}</d:grant>",
                list(&ace.grant, &mut extra)
            ));
        }
        if !ace.deny.is_empty() {
            what.push_str(&format!("<d:deny>{}</d:deny>", list(&ace.deny, &mut extra)));
        }
        if what.is_empty() {
            continue;
        }
        body.push_str(&format!("<d:ace>{principal}{what}</d:ace>"));
    }
    let namespaces: String = extra
        .iter()
        .enumerate()
        .map(|(i, ns)| format!(" xmlns:x{i}=\"{}\"", xml_escape(ns).replace('"', "&quot;")))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:acl xmlns:d=\"DAV:\" xmlns:c=\"{CALDAV}\" xmlns:r=\"{CARDDAV}\"{namespaces}>{body}</d:acl>"
    )
}

/// Principals in a multistatus answer, with their names and addresses.
fn found_principals(base: &url::Url, text: &str) -> Result<Vec<FoundPrincipal>> {
    let doc = parse(text)?;
    let mut out = Vec::new();
    for (href, response) in responses(&doc).take(MAX_PRINCIPALS) {
        let Ok(at) = base.join(&href) else { continue };
        if !same_site(&at, base) {
            continue;
        }
        let name = response
            .descendants()
            .find(|n| in_dav(n, "displayname"))
            .and_then(|n| n.text())
            .unwrap_or_default()
            .trim()
            .to_owned();
        let mut addresses: Vec<String> = Vec::new();
        for node in response.descendants().filter(|n| is_address_property(n)) {
            // An address set lists hrefs (`mailto:…`); SabreDAV's
            // `email-address` is the address as text.
            let texts: Vec<&str> = if node.tag_name().namespace() == Some(SABRE) {
                node.text().into_iter().collect()
            } else {
                node.descendants()
                    .filter(|h| in_dav(h, "href"))
                    .filter_map(|h| h.text())
                    .collect()
            };
            for text in texts {
                let text = text.trim();
                let address = match text.get(..7) {
                    Some(p) if p.eq_ignore_ascii_case("mailto:") => &text[7..],
                    _ if node.tag_name().namespace() == Some(SABRE) => text,
                    _ => continue,
                };
                if let Some(address) = plain_address(address)
                    && addresses.len() < MAX_ADDRESSES
                    && !addresses.iter().any(|a| a.eq_ignore_ascii_case(&address))
                {
                    addresses.push(address);
                }
            }
        }
        out.push(FoundPrincipal {
            href,
            name,
            addresses,
        });
    }
    Ok(out)
}

/// Whether `node` is one of the properties principals' addresses are in:
/// CalDAV's `calendar-user-address-set`, SabreDAV's `email-address` or
/// CalendarServer's `email-address-set`.
fn is_address_property(node: &roxmltree::Node) -> bool {
    let tag = node.tag_name();
    matches!(
        (tag.namespace(), tag.name()),
        (Some(CALDAV), "calendar-user-address-set")
            | (Some(SABRE), "email-address")
            | (Some(CALENDARSERVER), "email-address-set")
    )
}

/// A refused ACL request's reason (RFC 3744 §8.1.1's preconditions).
fn acl_refusal(body: &str) -> &'static str {
    if body.contains("no-protected-ace-conflict") || body.contains("no-ace-conflict") {
        t!("sync-dav-acl-that-conflicts-with-access-the")
    } else if body.contains("grant-only")
        || body.contains("no-invert")
        || body.contains("deny-before-grant")
    {
        t!("sync-dav-acl-the-server-only-takes-simpler")
    } else if body.contains("not-supported-privilege") || body.contains("no-abstract") {
        t!("sync-dav-acl-the-server-doesnt-offer-that")
    } else if body.contains("recognized-principal") || body.contains("allowed-principal") {
        t!("sync-dav-acl-the-server-doesnt-know-that")
    } else if body.contains("missing-required-principal") {
        t!("sync-dav-acl-the-server-requires-an-entry")
    } else {
        t!("sync-dav-acl-the-server-didnt-change-who")
    }
}

impl Client {
    /// A resource's access control list (RFC 3744 §5.5).
    pub fn acl(&self, url: &url::Url) -> Result<Vec<Ace>> {
        let body = "<?xml version=\"1.0\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:acl/></d:prop></d:propfind>";
        parse_acl(&self.xml("PROPFIND", url, "0", body)?)
    }

    /// Replaces a resource's access control list (the ACL method, RFC
    /// 3744 §8.1). Protected and inherited entries aren't sent: the
    /// server keeps them.
    pub fn set_acl(&self, url: &url::Url, aces: &[Ace]) -> Result<()> {
        match self.send(
            "ACL",
            url,
            &[("Content-Type", "application/xml; charset=utf-8")],
            write_acl(aces),
        ) {
            Ok(_) => Ok(()),
            Err(e) => match e.downcast_ref::<Forbidden>() {
                Some(Forbidden(body)) => bail!(acl_refusal(body)),
                None => Err(e),
            },
        }
    }

    /// Gives `principal` (its URL) `privileges` on a resource, in place of
    /// what it had: its other entries stay as they are.
    pub fn grant(&self, url: &url::Url, principal: &str, privileges: &[Privilege]) -> Result<()> {
        let mut aces = self.acl(url)?;
        let same = |a: &Ace| {
            !a.invert
                && !a.protected
                && a.inherited.is_none()
                && matches!(&a.principal, AcePrincipal::Href(h) if same_principal(h, principal, url))
        };
        aces.retain(|a| !(same(a) && a.deny.is_empty()));
        if !privileges.is_empty() {
            // RFC 3744 §5.5.5 orders entries: denials then grants are
            // evaluated in the order given; a new grant goes after the
            // server's own entries, before any it inherited.
            let at = aces
                .iter()
                .position(|a| a.inherited.is_some())
                .unwrap_or(aces.len());
            aces.insert(
                at,
                Ace {
                    principal: AcePrincipal::Href(principal.to_owned()),
                    invert: false,
                    grant: privileges.to_vec(),
                    deny: Vec::new(),
                    protected: false,
                    inherited: None,
                },
            );
        }
        self.set_acl(url, &aces)
    }

    /// Takes away what `principal` was granted on a resource.
    pub fn revoke(&self, url: &url::Url, principal: &str) -> Result<()> {
        self.grant(url, principal, &[])
    }

    /// The principals a resource's ACL names, with their names and
    /// addresses (the acl-principal-prop-set REPORT, RFC 3744 §9.2), as
    /// `kind`'s server keeps them.
    pub fn acl_principals(
        &self,
        url: &url::Url,
        kind: PrincipalKind,
    ) -> Result<Vec<FoundPrincipal>> {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:acl-principal-prop-set {}><d:prop>{}</d:prop></d:acl-principal-prop-set>",
            kind.namespaces(),
            kind.listed()
        );
        found_principals(url, &self.xml("REPORT", url, "0", &body)?)
    }

    /// Principals whose name or address contains `text` (the
    /// principal-property-search REPORT, RFC 3744 §9.4), searched in the
    /// server's principal collections (§9.4.1
    /// `apply-to-principal-collection-set`). A server that refuses to
    /// search by the address property `kind` names (§9.4: one it can't
    /// search by) is asked again by name alone.
    pub fn search_principals(
        &self,
        url: &url::Url,
        text: &str,
        kind: PrincipalKind,
    ) -> Result<Vec<FoundPrincipal>> {
        let text = xml_escape(text.trim());
        let by = |prop: &str| {
            format!(
                "<d:property-search><d:prop>{prop}</d:prop><d:match>{text}</d:match></d:property-search>"
            )
        };
        let body = |searched: String| {
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:principal-property-search {} test=\"anyof\">{searched}<d:prop>{}</d:prop><d:apply-to-principal-collection-set/></d:principal-property-search>",
                kind.namespaces(),
                kind.listed()
            )
        };
        let both = body(by("<d:displayname/>") + &by(kind.searched_address()));
        match self.xml("REPORT", url, "0", &both) {
            Ok(answer) => found_principals(url, &answer),
            Err(e)
                if kind == PrincipalKind::Contacts
                    && (e.is::<Forbidden>()
                        || e.downcast_ref::<Answered>().is_some_and(|a| {
                            matches!(a.status().as_u16(), 400 | 403 | 409 | 422 | 501)
                        })) =>
            {
                let named = body(by("<d:displayname/>"));
                found_principals(url, &self.xml("REPORT", url, "0", &named)?)
            }
            Err(e) => Err(e),
        }
    }
}

/// Whether two principal hrefs name the same principal: equal once made
/// absolute against `base`, ignoring a trailing slash.
fn same_principal(a: &str, b: &str, base: &url::Url) -> bool {
    match (base.join(a), base.join(b)) {
        (Ok(a), Ok(b)) => {
            a.origin() == b.origin()
                && a.path().trim_end_matches('/') == b.path().trim_end_matches('/')
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_server;
    use super::*;

    const ACL: &str = "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/cal/ana/home/</d:href><d:propstat><d:prop><d:acl>\
        <d:ace><d:principal><d:property><d:owner/></d:property></d:principal><d:grant><d:privilege><d:all/></d:privilege></d:grant><d:protected/></d:ace>\
        <d:ace><d:principal><d:href>/p/bo/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege></d:grant></d:ace>\
        <d:ace><d:invert><d:principal><d:authenticated/></d:principal></d:invert><d:deny><d:privilege><d:read/></d:privilege></d:deny></d:ace>\
        <d:ace><d:principal><d:all/></d:principal><d:grant><d:privilege><c:read-free-busy/></d:privilege></d:grant><d:inherited><d:href>/cal/ana/</d:href></d:inherited></d:ace>\
        </d:acl></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>";

    #[test]
    fn acls_are_read_and_written() -> Result<()> {
        let aces = parse_acl(ACL)?;
        assert_eq!(aces.len(), 4);
        assert_eq!(aces[0].principal, AcePrincipal::Property("owner".into()));
        assert!(aces[0].protected);
        assert_eq!(aces[1].principal, AcePrincipal::Href("/p/bo/".into()));
        assert_eq!(Access::of(&aces[1].grant), Some(Access::Read));
        assert!(aces[2].invert);
        assert_eq!(aces[2].deny, vec![Privilege::dav("read")]);
        assert_eq!(aces[3].inherited.as_deref(), Some("/cal/ana/"));
        assert_eq!(Access::of(&aces[3].grant), Some(Access::FreeBusy));
        let body = write_acl(&aces);
        // The server's own entries stay out of what is written.
        assert!(
            !body.contains("owner") && !body.contains("read-free-busy"),
            "{body}"
        );
        assert!(body.contains("<d:ace><d:principal><d:href>/p/bo/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege></d:grant></d:ace>"), "{body}");
        assert!(
            body.contains(
                "<d:invert><d:principal><d:authenticated/></d:principal></d:invert><d:deny>"
            ),
            "{body}"
        );
        let custom = write_acl(&[Ace {
            principal: AcePrincipal::All,
            invert: false,
            grant: vec![Privilege {
                namespace: "http://example.com/ns".into(),
                name: "shout".into(),
            }],
            deny: vec![],
            protected: false,
            inherited: None,
        }]);
        assert!(
            custom.contains("xmlns:x0=\"http://example.com/ns\"") && custom.contains("<x0:shout/>"),
            "{custom}"
        );
        Ok(())
    }

    #[test]
    fn sharing_grants_and_revokes() -> Result<()> {
        let (port, server) = test_server(5, |method, path, body| match (method, path) {
            ("PROPFIND", "/cal/ana/home/") => ("207 Multi-Status", ACL.into()),
            ("ACL", "/cal/ana/home/") => {
                if body.contains("/p/cy/") {
                    // Bo's read stays; Cy is given read and write.
                    assert!(body.contains("/p/bo/"), "{body}");
                    assert!(body.contains("<d:href>/p/cy/</d:href></d:principal><d:grant><d:privilege><d:read/></d:privilege><d:privilege><d:write/></d:privilege></d:grant>"), "{body}");
                    ("200 OK", String::new())
                } else if !body.contains("/p/bo/") {
                    ("200 OK", String::new())
                } else {
                    (
                        "403 Forbidden",
                        "<d:error xmlns:d=\"DAV:\"><d:no-ace-conflict/></d:error>".into(),
                    )
                }
            }
            ("REPORT", "/cal/ana/home/") if body.contains("principal-property-search") => {
                assert!(
                    body.contains("<d:match>bo</d:match>")
                        && body.contains("apply-to-principal-collection-set"),
                    "{body}"
                );
                ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\"><d:response><d:href>/p/bo/</d:href><d:propstat><d:prop><d:displayname>Bo Ek</d:displayname><c:calendar-user-address-set><d:href>mailto:bo@example.se</d:href><d:href>/p/bo/</d:href></c:calendar-user-address-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
            }
            _ => ("404 Not Found", String::new()),
        });
        let c = Client::new(
            "ana",
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
        )?;
        let home = url::Url::parse(&format!("http://127.0.0.1:{port}/cal/ana/home/"))?;
        c.grant(&home, "/p/cy/", &Access::ReadWrite.privileges())?;
        c.revoke(&home, "/p/bo")?;
        let found = c.search_principals(&home, "bo", PrincipalKind::Calendars)?;
        assert_eq!(
            found,
            vec![FoundPrincipal {
                href: "/p/bo/".into(),
                name: "Bo Ek".into(),
                addresses: vec!["bo@example.se".into()],
            }]
        );
        server.join().unwrap();
        Ok(())
    }

    /// A contacts server is asked by name and by the address its
    /// principals have there, never by CalDAV's properties; one that won't
    /// search by that address is asked by name alone.
    #[test]
    fn contacts_servers_are_searched_without_caldav() -> Result<()> {
        let (port, server) = test_server(3, |method, path, body| {
            assert!(!body.contains("caldav"), "{body}");
            match (method, path) {
                ("REPORT", "/p/ana/") if body.contains("<s:email-address/></d:prop><d:match>") => {
                    if body.contains("<d:match>cy</d:match>") {
                        return ("403 Forbidden", String::new());
                    }
                    ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\" xmlns:s=\"http://sabredav.org/ns\" xmlns:cs=\"http://calendarserver.org/ns/\"><d:response><d:href>/p/bo/</d:href><d:propstat><d:prop><d:displayname>Bo Ek</d:displayname><s:email-address>bo@example.se</s:email-address><cs:email-address-set><d:href>mailto:BO@example.se</d:href><d:href>mailto:bo.ek@example.se</d:href><d:href>mailto:not an address</d:href></cs:email-address-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
                }
                ("REPORT", "/p/ana/") => {
                    assert!(body.contains("<d:match>cy</d:match>"), "{body}");
                    ("207 Multi-Status", "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>/p/cy/</d:href><d:propstat><d:prop><d:displayname>Cy</d:displayname></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>".into())
                }
                _ => ("404 Not Found", String::new()),
            }
        });
        let c = Client::new(
            "ana",
            "secret",
            crate::sync::trust::Tls::new(native_tls::TlsConnector::new()?),
        )?;
        let me = url::Url::parse(&format!("http://127.0.0.1:{port}/p/ana/"))?;
        assert_eq!(
            c.search_principals(&me, "bo", PrincipalKind::Contacts)?,
            vec![FoundPrincipal {
                href: "/p/bo/".into(),
                name: "Bo Ek".into(),
                addresses: vec!["bo@example.se".into(), "bo.ek@example.se".into()],
            }]
        );
        let named = c.search_principals(&me, "cy", PrincipalKind::Contacts)?;
        assert_eq!(named.len(), 1);
        assert_eq!(named[0].name, "Cy");
        server.join().unwrap();
        Ok(())
    }

    #[test]
    fn refusals_say_why() {
        assert_eq!(
            acl_refusal("<d:error xmlns:d=\"DAV:\"><d:grant-only/></d:error>"),
            t!("sync-dav-acl-the-server-only-takes-simpler")
        );
    }
}
