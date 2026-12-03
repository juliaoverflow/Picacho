//! What screen readers are given of an HTML email: its structure (headings,
//! paragraphs, lists, data tables, block quotes), its links where they are
//! in the text, its images by their alt text, and where each of these is
//! painted.
//!
//! The email itself is painted into strips, which say nothing. So its
//! document (on the worker's thread) is walked into an `AccessibleTree`, a
//! flat list of nodes in document order, each naming its parent, which the
//! view (on the UI thread) turns into AccessKit nodes under its own
//! (`HtmlView`'s "Message" document).
//!
//! The tree follows what browsers expose, simplified for email:
//! - Text between blocks, or between the links and images in a block, is a
//!   text node (a run); runs of a block are grouped in a paragraph, unless
//!   the block is already one (`p`, a heading, a list item, a cell…).
//! - Links are leaves named by their text (alt text included), and open
//!   when activated. Images are named by their alt text; images without
//!   one are left out, as decorative or tracking images.
//! - Tables used for layout, which nearly every email template is made of,
//!   are left out as tables and only their content kept; tables that hold
//!   data (by the heuristics browsers use: a caption, header cells, row
//!   groups…) are tables of rows and cells, with their positions and spans.
//! - Hidden content (scripts, styles, `display: none`, `visibility:
//!   hidden`, `aria-hidden`, and boxes clipped to nothing as email
//!   preheaders are) is left out.
//!
//! The tree is bounded (`MAX_NODES`, `MAX_TEXT`): an email past that is
//! cut, and says so at its end.
use super::document::EmailDocument;
use blitz_dom::{LocalName, Node, NodeId};
use gpui::accesskit;

/// The most nodes one email gives screen readers: each is a node in every
/// frame's accessibility tree, with its own action handlers.
pub(super) const MAX_NODES: usize = 3000;
/// The most text (bytes, labels and addresses included) one email gives
/// screen readers.
pub(super) const MAX_TEXT: usize = 512 * 1024;
/// The longest name of a link or heading, in bytes.
const MAX_LABEL: usize = 1000;
/// The longest address read out as a link's description, in bytes.
const MAX_DESCRIPTION: usize = 2048;
/// The most columns a data table is given (HTML's own limit on `colspan`).
const MAX_COLUMNS: usize = 1000;
/// HTML's limit on `rowspan`.
const MAX_ROW_SPAN: u32 = 65534;

/// Elements whose content is never shown.
const SKIP: &[&str] = &[
    "script", "style", "head", "title", "template", "noscript", "noembed", "noframes", "iframe",
    "object", "embed", "select", "option", "datalist", "map", "area", "colgroup", "col", "param",
    "source", "track", "meta", "link", "base",
];

/// A box in the view's coordinates: logical pixels from the email's top left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(super) fn scaled(self, by: f32) -> Self {
        Rect {
            x: self.x * by,
            y: self.y * by,
            width: self.width * by,
            height: self.height * by,
        }
    }
    fn is_empty(&self) -> bool {
        !(self.width > 0. && self.height > 0.)
    }
    fn union(self, other: Rect) -> Rect {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Rect {
            x,
            y,
            width: (self.x + self.width).max(other.x + other.width) - x,
            height: (self.y + self.height).max(other.y + other.height) - y,
        }
    }
}

/// Which way a header cell heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Header {
    Column,
    Row,
}

/// What a node is.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A block's text, links and images.
    Paragraph,
    /// A run of text (its `text`).
    Text,
    /// A heading of this level (1 to 6), named by its text.
    Heading(u8),
    /// A link to this address, named by its text.
    Link(String),
    /// An image, named by its alt text.
    Image,
    List,
    /// An item of a list: its position (from 1) among the list's items.
    ListItem {
        position: usize,
        size: usize,
    },
    DescriptionList,
    Term,
    Definition,
    /// A table of data, this many rows and columns.
    Table {
        rows: usize,
        columns: usize,
    },
    Caption,
    /// A row of a table (from 0).
    Row(usize),
    /// A cell of a table: where it starts (from 0), how far it spans, and
    /// whether it heads its column or row.
    Cell {
        row: usize,
        column: usize,
        row_span: usize,
        column_span: usize,
        header: Option<Header>,
    },
    Blockquote,
    Separator,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AccessibleNode {
    /// The node's parent (an earlier node), or none for the email's own.
    pub parent: Option<usize>,
    pub kind: Kind,
    /// A text run's text, or a heading's, link's or image's name.
    pub text: String,
    /// Where it is painted.
    pub bounds: Rect,
}

/// What screen readers are given of an email: its nodes in document order,
/// parents before their children.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessibleTree {
    pub nodes: Vec<AccessibleNode>,
    /// Whether the email was cut at `MAX_NODES` or `MAX_TEXT`.
    pub truncated: bool,
}

impl AccessibleTree {
    /// The tree with its boxes scaled (the email is shown scaled by
    /// `EmailDocument::zoom`).
    pub(super) fn scaled(mut self, by: f32) -> Self {
        if by != 1. {
            for node in &mut self.nodes {
                node.bounds = node.bounds.scaled(by);
            }
        }
        self
    }
    /// Sets the nodes' boxes (one each, as `EmailDocument::accessible_bounds`
    /// gives them), returning whether any changed.
    pub(super) fn set_bounds(&mut self, bounds: Vec<Rect>) -> bool {
        if bounds.len() != self.nodes.len() {
            return false;
        }
        let mut changed = false;
        for (node, bounds) in self.nodes.iter_mut().zip(bounds) {
            changed |= node.bounds != bounds;
            node.bounds = bounds;
        }
        changed
    }
    /// The nodes' boxes.
    pub(super) fn bounds(&self) -> Vec<Rect> {
        self.nodes.iter().map(|n| n.bounds).collect()
    }
}

/// The DOM nodes measured for each node's box (see
/// `EmailDocument::accessible_bounds`).
pub(super) type Sources = Vec<NodeId>;

