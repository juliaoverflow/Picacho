//! Sharing a calendar or address book by invitation, as servers that don't
//! (or not only) share through access control lists do:
//!
//! - WebDAV Resource Sharing (draft-pot-webdav-resource-sharing, SabreDAV
//!   and Baïkal: `resource-sharing` in the DAV header): `DAV:invite` lists
//!   the sharees, a POST of `DAV:share-resource`
//!   (`application/davsharing+xml`) changes them, and the sharee answers
//!   the `DAV:share-invite-notification` in their notification collection
//!   with `DAV:invite-reply`.
//! - Apple's CalendarServer sharing (`calendarserver-sharing`, calendars
//!   alone): `CS:invite` lists them, a POST of `CS:share` changes them, and
//!   the sharee answers the `CS:invite-notification` with `CS:invite-reply`
//!   POSTed to their calendar home.
//! - ownCloud's and Nextcloud's (`oc-resource-sharing`): `OC:invite` lists
//!   them, a POST of `OC:share` changes them; shares there need no answer.
//!
//! Where a server speaks several, draft-pot's is used, then Nextcloud's,
//! then CalendarServer's. A collection shared with the account (by any of
//! them) is marked `shared_in` when its home is read.
use super::{
    Access, CARDDAV, Client, DAV, body_text_within, parse, responses, same_site, xml_escape,
};
use anyhow::{Context, Result, ensure};

/// Apple's CalendarServer namespace.
pub const CALENDARSERVER: &str = "http://calendarserver.org/ns/";
/// ownCloud's (and Nextcloud's) namespace.
pub const OWNCLOUD: &str = "http://owncloud.org/ns";

/// The most sharees read from one collection.
const MOST_SHAREES: usize = 500;
/// The most notifications read for invitations, and the largest one.
const MOST_NOTIFICATIONS: usize = 50;
const MOST_NOTIFICATION: u64 = 64 * 1024;
/// The longest name or address kept from an invitation or sharee.
const MOST_TEXT: usize = 256;

/// How a server shares collections by invitation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    /// draft-pot-webdav-resource-sharing (`DAV:` namespace).
    Resource,
    /// ownCloud's and Nextcloud's (`OC:` namespace).
    OwnCloud,
    /// Apple's CalendarServer (`CS:` namespace), calendars alone.
    CalendarServer,
}

impl Dialect {
    /// The dialect the compliance classes of a collection's DAV header
    /// name, if any; CalendarServer's only for a calendar.
    pub fn of(classes: &[String], calendar: bool) -> Option<Self> {
        let has = |c: &str| classes.iter().any(|x| x == c);
        if has("resource-sharing") {
            Some(Self::Resource)
        } else if has("oc-resource-sharing") {
            Some(Self::OwnCloud)
        } else if calendar && has("calendarserver-sharing") {
            Some(Self::CalendarServer)
        } else {
            None
        }
    }
    fn namespace(self) -> &'static str {
        match self {
            Self::Resource => DAV,
            Self::OwnCloud => OWNCLOUD,
            Self::CalendarServer => CALENDARSERVER,
        }
    }
    /// The element each sharee is in `invite`.
    fn sharee(self) -> &'static str {
        match self {
            Self::Resource => "sharee",
            _ => "user",
        }
    }
}

/// How a collection may be shared: by invitation in `dialect`, and through
/// its ACL (RFC 3744) where the server says it has access control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sharing {
    pub dialect: Option<Dialect>,
    pub acl: bool,
}

/// Where an invitation stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteStatus {
    Accepted,
    /// Not answered yet.
    Pending,
    Declined,
    /// The server couldn't deliver it (no such person).
    Invalid,
}

/// Someone a collection is shared with by invitation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sharee {
    /// As the server names them (a principal's URL, made absolute where
    /// Nextcloud gives its `principal:` form, or a `mailto:`).
    pub href: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub access: Access,
    pub status: InviteStatus,
}

/// An invitation to someone else's collection, from the account's
/// notification collection.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Invitation {
    /// The notification's URL: what it's answered by.
    pub id: String,
    /// CalendarServer's (`true`) or draft-pot's (`false`) notification.
    pub calendar_server: bool,
    /// CalendarServer's `uid`, answered `in-reply-to`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub uid: String,
    /// The account as the invitation names it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sharee: String,
    /// The shared collection's URL on the server.
    pub host: String,
    /// The collection's name, as its owner gave it.
    pub name: String,
    /// Who shared it: their name, else their address.
    pub from: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// What accepting gives.
    pub access: Access,
    /// An address book (else a calendar).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub address_book: bool,
}

