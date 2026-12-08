//! Code and equations in formatted mail, as it is sent: code blocks
//! colored by language (`code`), and LaTeX math drawn as pictures sent
//! beside the HTML (`math`), each turned on in Settings → Composing.
//!
//! Both happen to a copy of the message as it goes out, in inline CSS (the
//! only styling every mail app keeps) and inline pictures: the draft, its
//! copy in Drafts and the plain-text version keep what was written, so a
//! draft opened again is edited as written, and a reader without HTML
//! reads the code and the LaTeX as typed.
//!
//! What's quoted (a reply's original, in a blockquote) is someone else's
//! message and goes as it came: neither colored nor drawn.
//!
//! Math is written as in LaTeX and Markdown's extensions: `$…$` and
//! `\(…\)` in the text, `$$…$$` and `\[…\]` set apart, and code blocks
//! named `math`. A `$` counts as Pandoc counts it (an opening one is
//! followed by something other than a space, a closing one follows
//! something other than a space and isn't followed by a digit), so prices
//! ("$5 or $10") stay text; `\$` is a dollar sign.

pub mod code;
pub mod math;
#[cfg(test)]
mod tests;

use crate::manage::richtext::{self as rt, Block, Doc, El, Element, Image, Run, Style, css};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::rc::Rc;

/// The colors code blocks are sent in: syntect's built-in themes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeTheme {
    #[default]
    Github,
    SolarizedLight,
    OceanLight,
    SolarizedDark,
    OceanDark,
    Eighties,
    Mocha,
}

impl CodeTheme {
    pub const ALL: [CodeTheme; 7] = [
        CodeTheme::Github,
        CodeTheme::SolarizedLight,
        CodeTheme::OceanLight,
        CodeTheme::SolarizedDark,
        CodeTheme::OceanDark,
        CodeTheme::Eighties,
        CodeTheme::Mocha,
    ];
    /// Its name, a proper name in every language.
    pub fn label(self) -> &'static str {
        match self {
            CodeTheme::Github => "GitHub",
            CodeTheme::SolarizedLight => "Solarized Light",
            CodeTheme::OceanLight => "Ocean Light",
            CodeTheme::SolarizedDark => "Solarized Dark",
            CodeTheme::OceanDark => "Ocean Dark",
            CodeTheme::Eighties => "Eighties",
            CodeTheme::Mocha => "Mocha",
        }
    }
    /// syntect's name for it.
    pub fn syntect_name(self) -> &'static str {
        match self {
            CodeTheme::Github => "InspiredGitHub",
            CodeTheme::SolarizedLight => "Solarized (light)",
            CodeTheme::OceanLight => "base16-ocean.light",
            CodeTheme::SolarizedDark => "Solarized (dark)",
            CodeTheme::OceanDark => "base16-ocean.dark",
            CodeTheme::Eighties => "base16-eighties.dark",
            CodeTheme::Mocha => "base16-mocha.dark",
        }
    }
}

/// What a message's HTML gets as it is sent. The default does nothing: a
/// draft is typeset only as it is sent (`outgoing::prepare` sets this
/// from Settings → Composing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Code blocks colored, in a box of `theme`'s colors.
    pub highlight: bool,
    pub theme: CodeTheme,
    /// LaTeX math drawn as pictures.
    pub math: bool,
}

impl Options {
    pub fn any(self) -> bool {
        self.highlight || self.math
    }
}

/// The most bytes of pictures one message's equations make; those after
/// stay as text.
pub const MAX_PICTURE_BYTES: usize = 8 * 1024 * 1024;

/// A picture made for the message (an equation), sent beside its HTML
/// as an inline part (RFC 2387) named by its Content-ID.
#[derive(Clone, Debug, PartialEq)]
pub struct Generated {
    /// Without its angle brackets.
    pub content_id: String,
    /// The part's file name.
    pub name: String,
    pub png: Vec<u8>,
}

/// One message's typesetting: its options, what's left of its budgets,
/// the equations it found and the pictures made of them.
pub struct Typesetter {
    pub options: Options,
    domain: String,
    budget: code::Budget,
    formulas: Vec<math::Formula>,
    drawn: Vec<Option<math::Drawn>>,
    /// The pictures sent, in the order first shown, and the formula each
    /// shows (the same equation twice is one picture).
    parts: Vec<(math::Formula, Generated)>,
    picture_bytes: usize,
    /// Random, in the tokens marking equations' places in Markdown
    /// (`token`), so text that looks like one (quoted from another
    /// message) isn't taken for one.
    nonce: String,
}

