//! Office documents read for the preview with their structure: Word's
//! `.docx` and OpenDocument's `.odt` as headings, paragraphs (bold,
//! italic, underlined and struck-through text), lists and tables; Excel's
//! `.xlsx` and OpenDocument's `.ods` as their sheets' tables.
//!
//! Only what is shown is read, as text: no macros, no embedded objects,
//! no pictures, no fields evaluated, nothing linked to loaded. A sheet's
//! cells show the values the file stores (formulas' last results, numbers
//! and dates as stored). Every part read is held to a size, the XML to a
//! number of nodes (and no DTD, so no entity expansion), and what is kept
//! to `MAX_BLOCKS` blocks, `text::MAX_TEXT` of text and the table limits.

use super::csv::{MAX_CELL_BYTES, MAX_COLUMNS, MAX_ROWS, Table, kept_cell};
use super::text::{MAX_TEXT, sanitize};
use std::collections::HashMap;
use std::io::Read;
use std::ops::Range;
use std::sync::Arc;

/// The most entries a document's zip may list.
const MAX_ENTRIES: usize = 4096;
/// The most one part (an XML file) may inflate to, and all parts read.
const MAX_PART: u64 = 48 << 20;
const MAX_INFLATED: u64 = 160 << 20;
/// The most XML nodes one part may have.
const MAX_NODES: u32 = 3_000_000;
/// The most blocks (paragraphs, headings, table rows) kept.
pub const MAX_BLOCKS: usize = 100_000;
/// The longest paragraph kept, in bytes.
const MAX_PARAGRAPH: usize = 32 * 1024;
/// The most sheets of a workbook, and shared strings, read.
pub const MAX_SHEETS: usize = 64;
const MAX_SHARED: usize = 1_000_000;
/// The most cells of a workbook kept.
const MAX_CELLS: usize = 2_000_000;
/// How many spaces `<text:s c="…"/>` may stand for.
const MAX_SPACES: usize = 64;
/// The most levels of nesting followed (lists in lists, tables in cells…).
const MAX_DEPTH: usize = 64;

/// How a range of a paragraph's text is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

impl Style {
    fn plain(self) -> bool {
        self == Self::default()
    }
    fn merge(self, other: Self) -> Self {
        Self {
            bold: self.bold || other.bold,
            italic: self.italic || other.italic,
            underline: self.underline || other.underline,
            strike: self.strike || other.strike,
        }
    }
}

/// One block of a document, as shown.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A heading (`level` 1–6) or a paragraph (`level` 0): its text made
    /// safe to show, the ranges set otherwise, how deep in a list it is,
    /// and its list marker ("•", "3.", "b)").
    Paragraph {
        text: Arc<str>,
        styles: Vec<(Range<usize>, Style)>,
        level: u8,
        indent: u8,
        marker: Option<Arc<str>>,
    },
    /// A row of a table: its cells' text, each column's share of the
    /// table's width (in hundredths), and whether it heads the table.
    Row {
        cells: Vec<Arc<str>>,
        widths: Arc<Vec<u16>>,
        header: bool,
    },
}

/// A document's blocks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Document {
    pub blocks: Vec<Block>,
    /// Whether there was more than kept.
    pub truncated: bool,
}

impl Document {
    /// The document as plain text: a line each paragraph, table rows with
    /// their cells apart by tabs.
    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for block in &self.blocks {
            if !out.is_empty() {
                out.push('\n');
            }
            match block {
                Block::Paragraph {
                    text,
                    marker,
                    indent,
                    ..
                } => {
                    for _ in 0..*indent {
                        out.push_str("  ");
                    }
                    if let Some(marker) = marker {
                        out.push_str(marker);
                        out.push(' ');
                    }
                    out.push_str(text);
                }
                Block::Row { cells, .. } => {
                    for (i, cell) in cells.iter().enumerate() {
                        if i > 0 {
                            out.push('\t');
                        }
                        out.push_str(cell);
                    }
                }
            }
            if out.len() >= MAX_TEXT {
                break;
            }
        }
        out
    }

    /// Whether it has any text.
    pub fn is_empty(&self) -> bool {
        self.blocks.iter().all(|b| match b {
            Block::Paragraph { text, .. } => text.trim().is_empty(),
            Block::Row { cells, .. } => cells.iter().all(|c| c.trim().is_empty()),
        })
    }
}

/// A workbook's sheets: name (made safe to show) and table.
pub type Sheets = Vec<(Arc<str>, Arc<Table>)>;

// ---------------------------------------------------------------------
// Reading the package.

/// A document's zip, its parts read within `MAX_PART` each and
/// `MAX_INFLATED` in all.
struct Package<'a> {
    zip: zip::ZipArchive<std::io::Cursor<&'a [u8]>>,
    left: u64,
}

impl<'a> Package<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        let zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
        if zip.len() > MAX_ENTRIES {
            return None;
        }
        Some(Self {
            zip,
            left: MAX_INFLATED,
        })
    }

    /// The part named `name`, as text; `None` if it isn't there, is
    /// encrypted, or is larger than allowed.
    fn read(&mut self, name: &str) -> Option<String> {
        let limit = MAX_PART.min(self.left);
        let mut file = self.zip.by_name(name).ok()?;
        if file.size() > limit {
            return None;
        }
        let mut out = Vec::new();
        file.by_ref().take(limit + 1).read_to_end(&mut out).ok()?;
        if out.len() as u64 > limit {
            return None;
        }
        self.left -= out.len() as u64;
        Some(match String::from_utf8(out) {
            Ok(s) => s,
            Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
        })
    }
}

fn parse(xml: &str) -> Option<roxmltree::Document<'_>> {
    roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: MAX_NODES,
            ..Default::default()
        },
    )
    .ok()
}

/// An attribute by its local name (whatever its namespace prefix).
fn attr<'a>(node: roxmltree::Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name() == name)
        .map(|a| a.value())
}

fn named<'a, 'i>(
    node: roxmltree::Node<'a, 'i>,
    name: &'a str,
) -> impl Iterator<Item = roxmltree::Node<'a, 'i>> + 'a {
    node.children()
        .filter(move |c| c.is_element() && c.tag_name().name() == name)
}