/// `text` without control or direction characters, at most `MOST_TEXT`
/// bytes.
fn clean(text: &str) -> String {
    clean_within(text, MOST_TEXT)
}
/// `clean`, of at most `most` bytes.
pub(crate) fn clean_within(text: &str, most: usize) -> String {
    let mut out = String::new();
    for c in text.trim().chars().filter(|c| {
        !c.is_control() && !matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    }) {
        if out.len() + c.len_utf8() > most {
            break;
        }
        out.push(c);
    }
    out
}

fn in_ns(node: &roxmltree::Node, ns: &str, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(ns)
}
fn child<'a>(
    node: roxmltree::Node<'a, 'a>,
    ns: &str,
    name: &str,
) -> Option<roxmltree::Node<'a, 'a>> {
    node.children().find(|c| in_ns(c, ns, name))
}
fn child_text(node: roxmltree::Node, ns: &str, name: &str) -> Option<String> {
    child(node, ns, name)
        .and_then(|n| n.text())
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
}
fn href_in(node: roxmltree::Node) -> Option<String> {
    child_text(node, DAV, "href")
}

/// The status elements every dialect writes in its own namespace.
fn status_in(node: roxmltree::Node, ns: &str) -> InviteStatus {
    if child(node, ns, "invite-accepted").is_some() {
        InviteStatus::Accepted
    } else if child(node, ns, "invite-declined").is_some() {
        InviteStatus::Declined
    } else if child(node, ns, "invite-invalid").is_some() {
        InviteStatus::Invalid
    } else {
        InviteStatus::Pending
    }
}

/// The access an `access` (or `share-access`) element gives; `None` for
/// the owner's own entry and for none.
fn access_in(node: Option<roxmltree::Node>, ns: &str) -> Option<Access> {
    let node = node?;
    if child(node, ns, "read-write").is_some() {
        Some(Access::ReadWrite)
    } else if child(node, ns, "read").is_some() {
        Some(Access::Read)
    } else {
        None
    }
}

/// A `mailto:` href's address.
fn address_of(href: &str) -> Option<String> {
    href.get(..7)
        .filter(|p| p.eq_ignore_ascii_case("mailto:"))
        .map(|_| clean(&href[7..]))
        .filter(|a| !a.is_empty())
}

/// Nextcloud's `principal:principals/users/bo` as the principal's path on
/// the server of `collection` (its DAV root is what precedes `calendars/`
/// or `addressbooks/` in the collection's path).
fn from_owncloud(href: &str, collection: &url::Url) -> String {
    let Some(rest) = href.strip_prefix("principal:") else {
        return href.to_owned();
    };
    let path = collection.path();
    let root = ["/calendars/", "/addressbooks/"]
        .iter()
        .find_map(|seg| path.find(seg).map(|i| &path[..=i]))
        .unwrap_or("/");
    let joined = format!("{root}{}/", rest.trim_matches('/'));
    collection
        .join(&joined)
        .map(|u| u.path().to_owned())
        .unwrap_or(joined)
}

/// A principal's href in Nextcloud's `principal:` form: the path from its
/// `principals/` segment, without the trailing slash. Addresses and hrefs
/// already in that form are as they are.
fn to_owncloud(href: &str) -> String {
    if href.starts_with("principal:") || address_of(href).is_some() {
        return href.to_owned();
    }
    let path = url::Url::parse(href)
        .map(|u| u.path().to_owned())
        .unwrap_or_else(|_| href.to_owned());
    match path.find("principals/") {
        Some(i) => format!("principal:{}", path[i..].trim_end_matches('/')),
        None => href.to_owned(),
    }
}

