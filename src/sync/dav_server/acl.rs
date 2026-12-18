//! Access control (RFC 3744) and resource sharing
//! (draft-pot-webdav-resource-sharing): each app is a principal
//! (`/dav/principals/<user>/`), and Picacho's user (`OWNER`) owns every
//! collection. A collection's ACL lists the owner and the app asking
//! (both protected), and the other apps that may see it, to read or to
//! read and write. Where Picacho lets apps share (`may_share`), an app
//! that may write a collection may change the others' access: by ACL
//! (the whole list) or by POSTing a share (the apps named): draft-pot's
//! `share-resource`, Apple CalendarServer's `share` or Nextcloud's, each
//! with its own `invite` property. It
//! can't give more than reading and writing what it sees itself, nor
//! change its own access. Items inherit their collection's.
use super::*;

/// The principal of Picacho's user, who owns every collection: never an
/// app's user name, which has only letters and digits.
pub const OWNER: &str = "picacho-owner";
/// The most ACEs or sharees read from one request.
pub const MAX_ACES: usize = 64;
/// The most principals a principal search answers.
const MAX_FOUND: usize = 100;

/// Whether a path segment can be a principal's.
pub(super) fn user_ok(user: &str) -> bool {
    user == OWNER
        || !user.is_empty() && user.len() <= 64 && user.chars().all(|c| c.is_ascii_alphanumeric())
}

pub(super) fn principal_path(user: &str) -> String {
    format!("{PRINCIPALS}{user}/")
}
pub(super) fn owner_path() -> String {
    principal_path(OWNER)
}

/// Who an href names: the app asking (`/dav/principal/` or its own path),
/// the owner, or another app by user name.
#[derive(Debug, PartialEq, Eq)]
enum Who {
    Me,
    Owner,
    App(String),
}

/// The sharing dialects served, by their POST's root element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dialect {
    /// draft-pot-webdav-resource-sharing.
    Resource,
    /// Apple's CalendarServer (`CS:share`).
    CalendarServer,
    /// ownCloud's and Nextcloud's (`OC:share`), principals named
    /// `principal:principals/<user>`.
    OwnCloud,
}

/// ownCloud's and Nextcloud's namespace.
pub(super) const OC: &str = "http://owncloud.org/ns";

impl Dialect {
    /// The dialect of a POSTed body's root element, if it shares.
    pub(super) fn of(root: roxmltree::Node) -> Option<Self> {
        if root.has_tag_name((DAV, "share-resource")) {
            Some(Self::Resource)
        } else if root.has_tag_name((CS, "share")) {
            Some(Self::CalendarServer)
        } else if root.has_tag_name((OC, "share")) {
            Some(Self::OwnCloud)
        } else {
            None
        }
    }
    fn ns(self) -> &'static str {
        match self {
            Self::Resource => DAV,
            Self::CalendarServer => CS,
            Self::OwnCloud => OC,
        }
    }
}

fn who(repo: &dyn Repository, href: &str) -> Option<Who> {
    // Nextcloud's form, relative to the DAV root.
    let path = match href.trim().strip_prefix("principal:") {
        Some(rest) => format!("/dav/{}/", rest.trim_matches('/')),
        None => path_of(href),
    };
    match target(&path) {
        Target::Principal => Some(Who::Me),
        Target::PrincipalOf(OWNER) => Some(Who::Owner),
        Target::PrincipalOf(user) if user == repo.me() => Some(Who::Me),
        Target::PrincipalOf(user) => Some(Who::App(user.to_owned())),
        _ => None,
    }
}

fn privilege_list(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("<d:privilege><{n}/></d:privilege>"))
        .collect()
}

/// What the app asking may do in collection `c`.
fn own_privileges(repo: &dyn Repository, c: &Collection) -> Vec<&'static str> {
    let mut names = vec!["d:read", "d:read-acl", "d:read-current-user-privilege-set"];
    if c.writable {
        names.extend([
            "d:write",
            "d:write-content",
            "d:write-properties",
            "d:bind",
            "d:unbind",
        ]);
        if repo.may_share() {
            names.extend(["d:write-acl", "d:share"]);
        }
    }
    names
}