fn child<'a, 'i>(node: roxmltree::Node<'a, 'i>, name: &str) -> Option<roxmltree::Node<'a, 'i>> {
    node.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

/// Whether an on/off property (`<w:b/>`, `<w:b w:val="0"/>`) is on.
fn on(node: Option<roxmltree::Node<'_, '_>>) -> bool {
    node.is_some_and(|n| !matches!(attr(n, "val"), Some("0" | "false" | "off" | "none")))
}

// ---------------------------------------------------------------------
// Building blocks.

/// Text being gathered for one paragraph: made safe to show a run at a
/// time, with each run's style.
#[derive(Default)]
struct Line {
    text: String,
    styles: Vec<(Range<usize>, Style)>,
    cut: bool,
}

impl Line {
    fn push(&mut self, raw: &str, style: Style) {
        if raw.is_empty() || self.cut {
            return;
        }
        let (shown, cut, _) = sanitize(raw);
        let room = MAX_PARAGRAPH.saturating_sub(self.text.len());
        let shown = if shown.len() > room {
            self.cut = true;
            &shown[..super::text::floor_char_boundary(&shown, room)]
        } else {
            self.cut |= cut;
            &shown[..]
        };
        let start = self.text.len();
        self.text.push_str(shown);
        if !style.plain() && start < self.text.len() {
            match self.styles.last_mut() {
                Some((range, s)) if *s == style && range.end == start => {
                    range.end = self.text.len()
                }
                _ => self.styles.push((start..self.text.len(), style)),
            }
        }
    }
}

/// The blocks gathered, within their limits.
#[derive(Default)]
struct Blocks {
    doc: Document,
    text: usize,
}

impl Blocks {
    fn full(&self) -> bool {
        self.doc.blocks.len() >= MAX_BLOCKS || self.text >= MAX_TEXT
    }

    fn paragraph(&mut self, line: Line, level: u8, indent: u8, marker: Option<String>) {
        if self.full() {
            self.doc.truncated = true;
            return;
        }
        self.doc.truncated |= line.cut;
        self.text += line.text.len();
        self.doc.blocks.push(Block::Paragraph {
            text: Arc::from(line.text),
            styles: line.styles,
            level: level.min(6),
            indent: indent.min(8),
            marker: marker.map(Arc::from),
        });
    }

    /// Lines of one paragraph (a line break starts another): the first
    /// with the marker, the rest under it.
    fn paragraphs(&mut self, lines: Vec<Line>, level: u8, indent: u8, marker: Option<String>) {
        let mut marker = marker;
        let mut any = false;
        for line in lines {
            // An empty line between paragraphs is kept (spacing), but not
            // an empty line a break left at the end.
            if line.text.is_empty() && any {
                continue;
            }
            any = true;
            self.paragraph(line, level, indent, marker.take());
        }
    }

    /// A table's rows (cells' text), its first row a header if `header`.
    fn table(&mut self, rows: Vec<Vec<String>>, header: bool) {
        let columns = rows
            .iter()
            .map(Vec::len)
            .max()
            .unwrap_or(0)
            .min(MAX_COLUMNS);
        if columns == 0 {
            return;
        }
        let mut chars = vec![3usize; columns];
        let rows: Vec<Vec<Arc<str>>> = rows
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .take(columns)
                    .enumerate()
                    .map(|(i, cell)| {
                        let one_line: String = cell
                            .chars()
                            .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
                            .collect();
                        let (shown, cut, _) = sanitize(one_line.trim());
                        self.doc.truncated |= cut;
                        chars[i] = chars[i].max(shown.chars().count().min(40));
                        Arc::from(shown)
                    })
                    .collect()
            })
            .collect();
        let total: usize = chars.iter().sum::<usize>().max(1);
        let widths = Arc::new(
            chars
                .iter()
                .map(|c| ((c * 10_000 / total) as u16).max(1))
                .collect::<Vec<_>>(),
        );
        for (i, cells) in rows.into_iter().enumerate() {
            if self.full() {
                self.doc.truncated = true;
                return;
            }
            self.text += cells.iter().map(|c| c.len()).sum::<usize>();
            self.doc.blocks.push(Block::Row {
                cells,
                widths: widths.clone(),
                header: header && i == 0,
            });
        }
    }
}

/// A list item's marker: `n` (from 1) in `format` at `level`.
fn marker(format: &str, n: u32, level: usize) -> String {
    match format {
        "bullet" | "" => ["•", "◦", "▪"][level % 3].to_owned(),
        "lowerLetter" | "a" => format!("{})", letters(n, false)),
        "upperLetter" | "A" => format!("{}.", letters(n, true)),
        "lowerRoman" | "i" => format!("{}.", roman(n).to_lowercase()),
        "upperRoman" | "I" => format!("{}.", roman(n)),
        _ => format!("{n}."),
    }
}

fn letters(mut n: u32, upper: bool) -> String {
    let mut out = Vec::new();
    while n > 0 && out.len() < 8 {
        n -= 1;
        out.push(char::from(if upper { b'A' } else { b'a' } + (n % 26) as u8));
        n /= 26;
    }
    out.iter().rev().collect()
}

fn roman(n: u32) -> String {
    if n == 0 || n >= 4000 {
        return n.to_string();
    }
    let mut n = n;
    let mut out = String::new();
    for (value, digits) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out.push_str(digits);
            n -= value;
        }
    }
    out
}

/// List counters: each list's numbers at each level.
#[derive(Default)]
struct Counters(HashMap<String, [u32; 10]>);

impl Counters {
    fn next(&mut self, list: &str, level: usize) -> u32 {
        let level = level.min(9);
        let c = self.0.entry(list.to_owned()).or_default();
        c[level] = c[level].saturating_add(1);
        for deeper in &mut c[level + 1..] {
            *deeper = 0;
        }
        c[level]
    }
}

// ---------------------------------------------------------------------
// Word (.docx).

/// Paragraph styles' heading levels, by style id.
fn docx_headings(xml: &str) -> HashMap<String, u8> {
    let mut out = HashMap::new();
    let Some(doc) = parse(xml) else {
        return out;
    };
    for style in doc
        .root_element()
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "style")
    {
        let Some(id) = attr(style, "styleId") else {
            continue;
        };
        let name = child(style, "name")
            .and_then(|n| attr(n, "val"))
            .unwrap_or("")
            .to_ascii_lowercase();
        let level = if name == "title" {
            Some(1)
        } else if let Some(n) = name.strip_prefix("heading ") {
            n.trim().parse::<u8>().ok()
        } else {
            child(style, "pPr")
                .and_then(|p| child(p, "outlineLvl"))
                .and_then(|o| attr(o, "val"))
                .and_then(|v| v.parse::<u8>().ok())
                .filter(|v| *v < 9)
                .map(|v| v + 1)
        };
        if let Some(level) = level {
            out.insert(id.to_owned(), level.clamp(1, 6));
        }
    }
    out
}

