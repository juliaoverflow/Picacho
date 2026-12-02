//! The formatted editor's text for assistive technology: AccessKit text
//! runs under the editor's node (`Role::MultilineTextInput`), its caret and
//! selection, and what screen readers and voice control do with them
//! (select, type over the selection, replace everything, scroll a line into
//! view).
//!
//! Each row of a block as laid out is a run, so a reader's line commands
//! and its highlight follow what is shown; a block's last run ends with a
//! line break, so blocks read as paragraphs (a line break inside a block
//! ends its run too). Characters are grapheme clusters, as the caret moves;
//! a picture is one character, its description. Word starts are where the
//! editor's word moves stop.
//!
//! Runs are made again when the editor is laid out again, a block's
//! characters only when the block changed; the nodes are kept while
//! neither the runs nor where they are painted change. Nothing is made
//! while no assistive technology is listening, and what was made is let go
//! when it stops.
use super::*;
use gpui::accesskit::{self as ak, NodeId};
use std::collections::HashMap;

/// The most of the text exposed, in bytes: a longer draft reads up to here
/// (its caret past it reads at the end). Bounds the memory runs take, about
/// twenty bytes a character.
pub(super) const TEXT_MAX: usize = 1024 * 1024;
/// The most runs (rows) exposed, past which a draft reads up to there:
/// each is a node in every frame's tree. With long rows split, at most
/// `TEXT_MAX / RUN_CHARS_MAX` more.
const RUNS_MAX: usize = 20_000;
/// The most characters in one run: AccessKit's word starts are `u8`
/// indexes. A longer row is split into runs on the same line.
const RUN_CHARS_MAX: usize = 255;
/// The most bytes in one character: AccessKit's lengths are `u8`. A longer
/// cluster (stacked combining marks) is split at its chars.
const CHAR_BYTES_MAX: usize = 255;
/// The most text assistive technology types (or sets) at once.
const INPUT_MAX: usize = 256 * 1024;

/// A block's characters as they're read.
pub(super) struct BlockChars {
    /// Their text, a picture as its description.
    value: String,
    /// Each one's start in the block's text and in `value`.
    chars: Vec<(u32, u32)>,
    /// Where words start in the block's text, sorted.
    words: Vec<u32>,
    /// Just after each line break in the block's text.
    breaks: Vec<u32>,
    /// How much of the block's text is read: all of it, but past
    /// `TEXT_MAX`.
    len: usize,
}

impl BlockChars {
    fn new(block: &rt::Block, budget: usize) -> Self {
        let text = block.text();
        let len = floor_char(&text, budget.min(text.len()));
        let text = &text[..len];
        // Pictures' descriptions, by where their OBJECT is.
        let mut alts: Vec<(usize, &str)> = Vec::new();
        let mut at = 0;
        for run in &block.runs {
            if let Some(image) = &run.image {
                alts.push((at, image.alt.as_str()));
            }
            at += run.text.len();
        }
        let mut value = String::with_capacity(len);
        let mut chars = Vec::with_capacity(len);
        let mut push = |start: usize, text: &str, value: &mut String| {
            chars.push((start as u32, value.len() as u32));
            value.push_str(text);
        };
        for (start, cluster) in text.grapheme_indices(true) {
            let alt = (cluster.starts_with(rt::OBJECT))
                .then(|| alts.iter().find(|(at, _)| *at == start))
                .flatten();
            if let Some((_, alt)) = alt {
                push(start, &describe(alt), &mut value);
                // Text joined to the picture's OBJECT in one cluster.
                let rest = &cluster[rt::OBJECT.len_utf8()..];
                if !rest.is_empty() {
                    for (i, piece) in pieces(rest) {
                        push(start + rt::OBJECT.len_utf8() + i, piece, &mut value);
                    }
                }
            } else if cluster.len() <= CHAR_BYTES_MAX {
                push(start, cluster, &mut value);
            } else {
                for (i, piece) in pieces(cluster) {
                    push(start + i, piece, &mut value);
                }
            }
        }
        let words = text.unicode_word_indices().map(|(i, _)| i as u32).collect();
        let breaks = text
            .match_indices('\n')
            .map(|(i, _)| i as u32 + 1)
            .collect();
        BlockChars {
            value,
            chars,
            words,
            breaks,
            len,
        }
    }
    fn start(&self, i: usize) -> usize {
        self.chars[i].0 as usize
    }
    /// Character `i`'s text.
    fn text(&self, i: usize) -> &str {
        let from = self.chars[i].1 as usize;
        let to = self
            .chars
            .get(i + 1)
            .map_or(self.value.len(), |c| c.1 as usize);
        &self.value[from..to]
    }
    /// The first character starting at or after `offset`.
    fn index(&self, offset: usize) -> usize {
        self.chars.partition_point(|c| (c.0 as usize) < offset)
    }
}