impl EmailDocument {
    /// The email as screen readers are given it, laid out (see the module's
    /// documentation), with the DOM nodes its boxes are measured from.
    /// Boxes are in the document's own pixels.
    pub(super) fn accessible_tree(&self) -> (AccessibleTree, Sources) {
        let mut builder = Builder::new(&self.doc);
        builder.walk(self.doc.root_node().id);
        let bounds = self.accessible_bounds(&builder.sources);
        let mut tree = AccessibleTree {
            nodes: builder.nodes,
            truncated: builder.truncated,
        };
        tree.set_bounds(bounds);
        (tree, builder.sources)
    }
    /// Where the nodes measured from `sources` are painted now, in the
    /// document's own pixels.
    pub(super) fn accessible_bounds(&self, sources: &[NodeId]) -> Vec<Rect> {
        sources.iter().map(|&id| self.box_of(id)).collect()
    }
    /// The box of a DOM node: an element's border box, an inline element's
    /// line fragments together, or for text the block of lines it is in.
    fn box_of(&self, id: NodeId) -> Rect {
        let Some(node) = self.doc.get_node(id) else {
            return Rect::default();
        };
        if node.is_text_node() {
            return match inline_root(node) {
                Some(root) => border_box(root),
                None => Rect::default(),
            };
        }
        if let (Some(fragments), Some(root)) =
            (node.inline_fragment_boxes(), node.inline_root_ancestor())
        {
            let at = root.absolute_position(0., 0.);
            let joined = fragments
                .map(|f| Rect {
                    x: at.x + f.left,
                    y: at.y + f.top,
                    width: f.right - f.left,
                    height: f.bottom - f.top,
                })
                .fold(Rect::default(), Rect::union);
            return if joined.is_empty() {
                border_box(root)
            } else {
                joined
            };
        }
        let own = border_box(node);
        if !own.is_empty() {
            return own;
        }
        // A box laid out as its children (a table row is its cells).
        let children = node
            .children
            .iter()
            .map(|&c| node.with(c))
            .filter(|c| c.is_element())
            .map(border_box)
            .fold(Rect::default(), Rect::union);
        if !children.is_empty() {
            return children;
        }
        // An image not loaded yet, or another empty box: its lines'.
        match inline_root(node).filter(|r| r.id != node.id) {
            Some(root) => border_box(root),
            None => own,
        }
    }
}

/// A node's border box in document coordinates.
fn border_box(node: &Node) -> Rect {
    let at = node.absolute_position(0., 0.);
    let size = node.final_layout().size;
    Rect {
        x: at.x,
        y: at.y,
        width: size.width.max(0.),
        height: size.height.max(0.),
    }
}

/// The block whose lines hold `node` (a text node or an inline element).
fn inline_root(node: &Node) -> Option<&Node> {
    let mut at = node;
    // Bounded: a malformed tree must not loop.
    for _ in 0..4096 {
        if at.flags.is_inline_root() {
            return Some(at);
        }
        let next = at.layout_parent.get().or(at.parent)?;
        at = at.with(next);
    }
    None
}

/// An element's name, lowercase ASCII (HTML elements' always are).
fn tag(node: &Node) -> &str {
    node.element_data().map_or("", |e| &e.name.local)
}

fn attr<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.element_data()?.attr(LocalName::from(name))
}

/// The first of an element's ARIA roles, lowercase.
fn aria_role(node: &Node) -> Option<String> {
    attr(node, "role")
        .and_then(|r| r.split_ascii_whitespace().next())
        .map(str::to_ascii_lowercase)
}

/// An attribute's text, trimmed, if it says anything.
fn nonblank<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    attr(node, name).map(str::trim).filter(|v| !v.is_empty())
}

/// A table span attribute: a positive whole number, at most `max`.
fn span(node: &Node, name: &str, max: u32) -> u32 {
    attr(node, name)
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(1)
        .min(max)
}

/// Whether an element and what is inside it are never shown.
fn hidden(node: &Node) -> bool {
    use style::computed_values::{overflow_x::T as Overflow, visibility::T as Visibility};
    let name = tag(node);
    if SKIP.contains(&name)
        || attr(node, "aria-hidden").is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
        || (name == "input" && attr(node, "type").is_some_and(|t| t.eq_ignore_ascii_case("hidden")))
    {
        return true;
    }
    let Some(styles) = node.primary_styles() else {
        return false;
    };
    if styles.get_box().display.is_none()
        || styles.get_inherited_box().visibility != Visibility::Visible
    {
        return true;
    }
    if node.is_non_atomic_inline() {
        return false;
    }
    // A box clipped to nothing, as email preheaders are (`max-height: 0;
    // overflow: hidden`).
    let clips = |o: Overflow| matches!(o, Overflow::Hidden | Overflow::Clip);
    let (cx, cy) = (
        clips(styles.get_box().slow_clone_overflow_x()),
        clips(styles.get_box().slow_clone_overflow_y()),
    );
    drop(styles);
    let size = node.final_layout().size;
    (cx && size.width <= 0.) || (cy && size.height <= 0.)
}

/// Whether an element is laid out within its block's lines (or, for
/// `display: contents`, not at all), so its text joins its block's.
fn flows_inline(node: &Node) -> bool {
    node.is_non_atomic_inline()
        || node
            .primary_styles()
            .is_some_and(|s| s.get_box().display.is_contents())
}

/// Appends text to `out`, its whitespace collapsed, with a space where the
/// text or what came before had whitespace (`space`, updated).
fn push_words(out: &mut String, text: &str, space: &mut bool) {
    let mut words = text.split_whitespace().peekable();
    if words.peek().is_none() {
        *space |= !text.is_empty();
        return;
    }
    if (*space || text.starts_with(char::is_whitespace)) && !out.is_empty() && !out.ends_with(' ') {
        out.push(' ');
    }
    for (i, word) in words.enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    *space = text.ends_with(char::is_whitespace);
}

/// Cuts `text` to at most `max` bytes, at a character, marking the cut.
fn truncate(text: &mut String, max: usize) {
    if text.len() <= max {
        return;
    }
    let mut end = max.saturating_sub('…'.len_utf8());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push('…');
}

/// What an element is named by, as browsers name links and headings from
/// their content: its `aria-label`, else its text with images by their alt
/// text, at most `MAX_LABEL` bytes.
fn name_of(node: &Node) -> String {
    if let Some(label) = nonblank(node, "aria-label") {
        let mut label = label.split_whitespace().collect::<Vec<_>>().join(" ");
        truncate(&mut label, MAX_LABEL);
        return label;
    }
    let mut out = String::new();
    let mut space = false;
    let mut stack: Vec<NodeId> = node.children.iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        if out.len() > MAX_LABEL {
            break;
        }
        let child = node.with(id);
        if let Some(text) = child.text_data() {
            push_words(&mut out, &text.content, &mut space);
            continue;
        }
        if child.element_data().is_none() || hidden(child) {
            continue;
        }
        let name = tag(child);
        if let Some(alt) = image_name(child) {
            push_words(&mut out, &alt, &mut space);
            space = true;
            continue;
        }
        if name == "img" || name == "svg" {
            continue;
        }
        if name == "br" || !flows_inline(child) {
            space = true;
        }
        stack.extend(child.children.iter().rev().copied());
    }
    truncate(&mut out, MAX_LABEL);
    out
}