/// Lists' number formats, by (list id, level).
fn docx_numbering(xml: &str) -> HashMap<(String, usize), String> {
    let mut out = HashMap::new();
    let Some(doc) = parse(xml) else {
        return out;
    };
    let root = doc.root_element();
    let mut abstracts: HashMap<&str, Vec<(usize, &str)>> = HashMap::new();
    for a in named(root, "abstractNum") {
        let Some(id) = attr(a, "abstractNumId") else {
            continue;
        };
        let levels = named(a, "lvl")
            .filter_map(|l| {
                let level = attr(l, "ilvl")?.parse::<usize>().ok()?;
                let format = child(l, "numFmt")
                    .and_then(|f| attr(f, "val"))
                    .unwrap_or("decimal");
                Some((level, format))
            })
            .collect();
        abstracts.insert(id, levels);
    }
    for num in named(root, "num") {
        let (Some(id), Some(abstract_id)) = (
            attr(num, "numId"),
            child(num, "abstractNumId").and_then(|a| attr(a, "val")),
        ) else {
            continue;
        };
        for (level, format) in abstracts.get(abstract_id).into_iter().flatten() {
            out.insert((id.to_owned(), *level), (*format).to_owned());
        }
    }
    out
}

/// A run's style (`<w:rPr>`).
fn docx_style(run: roxmltree::Node<'_, '_>) -> Style {
    let Some(props) = child(run, "rPr") else {
        return Style::default();
    };
    Style {
        bold: on(child(props, "b")),
        italic: on(child(props, "i")),
        underline: child(props, "u").is_some_and(|u| attr(u, "val") != Some("none")),
        strike: on(child(props, "strike")) || on(child(props, "dstrike")),
    }
}

/// A paragraph's runs, in lines (a line break starts another), skipping
/// deleted text and field codes.
fn docx_runs(node: roxmltree::Node<'_, '_>, lines: &mut Vec<Line>, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }
    for c in node.children().filter(|c| c.is_element()) {
        match c.tag_name().name() {
            "r" => {
                let style = docx_style(c);
                for part in c.children().filter(|p| p.is_element()) {
                    let line = lines.last_mut().expect("a line");
                    match part.tag_name().name() {
                        "t" => line.push(part.text().unwrap_or(""), style),
                        "tab" | "ptab" => line.push("\t", style),
                        "noBreakHyphen" => line.push("-", style),
                        "br" | "cr" => lines.push(Line::default()),
                        _ => {}
                    }
                }
            }
            "del" | "moveFrom" | "pPr" | "rPr" | "instrText" | "delText" | "commentReference" => {}
            _ => docx_runs(c, lines, depth + 1),
        }
    }
}

/// Plain text of any element (a table cell's), paragraphs apart by spaces.
fn docx_text(node: roxmltree::Node<'_, '_>) -> String {
    let mut out = String::new();
    for p in node
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "p")
    {
        let mut lines = vec![Line::default()];
        docx_runs(p, &mut lines, 0);
        for line in lines {
            if !line.text.is_empty() {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&line.text);
            }
        }
        if out.len() > MAX_PARAGRAPH {
            break;
        }
    }
    out
}

struct Docx {
    headings: HashMap<String, u8>,
    numbering: HashMap<(String, usize), String>,
    counters: Counters,
}

impl Docx {
    fn body(&mut self, node: roxmltree::Node<'_, '_>, out: &mut Blocks, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        for c in node.children().filter(|c| c.is_element()) {
            if out.full() {
                out.doc.truncated = true;
                return;
            }
            match c.tag_name().name() {
                "p" => self.paragraph(c, out),
                "tbl" => {
                    let rows: Vec<_> = named(c, "tr")
                        .take(MAX_ROWS)
                        .map(|tr| named(tr, "tc").take(MAX_COLUMNS).map(docx_text).collect())
                        .collect();
                    let header = named(c, "tr")
                        .next()
                        .and_then(|tr| child(tr, "trPr"))
                        .is_some_and(|p| child(p, "tblHeader").is_some());
                    out.table(rows, header);
                }
                // Content controls, and text kept for insertions.
                "sdt" | "sdtContent" | "ins" | "customXml" | "smartTag" => {
                    self.body(c, out, depth + 1)
                }
                _ => {}
            }
        }
    }

    fn paragraph(&mut self, p: roxmltree::Node<'_, '_>, out: &mut Blocks) {
        let props = child(p, "pPr");
        let style = props
            .and_then(|pp| child(pp, "pStyle"))
            .and_then(|s| attr(s, "val"));
        let mut level = style
            .and_then(|s| self.headings.get(s).copied())
            .unwrap_or(0);
        if let Some(outline) = props
            .and_then(|pp| child(pp, "outlineLvl"))
            .and_then(|o| attr(o, "val"))
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|v| *v < 9)
        {
            level = (outline + 1).min(6);
        }
        let (indent, list_marker) = match props.and_then(|pp| child(pp, "numPr")) {
            Some(num) => {
                let id = child(num, "numId")
                    .and_then(|n| attr(n, "val"))
                    .unwrap_or("0");
                let lvl = child(num, "ilvl")
                    .and_then(|n| attr(n, "val"))
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0)
                    .min(8);
                if id == "0" {
                    (0, None)
                } else {
                    let format = self
                        .numbering
                        .get(&(id.to_owned(), lvl))
                        .map(String::as_str)
                        .unwrap_or("bullet");
                    let n = self.counters.next(id, lvl);
                    let m = (format != "none").then(|| marker(format, n, lvl));
                    (lvl as u8 + 1, m)
                }
            }
            None => (0, None),
        };
        let mut lines = vec![Line::default()];
        docx_runs(p, &mut lines, 0);
        out.paragraphs(lines, level, indent, list_marker);
    }
}

/// A Word document (`.docx`, `.docm`, `.dotx`, `.dotm`), if it is one.
pub fn docx(bytes: &[u8]) -> Option<Document> {
    let mut pkg = Package::open(bytes)?;
    let xml = pkg.read("word/document.xml")?;
    let headings = pkg
        .read("word/styles.xml")
        .map(|x| docx_headings(&x))
        .unwrap_or_default();
    let numbering = pkg
        .read("word/numbering.xml")
        .map(|x| docx_numbering(&x))
        .unwrap_or_default();
    let doc = parse(&xml)?;
    let body = child(doc.root_element(), "body")?;
    let mut out = Blocks::default();
    Docx {
        headings,
        numbering,
        counters: Counters::default(),
    }
    .body(body, &mut out, 0);
    Some(out.doc)
}

// ---------------------------------------------------------------------
// OpenDocument text (.odt).

/// Automatic and common styles' text properties, by name; and list
/// styles' formats by level ("" for bullets).
#[derive(Default)]
struct OdfStyles {
    text: HashMap<String, Style>,
    lists: HashMap<String, Vec<String>>,
}

