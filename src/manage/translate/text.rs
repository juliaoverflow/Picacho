//! A message's text in pieces to translate, and put back where it was.
//!
//! HTML: every run of text is translated in place, so links, pictures,
//! tables and styles stay as they were; text that isn't prose (scripts,
//! styles, code, addresses, numbers) is left alone. Plain text: each
//! paragraph, its hard-wrapped lines joined, with quoting (`> `) and list
//! markers kept.
//!
//! Also a message's text as a reader sees it (`html_text`), for what reads
//! mail rather than translating it in place (summaries).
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

/// What `html_text` does with an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visit {
    /// Its text is read.
    Read,
    /// It, and all in it, is left out.
    Skip,
    /// It, and everything after it in the document, is left out.
    Stop,
}

/// Elements whose text a reader never sees.
const UNSEEN: &[&str] = &[
    "script", "style", "head", "title", "template", "noscript", "svg", "math", "textarea",
    "select", "object", "iframe", "img",
];

/// Elements set apart as paragraphs (a blank line around them).
const PARAGRAPHS: &[&str] = &[
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "pre",
    "table",
    "ul",
    "ol",
    "dl",
    "hr",
    "figure",
];

/// Elements on lines of their own.
const LINES: &[&str] = &[
    "div",
    "li",
    "tr",
    "dt",
    "dd",
    "section",
    "article",
    "header",
    "footer",
    "aside",
    "nav",
    "main",
    "address",
    "center",
    "caption",
    "details",
    "summary",
    "form",
    "fieldset",
    "legend",
    "figcaption",
    "body",
];

/// Whether an element's own markup hides it: the `hidden` attribute, or a
/// style that shows nothing (display or visibility, no size, no height
/// with overflow hidden, nothing opaque). Mail hides text this way for
/// list previews, and to carry words for a machine that the reader never
/// sees.
fn hidden(attrs: &[html5ever::Attribute]) -> bool {
    attrs.iter().any(|a| {
        let name: &str = &a.name.local;
        if name == "hidden" || (name == "aria-hidden" && a.value.trim() == "true") {
            return true;
        }
        if name != "style" {
            return false;
        }
        let style: String = a
            .value
            .chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect();
        let has = |rule: &str| {
            style.split(';').any(|d| {
                d.strip_suffix("!important").unwrap_or(d) == rule
                    || d.split_once(':').is_some_and(|(k, v)| {
                        let v = v.strip_suffix("!important").unwrap_or(v);
                        format!("{k}:{v}") == rule
                    })
            })
        };
        let zero = |property: &str| {
            ["0", "0px", "0pt", "0em", "0rem", "0%"]
                .iter()
                .any(|z| has(&format!("{property}:{z}")))
        };
        has("display:none")
            || has("visibility:hidden")
            || has("opacity:0")
            || zero("font-size")
            || ((zero("max-height") || zero("height")) && has("overflow:hidden"))
    })
}

/// An element as `html_text`'s `visit` sees it.
pub struct Element<'a> {
    node: &'a Handle,
    name: &'a str,
    attrs: &'a [html5ever::Attribute],
}

impl<'a> Element<'a> {
    /// `node`, an element named `name` with `attrs`, as a walk of its own
    /// sees it (`summarize::text::sanitize_html`), for the same `visit`
    /// functions `html_text` takes.
    pub(crate) fn new(node: &'a Handle, name: &'a str, attrs: &'a [html5ever::Attribute]) -> Self {
        Self { node, name, attrs }
    }

    /// Its local name, lowercase ("div").
    pub fn name(&self) -> &str {
        self.name
    }

    /// The value of its attribute `name`, where it has one.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| &*a.name.local == name)
            .map(|a| &*a.value)
    }

    /// The start of its text, at most `max` bytes, a line for each element
    /// that has text (what's unseen left out).
    pub fn lead(&self, max: usize) -> String {
        let mut out = String::new();
        let mut stack = vec![self.node.clone()];
        while let Some(node) = stack.pop() {
            match &node.data {
                NodeData::Text { contents } => {
                    let text = contents.borrow();
                    let text = text.trim();
                    if !text.is_empty() {
                        for c in text.chars() {
                            if out.len() + c.len_utf8() > max {
                                return out;
                            }
                            out.push(c);
                        }
                        out.push('\n');
                    }
                }
                NodeData::Element { name, .. } if UNSEEN.contains(&&*name.local) => continue,
                NodeData::Element { .. } => {
                    stack.extend(node.children.borrow().iter().rev().cloned());
                }
                _ => {}
            }
            if out.len() >= max {
                break;
            }
        }
        out
    }
}