/// `cluster` in pieces of at most `CHAR_BYTES_MAX` bytes, at its chars.
fn pieces(cluster: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut from = 0;
    std::iter::from_fn(move || {
        if from >= cluster.len() {
            return None;
        }
        let mut to = from;
        for (i, c) in cluster[from..].char_indices() {
            if i + c.len_utf8() > CHAR_BYTES_MAX {
                break;
            }
            to = from + i + c.len_utf8();
        }
        let piece = (from, &cluster[from..to]);
        from = to;
        Some(piece)
    })
}

/// A picture as one character: its description on one line, short enough
/// to be one; a picture without one is the object it is.
fn describe(alt: &str) -> String {
    let mut out = String::new();
    for word in alt.split_whitespace() {
        let word: String = word.chars().filter(|c| !c.is_control()).collect();
        if word.is_empty() {
            continue;
        }
        let sep = usize::from(!out.is_empty());
        if out.len() + sep + word.len() > CHAR_BYTES_MAX {
            if out.is_empty() {
                out.push_str(&word[..floor_char(&word, CHAR_BYTES_MAX)]);
            }
            break;
        }
        if sep == 1 {
            out.push(' ');
        }
        out.push_str(&word);
    }
    if out.is_empty() {
        out.push(rt::OBJECT);
    }
    out
}