impl OdfStyles {
    fn read(&mut self, xml: &str) {
        let Some(doc) = parse(xml) else {
            return;
        };
        for node in doc.descendants().filter(|n| n.is_element()) {
            match node.tag_name().name() {
                "style" => {
                    let Some(name) = attr(node, "name") else {
                        continue;
                    };
                    let Some(props) = child(node, "text-properties") else {
                        continue;
                    };
                    let style = Style {
                        bold: attr(props, "font-weight").is_some_and(|w| {
                            w == "bold" || w.parse::<u32>().is_ok_and(|n| n >= 600)
                        }),
                        italic: matches!(attr(props, "font-style"), Some("italic" | "oblique")),
                        underline: attr(props, "text-underline-style").is_some_and(|u| u != "none"),
                        strike: attr(props, "text-line-through-style").is_some_and(|u| u != "none"),
                    };
                    self.text.insert(name.to_owned(), style);
                }
                "list-style" => {
                    let Some(name) = attr(node, "name") else {
                        continue;
                    };
                    let mut levels = vec![String::new(); 10];
                    for level in node.children().filter(|n| n.is_element()) {
                        let Some(l) = attr(level, "level")
                            .and_then(|l| l.parse::<usize>().ok())
                            .filter(|l| (1..=10).contains(l))
                        else {
                            continue;
                        };
                        levels[l - 1] = if level.tag_name().name() == "list-level-style-number" {
                            attr(level, "num-format").unwrap_or("1").to_owned()
                        } else {
                            String::new()
                        };
                    }
                    self.lists.insert(name.to_owned(), levels);
                }
                _ => {}
            }
        }
    }
}

struct Odt {
    styles: OdfStyles,
    counters: Counters,
    lists: usize,
}

impl Odt {
    /// Inline content of a paragraph or heading.
    fn inline(
        &self,
        node: roxmltree::Node<'_, '_>,
        style: Style,
        lines: &mut Vec<Line>,
        depth: usize,
    ) {
        if depth > MAX_DEPTH {
            return;
        }
        for c in node.children() {
            if c.is_text() {
                lines
                    .last_mut()
                    .expect("a line")
                    .push(c.text().unwrap_or(""), style);
                continue;
            }
            if !c.is_element() {
                continue;
            }
            let line = lines.last_mut().expect("a line");
            match c.tag_name().name() {
                "s" => {
                    let n = attr(c, "c")
                        .and_then(|n| n.parse::<usize>().ok())
                        .unwrap_or(1)
                        .min(MAX_SPACES);
                    line.push(&" ".repeat(n), style);
                }
                "tab" => line.push("\t", style),
                "line-break" => lines.push(Line::default()),
                "span" | "a" => {
                    let own = attr(c, "style-name")
                        .and_then(|n| self.styles.text.get(n).copied())
                        .unwrap_or_default();
                    self.inline(c, style.merge(own), lines, depth + 1);
                }
                // Notes, annotations, frames and fields' hidden parts.
                "note" | "annotation" | "frame" | "bookmark-ref" | "soft-page-break" => {}
                _ => self.inline(c, style, lines, depth + 1),
            }
        }
    }

    fn lines(&self, node: roxmltree::Node<'_, '_>) -> Vec<Line> {
        let style = attr(node, "style-name")
            .and_then(|n| self.styles.text.get(n).copied())
            .unwrap_or_default();
        let mut lines = vec![Line::default()];
        self.inline(node, style, &mut lines, 0);
        lines
    }

    fn cell_text(&self, cell: roxmltree::Node<'_, '_>) -> String {
        let mut out = String::new();
        for p in cell
            .descendants()
            .filter(|n| n.is_element() && matches!(n.tag_name().name(), "p" | "h"))
        {
            for line in self.lines(p) {
                if !line.text.is_empty() {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(&line.text);
                }
            }
            if out.len() > MAX_PARAGRAPH {
                break;
            }
        }
        out
    }

    /// Body content, in a list `list` (its style and id) at `indent`.
    fn body(
        &mut self,
        node: roxmltree::Node<'_, '_>,
        out: &mut Blocks,
        list: Option<(&str, &str)>,
        indent: usize,
        depth: usize,
    ) {
        if depth > MAX_DEPTH {
            return;
        }
        for c in node.children().filter(|c| c.is_element()) {
            if out.full() {
                out.doc.truncated = true;
                return;
            }
            match c.tag_name().name() {
                "p" => out.paragraphs(self.lines(c), 0, 0, None),
                "h" => {
                    let level = attr(c, "outline-level")
                        .and_then(|l| l.parse::<u8>().ok())
                        .unwrap_or(1)
                        .clamp(1, 6);
                    out.paragraphs(self.lines(c), level, 0, None);
                }
                "list" => self.list(c, out, list, indent, depth + 1),
                "table" => {
                    let mut rows = Vec::new();
                    self.rows(c, &mut rows, 0);
                    let header = child(c, "table-header-rows").is_some();
                    out.table(rows, header);
                }
                "section" | "index-body" | "table-of-content" | "illustration-index" => {
                    self.body(c, out, list, indent, depth + 1)
                }
                _ => {}
            }
        }
    }

    /// A list, inside `parent` (its style and id) at `indent` if nested.
    fn list(
        &mut self,
        node: roxmltree::Node<'_, '_>,
        out: &mut Blocks,
        parent: Option<(&str, &str)>,
        indent: usize,
        depth: usize,
    ) {
        if depth > MAX_DEPTH {
            return;
        }
        let style = attr(node, "style-name")
            .or(parent.map(|l| l.0))
            .unwrap_or("")
            .to_owned();
        // A list's numbers are its own, unless it continues another, or is
        // nested in one (whose levels it numbers).
        let id: String = match (parent, attr(node, "continue-list")) {
            (Some((_, id)), _) => id.to_owned(),
            (None, Some(continued)) => continued.to_owned(),
            (None, None) => {
                self.lists += 1;
                attr(node, "id")
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("list-{}", self.lists))
            }
        };
        let level = if parent.is_some() { indent + 1 } else { 0 };
        for item in node.children().filter(|n| {
            n.is_element() && matches!(n.tag_name().name(), "list-item" | "list-header")
        }) {
            if out.full() {
                out.doc.truncated = true;
                return;
            }
            let format = self
                .styles
                .lists
                .get(&style)
                .and_then(|l| l.get(level.min(9)))
                .cloned()
                .unwrap_or_default();
            let n = self.counters.next(&id, level);
            let mut first = Some(marker(&format, n, level));
            for part in item.children().filter(|p| p.is_element()) {
                match part.tag_name().name() {
                    "p" | "h" => out.paragraphs(self.lines(part), 0, level as u8 + 1, first.take()),
                    "list" => self.list(part, out, Some((&style, &id)), level, depth + 1),
                    _ => {}
                }
            }
        }
    }

    fn rows(&self, node: roxmltree::Node<'_, '_>, rows: &mut Vec<Vec<String>>, depth: usize) {
        if depth > MAX_DEPTH {
            return;
        }
        for c in node.children().filter(|c| c.is_element()) {
            if rows.len() >= MAX_ROWS {
                return;
            }
            match c.tag_name().name() {
                "table-row" => {
                    let cells = c
                        .children()
                        .filter(|n| {
                            n.is_element()
                                && matches!(
                                    n.tag_name().name(),
                                    "table-cell" | "covered-table-cell"
                                )
                        })
                        .take(MAX_COLUMNS)
                        .map(|cell| self.cell_text(cell))
                        .collect();
                    rows.push(cells);
                }
                "table-header-rows" | "table-rows" | "table-row-group" => {
                    self.rows(c, rows, depth + 1)
                }
                _ => {}
            }
        }
    }
}