/// The sharees in a PROPFIND answer's `invite` property, in `dialect`.
pub(crate) fn parse_invite(
    text: &str,
    dialect: Dialect,
    collection: &url::Url,
) -> Result<Vec<Sharee>> {
    let doc = parse(text)?;
    let ns = dialect.namespace();
    let Some(invite) = doc.descendants().find(|n| in_ns(n, ns, "invite")) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for user in invite
        .children()
        .filter(|c| in_ns(c, ns, dialect.sharee()))
        .take(MOST_SHAREES)
    {
        let Some(href) = href_in(user) else { continue };
        let access = match dialect {
            Dialect::Resource => access_in(child(user, DAV, "share-access"), DAV),
            _ => access_in(child(user, ns, "access"), ns),
        };
        let Some(access) = access else { continue };
        let name = match dialect {
            Dialect::Resource => {
                child(user, DAV, "prop").and_then(|p| child_text(p, DAV, "displayname"))
            }
            _ => child_text(user, ns, "common-name"),
        }
        .map(|n| clean(&n))
        .unwrap_or_default();
        let href = if dialect == Dialect::OwnCloud {
            from_owncloud(&href, collection)
        } else {
            href
        };
        out.push(Sharee {
            addresses: address_of(&href).into_iter().collect(),
            href,
            name,
            access,
            status: status_in(user, ns),
        });
    }
    Ok(out)
}

/// The request body that shares a collection with `href` at `access`, or
/// stops sharing it (`None`), in `dialect`.
pub(crate) fn share_body(dialect: Dialect, href: &str, access: Option<Access>) -> String {
    let href = xml_escape(href);
    match dialect {
        Dialect::Resource => {
            let what = match access {
                Some(Access::Read | Access::FreeBusy) => "read",
                Some(Access::ReadWrite | Access::Share) => "read-write",
                None => "no-access",
            };
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:share-resource xmlns:d=\"DAV:\"><d:sharee><d:href>{href}</d:href><d:share-access><d:{what}/></d:share-access></d:sharee></d:share-resource>"
            )
        }
        Dialect::OwnCloud | Dialect::CalendarServer => {
            let (prefix, ns) = if dialect == Dialect::OwnCloud {
                ("oc", OWNCLOUD)
            } else {
                ("cs", CALENDARSERVER)
            };
            let inner = match access {
                Some(Access::ReadWrite | Access::Share) => format!(
                    "<{prefix}:set><d:href>{href}</d:href><{prefix}:read-write/></{prefix}:set>"
                ),
                // Nextcloud reads a `set` without `read-write` as read-only;
                // CalendarServer asks for `read`.
                Some(_) if dialect == Dialect::OwnCloud => {
                    format!("<{prefix}:set><d:href>{href}</d:href></{prefix}:set>")
                }
                Some(_) => {
                    format!("<{prefix}:set><d:href>{href}</d:href><{prefix}:read/></{prefix}:set>")
                }
                None => format!("<{prefix}:remove><d:href>{href}</d:href></{prefix}:remove>"),
            };
            format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><{prefix}:share xmlns:d=\"DAV:\" xmlns:{prefix}=\"{ns}\">{inner}</{prefix}:share>"
            )
        }
    }
}

/// An invitation in a notification's text (`id`, its URL), if it is one
/// not answered yet.
pub(crate) fn parse_invitation(id: &str, text: &str) -> Option<Invitation> {
    let doc = roxmltree::Document::parse(text).ok()?;
    if let Some(n) = doc
        .descendants()
        .find(|n| in_ns(n, CALENDARSERVER, "invite-notification"))
    {
        if status_in(n, CALENDARSERVER) != InviteStatus::Pending {
            return None;
        }
        let organizer = child(n, CALENDARSERVER, "organizer");
        let address = organizer
            .and_then(href_in)
            .and_then(|h| address_of(&h))
            .unwrap_or_default();
        let from = organizer
            .and_then(|o| {
                child_text(o, CALENDARSERVER, "common-name").or_else(|| {
                    let first = child_text(o, CALENDARSERVER, "first-name").unwrap_or_default();
                    let last = child_text(o, CALENDARSERVER, "last-name").unwrap_or_default();
                    Some(format!("{first} {last}")).filter(|n| !n.trim().is_empty())
                })
            })
            .map(|n| clean(&n))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| address.clone());
        return Some(Invitation {
            id: id.to_owned(),
            calendar_server: true,
            uid: clean(&child_text(n, CALENDARSERVER, "uid")?),
            sharee: href_in(n).map(|h| clean(&h)).unwrap_or_default(),
            host: child(n, CALENDARSERVER, "hosturl").and_then(href_in)?,
            name: child_text(n, CALENDARSERVER, "summary")
                .map(|s| clean(&s))
                .unwrap_or_default(),
            from,
            address,
            access: access_in(child(n, CALENDARSERVER, "access"), CALENDARSERVER)
                .unwrap_or(Access::Read),
            address_book: n
                .attribute("shared-type")
                .is_some_and(|t| t.eq_ignore_ascii_case("addressbook")),
        });
    }
    let n = doc
        .descendants()
        .find(|n| in_ns(n, DAV, "share-invite-notification"))?;
    if status_in(n, DAV) != InviteStatus::Pending {
        return None;
    }
    let principal = child(n, DAV, "principal");
    let address = principal
        .and_then(href_in)
        .and_then(|h| address_of(&h))
        .unwrap_or_default();
    let from = principal
        .and_then(|p| child(p, DAV, "prop"))
        .and_then(|p| child_text(p, DAV, "displayname"))
        .map(|n| clean(&n))
        .filter(|n| !n.is_empty())
        .or_else(|| Some(address.clone()).filter(|a| !a.is_empty()))
        .or_else(|| principal.and_then(href_in).map(|h| clean(&h)))
        .unwrap_or_default();
    let prop = child(n, DAV, "prop");
    let address_book = prop
        .and_then(|p| child(p, DAV, "resourcetype"))
        .is_some_and(|t| t.children().any(|c| in_ns(&c, CARDDAV, "addressbook")));
    Some(Invitation {
        id: id.to_owned(),
        calendar_server: false,
        uid: String::new(),
        sharee: String::new(),
        host: child(n, DAV, "sharer-resource-uri").and_then(href_in)?,
        name: prop
            .and_then(|p| child_text(p, DAV, "displayname"))
            .map(|s| clean(&s))
            .unwrap_or_default(),
        from,
        address,
        access: access_in(child(n, DAV, "share-access"), DAV).unwrap_or(Access::Read),
        address_book,
    })
}

