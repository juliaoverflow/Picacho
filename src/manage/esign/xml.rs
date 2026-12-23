//! XML from strangers, read for its signatures: bounded before it is
//! parsed, no DTD (so no entities of its own, inside or out), and names as
//! they are written, which canonicalization needs and roxmltree leaves out.
use crate::manage::smime::budget::Budget;
use roxmltree::{Document, Node, ParsingOptions};

/// How much XML is read: more for a trusted list than for an attachment.
/// All of it is checked before the parser runs (`within`).
#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub bytes: usize,
    pub nodes: u32,
    /// Namespace declarations in all of it: an element with one keeps a
    /// list of all those above it.
    pub namespaces: usize,
}

pub(super) const ATTACHMENT: Limits = Limits {
    bytes: 32 << 20,
    nodes: 1_000_000,
    namespaces: 20_000,
};
pub(super) const TRUSTED_LIST: Limits = Limits {
    bytes: 32 << 20,
    nodes: 3_000_000,
    namespaces: 20_000,
};

/// How deep elements may nest: what walks them recurses.
const MAX_DEPTH: usize = 100;
/// The most attributes of one element, declarations too: the parser
/// compares each with every other.
const MAX_ATTRIBUTES: usize = 200;
/// The most namespaces declared where any one element is.
const MAX_IN_SCOPE: usize = 200;
/// The longest name of an element or attribute, and of a namespace:
/// canonical XML writes them again and again.
const MAX_NAME: usize = 256;
const MAX_NAMESPACE: usize = 1024;

pub(super) const DSIG: &str = "http://www.w3.org/2000/09/xmldsig#";

/// The document as text, by its byte order mark, its declaration, or as
/// UTF-8; `None` where it isn't what it says it is.
pub(super) fn text_of(bytes: &[u8], limits: Limits) -> Option<String> {
    if bytes.len() > limits.bytes {
        return None;
    }
    let encoding = match encoding_rs::Encoding::for_bom(bytes) {
        Some((encoding, _)) => encoding,
        None => {
            let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).into_owned();
            let declared = head
                .strip_prefix("<?xml")
                .and_then(|h| h.split_once("?>"))
                .and_then(|(h, _)| h.split_once("encoding"))
                .map(|(_, h)| h.trim_start_matches([' ', '\t', '\r', '\n', '=']))
                .and_then(|h| {
                    let quote = h.chars().next().filter(|c| matches!(c, '"' | '\''))?;
                    h[1..].split(quote).next()
                });
            match declared {
                Some(label) => encoding_rs::Encoding::for_label(label.as_bytes())?,
                None => encoding_rs::UTF_8,
            }
        }
    };
    let (text, _, damaged) = encoding.decode(bytes);
    (!damaged).then(|| text.into_owned())
}

/// Whether `text` is within `limits` and those above, told by its tags
/// alone. Markup inside comments and CDATA is skipped. A tag that can't be
/// read is refused here, as the parser would.
fn within(text: &str, limits: Limits) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut declared = 0;
    // How many namespaces each element that is open declares.
    let mut open: Vec<usize> = Vec::new();
    let mut in_scope = 0;
    while let Some(start) = memchr::memchr(b'<', &bytes[at..]).map(|i| at + i) {
        let rest = &bytes[start..];
        let skip = |end: &[u8]| {
            memchr::memmem::find(rest, end).map_or(bytes.len(), |i| start + i + end.len())
        };
        if rest.starts_with(b"<!--") {
            at = skip(b"-->");
        } else if rest.starts_with(b"<![CDATA[") {
            at = skip(b"]]>");
        } else if rest.starts_with(b"<?") {
            at = skip(b"?>");
        } else if rest.starts_with(b"</") {
            in_scope -= open.pop().unwrap_or(0);
            at = start + 2;
        } else {
            let end = start + tag_end(rest);
            let Some(namespaces) = declarations(&bytes[start..end]) else {
                return false;
            };
            declared += namespaces;
            if declared > limits.namespaces || in_scope + namespaces > MAX_IN_SCOPE {
                return false;
            }
            if !bytes[..end].ends_with(b"/>") {
                in_scope += namespaces;
                open.push(namespaces);
                if open.len() > MAX_DEPTH {
                    return false;
                }
            }
            at = end;
        }
    }
    true
}