/// An OpenDocument text (`.odt`, `.ott`), if it is one.
pub fn odt(bytes: &[u8]) -> Option<Document> {
    let mut pkg = Package::open(bytes)?;
    let content = pkg.read("content.xml")?;
    let mut styles = OdfStyles::default();
    if let Some(common) = pkg.read("styles.xml") {
        styles.read(&common);
    }
    styles.read(&content);
    let doc = parse(&content)?;
    let text = doc.descendants().find(|n| {
        n.is_element()
            && n.tag_name().name() == "text"
            && n.parent_element()
                .is_some_and(|p| p.tag_name().name() == "body")
    })?;
    let mut out = Blocks::default();
    Odt {
        styles,
        counters: Counters::default(),
        lists: 0,
    }
    .body(text, &mut out, None, 0, 0);
    Some(out.doc)
}

// ---------------------------------------------------------------------
// Spreadsheets.

/// A cell reference's column ("AB12" → 27), from 0.
fn column(reference: &str) -> Option<usize> {
    let mut n = 0usize;
    let mut any = false;
    for c in reference.chars() {
        if c.is_ascii_alphabetic() {
            n = n
                .checked_mul(26)?
                .checked_add((c.to_ascii_uppercase() as u8 - b'A' + 1) as usize)?;
            any = true;
        } else {
            break;
        }
    }
    (any && n > 0).then(|| n - 1)
}

/// The text of every `<t>` under `node` (a shared or inline string),
/// leaving out phonetic guides.
fn xlsx_string(node: roxmltree::Node<'_, '_>) -> String {
    let mut out = String::new();
    for t in node.descendants().filter(|n| {
        n.is_element()
            && n.tag_name().name() == "t"
            && !n.ancestors().any(|a| a.tag_name().name() == "rPh")
    }) {
        // No more of a text than a cell keeps (a text node may be
        // megabytes long).
        let text = t.text().unwrap_or("");
        let room = (MAX_CELL_BYTES + 1).saturating_sub(out.len());
        out.push_str(prefix_within(text, room));
        if out.len() > MAX_CELL_BYTES {
            break;
        }
    }
    kept_cell(out)
}

/// The longest start of `text` of at most `bytes` bytes.
fn prefix_within(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let mut at = bytes;
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    &text[..at]
}

/// Rows being filled, with what's left of the workbook's cells. A value
/// in many cells (repeated, or a shared string) is one string they share,
/// and the empty cells before a value share one empty string.
struct Grid {
    rows: Vec<Vec<Arc<str>>>,
    truncated: bool,
    empty: Arc<str>,
}

impl Grid {
    fn set(&mut self, row: usize, col: usize, value: Arc<str>, cells: &mut usize) {
        if row >= MAX_ROWS || col >= MAX_COLUMNS || *cells >= MAX_CELLS {
            self.truncated = true;
            return;
        }
        if value.is_empty() {
            return;
        }
        while self.rows.len() <= row {
            self.rows.push(Vec::new());
        }
        // Every place a row grows by counts (empty ones before the value
        // too, which the table keeps), not just the value's.
        let r = &mut self.rows[row];
        let added = (col + 1).saturating_sub(r.len()).max(1);
        if *cells + added > MAX_CELLS {
            self.truncated = true;
            return;
        }
        while r.len() <= col {
            r.push(self.empty.clone());
        }
        r[col] = value;
        *cells += added;
    }
}

/// A target in `xl/_rels/workbook.xml.rels`, as a path in the package.
fn xlsx_path(target: &str) -> String {
    if let Some(absolute) = target.strip_prefix('/') {
        return absolute.to_owned();
    }
    let mut parts: Vec<&str> = vec!["xl"];
    for part in target.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// An Excel workbook (`.xlsx`, `.xlsm`, `.xltx`, `.xltm`), if it is one.
pub fn xlsx(bytes: &[u8]) -> Option<Sheets> {
    let mut pkg = Package::open(bytes)?;
    let workbook = pkg.read("xl/workbook.xml")?;
    let rels = pkg.read("xl/_rels/workbook.xml.rels").unwrap_or_default();
    let targets: HashMap<String, String> = parse(&rels)
        .map(|d| {
            d.root_element()
                .children()
                .filter(|n| n.is_element())
                .filter_map(|r| Some((attr(r, "Id")?.to_owned(), xlsx_path(attr(r, "Target")?))))
                .collect()
        })
        .unwrap_or_default();
    let shared: Vec<Arc<str>> = pkg
        .read("xl/sharedStrings.xml")
        .and_then(|x| {
            let d = parse(&x)?;
            Some(
                named(d.root_element(), "si")
                    .take(MAX_SHARED)
                    .map(|si| Arc::from(xlsx_string(si)))
                    .collect(),
            )
        })
        .unwrap_or_default();
    let book = parse(&workbook)?;
    let sheets: Vec<(String, String)> = child(book.root_element(), "sheets")
        .map(|s| {
            named(s, "sheet")
                .filter_map(|sheet| {
                    let name = attr(sheet, "name").unwrap_or("").to_owned();
                    let id = sheet
                        .attributes()
                        .find(|a| a.name() == "id" && a.namespace().is_some())
                        .map(|a| a.value())?;
                    Some((name, targets.get(id)?.clone()))
                })
                .take(MAX_SHEETS)
                .collect()
        })
        .unwrap_or_default();
    let mut cells = 0usize;
    let mut out = Vec::new();
    for (name, path) in sheets {
        let Some(xml) = pkg.read(&path) else {
            continue;
        };
        let Some(doc) = parse(&xml) else {
            continue;
        };
        let mut grid = Grid {
            rows: Vec::new(),
            truncated: false,
            empty: Arc::from(""),
        };
        if let Some(data) = child(doc.root_element(), "sheetData") {
            let mut next_row = 0usize;
            for row in named(data, "row") {
                let r = attr(row, "r")
                    .and_then(|r| r.parse::<usize>().ok())
                    .filter(|r| *r > 0)
                    .map_or(next_row, |r| r - 1);
                next_row = r + 1;
                let mut next_col = 0usize;
                for c in named(row, "c") {
                    let col = attr(c, "r").and_then(column).unwrap_or(next_col);
                    next_col = col + 1;
                    let v = child(c, "v").and_then(|v| v.text()).unwrap_or("");
                    let value: Arc<str> = match attr(c, "t") {
                        // The shared string itself, not a copy.
                        Some("s") => v
                            .trim()
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| shared.get(i).cloned())
                            .unwrap_or_else(|| Arc::from("")),
                        Some("inlineStr") => {
                            Arc::from(child(c, "is").map(xlsx_string).unwrap_or_default())
                        }
                        Some("b") => match v.trim() {
                            "1" => Arc::from("TRUE"),
                            "0" => Arc::from("FALSE"),
                            other => Arc::from(kept_cell(other.to_owned())),
                        },
                        _ => Arc::from(kept_cell(prefix_within(v, MAX_CELL_BYTES + 1).to_owned())),
                    };
                    grid.set(r, col, value, &mut cells);
                }
                if r >= MAX_ROWS {
                    grid.truncated = true;
                    break;
                }
            }
        }
        let (shown, _, _) = sanitize(&name);
        out.push((
            Arc::from(shown),
            Arc::new(Table::from_rows(grid.rows, grid.truncated)),
        ));
    }
    (!out.is_empty()).then_some(out)
}

