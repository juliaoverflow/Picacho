//! Calendar delegation as Apple's CalendarServer defined it (caldav-proxy,
//! also served by SabreDAV, Nextcloud, Baïkal and DAViCal: `calendar-proxy`
//! in the DAV header): each principal has two group principals below it,
//! `calendar-proxy-read` and `calendar-proxy-write`, whose
//! `DAV:group-member-set` (RFC 3744 §4.3) lists its delegates; a
//! principal's `calendar-proxy-read-for` and `calendar-proxy-write-for`
//! name those it is a delegate of.
use super::expand::Wanted;
use super::{Client, DAV, parse, refused_properties, responses, same_site, xml_escape};
use crate::sync::dav::sharing::CALENDARSERVER;
use anyhow::{Result, ensure};

/// The most delegates or delegators read.
pub const MOST_PROXIES: usize = 50;

/// A principal's two proxy groups, where the server has them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProxyGroups {
    pub read: Option<url::Url>,
    pub write: Option<url::Url>,
}

/// A principal's name, addresses and calendar homes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrincipalInfo {
    /// As it was named (`group-member-set`, `calendar-proxy-*-for`).
    pub href: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub calendar_homes: Vec<url::Url>,
}

fn in_ns(node: &roxmltree::Node, ns: &str, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(ns)
}

/// The hrefs in each `name` element (in `ns`) of a PROPFIND answer that
/// the server found, as written, each once, at most `MOST_PROXIES`.
fn hrefs_of(node: roxmltree::Node, ns: &str, name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in node
        .descendants()
        .filter(|n| in_ns(n, ns, name) && !super::failed_propstat(*n))
        .flat_map(|n| n.descendants().filter(|h| in_ns(h, DAV, "href")))
        .filter_map(|h| h.text())
        .map(str::trim)
        .filter(|h| !h.is_empty())
    {
        if out.len() >= MOST_PROXIES {
            break;
        }
        if !out.iter().any(|o| o == h) {
            out.push(h.to_owned());
        }
    }
    out
}

/// The proxy groups below `principal` in a Depth 1 PROPFIND answer.
pub(crate) fn parse_groups(principal: &url::Url, text: &str) -> Result<ProxyGroups> {
    let doc = parse(text)?;
    let mut out = ProxyGroups::default();
    for (href, response) in responses(&doc) {
        let Ok(at) = principal.join(&href) else {
            continue;
        };
        if !same_site(&at, principal) {
            continue;
        }
        let kinds: Vec<&str> = response
            .descendants()
            .filter(|n| in_ns(n, DAV, "resourcetype"))
            .flat_map(|t| t.children())
            .filter(|c| c.tag_name().namespace() == Some(CALENDARSERVER))
            .map(|c| c.tag_name().name())
            .collect();
        if kinds.contains(&"calendar-proxy-read") {
            out.read = Some(at);
        } else if kinds.contains(&"calendar-proxy-write") {
            out.write = Some(at);
        }
    }
    Ok(out)
}

/// A principal's name, addresses and calendar homes from its PROPFIND
/// answer.
pub(crate) fn parse_info(href: &str, base: &url::Url, text: &str) -> Result<PrincipalInfo> {
    let doc = parse(text)?;
    Ok(info_of(href, base, doc.root()))
}

/// A principal's name, addresses and calendar homes from the properties
/// under `node`: a PROPFIND answer, or a `response` in an expanded
/// property (`expand`).
fn info_of(href: &str, base: &url::Url, node: roxmltree::Node) -> PrincipalInfo {
    let name = node
        .descendants()
        .find(|n| in_ns(n, DAV, "displayname") && !super::failed_propstat(*n))
        .and_then(|n| n.text())
        .map(|t| {
            t.trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(256)
                .collect()
        })
        .unwrap_or_default();
    let addresses = hrefs_of(node, super::CALDAV, "calendar-user-address-set")
        .into_iter()
        .filter_map(|h| {
            h.get(..7)
                .filter(|p| p.eq_ignore_ascii_case("mailto:"))
                .map(|_| h[7..].to_owned())
        })
        .collect();
    let calendar_homes = hrefs_of(node, super::CALDAV, "calendar-home-set")
        .into_iter()
        .filter_map(|h| base.join(&h).ok())
        .filter(|u| same_site(u, base))
        .collect();
    PrincipalInfo {
        href: href.to_owned(),
        name,
        addresses,
        calendar_homes,
    }
}

/// What a principal's name, addresses and homes are read from.
const INFO: [(&str, &str); 3] = [
    ("displayname", DAV),
    ("calendar-user-address-set", super::CALDAV),
    ("calendar-home-set", super::CALDAV),
];

/// Principals named by a property, as hrefs (as written), with what was
/// read of each (`PrincipalInfo`, those on `base`'s site).
pub type Named = (Vec<String>, Vec<PrincipalInfo>);

impl Client {
    /// The proxy groups below `principal` (Depth 1).
    pub fn proxy_groups(&self, principal: &url::Url) -> Result<ProxyGroups> {
        let body = "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:resourcetype/></d:prop></d:propfind>";
        parse_groups(principal, &self.xml("PROPFIND", principal, "1", body)?)
    }

