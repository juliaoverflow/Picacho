//! Canonical XML (C14N 1.0 and 1.1) and Exclusive XML Canonicalization 1.0:
//! the one way of writing out XML that a signature's digest is taken of.
//!
//! Only whole subtrees are written, which is all the signatures read here
//! select: a document or an element with everything in it, less the
//! signatures the transforms take out (`skip`).
use super::xml::{MAX_DEPTH, prefix, qualified_name, start_tag};
use crate::manage::smime::budget::Budget;
use roxmltree::Node;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Error, Result, Write};

const XML: &str = "http://www.w3.org/XML/1998/namespace";
/// The most prefixes a PrefixList may have: each is looked up for every
/// element.
const MAX_PREFIXES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Version {
    /// Canonical XML 1.0.
    Inclusive,
    /// Canonical XML 1.1.
    Inclusive11,
    /// Exclusive XML Canonicalization 1.0.
    Exclusive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Method {
    pub version: Version,
    pub comments: bool,
    /// Exclusive's InclusiveNamespaces PrefixList: prefixes declared as
    /// Canonical XML would, the default namespace's being empty here.
    pub inclusive: Vec<String>,
}

impl Method {
    /// The algorithm with this URI, its PrefixList (exclusive) as `list`.
    pub fn of(uri: &str, list: Option<&str>) -> Option<Self> {
        let (version, comments) = match uri {
            "http://www.w3.org/TR/2001/REC-xml-c14n-20010315" => (Version::Inclusive, false),
            "http://www.w3.org/TR/2001/REC-xml-c14n-20010315#WithComments" => {
                (Version::Inclusive, true)
            }
            "http://www.w3.org/2006/12/xml-c14n11" => (Version::Inclusive11, false),
            "http://www.w3.org/2006/12/xml-c14n11#WithComments" => (Version::Inclusive11, true),
            "http://www.w3.org/2001/10/xml-exc-c14n#" => (Version::Exclusive, false),
            "http://www.w3.org/2001/10/xml-exc-c14n#WithComments" => (Version::Exclusive, true),
            _ => return None,
        };
        let inclusive: Vec<String> = list
            .filter(|_| version == Version::Exclusive)
            .unwrap_or_default()
            .split_ascii_whitespace()
            .take(MAX_PREFIXES + 1)
            .map(|p| if p == "#default" { "" } else { p }.to_owned())
            .collect();
        if inclusive.len() > MAX_PREFIXES {
            return None;
        }
        Some(Self {
            version,
            comments,
            inclusive,
        })
    }
}

/// Writes `node` (a document's root, or an element) to `out`, leaving out
/// the elements `skip` names. An error where it can't be written right, or
/// takes more than `budget`: each byte written and each namespace looked
/// through is paid for, as elements repeating a long namespace make a small
/// file a large canonical one.
pub(super) fn write(
    node: Node<'_, '_>,
    method: &Method,
    skip: &dyn Fn(Node<'_, '_>) -> bool,
    out: &mut dyn Write,
    budget: &Budget,
) -> Result<()> {
    let mut writer = Writer {
        method,
        skip,
        out,
        budget,
        declared: HashMap::new(),
        depth: 0,
    };
    if node.is_element() {
        return writer.element(node, true);
    }
    // §2.3: what is outside the document element is on lines of its own.
    let mut after = false;
    for child in node.children() {
        if child.is_element() {
            writer.element(child, true)?;
            after = true;
        } else if child.is_pi() || (child.is_comment() && method.comments) {
            if after {
                writer.put("\n")?;
            }
            writer.other(child)?;
            if !after {
                writer.put("\n")?;
            }
        }
    }
    Ok(())
}

/// `write`, as bytes: `most` of them, each paid for as something kept.
pub(super) fn bytes(
    node: Node<'_, '_>,
    method: &Method,
    most: usize,
    budget: &Budget,
) -> Result<Vec<u8>> {
    let mut out = Kept::new(most, budget);
    write(node, method, &|_| false, &mut out, budget)?;
    Ok(out.bytes)
}

/// What is written and stays in memory: no more than `most`, and no more
/// than is left to keep.
pub(super) struct Kept<'b> {
    pub bytes: Vec<u8>,
    most: usize,
    budget: &'b Budget,
}