/// A cell of an OpenDocument sheet: its text (its paragraphs on one
/// line), else its value.
fn ods_value(cell: roxmltree::Node<'_, '_>) -> String {
    let mut out = String::new();
    for p in named(cell, "p") {
        if !out.is_empty() {
            out.push(' ');
        }
        for t in p.descendants() {
            if t.is_text() {
                // No more of a text than a cell keeps.
                let room = (MAX_CELL_BYTES + 1).saturating_sub(out.len());
                out.push_str(prefix_within(t.text().unwrap_or(""), room));
            } else if t.is_element() && t.tag_name().name() == "s" {
                let n = attr(t, "c")
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(MAX_SPACES);
                out.extend(std::iter::repeat_n(' ', n));
            }
            if out.len() > MAX_CELL_BYTES {
                return kept_cell(out);
            }
        }
    }
    if out.is_empty() {
        for name in [
            "value",
            "date-value",
            "time-value",
            "boolean-value",
            "string-value",
        ] {
            if let Some(v) = attr(cell, name) {
                return kept_cell(prefix_within(v, MAX_CELL_BYTES + 1).to_owned());
            }
        }
    }
    kept_cell(out)
}

fn ods_rows(
    node: roxmltree::Node<'_, '_>,
    grid: &mut Grid,
    row: &mut usize,
    cells: &mut usize,
    depth: usize,
) {
    if depth > MAX_DEPTH {
        return;
    }
    for c in node.children().filter(|c| c.is_element()) {
        match c.tag_name().name() {
            "table-row" => {
                let repeat = attr(c, "number-rows-repeated")
                    .and_then(|n| n.parse::<usize>().ok())
                    .unwrap_or(1)
                    .max(1);
                let mut values = Vec::new();
                let mut col = 0usize;
                for cell in c.children().filter(|n| {
                    n.is_element()
                        && matches!(n.tag_name().name(), "table-cell" | "covered-table-cell")
                }) {
                    let span = attr(cell, "number-columns-repeated")
                        .and_then(|n| n.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1);
                    let value = ods_value(cell);
                    if !value.is_empty() {
                        // One string for every column it's repeated in.
                        let value: Arc<str> = Arc::from(value);
                        for k in 0..span.min(MAX_COLUMNS) {
                            values.push((col + k, value.clone()));
                        }
                    }
                    col = col.saturating_add(span);
                    if col >= MAX_COLUMNS {
                        break;
                    }
                }
                if values.is_empty() {
                    // Empty rows, often repeated a million times to the
                    // end of the sheet: counted, not kept.
                    *row = row.saturating_add(repeat);
                    continue;
                }
                for _ in 0..repeat.min(MAX_ROWS) {
                    for (col, value) in &values {
                        grid.set(*row, *col, value.clone(), cells);
                    }
                    *row += 1;
                    if *row >= MAX_ROWS {
                        grid.truncated = true;
                        return;
                    }
                }
            }
            "table-header-rows" | "table-rows" | "table-row-group" => {
                ods_rows(c, grid, row, cells, depth + 1)
            }
            _ => {}
        }
    }
}

/// An OpenDocument spreadsheet (`.ods`, `.ots`), if it is one.
pub fn ods(bytes: &[u8]) -> Option<Sheets> {
    let mut pkg = Package::open(bytes)?;
    let content = pkg.read("content.xml")?;
    let doc = parse(&content)?;
    let sheet_root = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "spreadsheet")?;
    let mut cells = 0usize;
    let mut out = Vec::new();
    for table in named(sheet_root, "table").take(MAX_SHEETS) {
        let mut grid = Grid {
            rows: Vec::new(),
            truncated: false,
            empty: Arc::from(""),
        };
        let mut row = 0usize;
        ods_rows(table, &mut grid, &mut row, &mut cells, 0);
        let (name, _, _) = sanitize(attr(table, "name").unwrap_or(""));
        out.push((
            Arc::from(name),
            Arc::new(Table::from_rows(grid.rows, grid.truncated)),
        ));
    }
    (!out.is_empty()).then_some(out)
}