/// The body answering invitation `i` (`accept` or decline). A draft-pot
/// acceptance is made in `home` (the account's calendar or address book
/// home).
pub(crate) fn reply_body(i: &Invitation, accept: bool, home: Option<&url::Url>) -> String {
    let answer = if accept {
        "invite-accepted"
    } else {
        "invite-declined"
    };
    if i.calendar_server {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><cs:invite-reply xmlns:d=\"DAV:\" xmlns:cs=\"{CALENDARSERVER}\"><d:href>{}</d:href><cs:{answer}/><cs:hosturl><d:href>{}</d:href></cs:hosturl><cs:in-reply-to>{}</cs:in-reply-to></cs:invite-reply>",
            xml_escape(&i.sharee),
            xml_escape(&i.host),
            xml_escape(&i.uid)
        )
    } else {
        let create_in = home
            .filter(|_| accept)
            .map(|h| {
                format!(
                    "<d:create-in><d:href>{}</d:href></d:create-in>",
                    xml_escape(h.path())
                )
            })
            .unwrap_or_default();
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:invite-reply xmlns:d=\"DAV:\"><d:{answer}/>{create_in}</d:invite-reply>"
        )
    }
}

impl Client {
    /// How collection `url` may be shared (its DAV header: OPTIONS). A
    /// server that won't say shares through its ACL, as before.
    pub fn sharing(&self, url: &url::Url, calendar: bool) -> Sharing {
        match self.compliance(url) {
            Ok(classes) => Sharing {
                dialect: Dialect::of(&classes, calendar),
                acl: classes.iter().any(|c| c == "access-control"),
            },
            Err(_) => Sharing {
                dialect: None,
                acl: true,
            },
        }
    }