/// An image's name: an `<img>` or `role="img"` element's `aria-label` or
/// alt text, a blocked image's alt text (shown in its place, see
/// `EmailDocument::prepare_blocked_images`), or an `<svg>`'s label or title.
fn image_name(node: &Node) -> Option<String> {
    let name = tag(node);
    let role = aria_role(node);
    if matches!(role.as_deref(), Some("presentation" | "none")) {
        return None;
    }
    let collapse = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut label = if name == "img" {
        nonblank(node, "aria-label")
            .or_else(|| nonblank(node, "alt"))
            .map(collapse)
    } else if name == "span" && attr(node, "data-picacho-alt").is_some() {
        Some(collapse(&node.text_content())).filter(|t| !t.is_empty())
    } else if name == "svg" {
        nonblank(node, "aria-label").map(collapse).or_else(|| {
            node.children
                .iter()
                .map(|&c| node.with(c))
                .find(|c| tag(c) == "title")
                .map(|t| collapse(&t.text_content()))
                .filter(|t| !t.is_empty())
        })
    } else if role.as_deref() == Some("img") {
        nonblank(node, "aria-label").map(collapse)
    } else {
        return None;
    }?;
    truncate(&mut label, MAX_LABEL);
    Some(label)
}

/// Whether a `<table>` holds data rather than lays the email out, by the
/// heuristics browsers use: an ARIA role says, a caption, row groups, column
/// groups or header cells say data, and otherwise only a bordered table of
/// at least two rows and two columns, with no table inside it, is one.
fn is_data_table(table: &Node) -> bool {
    match aria_role(table).as_deref() {
        Some("presentation" | "none") => return false,
        Some("table" | "grid" | "treegrid") => return true,
        _ => {}
    }
    if nonblank(table, "summary").is_some() {
        return true;
    }
    let mut rows = 0usize;
    let mut columns = 0usize;
    let mut row_elements = Vec::new();
    for &id in &table.children {
        let child = table.with(id);
        match tag(child) {
            "caption" => {
                if !child.text_content().trim().is_empty() {
                    return true;
                }
            }
            "thead" | "tfoot" | "colgroup" | "col" => return true,
            "tbody" => row_elements.extend(
                child
                    .children
                    .iter()
                    .map(|&r| child.with(r))
                    .filter(|r| tag(r) == "tr"),
            ),
            "tr" => row_elements.push(child),
            _ => {}
        }
    }
    for row in &row_elements {
        rows += 1;
        let mut cells = 0;
        for &id in &row.children {
            let cell = row.with(id);
            match tag(cell) {
                "th" => return true,
                "td" => {
                    if attr(cell, "headers").is_some() || attr(cell, "scope").is_some() {
                        return true;
                    }
                    cells += 1;
                }
                _ => {}
            }
        }
        columns = columns.max(cells);
    }
    if rows < 2 || columns < 2 {
        return false;
    }
    let bordered = attr(table, "border")
        .and_then(|b| b.trim().parse::<f32>().ok())
        .is_some_and(|b| b > 0.);
    bordered && !row_elements.iter().any(|row| holds_table(row))
}

/// Whether a table is somewhere inside `node`.
fn holds_table(node: &Node) -> bool {
    let mut stack: Vec<NodeId> = node.children.to_vec();
    while let Some(id) = stack.pop() {
        let child = node.with(id);
        if tag(child) == "table" {
            return true;
        }
        stack.extend(child.children.iter().copied());
    }
    false
}

/// A data table's grid, as its rows are read.
struct Grid {
    node: usize,
    rows: usize,
    columns: usize,
    /// For each column, how many more rows (this one included) a cell
    /// from an earlier row spans down into it.
    occupied: Vec<u32>,
}

enum FrameKind {
    /// A block, or an element that is nothing for screen readers.
    Block,
    List {
        items: Vec<usize>,
    },
    Table(Grid),
    /// A table laid out for looks: its rows and cells are only blocks.
    LayoutTable,
    RowGroup {
        head: bool,
    },
    Row {
        index: usize,
        column: usize,
        head: bool,
        /// Whether all of the row's cells are header cells.
        all_headers: bool,
    },
}

/// An element being walked that holds blocks or text.
struct Frame {
    /// Its node, if it is one.
    node: Option<usize>,
    /// Whether its text and links are its own children (it is a paragraph,
    /// a heading, a list item, a cell…), or go in a paragraph it holds.
    hosts_inline: bool,
    /// The paragraph open for its text.
    paragraph: Option<usize>,
    /// The text run open, which more text joins.
    text: Option<usize>,
    /// Whether whitespace came after the open run's text.
    space: bool,
    /// Whether its text keeps its lines (`<pre>`).
    preformatted: bool,
    kind: FrameKind,
}

impl Frame {
    fn new(node: Option<usize>, hosts_inline: bool, preformatted: bool, kind: FrameKind) -> Self {
        Frame {
            node,
            hosts_inline,
            paragraph: None,
            text: None,
            space: false,
            preformatted,
            kind,
        }
    }
    /// Ends the paragraph and run open: what follows starts new ones.
    fn close_inline(&mut self) {
        self.paragraph = None;
        self.text = None;
        self.space = false;
    }
}

enum Step {
    Enter(NodeId),
    Exit,
}

struct Builder<'a> {
    doc: &'a blitz_dom::BaseDocument,
    nodes: Vec<AccessibleNode>,
    sources: Sources,
    frames: Vec<Frame>,
    text: usize,
    truncated: bool,
}

impl<'a> Builder<'a> {
    fn new(doc: &'a blitz_dom::BaseDocument) -> Self {
        Builder {
            doc,
            nodes: Vec::new(),
            sources: Vec::new(),
            frames: vec![Frame::new(None, false, false, FrameKind::Block)],
            text: 0,
            truncated: false,
        }
    }

    /// Walks the document from `root`, without recursion (emails nest
    /// tables deeply).
    fn walk(&mut self, root: NodeId) {
        let mut steps = vec![Step::Enter(root)];
        while let Some(step) = steps.pop() {
            if self.truncated {
                break;
            }
            match step {
                Step::Exit => self.exit(),
                Step::Enter(id) => {
                    let Some(node) = self.doc.get_node(id) else {
                        continue;
                    };
                    self.enter(node, &mut steps);
                }
            }
        }
        // Cut short: the elements still open are finished all the same.
        while self.frames.len() > 1 {
            self.exit();
        }
    }