impl Typesetter {
    /// For a message from an address at `domain`, where its pictures'
    /// Content-IDs are made (RFC 2392).
    pub fn new(options: Options, domain: &str) -> Self {
        Typesetter {
            options,
            domain: domain.to_owned(),
            budget: code::Budget::default(),
            formulas: Vec::new(),
            drawn: Vec::new(),
            parts: Vec::new(),
            picture_bytes: 0,
            nonce: uuid::Uuid::new_v4().simple().to_string()[..12].to_owned(),
        }
    }
    /// One that changes nothing.
    #[cfg(test)]
    pub fn off() -> Self {
        Typesetter::new(Options::default(), "localhost")
    }
    /// The pictures to send with the HTML.
    pub fn into_parts(self) -> Vec<Generated> {
        self.parts.into_iter().map(|(_, g)| g).collect()
    }
    /// Asks for an equation to be drawn: its number, or `None` past
    /// `math::MAX_FORMULAS` (it stays as written).
    fn request(&mut self, tex: &str, display: bool) -> Option<usize> {
        if self.formulas.len() >= math::MAX_FORMULAS {
            return None;
        }
        self.formulas.push(math::Formula {
            tex: tex.to_owned(),
            display,
        });
        Some(self.formulas.len() - 1)
    }
    /// Draws the equations asked for since last time.
    fn draw_pending(&mut self) {
        let from = self.drawn.len();
        if from < self.formulas.len() {
            let drawn = math::draw_all(&self.formulas[from..]);
            self.drawn.extend(drawn);
        }
    }
    /// Formula `i`'s picture, as sent: its Content-ID and size; `None`
    /// when it couldn't be drawn or would make the message too large.
    fn picture(&mut self, i: usize) -> Option<(String, math::Drawn)> {
        let drawn = self.drawn.get(i)?.clone()?;
        let formula = &self.formulas[i];
        if let Some((_, g)) = self.parts.iter().find(|(f, _)| f == formula) {
            return Some((g.content_id.clone(), drawn));
        }
        if self.picture_bytes + drawn.png.len() > MAX_PICTURE_BYTES {
            return None;
        }
        self.picture_bytes += drawn.png.len();
        let content_id = format!("math-{}@{}", uuid::Uuid::new_v4().simple(), self.domain);
        let name = format!("equation-{}.png", self.parts.len() + 1);
        self.parts.push((
            formula.clone(),
            Generated {
                content_id: content_id.clone(),
                name,
                png: drawn.png.clone(),
            },
        ));
        Some((content_id, drawn))
    }
}

// Finding math in text.

/// An equation in text: where it is (with its delimiters), its LaTeX
/// (without them), and whether it's set apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MathSpan {
    pub range: Range<usize>,
    pub tex: Range<usize>,
    pub display: bool,
}

/// Whether a blank line (paragraph break) is in `text`.
fn has_blank_line(text: &str) -> bool {
    let mut lines = text.split('\n');
    lines.next();
    // A line other than the first and last that's all white space.
    let inner: Vec<&str> = lines.collect();
    inner.len() > 1 && inner[..inner.len() - 1].iter().any(|l| l.trim().is_empty())
}

/// Whether what's between `\(` and `\)` (or `\[` and `\]`) is math rather
/// than escaped brackets in prose ("\[sic\]"): a single letter, or
/// something only math has.
fn looks_like_math(tex: &str) -> bool {
    let t = tex.trim();
    if t.is_empty() {
        return false;
    }
    let mut chars = t.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return c.is_alphanumeric();
    }
    t.chars()
        .any(|c| c.is_ascii_digit() || "\\^_=+-*/<>{}|".contains(c))
}

/// The equations in `text`, in order, none overlapping `skip` (code,
/// links, pictures).
pub fn find_math(text: &str, skip: &[Range<usize>]) -> Vec<MathSpan> {
    // So many dollar signs aren't prose with math (a table of prices, a
    // dump): left alone, rather than searched from each.
    if memchr::memchr_iter(b'$', text.as_bytes()).count() > MAX_DOLLARS {
        return Vec::new();
    }
    // The ranges to skip, in order and joined where they overlap.
    let mut sorted: Vec<Range<usize>> = skip.iter().filter(|r| r.start < r.end).cloned().collect();
    sorted.sort_by_key(|r| r.start);
    let mut skip: Vec<Range<usize>> = Vec::with_capacity(sorted.len());
    for r in sorted {
        match skip.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => skip.push(r),
        }
    }
    let overlaps = |r: &Range<usize>| {
        let k = skip.partition_point(|s| s.end <= r.start);
        k < skip.len() && skip[k].start < r.end
    };
    let bytes = text.as_bytes();
    let mut next_skip = 0;
    let mut found = Vec::new();
    let mut i = 0;
    // Each opening is tried once, within a window (`INLINE_MAX`,
    // `math::MAX_TEX`), and the search goes on after it.
    while i < bytes.len() {
        while next_skip < skip.len() && skip[next_skip].end <= i {
            next_skip += 1;
        }
        if next_skip < skip.len() && skip[next_skip].start <= i {
            i = skip[next_skip].end;
            continue;
        }
        let rest = &text[i..];
        let span = if rest.starts_with("\\(") || rest.starts_with("\\[") {
            let display = rest.starts_with("\\[");
            let close = if display { "\\]" } else { "\\)" };
            let limit = if display { math::MAX_TEX } else { INLINE_MAX };
            let window = &rest[2..floor_char(rest, 2 + limit)];
            window.find(close).and_then(|end| {
                let tex = &window[..end];
                (looks_like_math(tex) && !has_blank_line(tex)).then(|| MathSpan {
                    range: i..i + 2 + end + 2,
                    tex: i + 2..i + 2 + end,
                    display,
                })
            })
        } else if let Some(escaped) = rest.strip_prefix('\\') {
            // An escaped character (`\$`), not an opening.
            i += 1 + escaped.chars().next().map_or(0, char::len_utf8);
            continue;
        } else if rest.starts_with("$$") {
            let window = &rest[2..floor_char(rest, 2 + math::MAX_TEX)];
            closing_double(window).and_then(|end| {
                let tex = &window[..end];
                (!tex.trim().is_empty() && !has_blank_line(tex)).then(|| MathSpan {
                    range: i..i + 2 + end + 2,
                    tex: i + 2..i + 2 + end,
                    display: true,
                })
            })
        } else if rest.starts_with('$') {
            let window = &rest[1..floor_char(rest, 1 + INLINE_MAX)];
            closing_single(window).map(|end| MathSpan {
                range: i..i + 1 + end + 1,
                tex: i + 1..i + 1 + end,
                display: false,
            })
        } else {
            i += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        match span {
            Some(s) if !overlaps(&s.range) => {
                i = s.range.end;
                found.push(s);
            }
            // `$$` that doesn't open steps past both.
            _ if rest.starts_with("$$") => i += 2,
            _ => i += if rest.starts_with('$') { 1 } else { 2 },
        }
    }
    found
}