/// How many namespaces a start tag declares; `None` where it isn't one, or
/// has more attributes or longer names than it may.
fn declarations(tag: &[u8]) -> Option<usize> {
    let space = |b: &u8| matches!(b, b' ' | b'\t' | b'\r' | b'\n');
    let name = |from: &[u8]| {
        let end = from
            .iter()
            .position(|b| space(b) || matches!(b, b'=' | b'/' | b'>'))?;
        (1..=MAX_NAME).contains(&end).then_some(end)
    };
    let mut rest = &tag[1..];
    rest = &rest[name(rest)?..];
    let (mut attributes, mut namespaces) = (0, 0);
    loop {
        rest = &rest[rest.iter().take_while(|b| space(b)).count()..];
        match rest.first()? {
            b'>' => return Some(namespaces),
            b'/' => return (rest == b"/>").then_some(namespaces),
            _ => {}
        }
        attributes += 1;
        if attributes > MAX_ATTRIBUTES {
            return None;
        }
        let (called, after) = rest.split_at(name(rest)?);
        let after = &after[after.iter().take_while(|b| space(b)).count()..];
        let after = after.strip_prefix(b"=")?;
        let after = &after[after.iter().take_while(|b| space(b)).count()..];
        let (quote, value) = after.split_first()?;
        if !matches!(quote, b'"' | b'\'') {
            return None;
        }
        let length = memchr::memchr(*quote, value)?;
        if called == b"xmlns" || called.starts_with(b"xmlns:") {
            namespaces += 1;
            if length > MAX_NAMESPACE {
                return None;
            }
        }
        rest = &value[length + 1..];
    }
}

/// The length of the tag `bytes` starts with, its `>` included.
fn tag_end(bytes: &[u8]) -> usize {
    let mut quote = None;
    for (i, &b) in bytes.iter().enumerate() {
        match (quote, b) {
            (Some(q), _) if q == b => quote = None,
            (None, b'"' | b'\'') => quote = Some(b),
            (None, b'>') => return i + 1,
            _ => {}
        }
    }
    bytes.len()
}

/// What the parser keeps for each element, text or attribute, about.
const NODE: usize = 80;

/// Parses `text`: `None` for one past the limits, with a DTD, or that isn't
/// well-formed XML 1.0.
pub(super) fn parse<'a>(text: &'a str, limits: Limits, budget: &Budget) -> Option<Document<'a>> {
    budget.clock()?;
    // Gone through before it is parsed, by the parser, and by who asked.
    budget.read(text.len().saturating_mul(4))?;
    let marks = memchr::memchr2_iter(b'<', b'=', text.as_bytes()).count();
    budget.hold(marks.saturating_mul(NODE))?;
    // Canonical XML is defined for XML 1.0 alone.
    let declaration = text
        .trim_start_matches('\u{feff}')
        .strip_prefix("<?xml ")
        .and_then(|t| t.split_once("?>"))
        .map(|(d, _)| d);
    if declaration.is_some_and(|d| d.contains("1.1")) || !within(text, limits) {
        return None;
    }
    Document::parse_with_options(
        text,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit: limits.nodes,
            ..ParsingOptions::default()
        },
    )
    .ok()
}

/// An element's start tag as written.
pub(super) fn start_tag<'a>(node: Node<'a, '_>) -> &'a str {
    let text = &node.document().input_text()[node.range()];
    &text[..tag_end(text.as_bytes())]
}

/// An element's name as written, prefix and all.
pub(super) fn qualified_name<'a>(node: Node<'a, '_>) -> &'a str {
    let tag = start_tag(node).get(1..).unwrap_or_default();
    let end = tag
        .find(|c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>'))
        .unwrap_or(tag.len());
    &tag[..end]
}

pub(super) fn prefix(name: &str) -> &str {
    name.split_once(':').map_or("", |(prefix, _)| prefix)
}

/// The one child element of `node` with this name; `None` where there are
/// several, so that nothing read depends on which one is meant.
pub(super) fn child<'a, 'i>(node: Node<'a, 'i>, space: &str, name: &str) -> Option<Node<'a, 'i>> {
    let mut found = children(node, space, name);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

pub(super) fn children<'a, 'i>(
    node: Node<'a, 'i>,
    space: &str,
    name: &str,
) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children()
        .filter(move |n| n.is_element() && n.has_tag_name((space, name)))
}

/// An element's text, where it holds nothing else (comments aside), so that
/// a value split around another element isn't read as half of it.
pub(super) fn text<'a>(node: Node<'a, '_>) -> Option<String> {
    if node.children().any(|c| c.is_element()) {
        return None;
    }
    Some(
        node.children()
            .filter(Node::is_text)
            .filter_map(|c| c.text())
            .collect::<String>(),
    )
}