fn floor_char(s: &str, i: usize) -> usize {
    let mut i = i.min(s.len());
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// One text run.
pub(super) struct Run {
    pub(super) block: usize,
    /// Its place among its block's runs, for its node's id.
    part: usize,
    /// Where it starts in its block's text, and where the next starts.
    start: usize,
    end: usize,
    pub(super) value: String,
    lengths: Vec<u8>,
    /// Each character's start in the block's text (the line break between
    /// blocks starts at the block's end).
    starts: Vec<usize>,
    words: Vec<u8>,
    /// It ends with the line break between its block and the next.
    newline: bool,
    /// It goes on from the run before it in the same row.
    continued: bool,
    rtl: bool,
    /// Where it is, in the layout, and each character's place from its
    /// start edge (its left, its right if `rtl`) and width; none before
    /// it's laid out.
    pub(super) bounds: Option<Bounds<Pixels>>,
    positions: Vec<f32>,
    widths: Vec<f32>,
}

/// The document's text as runs.
#[derive(Default)]
pub(super) struct Text {
    pub(super) runs: Vec<Run>,
    /// Each block's first run; blocks past `TEXT_MAX` have none.
    first: Vec<usize>,
    /// The blocks' characters, kept for the next time.
    blocks: Vec<(Rc<rt::Block>, Rc<BlockChars>)>,
}

impl Text {
    /// The runs of `doc` as laid out in `layout` (where there is one, as
    /// with tests, they have no places); the characters of blocks that
    /// `previous` had are taken from it.
    pub(super) fn new(doc: &Doc, layout: Option<&Layout>, previous: Option<&Text>) -> Self {
        let mut known: HashMap<*const rt::Block, Rc<BlockChars>> = previous
            .map(|p| {
                p.blocks
                    .iter()
                    .map(|(b, c)| (Rc::as_ptr(b), c.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let mut text = Text::default();
        let mut budget = TEXT_MAX;
        let last = doc.blocks.len().saturating_sub(1);
        let mut spans = Spans::default();
        for (bi, block) in doc.blocks.iter().enumerate() {
            if bi > 0 && budget == 0 {
                break;
            }
            let full = block.len();
            let chars = match known.remove(&Rc::as_ptr(block)) {
                Some(c) if c.len == full => c,
                _ => Rc::new(BlockChars::new(block, budget)),
            };
            let truncated = chars.len < full;
            budget = budget.saturating_sub(chars.len + 1);
            let newline = bi < last && !truncated && budget > 0;
            if bi > 0 && text.runs.len() >= RUNS_MAX {
                break;
            }
            text.first.push(text.runs.len());
            let rows = layout
                .and_then(|l| l.blocks.get(bi))
                .map(|b| rows_of_block(b, &mut spans))
                .unwrap_or_default();
            let cut = push_runs(&mut text.runs, bi, &chars, &rows, newline, &mut spans);
            text.blocks.push((block.clone(), chars));
            if truncated || cut {
                break;
            }
        }
        text
    }

    /// Where `p` is: a run, and a character in it.
    fn position(&self, p: Pos) -> Option<(usize, usize)> {
        let last = self.runs.len().checked_sub(1)?;
        let Some(&first) = self.first.get(p.block) else {
            // Past what is read.
            return Some((last, self.runs[last].starts.len()));
        };
        let end = self
            .first
            .get(p.block + 1)
            .copied()
            .unwrap_or(self.runs.len());
        let ri = first
            + self.runs[first..end]
                .partition_point(|r| r.start <= p.offset)
                .saturating_sub(1);
        let r = &self.runs[ri];
        let n = r.starts.len();
        let i = r.starts.partition_point(|&s| s < p.offset);
        let index = if i < n && r.starts[i] == p.offset {
            i
        } else if p.offset >= r.end {
            n
        } else {
            // Inside a character: at its start.
            i.saturating_sub(1)
        };
        Some((ri, index))
    }

    /// The editor's position at character `index` of run `run`.
    fn pos_at(&self, run: usize, index: usize) -> Option<Pos> {
        let r = self.runs.get(run)?;
        Some(if let Some(&start) = r.starts.get(index) {
            Pos::new(r.block, start)
        } else if r.newline {
            Pos::new(r.block + 1, 0)
        } else {
            Pos::new(r.block, r.end)
        })
    }

    /// `sel` as AccessKit's, its runs' nodes `ids`.
    fn selection(&self, sel: Selection, ids: &[NodeId]) -> Option<ak::TextSelection> {
        let at = |p: Pos| {
            let (run, character_index) = self.position(p)?;
            Some(ak::TextPosition {
                node: *ids.get(run)?,
                character_index,
            })
        };
        Some(ak::TextSelection {
            anchor: at(sel.anchor)?,
            focus: at(sel.head)?,
        })
    }

    /// The runs' nodes, their ids `ids`, the layout painted at `origin`
    /// (in the window) at `scale`.
    fn nodes(&self, origin: Point<Pixels>, scale: f32, ids: &[NodeId]) -> Vec<ak::Node> {
        let scaled = |v: &[f32]| v.iter().map(|x| x * scale).collect::<Vec<f32>>();
        self.runs
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let mut node = ak::Node::new(ak::Role::TextRun);
                node.set_value(r.value.as_str());
                node.set_character_lengths(r.lengths.as_slice());
                if !r.words.is_empty() {
                    node.set_word_starts(r.words.as_slice());
                }
                node.set_text_direction(if r.rtl {
                    ak::TextDirection::RightToLeft
                } else {
                    ak::TextDirection::LeftToRight
                });
                if let Some(b) = r.bounds {
                    let o = origin + b.origin;
                    node.set_bounds(ak::Rect {
                        x0: f64::from(f32::from(o.x) * scale),
                        y0: f64::from(f32::from(o.y) * scale),
                        x1: f64::from(f32::from(o.x + b.size.width) * scale),
                        y1: f64::from(f32::from(o.y + b.size.height) * scale),
                    });
                    if r.positions.len() == r.lengths.len() {
                        node.set_character_positions(scaled(&r.positions));
                        node.set_character_widths(scaled(&r.widths));
                    }
                    node.add_action(ak::Action::ScrollIntoView);
                }
                if r.continued
                    && let Some(&id) = i.checked_sub(1).and_then(|p| ids.get(p))
                {
                    node.set_previous_on_line(id);
                }
                if self.runs.get(i + 1).is_some_and(|n| n.continued)
                    && let Some(&id) = ids.get(i + 1)
                {
                    node.set_next_on_line(id);
                }
                node
            })
            .collect()
    }
}

/// Cuts block `bi`'s characters into runs, row by row; whether it
/// stopped at `RUNS_MAX`.
fn push_runs(
    runs: &mut Vec<Run>,
    bi: usize,
    chars: &BlockChars,
    rows: &[Row<'_>],
    newline: bool,
    spans: &mut Spans,
) -> bool {
    let len = chars.len;
    // Runs start where rows do and after line breaks.
    let mut cuts: Vec<usize> = rows
        .iter()
        .map(|r| r.start)
        .chain(chars.breaks.iter().map(|&b| b as usize))
        .filter(|&c| c > 0 && c < len)
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut segments: Vec<(usize, usize)> = std::iter::once(0)
        .chain(cuts.iter().copied())
        .zip(cuts.iter().copied().chain(std::iter::once(len)))
        .collect();
    // A line break ending the block leaves an empty line after it.
    if len > 0 && chars.breaks.last().is_some_and(|&b| b as usize == len) {
        segments.push((len, len));
    }
    let room = RUNS_MAX.saturating_sub(runs.len()).max(1);
    let cut = segments.len() > room;
    let newline = newline && !cut;
    segments.truncate(room);
    let mut part = 0;
    let count = segments.len();
    for (si, &(a, b)) in segments.iter().enumerate() {
        let (c0, c1) = (chars.index(a), chars.index(b));
        let ends_block = si + 1 == count && newline;
        let total = c1 - c0 + usize::from(ends_block);
        // Where character `ci` starts, held to the segment.
        let start_of = |ci: usize| chars.chars.get(ci).map_or(len, |c| c.0 as usize).min(b);
        let row = rows
            .partition_point(|r| r.start <= a)
            .checked_sub(1)
            .or((!rows.is_empty()).then_some(0))
            .map(|i| &rows[i]);
        let mut from = 0;
        loop {
            let to = (from + RUN_CHARS_MAX).min(total);
            let real = (c0 + from)..(c0 + to).min(c1);
            let with_newline = ends_block && to == total;
            let start = if from == 0 { a } else { start_of(real.start) };
            let end = if to >= total { b } else { start_of(c0 + to) };
            let mut run = Run {
                block: bi,
                part,
                start,
                end,
                value: String::new(),
                lengths: Vec::with_capacity(to - from),
                starts: Vec::with_capacity(to - from),
                words: Vec::new(),
                newline: with_newline,
                continued: from > 0,
                rtl: false,
                bounds: None,
                positions: Vec::new(),
                widths: Vec::new(),
            };
            let mut ranges = Vec::with_capacity(to - from);
            for ci in real.clone() {
                let text = chars.text(ci);
                let s = chars.start(ci);
                let e = if ci + 1 < chars.chars.len() {
                    chars.start(ci + 1)
                } else {
                    len
                };
                if chars.words.binary_search(&(s as u32)).is_ok() {
                    run.words.push(run.lengths.len() as u8);
                }
                run.value.push_str(text);
                run.lengths.push(text.len() as u8);
                run.starts.push(s);
                ranges.push((s, e.min(b.max(s))));
            }
            if with_newline {
                run.value.push('\n');
                run.lengths.push(1);
                run.starts.push(len);
            }
            run.rtl = crate::i18n::text_direction(&run.value)
                == Some(crate::i18n::Direction::RightToLeft);
            if let Some(row) = row {
                place(&mut run, row, &ranges, with_newline, start, spans);
            }
            runs.push(run);
            part += 1;
            from = to;
            if from >= total {
                break;
            }
        }
    }
    cut
}

/// Gives `run` its place in `row`, its characters' (`ranges` of the
/// block's text, then perhaps the line break) from their boxes.
fn place(
    run: &mut Run,
    row: &Row<'_>,
    ranges: &[(usize, usize)],
    newline: bool,
    start: usize,
    spans: &mut Spans,
) {
    let mut boxes: Vec<(Pixels, Pixels)> =
        ranges.iter().map(|&(s, e)| row.span(s, e, spans)).collect();
    let left = boxes.iter().map(|b| b.0).reduce(|a, b| a.min(b));
    let right = boxes.iter().map(|b| b.1).reduce(|a, b| a.max(b));
    let (left, right) = match (left, right) {
        (Some(l), Some(r)) => (l, r),
        _ => {
            let x = row.span(start, start, spans).0;
            (x, x)
        }
    };
    if newline {
        // Where an end of paragraph mark would be: after the text.
        let x = if run.rtl { left } else { right };
        boxes.push((x, x));
    }
    let right = right.max(left + px(1.));
    run.positions = boxes
        .iter()
        .map(|&(l, r)| f32::from(if run.rtl { right - r } else { l - left }))
        .collect();
    run.widths = boxes.iter().map(|&(l, r)| f32::from(r - l)).collect();
    run.bounds = Some(Bounds::from_corners(
        point(left, row.top),
        point(right, row.top + row.height),
    ));
}

/// A row as laid out: where its text starts and ends in the block's text,
/// and where it is.
struct Row<'a> {
    start: usize,
    top: Pixels,
    height: Pixels,
    shape: Shape<'a>,
}

enum Shape<'a> {
    /// A row of text wrapped by GPUI.
    Line(&'a LineBox, &'a RowBox),
    /// Text and pictures flowed together, each text item's shift from its
    /// shaped line's x.
    Flow(&'a FlowRow, Vec<Pixels>),
    /// No text laid out (an empty line, a rule): everything at `x`.
    Empty(Pixels),
}

fn rows_of_block<'a>(b: &'a BlockBox, spans: &mut Spans) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    for piece in &b.pieces {
        match piece {
            Piece::Line(l) => {
                if l.rows.is_empty() || l.shaped.is_none() {
                    rows.push(Row {
                        start: l.start,
                        top: l.top,
                        height: l.line_height,
                        shape: Shape::Empty(l.left),
                    });
                    continue;
                }
                for (ri, r) in l.rows.iter().enumerate() {
                    rows.push(Row {
                        start: l.start + r.start,
                        top: l.top + l.line_height * ri as f32,
                        height: l.line_height,
                        shape: Shape::Line(l, r),
                    });
                }
            }
            Piece::Flow(f) => {
                for r in &f.rows {
                    let start = r.items.first().map_or(r.start, |i| i.range().0);
                    let shifts = r
                        .items
                        .iter()
                        .map(|item| match item {
                            FlowItem::Text(t) => {
                                let line: &gpui::LineLayout = &t.line;
                                t.x - spans.of(line).x_at(t.start)
                            }
                            FlowItem::Image(_) => px(0.),
                        })
                        .collect();
                    rows.push(Row {
                        start,
                        top: r.top,
                        height: r.height,
                        shape: Shape::Flow(r, shifts),
                    });
                }
            }
        }
    }
    if rows.is_empty() {
        rows.push(Row {
            start: 0,
            top: b.top,
            height: (b.bottom - b.top).max(px(1.)),
            shape: Shape::Empty(b.left),
        });
    }
    // In the text's order.
    let mut latest = 0;
    rows.retain(|r| {
        let keep = r.start >= latest;
        latest = latest.max(r.start);
        keep
    });
    rows
}

impl Row<'_> {
    /// The box (left and right, in the layout) of the block's text
    /// `s..e`, a character in this row.
    fn span(&self, s: usize, e: usize, spans: &mut Spans) -> (Pixels, Pixels) {
        match &self.shape {
            Shape::Empty(x) => (*x, *x),
            Shape::Line(l, r) => {
                let Some(shaped) = &l.shaped else {
                    return (l.left, l.left);
                };
                let shift = l.left + r.shift - r.x0;
                let local = |i: usize| i.saturating_sub(l.start).min(l.len);
                let local_s = local(s).clamp(r.start, r.end);
                let local_e = local(e).clamp(local_s, r.end);
                let (a, z) = spans.of(&shaped.unwrapped_layout).span(local_s, local_e);
                (a + shift, z + shift)
            }
            Shape::Flow(row, shifts) => {
                for (item, shift) in row.items.iter().zip(shifts) {
                    match item {
                        FlowItem::Text(t) => {
                            let (from, to) = (t.base + t.start, t.base + t.end);
                            if s >= from && (s < to || (s == to && e == s)) {
                                let line: &gpui::LineLayout = &t.line;
                                let (a, z) =
                                    spans.of(line).span(s - t.base, e.clamp(s, to) - t.base);
                                return (a + *shift, z + *shift);
                            }
                        }
                        FlowItem::Image(i) => {
                            if s == i.offset {
                                return (i.bounds.left(), i.bounds.right());
                            }
                        }
                    }
                }
                match (row.items.first(), row.items.last()) {
                    (Some(first), _) if s <= first.range().0 => (first.left(), first.left()),
                    (_, Some(last)) => (last.right(), last.right()),
                    _ => (row.left, row.left),
                }
            }
        }
    }
}