/// What `html_text` builds: text with whitespace as a browser shows it.
struct Writer {
    out: String,
    limit: usize,
    /// A space is owed before the next word.
    space: bool,
    /// Line breaks owed before the next word (at most two: one blank line).
    breaks: usize,
}

impl Writer {
    fn full(&self) -> bool {
        self.out.len() >= self.limit
    }

    fn lines(&mut self, n: usize) {
        self.breaks = self.breaks.max(n).min(2);
    }

    /// A line break of its own (`<br>`): two in a row leave a blank line.
    fn line_break(&mut self) {
        self.breaks = (self.breaks + 1).min(2);
    }

    fn owed(&mut self) {
        if self.out.is_empty() {
            self.breaks = 0;
            self.space = false;
        }
        if self.breaks > 0 {
            self.out.push_str(&"\n\n"[..self.breaks]);
        } else if self.space {
            self.out.push(' ');
        }
        self.breaks = 0;
        self.space = false;
    }

    fn text(&mut self, text: &str, pre: bool) {
        for c in text.chars() {
            if self.full() {
                return;
            }
            if pre && c == '\n' {
                self.line_break();
            } else if pre && c.is_whitespace() {
                // Kept as written (as a space), except at the very start.
                if !self.out.is_empty() {
                    self.owed();
                    self.out.push(' ');
                }
            } else if c.is_whitespace() {
                self.space = true;
            } else {
                self.owed();
                self.out.push(c);
            }
        }
    }
}

/// `html`'s text as a reader sees it, at most `limit` bytes: no scripts,
/// styles or hidden elements, block elements on lines of their own (list
/// items marked "- "), whitespace as a browser shows it. `visit` says what
/// is done with each element besides.
/// The document is walked without recursion, so nesting can't exhaust the
/// stack.
pub fn html_text(html: &str, limit: usize, visit: impl Fn(&Element) -> Visit) -> String {
    enum Step {
        Enter(Handle),
        /// Leaving an element: the line breaks after it, and whether it
        /// was `pre`.
        Leave(usize, bool),
    }
    let dom = parse(html);
    let mut w = Writer {
        out: String::new(),
        limit,
        space: false,
        breaks: 0,
    };
    let mut pre = 0usize;
    let mut steps = vec![Step::Enter(dom.document.clone())];
    while let Some(step) = steps.pop() {
        if w.full() {
            break;
        }
        let node = match step {
            Step::Leave(breaks, was_pre) => {
                w.lines(breaks);
                pre -= usize::from(was_pre);
                continue;
            }
            Step::Enter(node) => node,
        };
        let mut breaks = 0;
        let mut is_pre = false;
        match &node.data {
            NodeData::Text { contents } => {
                w.text(&contents.borrow(), pre > 0);
                continue;
            }
            NodeData::Element { name, attrs, .. } => {
                let local: &str = &name.local;
                let attrs = attrs.borrow();
                if UNSEEN.contains(&local) || hidden(&attrs) {
                    continue;
                }
                let element = Element {
                    node: &node,
                    name: local,
                    attrs: &attrs,
                };
                match visit(&element) {
                    Visit::Read => {}
                    Visit::Skip => continue,
                    Visit::Stop => break,
                }
                match local {
                    "br" => w.line_break(),
                    "td" | "th" => w.space = true,
                    "li" => {
                        w.lines(1);
                        w.owed();
                        w.out.push_str("- ");
                        breaks = 1;
                    }
                    _ if PARAGRAPHS.contains(&local) => {
                        w.lines(2);
                        breaks = 2;
                        is_pre = local == "pre";
                    }
                    _ if LINES.contains(&local) => {
                        w.lines(1);
                        breaks = 1;
                    }
                    _ => {}
                }
            }
            NodeData::Document => {}
            _ => continue,
        }
        pre += usize::from(is_pre);
        steps.push(Step::Leave(breaks, is_pre));
        for child in node.children.borrow().iter().rev() {
            steps.push(Step::Enter(child.clone()));
        }
    }
    let mut out = w.out;
    if out.len() > limit {
        let mut end = limit;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
    }
    out
}

/// A plain message's prose, for telling its language: quoted lines left out.
pub fn plain_sample(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('>'))
        .take_while(|l| l.trim_end() != "--")
        .collect::<Vec<_>>()
        .join("\n")
}