impl<'b> Kept<'b> {
    pub fn new(most: usize, budget: &'b Budget) -> Self {
        Self {
            bytes: Vec::new(),
            most,
            budget,
        }
    }
}

impl Write for Kept<'_> {
    fn write(&mut self, more: &[u8]) -> Result<usize> {
        let past = || Error::other("more than is kept");
        if self.bytes.len() + more.len() > self.most {
            return Err(past());
        }
        // Growing, it is there twice.
        self.budget.hold(2 * more.len()).ok_or_else(past)?;
        self.bytes.extend_from_slice(more);
        Ok(more.len())
    }
    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

struct Writer<'w, 'n> {
    method: &'w Method,
    skip: &'w dyn Fn(Node<'_, '_>) -> bool,
    out: &'w mut dyn Write,
    budget: &'w Budget,
    /// The namespaces declared by the elements open, for each prefix the
    /// innermost last.
    declared: HashMap<&'n str, Vec<&'n str>>,
    depth: usize,
}

impl<'n> Writer<'_, 'n> {
    fn spend(&mut self, work: usize) -> Result<()> {
        self.budget
            .read(work)
            .ok_or_else(|| Error::other("canonical XML past the limit"))
    }
    fn put(&mut self, text: &str) -> Result<()> {
        self.spend(text.len())?;
        self.out.write_all(text.as_bytes())
    }
    /// `text` with the characters `with` names written as references.
    fn escaped(&mut self, text: &str, with: fn(u8) -> Option<&'static str>) -> Result<()> {
        let mut from = 0;
        for (i, b) in text.bytes().enumerate() {
            if let Some(reference) = with(b) {
                self.put(&text[from..i])?;
                self.put(reference)?;
                from = i + 1;
            }
        }
        self.put(&text[from..])
    }
    fn declaration(&self, prefix: &str) -> Option<&'n str> {
        self.declared.get(prefix)?.last().copied()
    }
    /// Declares `prefix` as `uri` unless it is already so where it's read.
    fn declare(&mut self, new: &mut BTreeMap<&'n str, &'n str>, prefix: &'n str, uri: &'n str) {
        // No default namespace at all is the same as an empty one.
        let now = self.declaration(prefix).or(prefix.is_empty().then_some(""));
        if now != Some(uri) {
            new.insert(prefix, uri);
        }
    }
    fn element(&mut self, node: Node<'n, '_>, apex: bool) -> Result<()> {
        // Deeper than a document may be (`xml::parse`), it wouldn't fit the
        // stack.
        if self.depth > MAX_DEPTH {
            return Err(Error::other("too deep"));
        }
        self.depth += 1;
        self.spend(1 + node.attributes().len())?;
        let name = qualified_name(node);
        let source = node.document().input_text();
        let mut attributes: Vec<(&str, &str, String, &str)> = node
            .attributes()
            .map(|a| {
                (
                    a.namespace().unwrap_or_default(),
                    a.name(),
                    source[a.range_qname()].to_owned(),
                    a.value(),
                )
            })
            .collect();
        // The namespaces it is in, by prefix.
        self.spend(node.namespaces().count())?;
        let mut in_scope: HashMap<&'n str, &'n str> = HashMap::new();
        for n in node.namespaces() {
            in_scope
                .entry(n.name().unwrap_or_default())
                .or_insert(n.uri());
        }
        let mut new = BTreeMap::new();
        if self.method.version == Version::Exclusive {
            // §3: those it uses itself, and those listed.
            let mut used = vec![prefix(name)];
            used.extend(attributes.iter().filter(|a| a.0 != XML).filter_map(|a| {
                let at = a.2.find(':')?;
                in_scope.get_key_value(&a.2[..at]).map(|(name, _)| *name)
            }));
            for prefix in used {
                let uri = in_scope.get(prefix).copied().unwrap_or_default();
                self.declare(&mut new, prefix, uri);
            }
            for listed in &self.method.inclusive {
                match in_scope.get_key_value(listed.as_str()) {
                    Some((name, uri)) => self.declare(&mut new, name, uri),
                    None if listed.is_empty() => self.declare(&mut new, "", ""),
                    None => {}
                }
            }
        } else if apex || start_tag(node).contains("xmlns") {
            for (name, uri) in &in_scope {
                self.declare(&mut new, name, uri);
            }
            if !in_scope.contains_key("") {
                self.declare(&mut new, "", "");
            }
        }
        // §1.3: a relative namespace name is a failure.
        if new
            .values()
            .any(|uri| !uri.is_empty() && !uri.contains(':'))
        {
            return Err(Error::other("a relative namespace name"));
        }
        if apex && self.method.version != Version::Exclusive {
            self.inherit(node, &mut attributes)?;
        }
        attributes.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));

        let mut inner = Vec::new();
        self.put("<")?;
        self.put(name)?;
        for (prefix, uri) in new {
            self.put(" xmlns")?;
            if !prefix.is_empty() {
                self.put(":")?;
                self.put(prefix)?;
            }
            self.put("=\"")?;
            self.escaped(uri, in_attribute)?;
            self.put("\"")?;
            self.declared.entry(prefix).or_default().push(uri);
            inner.push(prefix);
        }
        for (_, _, name, value) in attributes {
            self.put(" ")?;
            self.put(&name)?;
            self.put("=\"")?;
            self.escaped(value, in_attribute)?;
            self.put("\"")?;
        }
        self.put(">")?;
        for child in node.children() {
            if child.is_element() {
                if !(self.skip)(child) {
                    self.element(child, false)?;
                }
            } else {
                self.other(child)?;
            }
        }
        self.put("</")?;
        self.put(name)?;
        self.put(">")?;
        for prefix in inner {
            if let Some(uris) = self.declared.get_mut(prefix) {
                uris.pop();
            }
        }
        self.depth -= 1;
        Ok(())
    }
    /// An element taken from its document keeps the `xml:` attributes of
    /// those it was in: all in 1.0 (§2.4); in 1.1 `xml:lang` and
    /// `xml:space`, and `xml:base` joined, which isn't done here.
    fn inherit(
        &mut self,
        node: Node<'n, '_>,
        attributes: &mut Vec<(&'n str, &'n str, String, &'n str)>,
    ) -> Result<()> {
        let mut had: HashSet<&str> = attributes
            .iter()
            .filter(|a| a.0 == XML)
            .map(|a| a.1)
            .collect();
        for above in node.ancestors().skip(1) {
            for a in above.attributes() {
                self.spend(1 + a.name().len())?;
                if a.namespace() != Some(XML) {
                    continue;
                }
                if self.method.version == Version::Inclusive11 {
                    match a.name() {
                        "lang" | "space" => {}
                        "base" => return Err(Error::other("an inherited xml:base")),
                        _ => continue,
                    }
                }
                if had.insert(a.name()) {
                    self.budget
                        .hold(a.name().len() + 64)
                        .ok_or_else(|| Error::other("canonical XML past the limit"))?;
                    attributes.push((XML, a.name(), format!("xml:{}", a.name()), a.value()));
                }
            }
        }
        Ok(())
    }
    /// Text, a comment or a processing instruction.
    fn other(&mut self, node: Node<'_, '_>) -> Result<()> {
        if let Some(pi) = node.pi() {
            self.put("<?")?;
            self.put(pi.target)?;
            if let Some(value) = pi.value {
                self.put(" ")?;
                self.lines(value)?;
            }
            return self.put("?>");
        }
        let text = node.text().unwrap_or_default();
        if node.is_text() {
            return self.escaped(text, in_text);
        }
        if node.is_comment() && self.method.comments {
            self.put("<!--")?;
            self.lines(text)?;
            self.put("-->")?;
        }
        Ok(())
    }
    /// A comment's or instruction's text, its line ends as XML has them
    /// read (§2.11), which roxmltree leaves as they were.
    fn lines(&mut self, text: &str) -> Result<()> {
        if !text.contains('\r') {
            return self.put(text);
        }
        self.put(&text.replace("\r\n", "\n").replace('\r', "\n"))
    }
}

fn in_text(b: u8) -> Option<&'static str> {
    match b {
        b'&' => Some("&amp;"),
        b'<' => Some("&lt;"),
        b'>' => Some("&gt;"),
        b'\r' => Some("&#xD;"),
        _ => None,
    }
}

fn in_attribute(b: u8) -> Option<&'static str> {
    match b {
        b'&' => Some("&amp;"),
        b'<' => Some("&lt;"),
        b'"' => Some("&quot;"),
        b'\t' => Some("&#x9;"),
        b'\n' => Some("&#xA;"),
        b'\r' => Some("&#xD;"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "c14n_tests.rs"]
mod tests;