/// Each shaped line's glyphs by where they are in its text, made once a
/// line: GPUI's `x_for_index` goes through every glyph (and, with
/// right-to-left text, sorts them) each time. Kept while the runs are made,
/// the layout borrowed, so the lines' addresses name them.
#[derive(Default)]
struct Spans {
    lines: HashMap<*const gpui::LineLayout, LineSpans>,
}

impl Spans {
    fn of(&mut self, line: &gpui::LineLayout) -> &LineSpans {
        self.lines
            .entry(line as *const gpui::LineLayout)
            .or_insert_with(|| LineSpans::new(line))
    }
}

/// A line's glyphs: each one's index in the text, left, right and x,
/// sorted by index.
struct LineSpans {
    glyphs: Vec<(usize, Pixels, Pixels, Pixels)>,
    width: Pixels,
}

impl LineSpans {
    fn new(line: &gpui::LineLayout) -> Self {
        let laid: Vec<&gpui::ShapedGlyph> = line.glyphs().collect();
        // A glyph reaches the next one painted (or the line's end).
        let mut glyphs: Vec<(usize, Pixels, Pixels, Pixels)> = laid
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let next = laid.get(i + 1).map_or(line.width, |n| n.position.x);
                let (a, z) = (g.position.x, next);
                (g.index, a.min(z), a.max(z), a)
            })
            .collect();
        // Stable: a character's glyphs keep the order they're painted in.
        glyphs.sort_by_key(|g| g.0);
        LineSpans {
            glyphs,
            width: line.width,
        }
    }
    /// The box of the text `s..e` (indexes in the line's text).
    fn span(&self, s: usize, e: usize) -> (Pixels, Pixels) {
        let lo = self.glyphs.partition_point(|g| g.0 < s);
        let hi = self.glyphs.partition_point(|g| g.0 < e.max(s));
        let mut found: Option<(Pixels, Pixels)> = None;
        for &(_, a, z, _) in &self.glyphs[lo..hi] {
            found = Some(found.map_or((a, z), |(l, r)| (l.min(a), r.max(z))));
        }
        found.unwrap_or_else(|| {
            // No glyph (a line's end, a character drawn as nothing): where
            // the next one starts.
            let x = self.glyphs.get(lo).map_or(self.width, |g| g.1);
            (x, x)
        })
    }
    /// Where the caret before index `i` is, as GPUI's `x_for_index` puts
    /// it in text in its order: the first glyph from there.
    fn x_at(&self, i: usize) -> Pixels {
        let at = self.glyphs.partition_point(|g| g.0 < i);
        self.glyphs.get(at).map_or(self.width, |g| g.3)
    }
}