fn access_privileges(access: Access) -> &'static [&'static str] {
    match access {
        Access::Read => &["d:read"],
        Access::ReadWrite => &["d:read", "d:write"],
    }
}

fn ace(principal: &str, privileges: &[&str], protected: bool, inherited: Option<&str>) -> String {
    let mut out = format!(
        "<d:ace><d:principal><d:href>{}</d:href></d:principal><d:grant>{}</d:grant>",
        href(principal),
        privilege_list(privileges)
    );
    if protected {
        out.push_str("<d:protected/>");
    }
    if let Some(from) = inherited {
        let _ = write!(
            out,
            "<d:inherited><d:href>{}</d:href></d:inherited>",
            href(from)
        );
    }
    out.push_str("</d:ace>");
    out
}

/// Collection `c`'s ACL (`inherited`: as an item of it has it).
fn acl_xml(repo: &dyn Repository, c: &Collection, inherited: Option<&str>) -> String {
    let mut out = String::from("<d:acl>");
    out.push_str(&ace(&owner_path(), &["d:all"], true, inherited));
    let mine: &[&str] = if c.writable {
        access_privileges(Access::ReadWrite)
    } else {
        access_privileges(Access::Read)
    };
    out.push_str(&ace(PRINCIPAL, mine, true, inherited));
    for g in repo.grants(&c.id).unwrap_or_default() {
        if let Some(access) = g.access {
            out.push_str(&ace(
                &principal_path(&g.user),
                access_privileges(access),
                false,
                inherited,
            ));
        }
    }
    out.push_str("</d:acl>");
    out
}

const SUPPORTED_PRIVILEGES: &str = "<d:supported-privilege-set><d:supported-privilege><d:privilege><d:all/></d:privilege><d:abstract/><d:description xml:lang=\"en\">All</d:description><d:supported-privilege><d:privilege><d:read/></d:privilege><d:description xml:lang=\"en\">Read</d:description><d:supported-privilege><d:privilege><d:read-acl/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Read the ACL</d:description></d:supported-privilege><d:supported-privilege><d:privilege><d:read-current-user-privilege-set/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Read one's own privileges</d:description></d:supported-privilege></d:supported-privilege><d:supported-privilege><d:privilege><d:write/></d:privilege><d:description xml:lang=\"en\">Write</d:description><d:supported-privilege><d:privilege><d:write-content/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Write content</d:description></d:supported-privilege><d:supported-privilege><d:privilege><d:write-properties/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Write properties</d:description></d:supported-privilege><d:supported-privilege><d:privilege><d:bind/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Add items</d:description></d:supported-privilege><d:supported-privilege><d:privilege><d:unbind/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Remove items</d:description></d:supported-privilege></d:supported-privilege><d:supported-privilege><d:privilege><d:write-acl/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Change the ACL</d:description></d:supported-privilege><d:supported-privilege><d:privilege><d:share/></d:privilege><d:abstract/><d:description xml:lang=\"en\">Share</d:description></d:supported-privilege></d:supported-privilege></d:supported-privilege-set>";

/// The collection a collection's or item's path is in, as the app sees it.
fn collection_at(repo: &dyn Repository, path: &str) -> Option<(Collection, bool)> {
    let (kind, id, item) = match target(path) {
        Target::Collection(kind, id) => (kind, id, false),
        Target::Item(kind, id, _) => (kind, id, true),
        _ => return None,
    };
    collection(repo, kind, id).ok().flatten().map(|c| (c, item))
}