    fn top(&mut self) -> &mut Frame {
        self.frames
            .last_mut()
            .expect("the root frame is never popped")
    }

    /// The nearest node open, which a new block goes in.
    fn parent(&self) -> Option<usize> {
        self.frames.iter().rev().find_map(|f| f.node)
    }

    /// Adds a node, unless the email has given all it may.
    fn push(
        &mut self,
        parent: Option<usize>,
        kind: Kind,
        text: String,
        source: NodeId,
    ) -> Option<usize> {
        let cost = text.len()
            + match &kind {
                Kind::Link(href) => href.len(),
                _ => 0,
            };
        if self.nodes.len() >= MAX_NODES || self.text + cost > MAX_TEXT {
            self.truncated = true;
            return None;
        }
        self.text += cost;
        self.nodes.push(AccessibleNode {
            parent,
            kind,
            text,
            bounds: Rect::default(),
        });
        self.sources.push(source);
        Some(self.nodes.len() - 1)
    }

    /// The node the current block's text and links go in: the block itself,
    /// or its paragraph, opened for `source`'s lines if none is.
    fn inline_parent(&mut self, source: NodeId) -> Option<usize> {
        let top = self.frames.last().expect("root frame");
        if top.hosts_inline {
            return top.node;
        }
        if let Some(paragraph) = top.paragraph {
            return Some(paragraph);
        }
        let parent = self.parent();
        let paragraph = self.push(parent, Kind::Paragraph, String::new(), source)?;
        // A paragraph's box is its lines', measured from its first text.
        if let Some(element) = self.doc.get_node(source).and_then(inline_root) {
            self.sources[paragraph] = element.id;
        }
        self.top().paragraph = Some(paragraph);
        Some(paragraph)
    }

    fn text(&mut self, node: &Node, content: &str) {
        if self.top().preformatted {
            for (i, line) in content.split('\n').enumerate() {
                if i > 0 {
                    self.top().text = None;
                    self.top().space = false;
                }
                self.words(node, line);
            }
        } else {
            self.words(node, content);
        }
    }

    fn words(&mut self, node: &Node, content: &str) {
        if content.split_whitespace().next().is_none() {
            self.top().space |= !content.is_empty();
            return;
        }
        if let Some(run) = self.top().text {
            let mut space = self.top().space;
            let before = self.nodes[run].text.len();
            let mut text = std::mem::take(&mut self.nodes[run].text);
            push_words(&mut text, content, &mut space);
            let added = text.len() - before;
            if self.text + added > MAX_TEXT {
                text.truncate(before);
                self.nodes[run].text = text;
                self.truncated = true;
                return;
            }
            self.text += added;
            self.nodes[run].text = text;
            self.top().space = space;
            return;
        }
        let Some(parent) = self.inline_parent(node.id) else {
            return;
        };
        let mut text = String::new();
        let mut space = false;
        push_words(&mut text, content, &mut space);
        if let Some(run) = self.push(Some(parent), Kind::Text, text, node.id) {
            let top = self.top();
            top.text = Some(run);
            top.space = space;
        }
    }

    /// A link or image, in the current block's lines.
    fn inline_item(&mut self, node: &Node, kind: Kind, name: String) {
        // One laid out as a block (an email's button) is a paragraph of its own.
        let block = !node.is_non_atomic_inline() && tag(node) != "img" && tag(node) != "svg";
        if block {
            self.top().close_inline();
        }
        self.top().text = None;
        self.top().space = false;
        if let Some(parent) = self.inline_parent(node.id) {
            self.push(Some(parent), kind, name, node.id);
        }
        if block {
            self.top().close_inline();
        }
    }

    /// Opens a node for an element that holds others, and walks into it.
    fn open(
        &mut self,
        node: &Node,
        kind: Option<Kind>,
        hosts_inline: bool,
        frame: FrameKind,
        steps: &mut Vec<Step>,
    ) {
        self.top().close_inline();
        let preformatted = self.top().preformatted || tag(node) == "pre";
        let index = match kind {
            Some(kind) => {
                let name = match kind {
                    Kind::Heading(_) => name_of(node),
                    _ => String::new(),
                };
                let parent = self.parent();
                match self.push(parent, kind, name, node.id) {
                    Some(index) => Some(index),
                    None => return,
                }
            }
            None => None,
        };
        if let (
            Some(index),
            Some(Frame {
                kind: FrameKind::List { items },
                ..
            }),
        ) = (index, self.frames.last_mut())
            && matches!(self.nodes[index].kind, Kind::ListItem { .. })
        {
            items.push(index);
        }
        self.frames
            .push(Frame::new(index, hosts_inline, preformatted, frame));
        steps.push(Step::Exit);
        steps.extend(node.children.iter().rev().map(|&c| Step::Enter(c)));
    }

    /// A block with nothing in it to read, as a rule is.
    fn leaf_block(&mut self, node: &Node, kind: Kind) {
        self.top().close_inline();
        let parent = self.parent();
        self.push(parent, kind, String::new(), node.id);
    }