/// What the editor's node is given each frame, and what it was given last
/// (for assistive technology's actions, which name the nodes sent last).
#[derive(Default)]
pub(super) struct Shared {
    /// The runs made last, and the layout and revision they were made for.
    built: Option<(Rc<Layout>, u64, Rc<Text>)>,
    /// This frame's, left by the editor's text element for its node.
    frame: Option<Frame>,
    /// What was sent last.
    sent: Option<Sent>,
    /// `sent` is this frame's: its runs take actions.
    sent_now: bool,
}

struct Frame {
    text: Rc<Text>,
    origin: Point<Pixels>,
    scale: f32,
    sel: Selection,
    disabled: bool,
}

struct Sent {
    text: Rc<Text>,
    origin: Point<Pixels>,
    scale: f32,
    ids: Vec<NodeId>,
    nodes: Vec<ak::Node>,
}

impl Shared {
    /// The editor laid out (at `layout`) for a frame with assistive
    /// technology listening: its runs for the editor's node.
    pub(super) fn prepare(&mut self, e: &RichEditor, layout: &Rc<Layout>, scale: f32) {
        let text = match &self.built {
            Some((l, revision, text)) if Rc::ptr_eq(l, layout) && *revision == e.revision => {
                text.clone()
            }
            _ => {
                let previous = self.built.take().map(|(_, _, t)| t);
                let text = Rc::new(Text::new(&e.doc, Some(layout), previous.as_deref()));
                self.built = Some((layout.clone(), e.revision, text.clone()));
                text
            }
        };
        self.frame = Some(Frame {
            text,
            origin: layout.origin.get(),
            scale,
            sel: e.sel,
            disabled: e.disabled,
        });
    }