/// The access properties, a principal's own, and sharing's.
pub(super) fn value(
    repo: &dyn Repository,
    path: &str,
    resource: &Resource,
    p: &Prop,
) -> Option<String> {
    const OURS: &[&str] = &[
        "principal-collection-set",
        "resourcetype",
        "displayname",
        "current-user-privilege-set",
        "principal-URL",
        "group-membership",
        "alternate-URI-set",
        "owner",
        "acl",
        "acl-restrictions",
        "inherited-acl-set",
        "supported-privilege-set",
        "share-access",
        "invite",
        "share-resource-uri",
    ];
    let other_dialect = (p.ns == CS
        && matches!(p.name.as_str(), "invite" | "allowed-sharing-modes"))
        || p.is(OC, "invite");
    if !other_dialect && (p.ns != DAV || !OURS.contains(&p.name.as_str())) {
        return None;
    }
    if p.is(DAV, "principal-collection-set") {
        return Some(format!(
            "<d:principal-collection-set><d:href>{PRINCIPALS}</d:href></d:principal-collection-set>"
        ));
    }
    match resource {
        Resource::Principals => {
            if p.is(DAV, "resourcetype") {
                return Some("<d:resourcetype><d:collection/></d:resourcetype>".into());
            }
            if p.is(DAV, "displayname") {
                return Some("<d:displayname>Picacho</d:displayname>".into());
            }
            if p.is(DAV, "current-user-privilege-set") {
                return Some(format!(
                    "<d:current-user-privilege-set>{}</d:current-user-privilege-set>",
                    privilege_list(&["d:read"])
                ));
            }
            return None;
        }
        Resource::Other(_) | Resource::Owner => {
            let own = match resource {
                Resource::Other(o) => principal_path(&o.user),
                _ => owner_path(),
            };
            if p.is(DAV, "resourcetype") {
                return Some("<d:resourcetype><d:principal/></d:resourcetype>".into());
            }
            if p.is(DAV, "displayname") {
                let name = match resource {
                    Resource::Other(o) => escape(&o.name),
                    _ => "Picacho".into(),
                };
                return Some(format!("<d:displayname>{name}</d:displayname>"));
            }
            if p.is(DAV, "principal-URL") {
                return Some(format!(
                    "<d:principal-URL><d:href>{}</d:href></d:principal-URL>",
                    href(&own)
                ));
            }
            if p.is(DAV, "group-membership") {
                return Some("<d:group-membership/>".into());
            }
            if p.is(DAV, "alternate-URI-set") {
                return Some("<d:alternate-URI-set/>".into());
            }
            if p.is(DAV, "current-user-privilege-set") {
                return Some(format!(
                    "<d:current-user-privilege-set>{}</d:current-user-privilege-set>",
                    privilege_list(&["d:read"])
                ));
            }
            return None;
        }
        Resource::Principal => {
            if p.is(DAV, "alternate-URI-set") && !repo.me().is_empty() {
                return Some(format!(
                    "<d:alternate-URI-set><d:href>{}</d:href></d:alternate-URI-set>",
                    href(&principal_path(repo.me()))
                ));
            }
            if p.is(DAV, "group-membership") {
                return Some("<d:group-membership/>".into());
            }
            return None;
        }
        _ => {}
    }
    let (c, item) = match resource {
        Resource::Collection(c, _) => ((*c).clone(), false),
        Resource::Item(..)
            if !matches!(
                p.name.as_str(),
                "resourcetype" | "displayname" | "principal-URL"
            ) =>
        {
            collection_at(repo, path)?
        }
        _ => return None,
    };
    if p.is(DAV, "owner") {
        return Some(format!(
            "<d:owner><d:href>{}</d:href></d:owner>",
            href(&owner_path())
        ));
    }
    if p.is(DAV, "acl") {
        let from = collection_path(c.kind, &c.id);
        return Some(acl_xml(repo, &c, item.then_some(from.as_str())));
    }
    if p.is(DAV, "acl-restrictions") {
        return Some(
            "<d:acl-restrictions><d:grant-only/><d:no-invert/></d:acl-restrictions>".into(),
        );
    }
    if p.is(DAV, "inherited-acl-set") {
        return Some(if item {
            format!(
                "<d:inherited-acl-set><d:href>{}</d:href></d:inherited-acl-set>",
                href(&collection_path(c.kind, &c.id))
            )
        } else {
            "<d:inherited-acl-set/>".into()
        });
    }
    if p.is(DAV, "supported-privilege-set") {
        return Some(SUPPORTED_PRIVILEGES.into());
    }
    if p.is(DAV, "current-user-privilege-set") {
        return Some(format!(
            "<d:current-user-privilege-set>{}</d:current-user-privilege-set>",
            privilege_list(&own_privileges(repo, &c))
        ));
    }
    if item {
        return None;
    }
    let shared: Vec<Grant> = repo
        .grants(&c.id)
        .unwrap_or_default()
        .into_iter()
        .filter(|g| g.access.is_some())
        .collect();
    if p.is(DAV, "share-access") {
        let access = if shared.is_empty() {
            "not-shared"
        } else {
            "shared-owner"
        };
        return Some(format!("<d:share-access><d:{access}/></d:share-access>"));
    }
    if p.is(DAV, "invite") {
        let names: Vec<Principal> = repo.principals().unwrap_or_default();
        let mut out = String::from("<d:invite>");
        for g in &shared {
            let name = names
                .iter()
                .find(|n| n.user == g.user)
                .map_or(g.user.as_str(), |n| n.name.as_str());
            let access = match g.access {
                Some(Access::ReadWrite) => "read-write",
                _ => "read",
            };
            let _ = write!(
                out,
                "<d:sharee><d:href>{}</d:href><d:prop><d:displayname>{}</d:displayname></d:prop><d:share-access><d:{access}/></d:share-access><d:invite-accepted/></d:sharee>",
                href(&principal_path(&g.user)),
                escape(name)
            );
        }
        out.push_str("</d:invite>");
        return Some(out);
    }
    if p.is(CS, "allowed-sharing-modes") {
        return Some(
            "<cs:allowed-sharing-modes><cs:can-be-shared/></cs:allowed-sharing-modes>".into(),
        );
    }
    if p.is(CS, "invite") || p.is(OC, "invite") {
        let cs = p.ns == CS;
        let names: Vec<Principal> = repo.principals().unwrap_or_default();
        let mut out = if cs {
            String::from("<cs:invite>")
        } else {
            format!("<oc:invite xmlns:oc=\"{OC}\">")
        };
        let prefix = if cs { "cs" } else { "oc" };
        for g in &shared {
            let name = names
                .iter()
                .find(|n| n.user == g.user)
                .map_or(g.user.as_str(), |n| n.name.as_str());
            let access = match g.access {
                Some(Access::ReadWrite) => "read-write",
                _ => "read",
            };
            let who = if cs {
                href(&principal_path(&g.user))
            } else {
                format!("principal:principals/{}", escape(&g.user))
            };
            let _ = write!(
                out,
                "<{prefix}:user><d:href>{who}</d:href><{prefix}:common-name>{}</{prefix}:common-name><{prefix}:invite-accepted/><{prefix}:access><{prefix}:{access}/></{prefix}:access></{prefix}:user>",
                escape(name)
            );
        }
        let _ = write!(out, "</{prefix}:invite>");
        return Some(out);
    }
    if p.is(DAV, "share-resource-uri") {
        return Some(format!(
            "<d:share-resource-uri><d:href>{}</d:href></d:share-resource-uri>",
            href(&collection_path(c.kind, &c.id))
        ));
    }
    None
}