    fn enter(&mut self, node: &Node, steps: &mut Vec<Step>) {
        if let Some(text) = node.text_data() {
            self.text(node, &text.content);
            return;
        }
        if node.element_data().is_none() {
            // The document itself.
            steps.extend(node.children.iter().rev().map(|&c| Step::Enter(c)));
            return;
        }
        if hidden(node) {
            return;
        }
        let name = tag(node);
        let role = aria_role(node);
        let role = role.as_deref();
        if name == "br" {
            let top = self.top();
            top.text = None;
            top.space = false;
            return;
        }
        if let Some(alt) = image_name(node) {
            self.inline_item(node, Kind::Image, alt);
            return;
        }
        if matches!(name, "img" | "svg" | "video" | "audio" | "canvas") {
            // Without a name: decorative, or a tracking pixel.
            return;
        }
        if name == "a"
            && let Some(href) = attr(node, "href").map(str::trim).filter(|h| !h.is_empty())
        {
            let mut label = name_of(node);
            if label.is_empty() {
                label = nonblank(node, "title")
                    .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
                    .unwrap_or_else(|| href.to_owned());
                truncate(&mut label, MAX_LABEL);
            }
            self.inline_item(node, Kind::Link(href.to_owned()), label);
            return;
        }
        if name == "hr" || role == Some("separator") {
            self.leaf_block(node, Kind::Separator);
            return;
        }
        let heading = match name.as_bytes() {
            [b'h', level @ b'1'..=b'6'] => Some(level - b'0'),
            _ if role == Some("heading") => Some(
                attr(node, "aria-level")
                    .and_then(|l| l.trim().parse::<u8>().ok())
                    .unwrap_or(2)
                    .clamp(1, 6),
            ),
            _ => None,
        };
        if let Some(level) = heading {
            self.open(
                node,
                Some(Kind::Heading(level)),
                true,
                FrameKind::Block,
                steps,
            );
            return;
        }
        let in_list = matches!(
            self.frames.last(),
            Some(Frame {
                kind: FrameKind::List { .. },
                ..
            })
        );
        match (name, role) {
            ("ul" | "ol" | "menu", None | Some("list")) | (_, Some("list")) => {
                self.open(
                    node,
                    Some(Kind::List),
                    false,
                    FrameKind::List { items: Vec::new() },
                    steps,
                );
            }
            ("li", None | Some("listitem")) | (_, Some("listitem")) if in_list => {
                let item = Kind::ListItem {
                    position: 0,
                    size: 0,
                };
                self.open(node, Some(item), true, FrameKind::Block, steps);
            }
            ("p" | "pre", _) => {
                self.open(node, Some(Kind::Paragraph), true, FrameKind::Block, steps)
            }
            ("dl", _) => self.open(
                node,
                Some(Kind::DescriptionList),
                false,
                FrameKind::Block,
                steps,
            ),
            ("dt", _) => self.open(node, Some(Kind::Term), true, FrameKind::Block, steps),
            ("dd", _) => self.open(node, Some(Kind::Definition), true, FrameKind::Block, steps),
            ("blockquote", _) => {
                self.open(node, Some(Kind::Blockquote), false, FrameKind::Block, steps)
            }
            ("table", _) => self.table(node, steps),
            ("caption" | "thead" | "tbody" | "tfoot" | "tr" | "td" | "th", _) => {
                self.table_part(node, name, steps)
            }
            _ if flows_inline(node) => {
                steps.extend(node.children.iter().rev().map(|&c| Step::Enter(c)));
            }
            _ => self.open(node, None, false, FrameKind::Block, steps),
        }
    }

    fn table(&mut self, node: &Node, steps: &mut Vec<Step>) {
        if !is_data_table(node) {
            self.open(node, None, false, FrameKind::LayoutTable, steps);
            return;
        }
        let kind = Kind::Table {
            rows: 0,
            columns: 0,
        };
        // The grid's node is set once it is opened.
        let grid = Grid {
            node: usize::MAX,
            rows: 0,
            columns: 0,
            occupied: Vec::new(),
        };
        self.open(node, Some(kind), false, FrameKind::Table(grid), steps);
        if let Some(Frame {
            node: Some(index),
            kind: FrameKind::Table(grid),
            ..
        }) = self.frames.last_mut()
        {
            grid.node = *index;
        }
    }

    /// A table's caption, row group, row or cell: one of a data table's, or
    /// only a block in a layout table.
    fn table_part(&mut self, node: &Node, name: &str, steps: &mut Vec<Step>) {
        let top = self.frames.last().map(|f| &f.kind);
        match (name, top) {
            ("caption", Some(FrameKind::Table(_))) => {
                self.open(node, Some(Kind::Caption), true, FrameKind::Block, steps);
            }
            ("thead" | "tbody" | "tfoot", Some(FrameKind::Table(_))) => {
                let head = name == "thead";
                self.open(node, None, false, FrameKind::RowGroup { head }, steps);
            }
            ("tr", Some(FrameKind::Table(_) | FrameKind::RowGroup { .. })) => {
                let head = matches!(top, Some(FrameKind::RowGroup { head: true }));
                let index = self.grid().map_or(0, |g| g.rows);
                let mut cells = node
                    .children
                    .iter()
                    .map(|&c| node.with(c))
                    .filter(|c| matches!(tag(c), "td" | "th"))
                    .peekable();
                let all_headers = cells.peek().is_some() && cells.all(|c| tag(c) == "th");
                let row = FrameKind::Row {
                    index,
                    column: 0,
                    head,
                    all_headers,
                };
                self.open(node, Some(Kind::Row(index)), false, row, steps);
            }
            ("td" | "th", Some(FrameKind::Row { .. })) => {
                let column_span = span(node, "colspan", MAX_COLUMNS as u32) as usize;
                let row_span = span(node, "rowspan", MAX_ROW_SPAN);
                let Some(FrameKind::Row {
                    index,
                    column,
                    head,
                    all_headers,
                }) = self.frames.last().map(|f| &f.kind)
                else {
                    return;
                };
                let (row, start, head, all_headers) = (*index, *column, *head, *all_headers);
                let (at, column_span) = match self.grid() {
                    Some(grid) => place(grid, start, column_span, row_span),
                    None => (start, column_span),
                };
                if let Some(Frame {
                    kind: FrameKind::Row { column, .. },
                    ..
                }) = self.frames.last_mut()
                {
                    *column = at + column_span;
                }
                let header = (name == "th").then(|| {
                    match attr(node, "scope")
                        .map(|s| s.trim().to_ascii_lowercase())
                        .as_deref()
                    {
                        Some("row" | "rowgroup") => Header::Row,
                        Some("col" | "colgroup") => Header::Column,
                        _ if head || all_headers || at > 0 => Header::Column,
                        _ => Header::Row,
                    }
                });
                let cell = Kind::Cell {
                    row,
                    column: at,
                    row_span: row_span as usize,
                    column_span,
                    header,
                };
                self.open(node, Some(cell), true, FrameKind::Block, steps);
            }
            _ => self.open(node, None, false, FrameKind::Block, steps),
        }
    }

    /// The grid of the data table being read.
    fn grid(&mut self) -> Option<&mut Grid> {
        self.frames
            .iter_mut()
            .rev()
            .find_map(|f| match &mut f.kind {
                FrameKind::Table(grid) => Some(grid),
                _ => None,
            })
    }