/// A workbook as plain text: each sheet's name, then its rows with their
/// cells apart by tabs.
pub fn sheets_text(sheets: &Sheets) -> String {
    let mut out = String::new();
    for (name, table) in sheets {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(name);
        for row in table.rows() {
            out.push('\n');
            for (i, cell) in row.iter().enumerate() {
                if i > 0 {
                    out.push('\t');
                }
                out.push_str(cell);
            }
            if out.len() >= MAX_TEXT {
                return out;
            }
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write as _;

    /// A zip of `files` (name, contents).
    pub(crate) fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut out);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, contents) in files {
            zip.start_file(*name, options).unwrap();
            zip.write_all(contents.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        out.into_inner()
    }

    /// The empty cells a row grows by before a value count against the
    /// workbook's cells, and share one empty string.
    #[test]
    fn padding_cells_count_toward_the_limit() {
        let mut grid = Grid {
            rows: Vec::new(),
            truncated: false,
            empty: Arc::from(""),
        };
        let mut cells = 0;
        grid.set(0, MAX_COLUMNS - 1, Arc::from("x"), &mut cells);
        assert_eq!(cells, MAX_COLUMNS);
        assert!(Arc::ptr_eq(&grid.rows[0][0], &grid.rows[0][1]));
        // A value put in a padded place counts as itself alone.
        grid.set(0, 0, Arc::from("y"), &mut cells);
        assert_eq!(cells, MAX_COLUMNS + 1);
        // A row whose padding would pass the limit isn't made.
        let mut cells = MAX_CELLS - 10;
        grid.set(1, MAX_COLUMNS - 1, Arc::from("x"), &mut cells);
        assert!(grid.truncated);
        assert_eq!(cells, MAX_CELLS - 10);
        assert!(grid.rows[1].is_empty());
    }

    const W: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;

    pub(crate) fn sample_docx() -> Vec<u8> {
        let document = format!(
            r#"<?xml version="1.0"?><w:document {W}><w:body>
            <w:p><w:pPr><w:pStyle w:val="Ttulo1"/></w:pPr><w:r><w:t>Quarterly report</w:t></w:r></w:p>
            <w:p><w:r><w:t xml:space="preserve">Sales were </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>up</w:t></w:r><w:r><w:rPr><w:b w:val="0"/><w:i/></w:rPr><w:t xml:space="preserve"> sharply</w:t></w:r><w:del><w:r><w:delText>deleted</w:delText></w:r></w:del><w:r><w:br/><w:t>second line</w:t></w:r></w:p>
            <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>First</w:t></w:r></w:p>
            <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>Second</w:t></w:r></w:p>
            <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:hyperlink><w:r><w:t>Bullet</w:t></w:r></w:hyperlink></w:p>
            <w:tbl><w:tr><w:trPr><w:tblHeader/></w:trPr><w:tc><w:p><w:r><w:t>Region</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Revenue</w:t></w:r></w:p></w:tc></w:tr>
            <w:tr><w:tc><w:p><w:r><w:t>North&#x202E;</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>1200</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
            </w:body></w:document>"#
        );
        let styles = format!(
            r#"<w:styles {W}><w:style w:type="paragraph" w:styleId="Ttulo1"><w:name w:val="heading 1"/></w:style></w:styles>"#
        );
        let numbering = format!(
            r#"<w:numbering {W}><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="8"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="7"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="8"/></w:num></w:numbering>"#
        );
        zip_of(&[
            ("word/document.xml", &document),
            ("word/styles.xml", &styles),
            ("word/numbering.xml", &numbering),
        ])
    }

    /// A paragraph's text, level, indent, marker and styled ranges.
    type Parts<'a> = (
        &'a str,
        u8,
        u8,
        Option<&'a str>,
        &'a [(Range<usize>, Style)],
    );

    fn paragraph(b: &Block) -> Parts<'_> {
        match b {
            Block::Paragraph {
                text,
                level,
                indent,
                marker,
                styles,
            } => (text, *level, *indent, marker.as_deref(), styles),
            Block::Row { .. } => panic!("{b:?}"),
        }
    }

    #[test]
    fn word_documents_keep_their_structure() {
        let doc = docx(&sample_docx()).unwrap();
        let (text, level, ..) = paragraph(&doc.blocks[0]);
        assert_eq!((text, level), ("Quarterly report", 1));
        let (text, level, _, _, styles) = paragraph(&doc.blocks[1]);
        assert_eq!((text, level), ("Sales were up sharply", 0));
        let bold = Style {
            bold: true,
            ..Style::default()
        };
        let italic = Style {
            italic: true,
            ..Style::default()
        };
        assert_eq!(styles, [(11..13, bold), (13..21, italic)]);
        // The line break: a line of its own; deleted text left out.
        assert_eq!(paragraph(&doc.blocks[2]).0, "second line");
        assert_eq!(paragraph(&doc.blocks[3]).3, Some("1."));
        assert_eq!(paragraph(&doc.blocks[4]).3, Some("2."));
        assert_eq!(paragraph(&doc.blocks[4]).2, 1);
        assert_eq!(
            paragraph(&doc.blocks[5]),
            ("Bullet", 0, 1, Some("•"), &[][..])
        );
        let Block::Row {
            cells,
            header,
            widths,
        } = &doc.blocks[6]
        else {
            panic!()
        };
        assert_eq!((cells.len(), *header), (2, true));
        assert_eq!(widths.len(), 2);
        let Block::Row { cells, header, .. } = &doc.blocks[7] else {
            panic!()
        };
        // Characters that reorder text: shown as their codes.
        assert_eq!(&*cells[0], "North⟨U+202E⟩");
        assert!(!header);
        assert!(!doc.truncated);
        let text = doc.plain_text();
        assert!(text.contains("1. First\n  2. Second"), "{text}");
        assert!(text.contains("Region\tRevenue"), "{text}");
    }

    #[test]
    fn opendocument_text_keeps_its_structure() {
        let content = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0">
            <office:automatic-styles>
              <style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>
              <text:list-style style:name="L1"><text:list-level-style-number text:level="1" style:num-format="1"/><text:list-level-style-bullet text:level="2"/></text:list-style>
            </office:automatic-styles>
            <office:body><office:text>
              <text:h text:outline-level="2">Minutes</text:h>
              <text:p>Present:<text:s text:c="2"/><text:span text:style-name="T1">Ana</text:span><text:line-break/>and Bo</text:p>
              <text:list text:style-name="L1"><text:list-item><text:p>Budget</text:p><text:list><text:list-item><text:p>Travel</text:p></text:list-item></text:list></text:list-item><text:list-item><text:p>Hiring</text:p></text:list-item></text:list>
              <table:table><table:table-header-rows><table:table-row><table:table-cell><text:p>Item</text:p></table:table-cell></table:table-row></table:table-header-rows><table:table-row><table:table-cell><text:p>Chairs</text:p></table:table-cell></table:table-row></table:table>
            </office:text></office:body></office:document-content>"#;
        let doc = odt(&zip_of(&[("content.xml", content)])).unwrap();
        assert_eq!(paragraph(&doc.blocks[0]).0, "Minutes");
        assert_eq!(paragraph(&doc.blocks[0]).1, 2);
        let (text, _, _, _, styles) = paragraph(&doc.blocks[1]);
        assert_eq!(text, "Present:  Ana");
        assert_eq!(styles[0].0, 10..13);
        assert!(styles[0].1.bold);
        assert_eq!(paragraph(&doc.blocks[2]).0, "and Bo");
        assert_eq!(
            paragraph(&doc.blocks[3]),
            ("Budget", 0, 1, Some("1."), &[][..])
        );
        assert_eq!(
            paragraph(&doc.blocks[4]),
            ("Travel", 0, 2, Some("◦"), &[][..])
        );
        assert_eq!(
            paragraph(&doc.blocks[5]),
            ("Hiring", 0, 1, Some("2."), &[][..])
        );
        assert!(matches!(&doc.blocks[6], Block::Row { header: true, .. }));
        assert!(
            matches!(&doc.blocks[7], Block::Row { header: false, cells, .. } if &*cells[0] == "Chairs")
        );
    }

    pub(crate) fn sample_xlsx() -> Vec<u8> {
        zip_of(&[
            (
                "xl/workbook.xml",
                r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Q3" sheetId="1" r:id="rId1"/><sheet name="Notes" sheetId="2" r:id="rId2"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="/xl/worksheets/sheet2.xml"/></Relationships>"#,
            ),
            (
                "xl/sharedStrings.xml",
                r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>Region</t></si><si><r><t>Rev</t></r><r><t>enue</t></r><rPh><t>x</t></rPh></si><si><t>Patagonia</t></si></sst>"#,
            ),
            (
                "xl/worksheets/sheet1.xml",
                r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row><row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2"><f>SUM(1,2)</f><v>1200.5</v></c><c r="D2" t="b"><v>1</v></c></row><row r="4"><c r="A4" t="inlineStr"><is><t>=cmd|' /C calc'!A0</t></is></c></row></sheetData></worksheet>"#,
            ),
            (
                "xl/worksheets/sheet2.xml",
                r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="str"><v>ok</v></c></row></sheetData></worksheet>"#,
            ),
        ])
    }

    #[test]
    fn excel_workbooks_are_tables_of_their_values() {
        let sheets = xlsx(&sample_xlsx()).unwrap();
        assert_eq!(sheets.len(), 2);
        assert_eq!(&*sheets[0].0, "Q3");
        let t = &sheets[0].1;
        let cells = |r: usize| t.row(r).iter().collect::<Vec<_>>();
        assert_eq!(cells(0), ["Region", "Revenue"]);
        assert_eq!(cells(1), ["Patagonia", "1200.5", "", "TRUE"]);
        assert!(cells(2).is_empty());
        // A formula is shown as the text it is, never run.
        assert_eq!(cells(3), ["=cmd|' /C calc'!A0"]);
        assert!(t.header);
        assert_eq!(&sheets[1].1.row(0)[0], "ok");
        assert!(sheets_text(&sheets).starts_with("Q3\nRegion\tRevenue"));
    }

    #[test]
    fn opendocument_sheets_skip_repeated_empty_rows() {
        let content = r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"><office:body><office:spreadsheet>
            <table:table table:name="Data">
              <table:table-row><table:table-cell office:value-type="string"><text:p>Name</text:p></table:table-cell><table:table-cell table:number-columns-repeated="2"><text:p>x</text:p></table:table-cell></table:table-row>
              <table:table-row table:number-rows-repeated="1048570"><table:table-cell table:number-columns-repeated="16384"/></table:table-row>
              <table:table-row><table:table-cell office:value-type="float" office:value="3.5"/></table:table-row>
            </table:table></office:spreadsheet></office:body></office:document-content>"#;
        let started = std::time::Instant::now();
        let sheets = ods(&zip_of(&[("content.xml", content)])).unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        let t = &sheets[0].1;
        assert_eq!(&*sheets[0].0, "Data");
        assert_eq!(t.row(0).len(), 3);
        assert_eq!(&t.row(0)[2], "x");
        // The value after a million empty rows is past what's kept.
        assert!(t.truncated);
        assert_eq!(t.len(), 1);
    }

    /// A long text repeated over many rows and columns is kept once, cut
    /// to what a cell shows: a small file can't make gigabytes of copies.
    #[test]
    fn repeated_cells_share_one_string() {
        let long = "x".repeat(200_000);
        let content = format!(
            r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"><office:body><office:spreadsheet>
            <table:table table:name="Big">
              <table:table-row table:number-rows-repeated="10000"><table:table-cell table:number-columns-repeated="128" office:value-type="string" office:string-value="{long}"/></table:table-row>
            </table:table></office:spreadsheet></office:body></office:document-content>"#
        );
        let sheets = ods(&zip_of(&[("content.xml", content.as_str())])).unwrap();
        let t = &sheets[0].1;
        assert_eq!(t.len(), 10_000);
        let first = &t.row(0)[0];
        assert!(first.chars().count() <= super::super::csv::MAX_CELL_CHARS + 1);
        assert!(t.truncated, "cut");
        assert!(
            t.rows()
                .all(|r| r.iter().all(|c| std::ptr::eq(c.as_ptr(), first.as_ptr()))),
            "one string"
        );
    }

    #[test]
    fn what_isnt_a_document_or_is_too_large_isnt_read() {
        assert!(docx(b"not a zip").is_none());
        assert!(xlsx(&zip_of(&[("other.xml", "<a/>")])).is_none());
        // XML with a DTD (entity expansion) isn't parsed.
        let bomb = format!(
            r#"<?xml version="1.0"?><!DOCTYPE w [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">]><w:document {W}><w:body><w:p><w:r><w:t>&b;</w:t></w:r></w:p></w:body></w:document>"#
        );
        assert!(docx(&zip_of(&[("word/document.xml", &bomb)])).is_none());
        // A part that inflates past its limit.
        let big = "a".repeat(MAX_PART as usize + 10);
        assert!(docx(&zip_of(&[("word/document.xml", &big)])).is_none());
        assert_eq!(column("AB12"), Some(27));
        assert_eq!(column("12"), None);
        assert_eq!(column(&"Z".repeat(30)), None);
        assert_eq!(marker("lowerRoman", 4, 0), "iv.");
        assert_eq!(marker("upperLetter", 28, 0), "AB.");
    }

    #[test]
    fn many_paragraphs_are_cut() {
        let paragraphs = "<w:p><w:r><w:t>x</w:t></w:r></w:p>".repeat(MAX_BLOCKS + 5);
        let document = format!(r#"<w:document {W}><w:body>{paragraphs}</w:body></w:document>"#);
        let doc = docx(&zip_of(&[("word/document.xml", &document)])).unwrap();
        assert_eq!(doc.blocks.len(), MAX_BLOCKS);
        assert!(doc.truncated);
    }
}