/// The access an ACE's privileges give: Err for privileges not offered
/// to grant (only reading, or reading and writing, whole).
fn access_of(privileges: &[String]) -> Result<Option<Access>, ()> {
    const READING: &[&str] = &["read", "read-acl", "read-current-user-privilege-set"];
    const WRITING: &[&str] = &["write-content", "write-properties", "bind", "unbind"];
    let has = |n: &str| privileges.iter().any(|p| p == n);
    if privileges.iter().any(|p| {
        !(READING.contains(&p.as_str())
            || WRITING.contains(&p.as_str())
            || p == "write"
            || p == "all")
    }) {
        return Err(());
    }
    let read = has("all") || READING.iter().any(|n| has(n));
    let some_write = WRITING.iter().any(|n| has(n));
    let write = has("all") || has("write") || WRITING.iter().all(|n| has(n));
    if some_write && !write || write && !read {
        return Err(());
    }
    Ok(if write {
        Some(Access::ReadWrite)
    } else if read {
        Some(Access::Read)
    } else {
        None
    })
}

/// Whether the app asking may change who sees collection `c`.
fn may_change(repo: &dyn Repository, c: &Collection) -> bool {
    c.writable && repo.may_share()
}

fn need(privilege: &str, path: &str) -> Response {
    refused(
        403,
        &format!(
            "<d:need-privileges><d:resource><d:href>{}</d:href><d:privilege><d:{privilege}/></d:privilege></d:resource></d:need-privileges>",
            href(path)
        ),
    )
}