    /// Leaves the element last opened.
    fn exit(&mut self) {
        let Some(frame) = self.frames.pop() else {
            return;
        };
        match frame.kind {
            FrameKind::List { items } => {
                let size = items.len();
                for (i, index) in items.into_iter().enumerate() {
                    self.nodes[index].kind = Kind::ListItem {
                        position: i + 1,
                        size,
                    };
                }
            }
            FrameKind::Table(grid) => {
                if let Some(node) = self.nodes.get_mut(grid.node) {
                    node.kind = Kind::Table {
                        rows: grid.rows,
                        columns: grid.columns,
                    };
                }
            }
            FrameKind::Row { .. } => {
                if let Some(grid) = self.grid() {
                    grid.rows += 1;
                    for o in &mut grid.occupied {
                        *o = o.saturating_sub(1);
                    }
                }
            }
            FrameKind::Block | FrameKind::LayoutTable | FrameKind::RowGroup { .. } => {}
        }
        if self.frames.is_empty() {
            // The root frame has no `Step::Exit`; kept all the same.
            self.frames
                .push(Frame::new(None, false, false, FrameKind::Block));
        }
        // What follows a block starts a paragraph of its own.
        self.top().close_inline();
    }
}

/// Places a cell spanning `column_span` columns and `row_span` rows in a
/// data table's grid, at the first free column from `start`: its column
/// and (clamped) span.
fn place(grid: &mut Grid, start: usize, column_span: usize, row_span: u32) -> (usize, usize) {
    let mut at = start;
    while grid.occupied.get(at).is_some_and(|o| *o > 0) {
        at += 1;
    }
    if at >= MAX_COLUMNS {
        return (MAX_COLUMNS - 1, 1);
    }
    let column_span = column_span.clamp(1, MAX_COLUMNS - at);
    let end = at + column_span;
    if grid.occupied.len() < end {
        grid.occupied.resize(end, 0);
    }
    for o in &mut grid.occupied[at..end] {
        *o = (*o).max(row_span);
    }
    grid.columns = grid.columns.max(end);
    (at, column_span)
}

