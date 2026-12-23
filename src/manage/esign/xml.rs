//! XML from strangers, read for its signatures: what parsing it may take is
//! paid for before, and what it holds is bounded after, no DTD (so no entities of its own, inside or out), and names as
//! they are written, which canonicalization needs and roxmltree leaves out.
use crate::manage::smime::budget::Budget;
use roxmltree::{Document, Node, ParsingOptions};

/// How much XML is read: more for a trusted list than for an attachment.
#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub bytes: usize,
    pub nodes: u32,
}

pub(super) const ATTACHMENT: Limits = Limits {
    bytes: 32 << 20,
    nodes: 1_000_000,
};
pub(super) const TRUSTED_LIST: Limits = Limits {
    bytes: 32 << 20,
    nodes: 3_000_000,
};

/// How deep elements may nest: what writes them recurses.
pub(super) const MAX_DEPTH: usize = 100;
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

/// Pays for what the parser compares, told by counting marks wherever they
/// are: in a comment or a text too, so that nothing in the file can hide
/// one the parser finds.
fn afford(text: &str, budget: &Budget) -> Option<()> {
    let bytes = text.as_bytes();
    budget.clock()?;
    // Gone through here, by the parser, and by who asked.
    budget.read(text.len().saturating_mul(4))?;
    let mut marks = 0usize;
    // An element's attributes are between its `<` and the next, which no
    // value may have in it. Each is compared with every other.
    for piece in bytes.split(|b| *b == b'<') {
        let quoted = |at: &usize| {
            let value = piece[at + 1..].iter().find(|b| !b.is_ascii_whitespace());
            matches!(value, Some(b'"' | b'\''))
        };
        let attributes = memchr::memchr_iter(b'=', piece).filter(quoted).count();
        budget.read(attributes.saturating_mul(attributes).saturating_mul(4))?;
        marks += 1 + attributes;
    }
    budget.hold(marks.saturating_mul(NODE))?;
    // Each name's prefix is looked for among the namespaces declared, and
    // an element with one keeps a list of all it is in.
    let namespaces = memchr::memmem::find_iter(bytes, b"xmlns").count();
    budget.read(marks.saturating_mul(namespaces).saturating_mul(2))?;
    budget.hold(namespaces.saturating_mul(namespaces).saturating_mul(2))
}

/// Whether what was parsed is within the limits above. Nodes are in the
/// order they are written in, each after the one it is in.
fn within(doc: &Document<'_>, budget: &Budget) -> bool {
    let mut depths: Vec<u8> = Vec::new();
    let short = |name: &str| name.len() <= MAX_NAME;
    let fits = |node: Node<'_, '_>| {
        let namespaces = node.namespaces();
        budget.read(1 + namespaces.len()).is_some()
            && namespaces.len() <= MAX_IN_SCOPE
            && short(node.tag_name().name())
            && node.attributes().all(|a| short(a.name()))
            && node
                .namespaces()
                .all(|n| n.name().is_none_or(short) && n.uri().len() <= MAX_NAMESPACE)
    };
    budget.each(doc.descendants()).all(|node| {
        let above = node.parent().map_or(0, |p| depths[p.id().get_usize()]);
        let depth = above + u8::from(node.is_element());
        depths.push(depth);
        usize::from(depth) <= MAX_DEPTH && (!node.is_element() || fits(node))
    }) && !budget.spent()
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
    // Canonical XML is defined for XML 1.0 alone.
    let declaration = text
        .trim_start_matches('\u{feff}')
        .strip_prefix("<?xml ")
        .and_then(|t| t.split_once("?>"))
        .map(|(d, _)| d);
    if declaration.is_some_and(|d| d.contains("1.1")) {
        return None;
    }
    afford(text, budget)?;
    Document::parse_with_options(
        text,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit: limits.nodes,
            ..ParsingOptions::default()
        },
    )
    .ok()
    .filter(|doc| within(doc, budget))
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
        // What a comment or CDATA ends with can be what one begins with.
        for (from, to) in [
            ("<!--><![CDATA[-->", "<!--]]>-->"),
            ("<!---><!--x-->", "<!---->"),
            ("<![CDATA[]><!--]]>", "<![CDATA[-->]]>"),
        ] {
            let hidden = |n| format!("<r>{from}{}{to}</r>", nested(n));
            let read = |n| parse(&hidden(n), ATTACHMENT, &Budget::new()).is_some();
            assert!(!read(MAX_DEPTH), "{from}");
        }
        let fits = |text: &str| parse(text, ATTACHMENT, &Budget::new()).is_some();
        let from = |first: usize, n: usize| -> String {
            (first..first + n)
                .map(|i| format!(" xmlns:n{i}='urn:{i}'"))
                .collect()
        };
        let declared = |n| from(0, n);
        assert!(fits(&format!("<r{}/>", declared(MAX_IN_SCOPE))));
        assert!(!fits(&format!("<r{}/>", declared(MAX_IN_SCOPE + 1))));
        // Together with those of the elements it is in, but not beside.
        let half = declared(MAX_IN_SCOPE / 2 + 1);
        let other = from(MAX_IN_SCOPE, MAX_IN_SCOPE / 2);
        assert!(!fits(&format!("<r{half}><a{other}/></r>")));
        assert!(fits(&format!("<r><a{half}/><a{half}/></r>")));
        let attributes = |n: usize| -> String { (0..n).map(|i| format!(" a{i} = '='")).collect() };
        assert!(fits(&format!("<r{}/>", attributes(1_000))));
        assert!(!fits(&format!("<r{}/>", attributes(100_000))));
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