/// An element's base64 (its line breaks and spaces passed over).
pub(super) fn base64(node: Node<'_, '_>) -> Option<Vec<u8>> {
    use base64::Engine as _;
    let text: String = text(node)?
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    base64::engine::general_purpose::STANDARD.decode(text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dtd_is_refused() {
        for text in [
            "<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>",
            "<!DOCTYPE a SYSTEM \"file:///etc/passwd\"><a/>",
            "<!DOCTYPE a [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><a>&x;</a>",
            "<!DOCTYPE a><a/>",
            "<a>&x;</a>",
            "<?xml version=\"1.1\"?><a/>",
        ] {
            assert!(parse(text, ATTACHMENT, &Budget::new()).is_none(), "{text}");
        }
        assert!(
            parse(
                "<?xml version=\"1.0\"?><a>&lt;&#65;</a>",
                ATTACHMENT,
                &Budget::new()
            )
            .is_some()
        );
    }

    #[test]
    fn deep_and_crowded_documents_are_refused() {
        let nested = |n: usize| "<a>".repeat(n) + &"</a>".repeat(n);
        assert!(parse(&nested(MAX_DEPTH), ATTACHMENT, &Budget::new()).is_some());
        assert!(parse(&nested(MAX_DEPTH + 1), ATTACHMENT, &Budget::new()).is_none());
        assert!(parse(&nested(1_000_000), ATTACHMENT, &Budget::new()).is_none());
        let wide = format!("<r>{}</r>", "<a b='>'/>".repeat(MAX_DEPTH * 2));
        assert!(parse(&wide, ATTACHMENT, &Budget::new()).is_some());
        let quoted = format!("<r><!--{0}--><![CDATA[{0}]]></r>", "<a>".repeat(500));
        assert!(parse(&quoted, ATTACHMENT, &Budget::new()).is_some());
        let fits = |text: &str| parse(text, ATTACHMENT, &Budget::new()).is_some();
        let declared =
            |n: usize| -> String { (0..n).map(|i| format!(" xmlns:n{i}='urn:{i}'")).collect() };
        assert!(fits(&format!("<r{}/>", declared(MAX_IN_SCOPE))));
        assert!(!fits(&format!("<r{}/>", declared(MAX_IN_SCOPE + 1))));
        // Together with those of the elements it is in, but not beside.
        let half = declared(MAX_IN_SCOPE / 2 + 1);
        assert!(!fits(&format!("<r{half}><a{half}/></r>")));
        assert!(fits(&format!("<r><a{half}/><a{half}/></r>")));
        let many = format!("<a{}/>", declared(100)).repeat(ATTACHMENT.namespaces / 100 + 1);
        assert!(!fits(&format!("<r>{many}</r>")));
        let attributes = |n: usize| -> String { (0..n).map(|i| format!(" a{i} = '='")).collect() };
        assert!(fits(&format!("<r{}/>", attributes(MAX_ATTRIBUTES))));
        assert!(!fits(&format!("<r{}/>", attributes(MAX_ATTRIBUTES + 1))));
        let long = "n".repeat(MAX_NAME);
        assert!(fits(&format!("<{long} {long}=\"\"/>")));
        assert!(!fits(&format!("<n{long}/>")) && !fits(&format!("<a n{long}=''/>")));
        let uri = |n: usize| format!("<a xmlns='urn:{}'/>", "n".repeat(n));
        assert!(fits(&uri(MAX_NAMESPACE - 4)) && !fits(&uri(MAX_NAMESPACE)));
    }

    #[test]
    fn text_is_read_in_the_encoding_it_names() {
        let latin = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><a>caf\xe9</a>";
        assert!(text_of(latin, ATTACHMENT).unwrap().contains("café"));
        assert!(text_of(b"<a>caf\xe9</a>", ATTACHMENT).is_none());
        let utf16: Vec<u8> = "\u{feff}<a>é</a>"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert!(text_of(&utf16, ATTACHMENT).unwrap().contains("é"));
        assert!(text_of(b"<?xml version='1.0' encoding='made-up'?><a/>", ATTACHMENT).is_none());
    }
}