/// An AccessKit node for `node`, its box in physical pixels from the
/// email's top left (the view's node is translated to the email's place).
pub(super) fn accesskit_node(node: &AccessibleNode, scale: f32) -> accesskit::Node {
    use accesskit::Role;
    let role = match &node.kind {
        Kind::Paragraph => Role::Paragraph,
        Kind::Text => Role::Label,
        Kind::Heading(_) => Role::Heading,
        Kind::Link(_) => Role::Link,
        Kind::Image => Role::Image,
        Kind::List => Role::List,
        Kind::ListItem { .. } => Role::ListItem,
        Kind::DescriptionList => Role::DescriptionList,
        Kind::Term => Role::Term,
        Kind::Definition => Role::Definition,
        Kind::Table { .. } => Role::Table,
        Kind::Caption => Role::Caption,
        Kind::Row(_) => Role::Row,
        Kind::Cell { header: None, .. } => Role::Cell,
        Kind::Cell {
            header: Some(Header::Column),
            ..
        } => Role::ColumnHeader,
        Kind::Cell {
            header: Some(Header::Row),
            ..
        } => Role::RowHeader,
        Kind::Blockquote => Role::Blockquote,
        Kind::Separator => Role::Splitter,
    };
    let mut out = accesskit::Node::new(role);
    match &node.kind {
        Kind::Text => out.set_value(node.text.as_str()),
        Kind::Heading(level) => {
            out.set_level(usize::from(*level));
            if !node.text.is_empty() {
                out.set_label(node.text.as_str());
            }
        }
        Kind::Link(href) => {
            out.set_label(node.text.as_str());
            // Only an address Picacho would open (web, mail) is handed to
            // the system's accessibility tree: an email's `file:` or
            // `javascript:` link isn't one for an assistive app to follow.
            if let Some(url) = super::openable_url(href) {
                out.set_url(url.as_str());
                let mut description = url.to_string();
                truncate(&mut description, MAX_DESCRIPTION);
                out.set_description(description);
            }
            out.add_action(accesskit::Action::Click);
        }
        Kind::Image => out.set_label(node.text.as_str()),
        Kind::ListItem { position, size } => {
            out.set_position_in_set(*position);
            out.set_size_of_set(*size);
        }
        Kind::Table { rows, columns } => {
            out.set_row_count(*rows);
            out.set_column_count(*columns);
        }
        Kind::Row(index) => out.set_row_index(*index),
        Kind::Cell {
            row,
            column,
            row_span,
            column_span,
            ..
        } => {
            out.set_row_index(*row);
            out.set_column_index(*column);
            out.set_row_span(*row_span);
            out.set_column_span(*column_span);
        }
        _ => {}
    }
    let b = node.bounds;
    if !b.is_empty() {
        let s = f64::from(scale);
        out.set_bounds(accesskit::Rect {
            x0: f64::from(b.x) * s,
            y0: f64::from(b.y) * s,
            x1: f64::from(b.x + b.width) * s,
            y1: f64::from(b.y + b.height) * s,
        });
        out.add_action(accesskit::Action::ScrollIntoView);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tree of `html` laid out `width` wide, as an outline: one line a
    /// node, indented by depth.
    fn outline(html: &str, width: u32) -> (String, AccessibleTree) {
        let mut email = EmailDocument::new(html, true);
        email.layout(width);
        let (tree, _) = email.accessible_tree();
        let mut depth = vec![0usize; tree.nodes.len()];
        let mut out = String::new();
        for (i, node) in tree.nodes.iter().enumerate() {
            depth[i] = node.parent.map_or(0, |p| depth[p] + 1);
            out += &"  ".repeat(depth[i]);
            out += &format!("{:?}", node.kind);
            if !node.text.is_empty() {
                out += &format!(" {:?}", node.text);
            }
            out.push('\n');
        }
        (out, tree)
    }

    #[test]
    fn headings_paragraphs_links_and_images_keep_their_place() {
        let (outline, tree) = outline(
            "<style>.x{color:red}</style><body><h1>Order shipped</h1>\
             <p>Your <b>parcel</b> is on its way. <img src='cid:a' alt='Truck'></p>\
             <div style='display:none'>preheader text</div>\
             <p aria-hidden='true'>spacer</p>\
             <div style='max-height:0;overflow:hidden'>hidden preheader</div>\
             <p style='visibility:hidden'>invisible</p>\
             <p><a href='https://example.com/track'>Track  it</a> or <a href='mailto:help@example.com'></a></p>\
             <div>intro<div>inner</div>outro, <a href='https://e.com/x'><img alt='Shop'> now</a>.<br>Line two</div>\
             <div role='heading' aria-level='3'>Fake heading</div>\
             <h2 aria-label='Named'>Shown</h2>\
             <script>var hidden = 1;</script><img src='cid:pixel'>",
            600,
        );
        assert_eq!(
            outline,
            "Heading(1) \"Order shipped\"\n\
             \x20 Text \"Order shipped\"\n\
             Paragraph\n\
             \x20 Text \"Your parcel is on its way.\"\n\
             \x20 Image \"Truck\"\n\
             Paragraph\n\
             \x20 Link(\"https://example.com/track\") \"Track it\"\n\
             \x20 Text \"or\"\n\
             \x20 Link(\"mailto:help@example.com\") \"mailto:help@example.com\"\n\
             Paragraph\n\
             \x20 Text \"intro\"\n\
             Paragraph\n\
             \x20 Text \"inner\"\n\
             Paragraph\n\
             \x20 Text \"outro,\"\n\
             \x20 Link(\"https://e.com/x\") \"Shop now\"\n\
             \x20 Text \".\"\n\
             \x20 Text \"Line two\"\n\
             Heading(3) \"Fake heading\"\n\
             \x20 Text \"Fake heading\"\n\
             Heading(2) \"Named\"\n\
             \x20 Text \"Shown\"\n",
        );
        assert!(!tree.truncated);
        // Each is where it is painted: the heading above the paragraph, the
        // link within its line, narrower than it.
        let heading = tree.nodes[0].bounds;
        let paragraph = tree.nodes[2].bounds;
        assert!(heading.height > 0. && heading.y + heading.height <= paragraph.y + 0.5);
        let track = tree.nodes[6].bounds;
        let line = tree.nodes[5].bounds;
        assert!(
            track.width > 0. && track.width < line.width / 2.,
            "{track:?} {line:?}"
        );
        assert!(track.y >= line.y && track.y + track.height <= line.y + line.height + 0.5);
        // An anonymous paragraph is its lines, not its whole block.
        let intro = tree.nodes[9].bounds;
        let outro = tree.nodes[13].bounds;
        assert!(intro.height > 0. && intro.y + intro.height <= outro.y + 0.5);
    }

    #[test]
    fn words_split_by_markup_stay_one_word() {
        let (outline, _) = outline(
            "<p>foo<b>bar</b> baz<i> qux</i></p><pre>a  b\n  c</pre>",
            600,
        );
        assert_eq!(
            outline,
            "Paragraph\n  Text \"foobar baz qux\"\nParagraph\n  Text \"a b\"\n  Text \"c\"\n"
        );
    }

    #[test]
    fn lists_say_where_each_item_is() {
        let (outline, _) = outline(
            "<ul><li>One</li><li>Two<ol><li><p>Inner</p></li></ol></li><li>Three</li></ul>\
             <div role='list'><div role='listitem'>Aria</div></div>\
             <li>Orphan</li>\
             <dl><dt>Term</dt><dd>Meaning</dd></dl>\
             <blockquote>Quoted</blockquote><hr>",
            600,
        );
        assert_eq!(
            outline,
            "List\n\
             \x20 ListItem { position: 1, size: 3 }\n\
             \x20   Text \"One\"\n\
             \x20 ListItem { position: 2, size: 3 }\n\
             \x20   Text \"Two\"\n\
             \x20   List\n\
             \x20     ListItem { position: 1, size: 1 }\n\
             \x20       Paragraph\n\
             \x20         Text \"Inner\"\n\
             \x20 ListItem { position: 3, size: 3 }\n\
             \x20   Text \"Three\"\n\
             List\n\
             \x20 ListItem { position: 1, size: 1 }\n\
             \x20   Text \"Aria\"\n\
             Paragraph\n\
             \x20 Text \"Orphan\"\n\
             DescriptionList\n\
             \x20 Term\n\
             \x20   Text \"Term\"\n\
             \x20 Definition\n\
             \x20   Text \"Meaning\"\n\
             Blockquote\n\
             \x20 Paragraph\n\
             \x20   Text \"Quoted\"\n\
             Separator\n"
        );
    }

    #[test]
    fn layout_tables_are_only_their_content() {
        let (outline, _) = outline(
            "<table role='presentation' width='600'><tr><td>\
               <table><tr><td>Left</td><td>Right <a href='https://e.com'>link</a></td></tr>\
               <tr><td colspan='2'><h2>Below</h2></td></tr></table>\
             </td></tr></table>\
             <table border='1'><tr><td><table><tr><td>a</td></tr></table></td><td>b</td></tr>\
             <tr><td>c</td><td>d</td></tr></table>",
            600,
        );
        assert_eq!(
            outline,
            "Paragraph\n\
             \x20 Text \"Left\"\n\
             Paragraph\n\
             \x20 Text \"Right\"\n\
             \x20 Link(\"https://e.com\") \"link\"\n\
             Heading(2) \"Below\"\n\
             \x20 Text \"Below\"\n\
             Paragraph\n\
             \x20 Text \"a\"\n\
             Paragraph\n\
             \x20 Text \"b\"\n\
             Paragraph\n\
             \x20 Text \"c\"\n\
             Paragraph\n\
             \x20 Text \"d\"\n"
        );
    }

    #[test]
    fn data_tables_are_rows_and_cells() {
        let (outline, tree) = outline(
            "<table><caption>Your order</caption>\
             <thead><tr><th>Item</th><th>Qty</th><th>Price</th></tr></thead>\
             <tbody><tr><th>Mug</th><td rowspan='2'>2</td><td>$8</td></tr>\
             <tr><th>Cup</th><td>$6</td></tr>\
             <tr><td colspan='3'>Total <b>$14</b></td></tr></tbody></table>",
            600,
        );
        let cell = |row, column, row_span, column_span, header| Kind::Cell {
            row,
            column,
            row_span,
            column_span,
            header,
        };
        let kinds: Vec<&Kind> = tree.nodes.iter().map(|n| &n.kind).collect();
        let c = Some(Header::Column);
        let r = Some(Header::Row);
        assert_eq!(
            kinds,
            [
                &Kind::Table {
                    rows: 4,
                    columns: 3
                },
                &Kind::Caption,
                &Kind::Text,
                &Kind::Row(0),
                &cell(0, 0, 1, 1, c),
                &Kind::Text,
                &cell(0, 1, 1, 1, c),
                &Kind::Text,
                &cell(0, 2, 1, 1, c),
                &Kind::Text,
                &Kind::Row(1),
                &cell(1, 0, 1, 1, r),
                &Kind::Text,
                &cell(1, 1, 2, 1, None),
                &Kind::Text,
                &cell(1, 2, 1, 1, None),
                &Kind::Text,
                &Kind::Row(2),
                &cell(2, 0, 1, 1, r),
                &Kind::Text,
                // Past the cell spanning down from the row above.
                &cell(2, 2, 1, 1, None),
                &Kind::Text,
                &Kind::Row(3),
                &cell(3, 0, 1, 3, None),
                &Kind::Text,
            ],
            "{outline}"
        );
        assert_eq!(tree.nodes.last().unwrap().text, "Total $14");
        // Rows go down the table, cells across their row.
        let (row0, row1) = (tree.nodes[3].bounds, tree.nodes[10].bounds);
        assert!(
            row0.height > 0. && row0.y < row1.y,
            "{row0:?} {row1:?} {:?}",
            tree.nodes[4].bounds
        );
        let (item, qty) = (tree.nodes[4].bounds, tree.nodes[6].bounds);
        assert!(item.x < qty.x && (item.y - qty.y).abs() < 0.5);
    }

    #[test]
    fn blocked_images_and_buttons_are_named() {
        // A blocked remote image is shown as its alt text (see
        // `prepare_blocked_images`): still an image to screen readers.
        let (outline, _) = outline(
            "<p><img src='https://e.com/logo.png' alt='Acme' width='100' height='20'> news</p>\
             <a href='https://e.com/buy' style='display:inline-block;padding:10px'>Buy</a>\
             <svg role='img' aria-label='Chart' width='10' height='10'></svg>\
             <svg width='10' height='10'><title>Titled</title></svg>\
             <a href='#top' title='Back up'></a>",
            600,
        );
        assert_eq!(
            outline,
            "Paragraph\n\
             \x20 Image \"Acme\"\n\
             \x20 Text \"news\"\n\
             Paragraph\n\
             \x20 Link(\"https://e.com/buy\") \"Buy\"\n\
             Paragraph\n\
             \x20 Image \"Chart\"\n\
             \x20 Image \"Titled\"\n\
             \x20 Link(\"#top\") \"Back up\"\n"
        );
    }

    #[test]
    fn long_emails_are_cut_within_bounds() {
        let paragraphs =
            "<p>Some words, then <a href='https://e.com/a'>a link</a>.</p>".repeat(2000);
        let (_, tree) = outline(&paragraphs, 600);
        assert!(tree.truncated);
        assert_eq!(tree.nodes.len(), MAX_NODES);
        // Every node's parent comes before it.
        assert!(
            tree.nodes
                .iter()
                .enumerate()
                .all(|(i, n)| n.parent.is_none_or(|p| p < i))
        );
        let text = "word ".repeat(MAX_TEXT / 4);
        let (_, tree) = outline(&format!("<p>{text}</p><p>after</p>"), 600);
        assert!(tree.truncated);
        let used: usize = tree.nodes.iter().map(|n| n.text.len()).sum();
        assert!(used <= MAX_TEXT, "{used}");
        // Labels are cut too.
        let (_, tree) = outline(&format!("<h1>{}</h1>", "long ".repeat(1000)), 600);
        assert!(tree.nodes[0].text.len() <= MAX_LABEL);
        assert!(tree.nodes[0].text.ends_with('…'));
    }

    #[test]
    fn huge_spans_and_deep_nesting_stay_bounded() {
        let (_, tree) = outline(
            "<table><tr><th colspan='99999999'>a</th><th rowspan='99999999'>b</th></tr>\
             <tr><td>c</td></tr></table>",
            600,
        );
        let Kind::Table { columns, .. } = tree.nodes[0].kind else {
            panic!("{:?}", tree.nodes[0].kind);
        };
        assert!(columns <= MAX_COLUMNS);
        let deep = "<div>".repeat(200) + "deep" + &"</div>".repeat(200);
        let mut email = EmailDocument::new(&deep, true);
        email.layout(600);
        let (tree, _) = email.accessible_tree();
        assert!(tree.nodes.iter().any(|n| n.text == "deep"));
    }

    #[test]
    fn accesskit_nodes_carry_roles_positions_and_boxes() {
        use accesskit::{Action, Role};
        let node = |kind, text: &str| AccessibleNode {
            parent: None,
            kind,
            text: text.into(),
            bounds: Rect {
                x: 10.,
                y: 20.,
                width: 30.,
                height: 5.,
            },
        };
        let link = accesskit_node(&node(Kind::Link("https://e.com/".into()), "Shop"), 2.);
        assert_eq!(link.role(), Role::Link);
        assert_eq!(link.label(), Some("Shop"));
        assert_eq!(link.url(), Some("https://e.com/"));
        assert!(link.supports_action(Action::Click));
        assert!(link.supports_action(Action::ScrollIntoView));
        assert_eq!(
            link.bounds(),
            Some(accesskit::Rect::new(20., 40., 80., 50.))
        );
        let heading = accesskit_node(&node(Kind::Heading(2), "Hi"), 1.);
        assert_eq!((heading.role(), heading.level()), (Role::Heading, Some(2)));
        let text = accesskit_node(&node(Kind::Text, "words"), 1.);
        assert_eq!((text.role(), text.value()), (Role::Label, Some("words")));
        let item = accesskit_node(
            &node(
                Kind::ListItem {
                    position: 2,
                    size: 5,
                },
                "",
            ),
            1.,
        );
        assert_eq!(
            (item.position_in_set(), item.size_of_set()),
            (Some(2), Some(5))
        );
        let header = accesskit_node(
            &node(
                Kind::Cell {
                    row: 1,
                    column: 0,
                    row_span: 1,
                    column_span: 2,
                    header: Some(Header::Row),
                },
                "",
            ),
            1.,
        );
        assert_eq!(header.role(), Role::RowHeader);
        assert_eq!(
            (
                header.row_index(),
                header.column_index(),
                header.column_span()
            ),
            (Some(1), Some(0), Some(2))
        );
        let mut empty = node(Kind::Paragraph, "");
        empty.bounds = Rect::default();
        let empty = accesskit_node(&empty, 1.);
        assert_eq!(empty.bounds(), None);
        assert!(!empty.supports_action(Action::ScrollIntoView));
        // A long address is described only in part.
        let long = format!("https://e.com/{}", "x".repeat(10_000));
        let long = accesskit_node(&node(Kind::Link(long.clone()), "x"), 1.);
        assert_eq!(long.url(), Some(long_url(&long)));
        assert!(long.description().unwrap().len() <= MAX_DESCRIPTION);
        // Addresses Picacho wouldn't open aren't handed over.
        for href in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "smb://host/share",
        ] {
            let link = accesskit_node(&node(Kind::Link(href.into()), "x"), 1.);
            assert_eq!(link.url(), None, "{href}");
            assert_eq!(link.description(), None, "{href}");
        }
    }

    fn long_url(node: &accesskit::Node) -> &str {
        node.url().unwrap()
    }
}
