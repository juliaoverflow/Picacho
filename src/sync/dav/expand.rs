//! WebDAV's `expand-property` report (RFC 3253 §3.8): a resource's
//! href-valued properties with the properties of each resource they name,
//! in one request, instead of a PROPFIND for the property and another for
//! each href. SabreDAV (and so Nextcloud and Baïkal), Apple's
//! CalendarServer and DAViCal answer it; a server that doesn't is asked
//! the old way by the caller.
use super::{Client, DAV, body_text_within, failed_propstat, parse, xml_escape};
use anyhow::{Result, ensure};

/// The most an `expand-property` answer may be: a few dozen principals
/// with their names and addresses.
const MAX_ANSWER: u64 = 4 * 1024 * 1024;
/// The most resources read from one expanded property.
pub const MAX_EXPANDED: usize = 100;

/// A property to expand: its name and namespace, and the properties
/// (name, namespace) to return of each resource it names.
pub struct Wanted<'a> {
    pub name: &'a str,
    pub namespace: &'a str,
    pub properties: &'a [(&'a str, &'a str)],
}

/// What one expanded property held: each resource it named as `read`
/// made it, and hrefs the server left as they were (not expanded).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expansion<T> {
    pub expanded: Vec<T>,
    pub unexpanded: Vec<String>,
}
impl<T> Default for Expansion<T> {
    fn default() -> Self {
        Self {
            expanded: Vec::new(),
            unexpanded: Vec::new(),
        }
    }
}

fn in_ns(node: &roxmltree::Node, ns: &str, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == Some(ns)
}

/// The request body for `wanted`.
pub(crate) fn body(wanted: &[Wanted]) -> String {
    let property = |name: &str, namespace: &str| {
        format!(
            "name=\"{}\" namespace=\"{}\"",
            xml_escape(name).replace('"', "&quot;"),
            xml_escape(namespace).replace('"', "&quot;")
        )
    };
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:expand-property xmlns:d=\"DAV:\">",
    );
    for w in wanted {
        out.push_str(&format!("<d:property {}>", property(w.name, w.namespace)));
        for (name, namespace) in w.properties {
            out.push_str(&format!("<d:property {}/>", property(name, namespace)));
        }
        out.push_str("</d:property>");
    }
    out.push_str("</d:expand-property>");
    out
}

/// An `expand-property` answer: for each of `wanted`, `None` where the
/// server didn't give it (a 404 propstat, or left out), else what it
/// named; `read` makes each named resource's `response` (with its href,
/// as written) into a `T`, or leaves it out. Fails where the answer has
/// no response at all.
pub(crate) fn parse_answer<T>(
    text: &str,
    wanted: &[Wanted],
    read: impl Fn(&str, roxmltree::Node) -> Option<T>,
) -> Result<Vec<Option<Expansion<T>>>> {
    let doc = parse(text)?;
    let root = doc.root_element();
    ensure!(
        in_ns(&root, DAV, "multistatus"),
        t!("sync-dav-the-servers-answer-couldnt-be-read")
    );
    // The resource asked about: the first response at the top level (the
    // named ones are inside its properties).
    let top = root
        .children()
        .find(|n| in_ns(n, DAV, "response"))
        .ok_or_else(|| anyhow::anyhow!(t!("sync-dav-the-servers-answer-couldnt-be-read")))?;
    let props: Vec<roxmltree::Node> = top
        .children()
        .filter(|n| in_ns(n, DAV, "propstat"))
        .flat_map(|p| p.children().filter(|c| in_ns(c, DAV, "prop")))
        .flat_map(|prop| prop.children().filter(|c| c.is_element()))
        .filter(|c| !failed_propstat(*c))
        .collect();
    Ok(wanted
        .iter()
        .map(|w| {
            let property = props.iter().find(|p| in_ns(p, w.namespace, w.name))?;
            let mut out = Expansion::default();
            for child in property.children().filter(|c| c.is_element()) {
                if out.expanded.len() + out.unexpanded.len() >= MAX_EXPANDED {
                    break;
                }
                if in_ns(&child, DAV, "response") {
                    let Some(href) = child
                        .children()
                        .find(|c| in_ns(c, DAV, "href"))
                        .and_then(|h| h.text())
                        .map(str::trim)
                        .filter(|h| !h.is_empty())
                    else {
                        continue;
                    };
                    if let Some(item) = read(href, child) {
                        out.expanded.push(item);
                    }
                } else if in_ns(&child, DAV, "href")
                    && let Some(href) = child.text().map(str::trim).filter(|h| !h.is_empty())
                    && !out.unexpanded.iter().any(|u| u == href)
                {
                    out.unexpanded.push(href.to_owned());
                }
            }
            Some(out)
        })
        .collect())
}

impl Client {
    /// The `expand-property` report on `at` (Depth 0) for `wanted`, read
    /// as `parse_answer` reads it. Fails where the server doesn't answer
    /// it (403, 405, 501…), so the caller asks the old way.
    pub fn expand_property<T>(
        &self,
        at: &url::Url,
        wanted: &[Wanted],
        read: impl Fn(&str, roxmltree::Node) -> Option<T>,
    ) -> Result<Vec<Option<Expansion<T>>>> {
        let response = self.send(
            "REPORT",
            at,
            &[
                ("Depth", "0"),
                ("Content-Type", "application/xml; charset=utf-8"),
            ],
            body(wanted),
        )?;
        let text = body_text_within(response, MAX_ANSWER)?;
        parse_answer(&text, wanted, read)
    }
}

#[cfg(test)]
#[path = "expand_tests.rs"]
mod tests;
