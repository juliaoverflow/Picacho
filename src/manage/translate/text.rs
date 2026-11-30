//! A message's text in pieces to translate, and put back where it was.
//!
//! HTML: every run of text is translated in place, so links, pictures,
//! tables and styles stay as they were; text that isn't prose (scripts,
//! styles, code, addresses, numbers) is left alone. Plain text: each
//! paragraph, its hard-wrapped lines joined, with quoting (`> `) and list
//! markers kept.
use anyhow::Result;
use html5ever::tendril::TendrilSink as _;
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// Elements whose text is never translated.
const KEPT: &[&str] = &[
    "script", "style", "head", "title", "pre", "code", "kbd", "samp", "var", "textarea", "svg",
    "math", "noscript", "template",
];

/// Whether `text` holds anything to translate: letters, and not an address.
fn prose(text: &str) -> bool {
    let t = text.trim();
    if t.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return false;
    }
    let one_word = !t.contains(char::is_whitespace);
    let address =
        t.contains("://") || t.starts_with("www.") || (t.contains('@') && t.contains('.'));
    !(one_word && address)
}

/// `text` split around its words: the whitespace before, the words, the
/// whitespace after (kept when the words are replaced).
fn trimmed(text: &str) -> (&str, &str, &str) {
    let start = text.len() - text.trim_start().len();
    let end = text.trim_end().len();
    if start >= end {
        return (text, "", "");
    }
    (&text[..start], &text[start..end], &text[end..])
}

/// Collects the text nodes worth translating, in document order.
fn collect(node: &Handle, out: &mut Vec<Handle>) {
    match &node.data {
        NodeData::Text { contents } => {
            if prose(&contents.borrow()) {
                out.push(node.clone());
            }
        }
        NodeData::Element { name, attrs, .. } => {
            let local: &str = &name.local;
            if KEPT.contains(&local) {
                return;
            }
            // Marked as not for translation (HTML's translate="no").
            let no = attrs.borrow().iter().any(|a| {
                &*a.name.local == "translate" && a.value.trim().eq_ignore_ascii_case("no")
            });
            if no {
                return;
            }
            for child in node.children.borrow().iter() {
                collect(child, out);
            }
        }
        NodeData::Document => {
            for child in node.children.borrow().iter() {
                collect(child, out);
            }
        }
        _ => {}
    }
}

fn parse(html: &str) -> RcDom {
    html5ever::parse_document(RcDom::default(), Default::default()).one(html)
}

/// An HTML message's prose, for telling its language.
pub fn html_sample(html: &str) -> String {
    let dom = parse(html);
    let mut nodes = Vec::new();
    collect(&dom.document, &mut nodes);
    let mut out = String::new();
    for node in nodes {
        if let NodeData::Text { contents } = &node.data {
            out.push_str(contents.borrow().trim());
            out.push('\n');
        }
        if out.len() > 6000 {
            break;
        }
    }
    out
}

/// `html` with its prose translated by `translate`, which gets every piece
/// at once and gives back one translation for each, in order.
pub fn translate_html(
    html: &str,
    translate: impl FnOnce(&[String]) -> Result<Vec<String>>,
) -> Result<String> {
    use html5ever::{serialize, serialize::SerializeOpts};
    let dom = parse(html);
    let mut nodes = Vec::new();
    collect(&dom.document, &mut nodes);
    let pieces: Vec<String> = nodes
        .iter()
        .map(|n| match &n.data {
            NodeData::Text { contents } => trimmed(&contents.borrow()).1.to_owned(),
            _ => String::new(),
        })
        .collect();
    let translated = translate(&pieces)?;
    for (node, new) in nodes.iter().zip(translated) {
        if let NodeData::Text { contents } = &node.data {
            let old = contents.borrow().to_string();
            let (before, _, after) = trimmed(&old);
            *contents.borrow_mut() = format!("{before}{}{after}", new.trim()).into();
        }
    }
    let mut out = Vec::with_capacity(html.len() + 64);
    let document: markup5ever_rcdom::SerializableHandle = dom.document.clone().into();
    serialize(&mut out, &document, SerializeOpts::default())?;
    Ok(String::from_utf8(out).unwrap_or_default())
}

/// A line's quoting ("> > ") and list marker ("- ", "1. "), and its text.
fn prefix(line: &str) -> (&str, &str, &str) {
    let mut quote = 0;
    let bytes = line.as_bytes();
    while quote < bytes.len() && (bytes[quote] == b'>' || bytes[quote] == b' ') {
        quote += 1;
    }
    // Leading spaces alone aren't quoting.
    if !line[..quote].contains('>') {
        quote = 0;
    }
    let rest = &line[quote..];
    let marker = ["- ", "* ", "• "]
        .iter()
        .find(|m| rest.starts_with(**m))
        .map(|m| m.len())
        .or_else(|| {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0 && digits < 4 && rest[digits..].starts_with(". ")).then_some(digits + 2)
        })
        .unwrap_or(0);
    (&line[..quote], &rest[..marker], &rest[marker..])
}

/// One paragraph of a plain message: its quoting, list marker and text.
#[derive(Debug, PartialEq)]
enum Line {
    Blank(String),
    Kept(String),
    Text {
        quote: String,
        marker: String,
        text: String,
    },
}

fn paragraphs(text: &str) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for line in text.lines() {
        let (quote, marker, rest) = prefix(line.trim_end());
        if rest.trim().is_empty() {
            out.push(Line::Blank(line.to_owned()));
            continue;
        }
        // Signatures and lines of symbols stay as they are.
        if line.trim_end() == "-- " || line == "--" || !prose(rest) {
            out.push(Line::Kept(line.to_owned()));
            continue;
        }
        // A wrapped line continues the paragraph above it: same quoting, no
        // list marker of its own.
        if marker.is_empty()
            && let Some(Line::Text {
                quote: q, text: t, ..
            }) = out.last_mut()
            && q == quote
        {
            t.push(' ');
            t.push_str(rest.trim());
            continue;
        }
        out.push(Line::Text {
            quote: quote.to_owned(),
            marker: marker.to_owned(),
            text: rest.trim().to_owned(),
        });
    }
    out
}

/// A plain message with each paragraph translated by `translate`, which
/// gets every paragraph at once and gives back one for each, in order.
pub fn translate_plain(
    text: &str,
    translate: impl FnOnce(&[String]) -> Result<Vec<String>>,
) -> Result<String> {
    let lines = paragraphs(text);
    let pieces: Vec<String> = lines
        .iter()
        .filter_map(|l| match l {
            Line::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    let mut translated = translate(&pieces)?.into_iter();
    let mut out = String::with_capacity(text.len() + 64);
    for line in lines {
        match line {
            Line::Blank(l) | Line::Kept(l) => out.push_str(&l),
            Line::Text { quote, marker, .. } => {
                out.push_str(&quote);
                out.push_str(&marker);
                out.push_str(translated.next().unwrap_or_default().trim());
            }
        }
        out.push('\n');
    }
    Ok(out)
}

/// A plain message's prose, for telling its language: quoted lines left out.
pub fn plain_sample(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('>'))
        .take_while(|l| l.trim_end() != "--")
        .collect::<Vec<_>>()
        .join("\n")
}