    /// Who collection `url` is shared with by invitation, in `dialect`.
    pub fn sharees(&self, url: &url::Url, dialect: Dialect) -> Result<Vec<Sharee>> {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\" xmlns:x=\"{}\"><d:prop><x:invite/></d:prop></d:propfind>",
            dialect.namespace()
        );
        parse_invite(&self.xml("PROPFIND", url, "0", &body)?, dialect, url)
    }

    /// Shares collection `url` with `href` (a principal's URL or an
    /// address) at `access`, or stops sharing it (`None`), in `dialect`.
    pub fn share_resource(
        &self,
        url: &url::Url,
        dialect: Dialect,
        href: &str,
        access: Option<Access>,
    ) -> Result<()> {
        let href = match dialect {
            Dialect::OwnCloud => to_owncloud(href),
            _ => href.to_owned(),
        };
        let content_type = match dialect {
            Dialect::Resource => "application/davsharing+xml; charset=utf-8",
            _ => "application/xml; charset=utf-8",
        };
        self.send(
            "POST",
            url,
            &[("Content-Type", content_type)],
            share_body(dialect, &href, access),
        )
        .map(|_| ())
        .with_context(|| t!("sync-dav-sharing-the-server-didnt-share-it"))
    }

    /// The account's notification collection (CalendarServer's or
    /// draft-pot's `notification-URL` on its principal), if it has one.
    fn notifications_at(&self, principal: &url::Url) -> Result<Option<url::Url>> {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\" xmlns:cs=\"{CALENDARSERVER}\"><d:prop><cs:notification-URL/><d:notification-URL/></d:prop></d:propfind>"
        );
        let text = self.xml("PROPFIND", principal, "0", &body)?;
        let doc = parse(&text)?;
        Ok(doc
            .descendants()
            .filter(|n| n.tag_name().name() == "notification-URL" && !super::failed_propstat(*n))
            .find_map(href_in)
            .and_then(|h| principal.join(&h).ok())
            .filter(|u| same_site(u, principal)))
    }

    /// Invitations to others' collections the account hasn't answered, from
    /// the notification collection of `principal` (at most
    /// `MOST_NOTIFICATIONS` read, each at most `MOST_NOTIFICATION`). None
    /// where the server keeps no notifications.
    pub fn share_invitations(&self, principal: &url::Url) -> Result<Vec<Invitation>> {
        let Some(collection) = self.notifications_at(principal)? else {
            return Ok(Vec::new());
        };
        let body = "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:resourcetype/><d:getetag/></d:prop></d:propfind>";
        let text = self.xml("PROPFIND", &collection, "1", body)?;
        let doc = parse(&text)?;
        let members: Vec<url::Url> = responses(&doc)
            .filter(|(_, r)| !r.descendants().any(|n| in_ns(&n, DAV, "collection")))
            .filter_map(|(href, _)| collection.join(&href).ok())
            .filter(|u| same_site(u, &collection) && u.path() != collection.path())
            .take(MOST_NOTIFICATIONS)
            .collect();
        let mut out = Vec::new();
        for member in members {
            let Ok(response) = self.send("GET", &member, &[], String::new()) else {
                continue;
            };
            let Ok(text) = body_text_within(response, MOST_NOTIFICATION) else {
                continue;
            };
            if let Some(i) = parse_invitation(member.as_str(), &text) {
                out.push(i);
            }
        }
        Ok(out)
    }

    /// Answers invitation `i` (as `share_invitations` read it), accepting
    /// it into `home` or declining it: CalendarServer's POSTed to `home`
    /// (the account's calendar home), draft-pot's to the notification.
    pub fn answer_share_invitation(
        &self,
        i: &Invitation,
        accept: bool,
        home: &url::Url,
    ) -> Result<()> {
        let at = url::Url::parse(&i.id)?;
        ensure!(same_site(&at, home), t!("sync-dav-sharing-invitation-gone"));
        let (to, content_type) = if i.calendar_server {
            (home.clone(), "application/xml; charset=utf-8")
        } else {
            (at.clone(), "application/davsharing+xml; charset=utf-8")
        };
        self.send(
            "POST",
            &to,
            &[("Content-Type", content_type)],
            reply_body(i, accept, Some(home)),
        )
        .with_context(|| t!("sync-dav-sharing-the-server-didnt-take-the-answer"))?;
        // CalendarServer removes the notification itself; one left behind
        // would be listed again.
        if i.calendar_server {
            let _ = self.send("DELETE", &at, &[], String::new());
        }
        Ok(())
    }
}

/// Whether a collection's PROPFIND response says it's someone else's,
/// shared with the account: CalendarServer's `shared` resource type, or
/// draft-pot's `share-access` of `read` or `read-write`.
pub(crate) fn shared_in(response: roxmltree::Node) -> bool {
    let shared_type = response
        .descendants()
        .filter(|n| in_ns(n, DAV, "resourcetype"))
        .any(|t| t.children().any(|c| in_ns(&c, CALENDARSERVER, "shared")));
    let shared_access = response
        .descendants()
        .filter(|n| in_ns(n, DAV, "share-access") && !super::failed_propstat(*n))
        .any(|a| {
            a.children()
                .any(|c| in_ns(&c, DAV, "read") || in_ns(&c, DAV, "read-write"))
        });
    shared_type || shared_access
}

#[cfg(test)]
#[path = "sharing_tests.rs"]
mod tests;