    /// No assistive technology listening: lets go of everything.
    pub(super) fn clear(&mut self) {
        if self.built.is_some() || self.sent.is_some() || self.frame.is_some() {
            *self = Shared::default();
        }
    }

    /// The editor's node's runs, caret and selection.
    pub(super) fn emit(&mut self, builder: &mut gpui::A11ySubtreeBuilder) {
        let Some(frame) = self.frame.take() else {
            return;
        };
        let ids: Vec<NodeId> = frame
            .text
            .runs
            .iter()
            .map(|r| builder.synthetic_node_id(("rich-text-run", r.block, r.part)))
            .collect();
        let same = self.sent.as_ref().is_some_and(|s| {
            Rc::ptr_eq(&s.text, &frame.text)
                && s.origin == frame.origin
                && s.scale == frame.scale
                && s.ids == ids
        });
        if !same {
            let nodes = frame.text.nodes(frame.origin, frame.scale, &ids);
            self.sent = Some(Sent {
                text: frame.text.clone(),
                origin: frame.origin,
                scale: frame.scale,
                ids,
                nodes,
            });
        }
        let Some(sent) = &self.sent else { return };
        for (id, node) in sent.ids.iter().zip(&sent.nodes) {
            builder.push_child(*id, node.clone());
        }
        self.sent_now = true;
        let parent = builder.parent_node();
        if let Some(selection) = sent.text.selection(frame.sel, &sent.ids) {
            parent.set_text_selection(selection);
        }
        if frame.disabled {
            parent.set_read_only();
        }
    }

    /// The runs sent this frame, each its node and where it is in the
    /// layout, for their scroll actions (once a frame).
    pub(super) fn take_scroll_targets(&mut self) -> Vec<(NodeId, Bounds<Pixels>)> {
        if !std::mem::take(&mut self.sent_now) {
            return Vec::new();
        }
        let Some(sent) = &self.sent else {
            return Vec::new();
        };
        sent.ids
            .iter()
            .zip(&sent.text.runs)
            .filter_map(|(id, r)| Some((*id, r.bounds?)))
            .collect()
    }

    /// The editor's positions of AccessKit's selection `sel`, in the runs
    /// sent last.
    pub(super) fn resolve(&self, sel: &ak::TextSelection) -> Option<(Pos, Pos)> {
        let sent = self.sent.as_ref()?;
        let at = |p: &ak::TextPosition| {
            let run = sent.ids.iter().position(|id| *id == p.node)?;
            sent.text.pos_at(run, p.character_index)
        };
        Some((at(&sel.anchor)?, at(&sel.focus)?))
    }
}

/// Text assistive technology types, as the editor takes it: lines as `\n`,
/// no control characters (or OBJECTs, which only pictures are), at most
/// `INPUT_MAX` bytes.
pub(super) fn input(text: &str) -> String {
    let text = &text[..floor_char(text, INPUT_MAX)];
    text.replace("\r\n", "\n")
        .chars()
        .map(|c| if c == '\r' { '\n' } else { c })
        .filter(|&c| c == '\n' || c == '\t' || (!c.is_control() && c != rt::OBJECT))
        .collect()
}