/// Another app's access asked for one that can't have it: write for an
/// app Picacho lets only read is refused by the repository.
fn grant_all(repo: &dyn Repository, id: &str, grants: &[Grant]) -> Result<Response> {
    match repo.grant(id, grants) {
        Ok(()) => Ok(Response::status(200)),
        Err(e) if e.downcast_ref::<Forbidden>().is_some() => {
            Ok(refused(403, "<d:no-ace-conflict/>"))
        }
        Err(e) => Err(e),
    }
}

/// ACL (RFC 3744 §8.1): the apps that may see a collection, and how.
pub(super) fn acl(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let (kind, id) = match *t {
        Target::Collection(kind, id) => (kind, id),
        Target::Item(..) => return Ok(refused(403, "<d:no-inherited-ace-conflict/>")),
        _ => return Ok(refused(403, "<d:no-protected-ace-conflict/>")),
    };
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    let path = collection_path(kind, id);
    if !may_change(repo, &c) {
        return Ok(need("write-acl", &path));
    }
    if let Some(refusal) = locks::guard(repo, r, t, &[locks::Change::Resource(path.clone())])? {
        return Ok(refusal);
    }
    let doc = match xml_body(r) {
        Ok(d) => d,
        Err(refusal) => return Ok(refusal),
    };
    let root = doc.root_element();
    if !root.has_tag_name((DAV, "acl")) {
        return Ok(Response::status(400));
    }
    let principals = repo.principals()?;
    let mut wanted: std::collections::BTreeMap<String, Access> = Default::default();
    for (i, ace) in root
        .children()
        .filter(|n| n.has_tag_name((DAV, "ace")))
        .enumerate()
    {
        if i >= MAX_ACES {
            return Ok(Response::status(400));
        }
        if ace.children().any(|n| n.has_tag_name((DAV, "inherited"))) {
            continue;
        }
        if ace.children().any(|n| n.has_tag_name((DAV, "invert"))) {
            return Ok(refused(403, "<d:no-invert/>"));
        }
        if ace.children().any(|n| n.has_tag_name((DAV, "deny"))) {
            return Ok(refused(403, "<d:grant-only/>"));
        }
        let Some(principal) = ace
            .children()
            .find(|n| n.has_tag_name((DAV, "principal")))
            .and_then(|p| p.children().find(|n| n.is_element()))
        else {
            return Ok(Response::status(400));
        };
        if !principal.has_tag_name((DAV, "href")) {
            return Ok(refused(403, "<d:allowed-principal/>"));
        }
        let Some(whom) = who(repo, principal.text().unwrap_or_default()) else {
            return Ok(refused(403, "<d:recognized-principal/>"));
        };
        let privileges: Vec<String> = ace
            .children()
            .filter(|n| n.has_tag_name((DAV, "grant")))
            .flat_map(|g| g.children().filter(|n| n.has_tag_name((DAV, "privilege"))))
            .flat_map(|p| p.children().filter(|n| n.is_element()))
            .filter(|n| n.tag_name().namespace() == Some(DAV))
            .map(|n| n.tag_name().name().to_owned())
            .take(MAX_PROPS)
            .collect();
        let Ok(access) = access_of(&privileges) else {
            return Ok(refused(403, "<d:not-supported-privilege/>"));
        };
        match whom {
            Who::Owner => continue,
            Who::Me => {
                let mine = if c.writable {
                    Access::ReadWrite
                } else {
                    Access::Read
                };
                if access != Some(mine) {
                    return Ok(refused(403, "<d:no-protected-ace-conflict/>"));
                }
            }
            Who::App(user) => {
                if !principals.iter().any(|p| p.user == user) {
                    return Ok(refused(403, "<d:recognized-principal/>"));
                }
                if let Some(a) = access {
                    let now = wanted.entry(user).or_insert(a);
                    if a == Access::ReadWrite {
                        *now = Access::ReadWrite;
                    }
                }
            }
        }
    }
    // The ACL is the whole list: the apps it leaves out see it no more.
    let grants: Vec<Grant> = principals
        .iter()
        .map(|p| Grant {
            user: p.user.clone(),
            access: wanted.get(&p.user).copied(),
        })
        .collect();
    grant_all(repo, id, &grants)
}