    /// A group principal's members, as written.
    pub fn group_members(&self, group: &url::Url) -> Result<Vec<String>> {
        let body = "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\"><d:prop><d:group-member-set/></d:prop></d:propfind>";
        let text = self.xml("PROPFIND", group, "0", body)?;
        Ok(hrefs_of(parse(&text)?.root(), DAV, "group-member-set"))
    }

    /// Replaces a group principal's members (PROPPATCH, RFC 3744 §4.3).
    pub fn set_group_members(&self, group: &url::Url, members: &[String]) -> Result<()> {
        let hrefs: String = members
            .iter()
            .map(|m| format!("<d:href>{}</d:href>", xml_escape(m)))
            .collect();
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propertyupdate xmlns:d=\"DAV:\"><d:set><d:prop><d:group-member-set>{hrefs}</d:group-member-set></d:prop></d:set></d:propertyupdate>"
        );
        let text = self.xml("PROPPATCH", group, "0", &body)?;
        let refused = refused_properties(&text);
        ensure!(
            refused.is_empty(),
            t!(
                "sync-dav-the-server-refused",
                properties = refused.join(", ")
            )
        );
        Ok(())
    }

    /// The names, addresses and calendar homes of principals `hrefs` (on
    /// `base`'s site; others, and those that can't be read, left out), at
    /// most `MOST_PROXIES`.
    pub fn principals_info(&self, base: &url::Url, hrefs: &[String]) -> Vec<PrincipalInfo> {
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\" xmlns:c=\"{}\"><d:prop><d:displayname/><c:calendar-user-address-set/><c:calendar-home-set/></d:prop></d:propfind>",
            super::CALDAV
        );
        hrefs
            .iter()
            .take(MOST_PROXIES)
            .filter_map(|h| {
                let at = base.join(h).ok().filter(|u| same_site(u, base))?;
                let text = self.xml("PROPFIND", &at, "0", &body).ok()?;
                parse_info(h, &at, &text).ok()
            })
            .collect()
    }

    /// The principals each of `properties` (name, namespace) of `at`
    /// names, as written, with what was read of them (names, addresses,
    /// homes): by one `expand-property` report (RFC 3253 §3.8) where the
    /// server answers it, else by a PROPFIND for the properties alone,
    /// with nothing read of them. `complete` reads the rest. A property
    /// the server doesn't have names none.
    pub fn principals_named(
        &self,
        at: &url::Url,
        properties: &[(&str, &str)],
    ) -> Result<Vec<Named>> {
        let wanted: Vec<Wanted> = properties
            .iter()
            .map(|(name, namespace)| Wanted {
                name,
                namespace,
                properties: &INFO,
            })
            .collect();
        let expanded = self.expand_property(at, &wanted, |href, node| {
            let place = at.join(href).ok().filter(|u| same_site(u, at))?;
            Some(info_of(href, &place, node))
        });
        if let Ok(found) = expanded {
            return Ok(found
                .into_iter()
                .map(|e| {
                    let e = e.unwrap_or_default();
                    let mut hrefs: Vec<String> = Vec::new();
                    for h in e
                        .expanded
                        .iter()
                        .map(|i| i.href.clone())
                        .chain(e.unexpanded)
                    {
                        if hrefs.len() < MOST_PROXIES && !hrefs.contains(&h) {
                            hrefs.push(h);
                        }
                    }
                    let mut info = e.expanded;
                    info.truncate(MOST_PROXIES);
                    (hrefs, info)
                })
                .collect());
        }
        let asked: String = properties
            .iter()
            .enumerate()
            .map(|(i, (name, ns))| format!("<p{i}:{name} xmlns:p{i}=\"{}\"/>", xml_escape(ns)))
            .collect();
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:propfind xmlns:d=\"DAV:\"><d:prop>{asked}</d:prop></d:propfind>"
        );
        let text = self.xml("PROPFIND", at, "0", &body)?;
        let doc = parse(&text)?;
        Ok(properties
            .iter()
            .map(|(name, ns)| (hrefs_of(doc.root(), ns, name), Vec::new()))
            .collect())
    }

    /// Reads the principals among `hrefs` that `info` has nothing of yet
    /// (`principals_info`), adding them to it.
    pub fn complete(&self, base: &url::Url, hrefs: &[String], info: &mut Vec<PrincipalInfo>) {
        let path = |h: &str| {
            base.join(h)
                .ok()
                .map(|u| (u.origin(), u.path().trim_end_matches('/').to_owned()))
        };
        let missing: Vec<String> = hrefs
            .iter()
            .filter(|h| {
                let p = path(h);
                !info
                    .iter()
                    .any(|i| i.href == **h || (p.is_some() && path(&i.href) == p))
            })
            .cloned()
            .collect();
        if !missing.is_empty() {
            info.extend(self.principals_info(base, &missing));
        }
    }

    /// The calendars in `home` (another's, for a delegate).
    pub fn calendars_at(&self, home: &url::Url) -> Result<Vec<super::Collection>> {
        self.collections(home, "calendar")
    }
}

#[cfg(test)]
#[path = "proxy_tests.rs"]
mod tests;