#[cfg(test)]
impl Run {
    /// Each character's place from the run's start edge (tests).
    pub(super) fn test_positions(&self) -> &[f32] {
        &self.positions
    }
}

#[cfg(test)]
impl Text {
    /// Each run's text (tests).
    pub(super) fn values(&self) -> Vec<&str> {
        self.runs.iter().map(|r| r.value.as_str()).collect()
    }
    /// Where `p` is, as a run and a character (tests).
    pub(super) fn test_position(&self, p: Pos) -> Option<(usize, usize)> {
        self.position(p)
    }
    /// The position at character `index` of run `run` (tests).
    pub(super) fn test_pos_at(&self, run: usize, index: usize) -> Option<Pos> {
        self.pos_at(run, index)
    }
    /// The nodes (tests), their ids the runs' indexes.
    pub(super) fn test_nodes(&self) -> Vec<ak::Node> {
        let ids: Vec<NodeId> = (0..self.runs.len() as u64).map(NodeId).collect();
        self.nodes(Point::default(), 2., &ids)
    }
    /// `sel` as AccessKit's, the runs' ids their indexes (tests).
    pub(super) fn test_selection(&self, sel: Selection) -> Option<ak::TextSelection> {
        let ids: Vec<NodeId> = (0..self.runs.len() as u64).map(NodeId).collect();
        self.selection(sel, &ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::richtext::html;

    fn text_of(source: &str) -> (Doc, Text) {
        let doc = html::parse(source, true);
        let text = Text::new(&doc, None, None);
        (doc, text)
    }

    #[::core::prelude::v1::test]
    fn blocks_read_as_paragraphs() {
        let mut doc = html::parse("<p>One two</p><p>Three</p>", true);
        let end = doc.end();
        doc.split(end);
        let text = Text::new(&doc, None, None);
        assert_eq!(text.values(), ["One two\n", "Three\n", ""]);
        let nodes = text.test_nodes();
        assert_eq!(nodes[0].character_lengths().len(), 8);
        assert_eq!(nodes[0].word_starts(), &[0, 4]);
        assert_eq!(nodes[2].character_lengths().len(), 0);
        // Without a layout, no places.
        assert!(nodes[0].bounds().is_none());
        assert!(nodes[0].character_positions().is_none());
    }

    #[::core::prelude::v1::test]
    fn carets_map_both_ways() {
        let (_, text) = text_of("<p>ab</p><p>c</p>");
        // At the end of a paragraph: on its line break.
        assert_eq!(text.test_position(Pos::new(0, 2)), Some((0, 2)));
        assert_eq!(text.test_position(Pos::new(1, 0)), Some((1, 0)));
        assert_eq!(text.test_position(Pos::new(1, 1)), Some((1, 1)));
        assert_eq!(text.test_pos_at(0, 2), Some(Pos::new(0, 2)));
        // After the line break: the next paragraph's start.
        assert_eq!(text.test_pos_at(0, 3), Some(Pos::new(1, 0)));
        assert_eq!(text.test_pos_at(1, 1), Some(Pos::new(1, 1)));
        assert_eq!(text.test_pos_at(9, 0), None);
        let sel = Selection {
            anchor: Pos::new(1, 1),
            head: Pos::new(0, 1),
        };
        let s = text.test_selection(sel).unwrap();
        assert_eq!((s.anchor.node, s.anchor.character_index), (NodeId(1), 1));
        assert_eq!((s.focus.node, s.focus.character_index), (NodeId(0), 1));
    }

    #[::core::prelude::v1::test]
    fn characters_are_clusters_and_pictures_their_descriptions() {
        let (doc, text) = text_of(
            "<div>e\u{301}h <img src=\"https://e.com/x.png\" alt=\" A  red\ncar \"> ok</div>",
        );
        let block = doc.block(0).text();
        assert_eq!(text.values(), ["e\u{301}h A red car ok"]);
        let nodes = text.test_nodes();
        let lengths = nodes[0].character_lengths();
        // é is one character of three bytes; the picture one of its words.
        assert_eq!(lengths[0], 3);
        assert_eq!(lengths[3], "A red car".len() as u8);
        assert_eq!(lengths.len(), 7);
        // The caret after the picture.
        let after = block.find(rt::OBJECT).unwrap() + rt::OBJECT.len_utf8();
        assert_eq!(text.test_position(Pos::new(0, after)), Some((0, 4)));
        assert_eq!(text.test_pos_at(0, 4), Some(Pos::new(0, after)));
    }

    #[::core::prelude::v1::test]
    fn long_rows_and_clusters_are_split() {
        let long = "a".repeat(600);
        let (_, text) = text_of(&format!("<p>{long}</p><p>b</p>"));
        let values = text.values();
        assert_eq!(values.len(), 4);
        assert_eq!(values[0].len(), RUN_CHARS_MAX);
        assert_eq!(
            values[2],
            format!("{}\n", "a".repeat(600 - 2 * RUN_CHARS_MAX))
        );
        let nodes = text.test_nodes();
        assert_eq!(nodes[0].next_on_line(), Some(NodeId(1)));
        assert_eq!(nodes[1].previous_on_line(), Some(NodeId(0)));
        assert_eq!(nodes[2].next_on_line(), None);
        assert_eq!(text.test_position(Pos::new(0, 300)), Some((1, 45)));
        assert_eq!(text.test_pos_at(1, 45), Some(Pos::new(0, 300)));
        // A row just as long as a run: its line break a run of its own.
        let full = "b".repeat(RUN_CHARS_MAX);
        let (_, text) = text_of(&format!("<p>{full}</p><p>c</p>"));
        assert_eq!(text.values(), [full.as_str(), "\n", "c"]);
        assert_eq!(text.test_position(Pos::new(0, RUN_CHARS_MAX)), Some((1, 0)));
        assert_eq!(text.test_pos_at(1, 1), Some(Pos::new(1, 0)));
        // A cluster longer than a character can be: in pieces.
        let zalgo = format!("x{}", "\u{301}".repeat(200));
        let (_, text) = text_of(&format!("<p>{zalgo}</p>"));
        let nodes = text.test_nodes();
        let lengths = nodes[0].character_lengths();
        assert!(lengths.iter().all(|&l| l as usize <= CHAR_BYTES_MAX));
        assert_eq!(
            lengths.iter().map(|&l| l as usize).sum::<usize>(),
            zalgo.len()
        );
    }

    #[::core::prelude::v1::test]
    fn line_breaks_in_a_block_end_runs() {
        let mut doc = html::parse("<p>one<br>two</p><p>x</p>", true);
        // A line break ending its block.
        doc.block_mut(0).runs.last_mut().unwrap().text.push('\n');
        let text = Text::new(&doc, None, None);
        assert_eq!(text.values(), ["one\n", "two\n", "\n", "x"]);
        assert_eq!(text.test_position(Pos::new(0, 4)), Some((1, 0)));
        assert_eq!(text.test_position(Pos::new(0, 8)), Some((2, 0)));
        assert_eq!(text.test_pos_at(2, 1), Some(Pos::new(1, 0)));
    }

    #[::core::prelude::v1::test]
    fn long_text_is_read_up_to_the_limit() {
        let para = "w ".repeat(1000);
        let source: String = (0..(TEXT_MAX / para.len() + 10))
            .map(|_| format!("<p>{para}</p>"))
            .collect();
        let (doc, text) = text_of(&source);
        let read: usize = text.runs.iter().map(|r| r.value.len()).sum();
        assert!(read <= TEXT_MAX + doc.blocks.len(), "{read}");
        assert!(text.first.len() < doc.blocks.len());
        // The caret past it reads at the end.
        let last = text.runs.len() - 1;
        let end = text.runs[last].lengths.len();
        assert_eq!(text.test_position(doc.end()), Some((last, end)));
    }

    #[::core::prelude::v1::test]
    fn unchanged_blocks_keep_their_characters() {
        let (mut doc, first) = text_of("<p>one</p><p>two</p>");
        doc.block_mut(1).runs[0].text.push('!');
        let second = Text::new(&doc, None, Some(&first));
        assert!(Rc::ptr_eq(&first.blocks[0].1, &second.blocks[0].1));
        assert!(!Rc::ptr_eq(&first.blocks[1].1, &second.blocks[1].1));
        assert_eq!(second.values(), ["one\n", "two!"]);
    }

    #[::core::prelude::v1::test]
    fn many_rows_are_read_up_to_the_limit() {
        let mut doc = html::parse("<p>x</p>", true);
        doc.block_mut(0).runs[0].text = "x\n".repeat(RUNS_MAX + 50);
        let text = Text::new(&doc, None, None);
        assert_eq!(text.runs.len(), RUNS_MAX);
        assert!(text.runs.iter().all(|r| !r.newline));
    }

    #[::core::prelude::v1::test]
    fn typed_text_is_cleaned() {
        assert_eq!(input("a\r\nb\rc\u{0}\u{FFFC}\td"), "a\nb\nc\td");
        let long = "é".repeat(INPUT_MAX);
        let cleaned = input(&long);
        assert!(cleaned.len() <= INPUT_MAX && cleaned.chars().all(|c| c == 'é'));
    }

    #[::core::prelude::v1::test]
    fn descriptions_fit_one_character() {
        assert_eq!(describe(""), "\u{FFFC}");
        assert_eq!(describe(" \n "), "\u{FFFC}");
        assert_eq!(describe("a\u{7}b  c"), "ab c");
        let long = describe(&"word ".repeat(200));
        assert!(long.len() <= CHAR_BYTES_MAX && long.starts_with("word word"));
        let one = describe(&"é".repeat(300));
        assert!(one.len() <= CHAR_BYTES_MAX && !one.is_empty());
    }
}