/// A POSTed share: draft-pot's `share-resource` (§4.2: each `sharee` with
/// its `share-access`, `no-access` for none), CalendarServer's or
/// Nextcloud's `share` (each `set` with `read-write`, else reading; each
/// `remove`): the apps named given their access, or none.
pub(super) fn share(
    repo: &dyn Repository,
    r: &Request,
    t: &Target,
    root: roxmltree::Node,
    dialect: Dialect,
) -> Result<Response> {
    let Target::Collection(kind, id) = *t else {
        return Ok(Response::status(403));
    };
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    let path = collection_path(kind, id);
    if !may_change(repo, &c) {
        return Ok(need("share", &path));
    }
    if let Some(refusal) = locks::guard(repo, r, t, &[locks::Change::Resource(path)])? {
        return Ok(refusal);
    }
    let principals = repo.principals()?;
    let ns = dialect.ns();
    let named: Vec<roxmltree::Node> = root
        .children()
        .filter(|n| match dialect {
            Dialect::Resource => n.has_tag_name((DAV, "sharee")),
            _ => n.has_tag_name((ns, "set")) || n.has_tag_name((ns, "remove")),
        })
        .collect();
    if named.len() > MAX_ACES {
        return Ok(Response::status(400));
    }
    let mut grants = Vec::new();
    for sharee in named {
        let Some(h) = sharee
            .children()
            .find(|n| n.has_tag_name((DAV, "href")))
            .and_then(|n| n.text())
        else {
            return Ok(Response::status(400));
        };
        let user = match who(repo, h) {
            Some(Who::App(user)) if principals.iter().any(|p| p.user == user) => user,
            Some(Who::Me | Who::Owner) => return Ok(refused(403, "<d:allowed-sharee/>")),
            _ => return Ok(refused(403, "<d:recognized-principal/>")),
        };
        let has = |name: &str| sharee.children().any(|n| n.has_tag_name((ns, name)));
        let access = match dialect {
            Dialect::Resource => {
                let access = sharee
                    .children()
                    .find(|n| n.has_tag_name((DAV, "share-access")))
                    .and_then(|a| a.children().find(|n| n.is_element()));
                match access.map(|a| a.tag_name().name()) {
                    Some("read") => Some(Access::Read),
                    Some("read-write") => Some(Access::ReadWrite),
                    Some("no-access" | "not-shared") => None,
                    _ => return Ok(Response::status(400)),
                }
            }
            _ if sharee.tag_name().name() == "remove" => None,
            _ if has("read-write") => Some(Access::ReadWrite),
            // Nextcloud's `set` alone reads; CalendarServer says `read`.
            Dialect::OwnCloud => Some(Access::Read),
            _ if has("read") => Some(Access::Read),
            _ => return Ok(Response::status(400)),
        };
        grants.push(Grant { user, access });
    }
    grant_all(repo, id, &grants)
}