/// The longest equation in the text (`$…$`, `\(…\)`), in bytes.
const INLINE_MAX: usize = 1024;
/// The most dollar signs a text is searched for math with.
const MAX_DOLLARS: usize = 4096;

/// The largest char boundary of `s` at most `at`.
fn floor_char(s: &str, at: usize) -> usize {
    let mut at = at.min(s.len());
    while !s.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// Where the `$$` closing a display equation starts in `window` (what
/// follows the opening `$$`), unescaped.
fn closing_double(window: &str) -> Option<usize> {
    let b = window.as_bytes();
    let mut k = 0;
    while k + 1 < b.len() {
        match b[k] {
            b'\\' => k += 2,
            b'$' if b[k + 1] == b'$' => return Some(k),
            _ => k += 1,
        }
    }
    None
}

/// Where the `$` closing an inline equation is in `window` (what follows
/// the opening `$`), by Pandoc's rules; `None` where the opening doesn't
/// open (a space after it) or nothing closes it before a blank line.
fn closing_single(window: &str) -> Option<usize> {
    let first = window.chars().next()?;
    if first.is_whitespace() || first == '$' {
        return None;
    }
    let b = window.as_bytes();
    let mut k = 0;
    let mut newline_at: Option<usize> = None;
    while k < b.len() {
        match b[k] {
            b'\\' => {
                k += 2;
                continue;
            }
            b'\n' => {
                // A blank line ends the paragraph, and the search.
                if let Some(n) = newline_at
                    && window[n + 1..k].trim().is_empty()
                {
                    return None;
                }
                newline_at = Some(k);
            }
            b'$' if k > 0 => {
                let before = window[..k].chars().next_back()?;
                let after = window[k + 1..].chars().next();
                if !before.is_whitespace() && !after.is_some_and(|c| c.is_ascii_digit()) {
                    return Some(k);
                }
                // `$x $` or `$5 … $10`: not closing; nor can it open
                // inside this one, so the search goes on.
            }
            _ => {}
        }
        k += 1;
    }
    None
}

// The formatted composer's document.

/// The language a code block's HTML names: a `language-…` or `lang-…`
/// class, or a `data-lang`/`lang` attribute (GitHub's), on its `<pre>`
/// or the `<code>` inside it.
fn element_language(attrs: &[(String, String)]) -> Option<String> {
    for (name, value) in attrs {
        match name.as_str() {
            "class" => {
                if let Some(word) = value.split_whitespace().find_map(|c| {
                    c.strip_prefix("language-")
                        .or_else(|| c.strip_prefix("lang-"))
                }) {
                    return code::info_word(word);
                }
            }
            "data-lang" | "data-language" => return code::info_word(value),
            _ => {}
        }
    }
    attrs
        .iter()
        .find(|(n, _)| n == "lang")
        .and_then(|(_, v)| code::info_word(v))
        // `lang` is also a human language ("en"): only one the grammars know.
        .filter(|w| code::language(Some(w), "").is_some())
}

/// The `pre` element block `b` is in.
fn pre_of(b: &Block) -> Option<&El> {
    b.path.iter().rev().find(|e| e.is("pre"))
}

/// Joins each run of neighbouring `<pre>`s into one (each line of a code
/// block made separately, Code chosen over several lines), and the lines
/// of one `<pre>` written as blocks of their own into one block: one box,
/// colored as one text.
fn merge_code_blocks(doc: &mut Doc) {
    let joinable = |a: &Block, b: &Block| {
        a.element().is("pre")
            && b.element().is("pre")
            && !a.quoted()
            && same_container(a, b)
            && (Rc::ptr_eq(a.element(), b.element()) || a.element().attrs == b.element().attrs)
    };
    let mut out: Vec<Rc<Block>> = Vec::with_capacity(doc.blocks.len());
    for b in doc.blocks.drain(..) {
        match out.last_mut() {
            Some(last) if joinable(last, &b) => {
                let first = Rc::make_mut(last);
                let style = first
                    .runs
                    .last()
                    .map(|r| r.style.clone())
                    .unwrap_or_else(Style::plain);
                first.runs.push(Run::text("\n", style));
                first.runs.extend(b.runs.iter().cloned());
                first.normalize();
            }
            _ => out.push(b),
        }
    }
    doc.blocks = out;
}

/// `el` with the declarations of `style` it doesn't set itself.
fn with_styles(el: &Element, style: &[(String, String)]) -> El {
    let mut own = el.style();
    for (n, v) in style {
        if !own.iter().any(|(o, _)| o == n) {
            own.push((n.clone(), v.clone()));
        }
    }
    let mut e = el.clone();
    e.attrs.retain(|(n, _)| n != "style");
    e.attrs.push(("style".into(), css::style_attr(&own)));
    Rc::new(e)
}

/// The `old` element of blocks `range` (all that hold it: blocks sharing
/// an element are neighbours) made `new`.
fn replace_element(doc: &mut Doc, range: std::ops::RangeInclusive<usize>, old: &El, new: &El) {
    for i in range {
        if doc.blocks[i].path.iter().any(|e| Rc::ptr_eq(e, old)) {
            for e in doc.block_mut(i).path.iter_mut() {
                if Rc::ptr_eq(e, old) {
                    *e = new.clone();
                }
            }
        }
    }
}

/// Block `b`'s runs restyled by `spans` (byte ranges of a text in which
/// the block starts at `base`): split where a span starts or ends, each
/// part inside one taking its look.
fn restyle(b: &mut Block, base: usize, spans: &[(Range<usize>, code::TokenStyle)]) {
    let end = base + b.len();
    // The spans are in order and apart: those over this block.
    let from = spans.partition_point(|(r, _)| r.end <= base);
    let to = from + spans[from..].partition_point(|(r, _)| r.start < end);
    let spans = &spans[from..to];
    if spans.is_empty() {
        return;
    }
    let mut out: Vec<Run> = Vec::with_capacity(b.runs.len() + spans.len() * 2);
    let mut at = base;
    // The first span not ended before the run being cut.
    let mut k = 0;
    for run in b.runs.drain(..) {
        let (start, stop) = (at, at + run.text.len());
        at = stop;
        if run.image.is_some() {
            out.push(run);
            continue;
        }
        while k < spans.len() && spans[k].0.end <= start {
            k += 1;
        }
        let here: &[(Range<usize>, code::TokenStyle)] = {
            let n = spans[k..].partition_point(|(r, _)| r.start < stop);
            &spans[k..k + n]
        };
        // Cut points inside this run.
        let mut cuts: Vec<usize> = vec![start, stop];
        for (r, _) in here {
            for p in [r.start, r.end] {
                if p > start && p < stop && run.text.is_char_boundary(p - start) {
                    cuts.push(p);
                }
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        let mut j = 0;
        for w in cuts.windows(2) {
            let (s, e) = (w[0], w[1]);
            let piece = &run.text[s - start..e - start];
            while j < here.len() && here[j].0.end <= s {
                j += 1;
            }
            let token = here
                .get(j)
                .filter(|(r, _)| r.start <= s && e <= r.end)
                .map(|(_, t)| *t);
            let style = match token {
                Some(t) => {
                    let mut st = (*run.style).clone();
                    if t.color.is_some() {
                        st.color = t.color;
                    }
                    if t.bold {
                        st.bold = Some(true);
                    }
                    if t.italic {
                        st.italic = Some(true);
                    }
                    st.underline |= t.underline;
                    Rc::new(st)
                }
                None => run.style.clone(),
            };
            out.push(Run::text(piece, style));
        }
    }
    b.runs = out;
    b.normalize();
}

/// The language a code block in `doc` names: on its `<pre>`, or on the
/// `<code>` its text came in (kept as a wrapper of its first run).
fn doc_block_language(pre: &El, first: Option<&Run>) -> Option<String> {
    element_language(&pre.attrs).or_else(|| {
        first?
            .style
            .wrappers
            .iter()
            .find_map(|w| element_language(&w.attrs))
    })
}

/// A picture's run for an equation.
fn math_image(
    cid: &str,
    drawn: &math::Drawn,
    source: &str,
    display: bool,
    style: Rc<Style>,
) -> Run {
    let align = if display {
        "vertical-align:middle".to_owned()
    } else {
        format!("vertical-align:{}px", fmt_px(-drawn.depth))
    };
    Run::image(
        Image {
            src: format!("cid:{cid}"),
            alt: alt_text(source),
            width: Some(drawn.width as f32),
            height: Some(drawn.height as f32),
            attrs: vec![
                ("class".into(), "picacho-math".into()),
                ("style".into(), format!("{align};border:0")),
            ],
        },
        style,
    )
}

fn fmt_px(v: f32) -> String {
    let v = (v * 10.).round() / 10.;
    if v == 0. { "0".into() } else { format!("{v}") }
}

/// An equation's description: its LaTeX as written, on one line, with
/// its delimiters, so a reader whose app hides pictures reads it as math.
fn alt_text(source: &str) -> String {
    let one_line: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = one_line.chars().take(1000).collect();
    if out.len() < one_line.len() {
        out.push('…');
    }
    out
}

/// What the text of runs `runs` keeps out of math: code, links and
/// pictures, as byte ranges.
fn untouchable(runs: &[Run]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    for r in runs {
        let end = at + r.text.len();
        if r.image.is_some() || r.style.code || r.style.link.is_some() {
            out.push(at..end);
        }
        at = end;
    }
    out
}

/// The container of block `b`: its path without its own element.
fn container(b: &Block) -> &[El] {
    &b.path[..b.path.len() - 1]
}

fn same_container(a: &Block, b: &Block) -> bool {
    container(a).len() == container(b).len()
        && container(a)
            .iter()
            .zip(container(b))
            .all(|(x, y)| Rc::ptr_eq(x, y))
}

/// Block `b`'s own element centered: a display equation alone on it.
fn centered(b: &mut Block) {
    let last = b.path.len() - 1;
    b.path[last] = b.path[last].with_style("text-align", Some("center"));
}

/// What to do to the document once its equations are drawn.
enum MathEdit {
    /// Blocks `start..=end` (a `$$` line, the equation's lines, a `$$`
    /// line; or a code block named `math`) become the equation, centered.
    Blocks {
        start: usize,
        end: usize,
        formula: usize,
        source: String,
    },
    /// Spans of block `block`'s text become equations.
    Spans {
        block: usize,
        spans: Vec<(MathSpan, usize)>,
    },
}

/// The formatted composer's document as sent: its code blocks colored,
/// its math drawn (as `ts` says).
pub fn typeset_doc(doc: &mut Doc, ts: &mut Typesetter) {
    if !ts.options.any() {
        return;
    }
    merge_code_blocks(doc);
    let mut edits: Vec<MathEdit> = Vec::new();
    // Code blocks: each run of blocks in one `<pre>`.
    let mut i = 0;
    while i < doc.blocks.len() {
        let Some(pre) = pre_of(&doc.blocks[i])
            .filter(|_| !doc.blocks[i].quoted())
            .cloned()
        else {
            i += 1;
            continue;
        };
        let mut end = i;
        while end + 1 < doc.blocks.len()
            && pre_of(&doc.blocks[end + 1]).is_some_and(|p| Rc::ptr_eq(p, &pre))
        {
            end += 1;
        }
        let text: String = (i..=end)
            .map(|k| doc.blocks[k].text())
            .collect::<Vec<_>>()
            .join("\n");
        let language = doc_block_language(&pre, doc.blocks[i].runs.first());
        let has_images = (i..=end).any(|k| doc.blocks[k].runs.iter().any(|r| r.image.is_some()));
        let math_block = ts.options.math && language.as_deref() == Some("math") && !has_images;
        if math_block && let Some(formula) = ts.request(text.trim(), true) {
            edits.push(MathEdit::Blocks {
                start: i,
                end,
                formula,
                source: format!("$${}$$", text.trim()),
            });
        } else if ts.options.highlight && !math_block {
            // Code colored by hand keeps its colors (and its look).
            let colored_by_hand = (i..=end).any(|k| {
                doc.blocks[k]
                    .runs
                    .iter()
                    .any(|r| r.style.color.is_some() || r.style.background.is_some())
            });
            if !colored_by_hand {
                let colored = code::language(language.as_deref(), &text)
                    .and_then(|s| code::color(&text, &s, ts.options.theme, &mut ts.budget));
                let mut base = 0;
                for k in i..=end {
                    let len = doc.blocks[k].len();
                    if let Some(c) = &colored {
                        restyle(doc.block_mut(k), base, &c.spans);
                    }
                    base += len + 1;
                }
                let boxed = with_styles(&pre, &code::box_style(ts.options.theme));
                replace_element(doc, i..=end, &pre, &boxed);
            }
        }
        i = end + 1;
    }
    if ts.options.math {
        find_doc_math(doc, ts, &mut edits);
    }
    if edits.is_empty() {
        return;
    }
    ts.draw_pending();
    apply_math(doc, ts, edits);
}

/// The equations in `doc`'s text, as edits to make once they're drawn.
fn find_doc_math(doc: &Doc, ts: &mut Typesetter, edits: &mut Vec<MathEdit>) {
    let mut taken = vec![false; doc.blocks.len()];
    for e in edits.iter() {
        if let MathEdit::Blocks { start, end, .. } = e {
            taken[*start..=*end].fill(true);
        }
    }
    let mut i = 0;
    while i < doc.blocks.len() {
        let b = &doc.blocks[i];
        if taken[i] || b.is_pre() || b.is_rule() || b.quoted() {
            i += 1;
            continue;
        }
        let text = b.text();
        let opener = text.trim();
        // `$$` (or `\[`) on a line of its own, the equation on the lines
        // after, and `$$` (or `\]`) on a line of its own.
        let closer = match opener {
            "$$" => Some("$$"),
            "\\[" => Some("\\]"),
            _ => None,
        };
        if let Some(closer) = closer {
            let last = (i + 1..doc.blocks.len().min(i + 64)).find(|&k| {
                let c = &doc.blocks[k];
                c.text().trim() == closer
                    || c.is_pre()
                    || c.quoted()
                    || !same_container(c, b)
                    || c.runs.iter().any(|r| r.image.is_some() || r.style.code)
            });
            if let Some(k) = last.filter(|&k| doc.blocks[k].text().trim() == closer && k > i + 1) {
                let tex = (i + 1..k)
                    .map(|j| doc.blocks[j].text())
                    .collect::<Vec<_>>()
                    .join("\n");
                if !tex.trim().is_empty()
                    && tex.len() <= math::MAX_TEX
                    && let Some(formula) = ts.request(tex.trim(), true)
                {
                    edits.push(MathEdit::Blocks {
                        start: i,
                        end: k,
                        formula,
                        source: format!("{opener}{}{closer}", tex.trim()),
                    });
                    i = k + 1;
                    continue;
                }
            }
        }
        let spans: Vec<(MathSpan, usize)> = find_math(&text, &untouchable(&b.runs))
            .into_iter()
            .map_while(|s| {
                let f = ts.request(text[s.tex.clone()].trim(), s.display)?;
                Some((s, f))
            })
            .collect();
        if !spans.is_empty() {
            edits.push(MathEdit::Spans { block: i, spans });
        }
        i += 1;
    }
}

/// `edits` made, each equation drawn shown by its picture; one that
/// couldn't be drawn stays as written.
fn apply_math(doc: &mut Doc, ts: &mut Typesetter, mut edits: Vec<MathEdit>) {
    // From the end, so the blocks before keep their places.
    edits.sort_by_key(|e| {
        std::cmp::Reverse(match e {
            MathEdit::Blocks { start, .. } => *start,
            MathEdit::Spans { block, .. } => *block,
        })
    });
    // Pictures numbered in the order their equations were found.
    let mut order: Vec<usize> = edits
        .iter()
        .flat_map(|e| match e {
            MathEdit::Blocks { formula, .. } => vec![*formula],
            MathEdit::Spans { spans, .. } => spans.iter().map(|(_, f)| *f).collect(),
        })
        .collect();
    order.sort_unstable();
    let pictures: std::collections::HashMap<usize, Option<(String, math::Drawn)>> =
        order.into_iter().map(|f| (f, ts.picture(f))).collect();
    let picture = |f: usize| pictures.get(&f).cloned().flatten();
    for edit in edits {
        match edit {
            MathEdit::Blocks {
                start,
                end,
                formula,
                source,
            } => {
                let Some((cid, drawn)) = picture(formula) else {
                    continue;
                };
                let first = &doc.blocks[start];
                let mut path: Vec<El> = first.path.clone();
                // A code block named `math` becomes an ordinary line.
                if let Some(k) = path.iter().rposition(|e| e.is("pre")) {
                    path.truncate(k);
                    path.push(Element::new("div"));
                }
                let style = first
                    .runs
                    .first()
                    .map(|r| r.style.clone())
                    .unwrap_or_else(Style::plain);
                let style = Rc::new(Style {
                    code: false,
                    link: None,
                    ..(*style).clone()
                });
                let mut block = Block {
                    path,
                    runs: vec![math_image(&cid, &drawn, &source, true, style)],
                };
                // A block of its own, centered (`with_style` makes a new
                // element, so the lines around keep theirs).
                centered(&mut block);
                doc.blocks.splice(start..=end, [Rc::new(block)]);
            }
            MathEdit::Spans { block, spans } => {
                let text = doc.blocks[block].text();
                let mut replaced: Vec<(Range<usize>, Run)> = Vec::new();
                for (span, formula) in spans {
                    let Some((cid, drawn)) = picture(formula) else {
                        continue;
                    };
                    let style = doc.blocks[block].style_at(span.range.start + 1);
                    let style = Rc::new(Style {
                        code: false,
                        link: None,
                        ..(*style).clone()
                    });
                    replaced.push((
                        span.range.clone(),
                        math_image(&cid, &drawn, &text[span.range.clone()], span.display, style),
                    ));
                }
                if replaced.is_empty() {
                    continue;
                }
                // A display equation alone on its line is centered.
                let alone = match &replaced[..] {
                    [(r, _)] => {
                        let source = &text[r.clone()];
                        text[..r.start].trim().is_empty()
                            && text[r.end..].trim().is_empty()
                            && (source.starts_with("$$") || source.starts_with("\\["))
                    }
                    _ => false,
                };
                let b = doc.block_mut(block);
                replace_ranges(b, replaced);
                if alone {
                    // Its own element, so the lines it shared one with
                    // keep their alignment.
                    centered(b);
                    // Only the picture: no space around it.
                    b.runs
                        .retain(|r| r.image.is_some() || !r.text.trim().is_empty());
                }
            }
        }
    }
}

/// Block `b` with each of `replaced`'s byte ranges (in order, apart) put
/// in place by its run.
fn replace_ranges(b: &mut Block, replaced: Vec<(Range<usize>, Run)>) {
    let (ranges, mut images): (Vec<Range<usize>>, Vec<Option<Run>>) =
        replaced.into_iter().map(|(r, run)| (r, Some(run))).unzip();
    let mut out: Vec<Run> = Vec::with_capacity(b.runs.len() + ranges.len() * 2);
    let mut k = 0;
    let mut at = 0;
    for run in b.runs.drain(..) {
        let (start, stop) = (at, at + run.text.len());
        at = stop;
        // Ranges hold text only (`untouchable`): a picture is never inside.
        if run.image.is_some() {
            out.push(run);
            continue;
        }
        let mut cursor = start;
        while k < ranges.len() && ranges[k].start < stop {
            let r = &ranges[k];
            if r.start > cursor {
                out.push(Run::text(
                    &run.text[cursor - start..r.start - start],
                    run.style.clone(),
                ));
            }
            // The picture goes where its range starts.
            if r.start >= start
                && let Some(image) = images[k].take()
            {
                out.push(image);
            }
            if r.end <= stop {
                cursor = cursor.max(r.end);
                k += 1;
            } else {
                // It goes on into the next run.
                cursor = stop;
                break;
            }
        }
        if cursor < stop {
            out.push(Run::text(&run.text[cursor - start..], run.style.clone()));
        }
    }
    b.runs = out;
    b.normalize();
}

// Markdown (formatted mail Picacho wrote before its formatted composer,
// templates and signatures).

/// Marks an equation's place in Markdown until its HTML is written: text
/// the compiler leaves as it is (private-use characters around a name,
/// the message's nonce and the equation's number).
const TOKEN_OPEN: char = '\u{E000}';
const TOKEN_CLOSE: char = '\u{E001}';
fn token(nonce: &str, i: usize) -> String {
    format!("{TOKEN_OPEN}picacho-math-{nonce}-{i}{TOKEN_CLOSE}")
}

/// The source ranges of Markdown math mustn't be found in: code, links,
/// pictures, raw HTML, link definitions and quotes.
fn markdown_skips(markdown: &str) -> Vec<Range<usize>> {
    use markdown::mdast::Node;
    let mut out = Vec::new();
    let Ok(tree) = markdown::to_mdast(markdown, &markdown::ParseOptions::gfm()) else {
        // Unreadable: all of it skipped.
        out.push(0..markdown.len());
        return out;
    };
    let mut stack = vec![&tree];
    while let Some(node) = stack.pop() {
        let skip = matches!(
            node,
            Node::Code(_)
                | Node::InlineCode(_)
                | Node::Link(_)
                | Node::LinkReference(_)
                | Node::Image(_)
                | Node::ImageReference(_)
                | Node::Html(_)
                | Node::Definition(_)
                | Node::Blockquote(_)
        );
        if skip {
            if let Some(p) = node.position() {
                out.push(p.start.offset..p.end.offset);
            }
            continue;
        }
        if let Some(children) = node.children() {
            stack.extend(children.iter());
        }
    }
    out.sort_by_key(|r| r.start);
    out
}

/// `markdown` with each equation in its text replaced by a token, to be
/// drawn once the HTML is written (`finish_markdown_html`).
pub fn mark_markdown_math(markdown: &str, ts: &mut Typesetter) -> String {
    if !ts.options.math || !markdown.contains(['$', '\\']) {
        return markdown.to_owned();
    }
    let spans = find_math(markdown, &markdown_skips(markdown));
    if spans.is_empty() {
        return markdown.to_owned();
    }
    let mut out = String::with_capacity(markdown.len());
    let mut at = 0;
    for s in spans {
        let Some(f) = ts.request(markdown[s.tex.clone()].trim(), s.display) else {
            break;
        };
        out.push_str(&markdown[at..s.range.start]);
        out.push_str(&token(&ts.nonce, f));
        at = s.range.end;
    }
    out.push_str(&markdown[at..]);
    out
}

/// Decodes the entities markdown-rs writes in code (`&amp;`, `&lt;`,
/// `&gt;`, `&quot;`); others are left as they are.
fn unescape(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (entity, ch) = [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
        ]
        .into_iter()
        .find(|(e, _)| rest.starts_with(e))
        .map_or(("&", '&'), |(e, c)| (e, c));
        out.push(ch);
        rest = &rest[entity.len()..];
    }
    out.push_str(rest);
    out
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// An equation's `<img>`.
fn img_html(cid: &str, drawn: &math::Drawn, source: &str, display: bool) -> String {
    let align = if display {
        "vertical-align:middle".to_owned()
    } else {
        format!("vertical-align:{}px", fmt_px(-drawn.depth))
    };
    format!(
        "<img class=\"picacho-math\" src=\"cid:{}\" alt=\"{}\" width=\"{}\" height=\"{}\" style=\"{align};border:0\">",
        escape(cid),
        escape(&alt_text(source)),
        drawn.width,
        drawn.height,
    )
}

const CENTERED: &str = "<div style=\"text-align:center;margin:12px 0\">";

/// A code block markdown-rs wrote: where it is in the HTML, the language
/// its fence named, and its text.
struct CompiledCode {
    range: Range<usize>,
    info: Option<String>,
    code: String,
    /// Inside a `<blockquote>`.
    quoted: bool,
}

/// The code blocks in HTML markdown-rs wrote: `<pre><code>` or
/// `<pre><code class="language-…">`, to `</code></pre>` (which can't be
/// inside: the code's `<` is written `&lt;`).
fn compiled_code(html: &str) -> Vec<CompiledCode> {
    const OPEN: &str = "<pre><code";
    const CLOSE: &str = "</code></pre>";
    let mut out = Vec::new();
    let mut from = 0;
    // How many `<blockquote>`s are open at `from`.
    let mut depth: usize = 0;
    let quotes = |s: &str| {
        (
            s.matches("<blockquote>").count(),
            s.matches("</blockquote>").count(),
        )
    };
    while let Some(rel) = html[from..].find(OPEN) {
        let start = from + rel;
        let (opened, closed) = quotes(&html[from..start]);
        depth = (depth + opened).saturating_sub(closed);
        let attrs_at = start + OPEN.len();
        let Some(gt) = html[attrs_at..].find('>') else {
            break;
        };
        let tag = &html[attrs_at..attrs_at + gt];
        let info = tag
            .trim()
            .strip_prefix("class=\"language-")
            .and_then(|v| v.split_once('"'))
            .map(|(v, _)| unescape(v));
        let body = attrs_at + gt + 1;
        let Some(len) = html[body..].find(CLOSE) else {
            break;
        };
        out.push(CompiledCode {
            range: start..body + len + CLOSE.len(),
            info,
            code: unescape(&html[body..body + len]),
            quoted: depth > 0,
        });
        from = body + len + CLOSE.len();
    }
    out
}

/// HTML markdown-rs wrote from Markdown that `mark_markdown_math` marked,
/// as sent: its code blocks colored and boxed, those named `math` and the
/// marked equations drawn, as `ts` says. An equation that can't be drawn
/// is its LaTeX as written.
pub fn finish_markdown_html(html: &str, ts: &mut Typesetter) -> String {
    if !ts.options.any() {
        return html.to_owned();
    }
    let blocks = compiled_code(html);
    // Code blocks named `math`, drawn with the rest.
    let fences: Vec<Option<usize>> = blocks
        .iter()
        .map(|b| {
            let is_math = b.info.as_deref().and_then(code::info_word).as_deref() == Some("math");
            (ts.options.math && is_math && !b.quoted && !b.code.trim().is_empty())
                .then(|| ts.request(b.code.trim(), true))
                .flatten()
        })
        .collect();
    ts.draw_pending();
    let mut out = String::with_capacity(html.len() * 2);
    let mut at = 0;
    for (b, fence) in blocks.iter().zip(fences) {
        out.push_str(&html[at..b.range.start]);
        at = b.range.end;
        if b.quoted {
            out.push_str(&html[b.range.clone()]);
        } else if let Some(f) = fence
            && let Some((cid, drawn)) = ts.picture(f)
        {
            out.push_str(CENTERED);
            out.push_str(&img_html(
                &cid,
                &drawn,
                &format!("$${}$$", b.code.trim()),
                true,
            ));
            out.push_str("</div>");
        } else if ts.options.highlight {
            out.push_str(&code::block_html(
                &b.code,
                b.info.as_deref(),
                ts.options.theme,
                &mut ts.budget,
            ));
        } else {
            out.push_str(&html[b.range.clone()]);
        }
    }
    out.push_str(&html[at..]);
    if !out.contains(TOKEN_OPEN) {
        return out;
    }
    replace_tokens(&out, ts)
}

/// Each equation's token in `html` replaced by its picture (centered, in
/// a paragraph of its own where it's alone in one and set apart) or its
/// LaTeX as written.
fn replace_tokens(html: &str, ts: &mut Typesetter) -> String {
    let mut out = String::with_capacity(html.len());
    let prefix = format!("picacho-math-{}-", ts.nonce);
    let mut rest = html;
    while let Some(open) = rest.find(TOKEN_OPEN) {
        let after = &rest[open + TOKEN_OPEN.len_utf8()..];
        let parsed = after
            .strip_prefix(prefix.as_str())
            .and_then(|s| s.split_once(TOKEN_CLOSE))
            .and_then(|(n, tail)| Some((n.parse::<usize>().ok()?, tail)));
        let Some((i, tail)) = parsed.filter(|(i, _)| *i < ts.formulas.len()) else {
            out.push_str(&rest[..open + TOKEN_OPEN.len_utf8()]);
            rest = after;
            continue;
        };
        let formula = ts.formulas[i].clone();
        let source = if formula.display {
            format!("$${}$$", formula.tex)
        } else {
            format!("${}$", formula.tex)
        };
        let before = &rest[..open];
        let alone = formula.display && before.ends_with("<p>") && tail.starts_with("</p>");
        match ts.picture(i) {
            Some((cid, drawn)) if alone => {
                out.push_str(&before[..before.len() - 3]);
                out.push_str(CENTERED);
                out.push_str(&img_html(&cid, &drawn, &source, true));
                out.push_str("</div>");
                rest = &tail[4..];
                continue;
            }
            Some((cid, drawn)) => {
                out.push_str(before);
                out.push_str(&img_html(&cid, &drawn, &source, formula.display));
            }
            None => {
                out.push_str(before);
                out.push_str(&escape(&source));
            }
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// HTML of the formatted composer, as sent: parsed, typeset, written.
/// `change` rewrites its pictures' addresses first
/// (`rt::html::rewrite_doc_images`).
pub fn typeset_html(
    html: &str,
    ts: &mut Typesetter,
    change: &dyn Fn(&Image) -> Option<Image>,
) -> String {
    let mut doc = rt::html::parse(html, true);
    rt::html::rewrite_doc_images(&mut doc, change);
    typeset_doc(&mut doc, ts);
    rt::html::to_html(&doc)
}

// The composer's Preview.

/// The formatted composer's HTML as its Preview shows it: its equations
/// drawn as `options` says, as `data:` pictures the preview shows from
/// memory. Its code blocks are left as written, for the preview's own
/// highlighter (`preview_spans`), which colors what it draws itself.
pub fn preview_html(html: &str, options: Options) -> String {
    if !options.math {
        return html.to_owned();
    }
    let mut ts = Typesetter::new(
        Options {
            highlight: false,
            ..options
        },
        "preview.invalid",
    );
    let mut doc = rt::html::parse(html, true);
    typeset_doc(&mut doc, &mut ts);
    let parts = ts.into_parts();
    if parts.is_empty() {
        return html.to_owned();
    }
    use base64::Engine as _;
    rt::html::rewrite_doc_images(&mut doc, &|image| {
        let part = image
            .src
            .strip_prefix("cid:")
            .and_then(|id| parts.iter().find(|p| p.content_id == id));
        Some(match part {
            Some(p) => Image {
                src: format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(&p.png)
                ),
                ..image.clone()
            },
            None => image.clone(),
        })
    });
    rt::html::to_html(&doc)
}

/// A code block's tokens as the Preview colors them: as sent with
/// `theme`, its language the one `language` names or `code` reads as.
pub fn preview_spans(
    language: Option<&str>,
    code: &str,
    theme: CodeTheme,
) -> Vec<(Range<usize>, code::TokenStyle)> {
    code::language(language, code)
        .and_then(|syntax| code::color(code, &syntax, theme, &mut code::Budget::default()))
        .map(|c| c.spans)
        .unwrap_or_default()
}

/// The theme the Preview colors code with, in an app `dark` or not: the
/// chosen one, unless its box is light in a dark app (or dark in a light
/// one), where the preview draws code on the app's own colors and its
/// tokens wouldn't read: then the default of the app's kind.
pub fn preview_theme(chosen: CodeTheme, dark: bool) -> CodeTheme {
    let light_box = code::palette(chosen).0.luminance() > 0.5;
    match (dark, light_box) {
        (true, true) => CodeTheme::OceanDark,
        (false, false) => CodeTheme::Github,
        _ => chosen,
    }
}