/// The principals a principal search finds: those whose name or user name
/// holds each (or any) text asked, case aside.
fn search(
    repo: &dyn Repository,
    root: roxmltree::Node,
) -> Result<Vec<(String, Resource<'static>)>> {
    let any = root.attribute("test") == Some("anyof");
    let texts: Vec<String> = root
        .children()
        .filter(|n| n.has_tag_name((DAV, "property-search")))
        .take(MAX_PROPS)
        .filter_map(|s| {
            s.children()
                .find(|n| n.has_tag_name((DAV, "match")))
                .and_then(|m| m.text())
                .map(|t| {
                    t.trim()
                        .chars()
                        .take(256)
                        .collect::<String>()
                        .to_lowercase()
                })
        })
        .collect();
    let matches = |name: &str, user: &str| {
        let (name, user) = (name.to_lowercase(), user.to_lowercase());
        let one = |t: &String| name.contains(t.as_str()) || user.contains(t.as_str());
        if any {
            texts.iter().any(one)
        } else {
            texts.iter().all(one)
        }
    };
    let mut found = Vec::new();
    if matches("Picacho", OWNER) {
        found.push((owner_path(), Resource::Owner));
    }
    if matches("", repo.me()) {
        found.push((PRINCIPAL.to_owned(), Resource::Principal));
    }
    for p in repo.principals()? {
        if found.len() >= MAX_FOUND {
            break;
        }
        if matches(&p.name, &p.user) {
            found.push((principal_path(&p.user), Resource::Other(p)));
        }
    }
    Ok(found)
}

/// RFC 3744's reports (§9): `principal-property-search`,
/// `principal-search-property-set`, `principal-match`,
/// `acl-principal-prop-set`. None for any other report.
pub(super) fn report(
    asking: &Asking,
    root: roxmltree::Node,
    t: &Target,
) -> Result<Option<Response>> {
    if root.tag_name().namespace() != Some(DAV) {
        return Ok(None);
    }
    let repo = asking.repo;
    let props = props_of(root);
    match root.tag_name().name() {
        "principal-search-property-set" => Ok(Some(Response::xml(
            200,
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:principal-search-property-set {NAMESPACES}><d:principal-search-property><d:prop><d:displayname/></d:prop><d:description xml:lang=\"en\">Name</d:description></d:principal-search-property></d:principal-search-property-set>"
            ),
        ))),
        "principal-property-search" => {
            let answers: Vec<Answer> = search(repo, root)?
                .iter()
                .map(|(path, resource)| properties(asking, path, resource, &props))
                .collect();
            Ok(Some(multistatus(&answers, "")))
        }
        "principal-match" => {
            // Only `self` is anyone here; no collection's owner is an app.
            let answers = if root.children().any(|n| n.has_tag_name((DAV, "self"))) {
                vec![properties(asking, PRINCIPAL, &Resource::Principal, &props)]
            } else {
                Vec::new()
            };
            Ok(Some(multistatus(&answers, "")))
        }
        "acl-principal-prop-set" => {
            let path = t.path().unwrap_or_default();
            let Some((c, _)) = collection_at(repo, &path) else {
                return Ok(Some(Response::status(404)));
            };
            let mut answers = vec![
                properties(asking, &owner_path(), &Resource::Owner, &props),
                properties(asking, PRINCIPAL, &Resource::Principal, &props),
            ];
            let principals = repo.principals()?;
            for g in repo
                .grants(&c.id)?
                .into_iter()
                .filter(|g| g.access.is_some())
            {
                if let Some(p) = principals.iter().find(|p| p.user == g.user) {
                    answers.push(properties(
                        asking,
                        &principal_path(&p.user),
                        &Resource::Other(p.clone()),
                        &props,
                    ));
                }
            }
            Ok(Some(multistatus(&answers, "")))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
#[path = "acl_tests.rs"]
mod tests;
