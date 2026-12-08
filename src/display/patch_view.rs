//! Patches in a plain-text message, drawn as diffs (`manage::patch` finds
//! them): each file under a title with its path and how many lines it
//! adds and removes, added lines on green and removed ones on red with
//! their line numbers, hunk headers in the accent color, diffstats' bars
//! colored, and the hunks a review quotes (`> +x`) colored inside their
//! quote. The message's own words around a patch are drawn as plain text
//! is, by the caller. Each hunk offers to be quoted in a reply or copied.
//!
//! What's drawn is made once per message and what it's shown with (the
//! reader's `plain_body` cache), never per frame: the lines made safe to
//! show (`preview::text::sanitize`: tabs, control characters, and the
//! bidirectional controls a "Trojan Source" patch hides changes with,
//! shown as their codes), each block's Markdown, and the gutter's width.
//! A long patch draws its first `FOLDED_LINES` lines until asked for all
//! of it, and never more than `MAX_DRAWN` as a diff.

use super::*;
use crate::manage::patch::{self, Kind, Patch};

/// The lines of a patch drawn until it is opened whole.
pub(super) const FOLDED_LINES: usize = 800;
/// The most lines drawn as a diff; past them, the rest is plain text.
pub(super) const MAX_DRAWN: usize = 5_000;
/// The height of a diff's line.
const LINE: f32 = 18.;

/// A plain-text message's text, with the patch in it ready to draw.
pub(super) struct PatchBody {
    /// The text the patch was read from (as shown: quotes, codes, aliases
    /// and links already dealt with).
    pub(super) text: String,
    pub(super) patch: Patch,
    /// Each diff line's text after its quote, made safe to show; empty for
    /// prose lines.
    shown: Vec<SharedString>,
    /// Each prose block's Markdown (by block); `None` for diff blocks and
    /// prose that is only blank lines.
    prose: Vec<Option<SharedString>>,
    /// The hunk starting at each line (by line), for its tools.
    hunk_at: HashMap<usize, usize>,
    /// The file whose title goes above each line (by line).
    titles: HashMap<usize, usize>,
    /// The header lines a file's title says (`diff`, `---`, `+++`), not drawn.
    titled: Vec<bool>,
    /// Past `MAX_DRAWN` diff lines, the rest of the text as Markdown.
    rest: Option<SharedString>,
    /// The words each replaced line changed (by line, byte ranges of its
    /// shown text): what a removed line had that the added line replacing
    /// it doesn't, and the other way around.
    words: HashMap<usize, Vec<std::ops::Range<usize>>>,
    /// The widest line number, in digits; 0 where no line has one.
    digits: usize,
    /// How many characters that reorder text were made visible.
    pub(super) bidi: usize,
    /// How many lines are diff lines.
    pub(super) diff_lines: usize,
}

/// `text` ready to draw as a message with a patch in it; `None` when it
/// holds none (it's drawn as plain text, as before).
pub(super) fn prepare(text: &str) -> Option<PatchBody> {
    let patch = patch::parse(text)?;
    let mut shown = Vec::with_capacity(patch.lines.len());
    let mut bidi = 0;
    let mut widest = 0u32;
    for (i, line) in patch.lines.iter().enumerate() {
        if line.kind == Kind::Prose {
            shown.push(SharedString::default());
            continue;
        }
        let (text, _, reordering) = crate::manage::preview::text::sanitize(patch.content(text, i));
        bidi += reordering;
        widest = widest.max(line.old.unwrap_or(0)).max(line.new.unwrap_or(0));
        shown.push(text.into());
    }
    let prose = patch
        .blocks
        .iter()
        .map(|b| {
            if b.diff {
                return None;
            }
            let start = patch.ranges[b.lines.start].start;
            let end = patch.ranges[b.lines.end - 1].end;
            let words = text[start..end].trim_matches(['\n', '\r']);
            (!words.trim().is_empty()).then(|| SharedString::from(plain_markdown(words)))
        })
        .collect();
    let hunk_at = patch
        .hunks
        .iter()
        .enumerate()
        .map(|(i, h)| (h.lines.start, i))
        .collect();
    let diff_lines = patch.lines.iter().filter(|l| l.kind != Kind::Prose).count();
    let mut titles = HashMap::new();
    let mut titled = vec![false; patch.lines.len()];
    for (f, file) in patch.files.iter().enumerate() {
        if file.header.is_empty() || file.path.is_empty() {
            continue;
        }
        titles.insert(file.header.start, f);
        for i in file.header.clone() {
            titled[i] = patch.lines[i].kind == Kind::FileHeader;
        }
    }
    // Replaced lines' changed words, compared on the text as shown (tabs
    // expanded), after their sign; within one budget for the whole text.
    let mut words = HashMap::new();
    let mut budget = patch::WORD_DIFF_BUDGET;
    for (removed, added) in patch::replaced_pairs(&patch.lines) {
        let signs = |i: usize| usize::from(patch.lines[i].signs);
        let (old, new) = (&shown[removed], &shown[added]);
        let (Some(old_text), Some(new_text)) = (old.get(signs(removed)..), new.get(signs(added)..))
        else {
            continue;
        };
        if let Some((a, b)) = patch::changed_words(old_text, new_text, &mut budget) {
            let shift = |ranges: Vec<std::ops::Range<usize>>, by: usize| {
                ranges
                    .into_iter()
                    .map(|r| r.start + by..r.end + by)
                    .collect::<Vec<_>>()
            };
            if !a.is_empty() {
                words.insert(removed, shift(a, signs(removed)));
            }
            if !b.is_empty() {
                words.insert(added, shift(b, signs(added)));
            }
        }
    }
    let rest = (diff_lines > MAX_DRAWN)
        .then(|| {
            let first = (0..patch.lines.len())
                .filter(|&i| patch.lines[i].kind != Kind::Prose)
                .nth(MAX_DRAWN)?;
            Some(SharedString::from(plain_markdown(
                &text[patch.ranges[first].start..],
            )))
        })
        .flatten();
    Some(PatchBody {
        text: text.to_owned(),
        patch,
        shown,
        prose,
        hunk_at,
        titles,
        titled,
        rest,
        words,
        digits: if widest == 0 {
            0
        } else {
            widest.ilog10() as usize + 1
        },
        bidi,
        diff_lines,
    })
}

impl PatchBody {
    /// Hunk `hunk`'s lines as they read without quote markers, for the
    /// clipboard: its file's header and the hunk.
    pub(super) fn hunk_text(&self, hunk: usize) -> String {
        let lines: Vec<&str> = self
            .patch
            .excerpt(hunk)
            .into_iter()
            .map(|i| self.patch.content(&self.text, i))
            .collect();
        lines.join("\n")
    }
}

/// What drawing a patch needs from the view drawing it.
pub(super) struct Drawing<'a> {
    pub(super) colors: Colors,
    /// The monospace family, where one can be named (phones have none).
    pub(super) mono: Option<SharedString>,
    /// Ids of what's drawn start with this.
    pub(super) id: String,
    /// Whether the whole patch is shown, rather than its first lines.
    pub(super) open: bool,
    /// Draws prose (Markdown, by block) as the view draws plain text.
    pub(super) prose: &'a dyn Fn(usize, SharedString) -> AnyElement,
    /// The tools of a hunk (by index), drawn at its first line.
    pub(super) hunk_tools: &'a dyn Fn(usize) -> Option<AnyElement>,
    /// What shows the rest of a folded patch, given how many lines are
    /// left out.
    pub(super) more: &'a dyn Fn(usize) -> AnyElement,
}

/// The message drawn: its prose blocks as the view draws plain text, its
/// diff blocks as diffs.
pub(super) fn draw(body: &PatchBody, d: &Drawing) -> Vec<AnyElement> {
    let c = d.colors;
    let mut out = Vec::new();
    if body.bidi > 0 {
        out.push(
            div()
                .id(SharedString::from(format!("{}-bidi", d.id)))
                .debug_selector(|| "patch-bidi".into())
                .mb_2()
                .px_3()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .bg(rgba((c.warning << 8) | 0x24))
                .text_size(c.ts(12.))
                .child(icon_el("warning", 14., c.warning))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(t!("reader-patch-reordering", count = body.bidi)),
                )
                .into_any_element(),
        );
    }
    let limit = if d.open { MAX_DRAWN } else { FOLDED_LINES };
    let mut drawn = 0usize;
    for (b, block) in body.patch.blocks.iter().enumerate() {
        if !block.diff {
            if let Some(md) = &body.prose[b] {
                out.push((d.prose)(b, md.clone()));
            }
            continue;
        }
        let room = limit.saturating_sub(drawn);
        if room == 0 {
            break;
        }
        let end = block.lines.end.min(block.lines.start + room);
        drawn += end - block.lines.start;
        out.push(diff_block(body, b, block.lines.start..end, d));
        if end < block.lines.end {
            break;
        }
    }
    let left = body.diff_lines.saturating_sub(drawn);
    if left > 0 {
        if d.open {
            // Past what's ever drawn as a diff: the rest as plain text.
            if let Some(rest) = &body.rest {
                out.push((d.prose)(body.patch.blocks.len(), rest.clone()));
            }
        } else {
            out.push((d.more)(left));
        }
    }
    out
}

/// One diff block's lines `lines` (indexes into the patch's lines).
fn diff_block(
    body: &PatchBody,
    block: usize,
    lines: std::ops::Range<usize>,
    d: &Drawing,
) -> AnyElement {
    let c = d.colors;
    let p = &body.patch;
    let numbered = body.digits > 0;
    // Room for the widest number, at about 7.5 points a digit.
    let gutter = body.digits as f32 * 7.5 + 10.;
    let green = rgba((c.success << 8) | 0x24);
    let red = rgba((c.danger << 8) | 0x24);
    let base = SharedString::from(format!("{}-line", d.id));
    let mut rows: Vec<AnyElement> = Vec::with_capacity(lines.len());
    for i in lines {
        let line = &p.lines[i];
        let text = body.shown[i].clone();
        if let Some(&f) = body.titles.get(&i) {
            rows.push(file_title(&p.files[f], i, line.quote, d));
        }
        // A titled file's `diff`, `---` and `+++` lines say what its title
        // does; its other header lines (modes, renames) are kept.
        if body.titled[i] {
            continue;
        }
        let (bg, fg) = match line.kind {
            Kind::Added => (Some(green), c.text),
            Kind::Removed => (Some(red), c.text),
            Kind::Hunk => (Some(rgba((c.accent << 8) | 0x16)), c.accent),
            Kind::Meta | Kind::NoNewline | Kind::StatSummary => (None, c.muted),
            _ => (None, c.text),
        };
        let highlights = line_highlights(body, i, &text, c);
        let number = |n: Option<u32>| {
            div()
                .w(px(gutter))
                .flex_shrink_0()
                .pr(px(6.))
                .text_right()
                .text_color(rgb(c.muted))
                .opacity(0.8)
                .child(n.map(|n| n.to_string()).unwrap_or_default())
        };
        let tools = body.hunk_at.get(&i).and_then(|&h| (d.hunk_tools)(h));
        rows.push(
            div()
                .flex()
                .items_start()
                .min_h(px(LINE))
                .when_some(bg, |r, bg| r.bg(bg))
                .when(line.quote > 0, |r| {
                    r.border_l(px(2. * f32::from(line.quote.min(4))))
                        .border_color(rgb(c.border))
                })
                .when(line.kind == Kind::NoNewline, |r| r.italic())
                .when(numbered, |r| {
                    r.child(number(line.old)).child(number(line.new))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pl(px(if numbered { 4. } else { 10. }))
                        .pr_2()
                        .text_color(rgb(fg))
                        .when(text.is_empty(), |d| d.h(px(LINE)))
                        // Selectable as the message's words around it are,
                        // a line at a time in reading order; the line
                        // numbers aren't, so they aren't copied.
                        .when(!text.is_empty(), |d| {
                            d.child(
                                gpui_base::SelectableText::new(
                                    ElementId::NamedInteger(base.clone(), i as u64),
                                    text.clone(),
                                )
                                .document_order(i as u64)
                                .highlights(highlights),
                            )
                        }),
                )
                .children(tools)
                .into_any_element(),
        );
    }
    div()
        .id(SharedString::from(format!("{}-diff-{block}", d.id)))
        .debug_selector(|| "patch-block".into())
        .my_2()
        .py_1()
        .flex()
        .flex_col()
        .rounded(px(radius_sm()))
        .border_1()
        .border_color(rgb(c.border))
        .bg(rgb(c.surface))
        .overflow_hidden()
        .text_size(c.ts(12.))
        .line_height(px(LINE))
        .when_some(d.mono.clone(), |e, f| e.font_family(f))
        .children(rows)
        .into_any_element()
}

/// A diff line's colored ranges (of its shown text), in order and apart:
/// its sign columns (`+` green, `-` red), the words it changed (on a
/// stronger tint of its color), or a diffstat's bars.
fn line_highlights(
    body: &PatchBody,
    i: usize,
    text: &str,
    c: Colors,
) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    let line = &body.patch.lines[i];
    let color = |color: u32, bold: bool| HighlightStyle {
        color: Some(rgb(color).into()),
        font_weight: bold.then_some(FontWeight::BOLD),
        ..Default::default()
    };
    if line.kind == Kind::Stat {
        return patch::stat_bars(text)
            .map(|(plus, minus)| {
                [(plus, c.success), (minus, c.danger)]
                    .into_iter()
                    .filter(|(r, _)| !r.is_empty())
                    .map(|(r, k)| (r, color(k, false)))
                    .collect()
            })
            .unwrap_or_default();
    }
    let mut out = Vec::new();
    let signs = usize::from(line.signs).min(text.len());
    if matches!(line.kind, Kind::Added | Kind::Removed) {
        // Sign columns are ASCII (`+`, `-`, ` `): a byte each.
        for (k, b) in text.as_bytes()[..signs].iter().enumerate() {
            match b {
                b'+' => out.push((k..k + 1, color(c.success, true))),
                b'-' => out.push((k..k + 1, color(c.danger, true))),
                _ => {}
            }
        }
    }
    if let Some(words) = body.words.get(&i) {
        let tint = if line.kind == Kind::Added {
            c.success
        } else {
            c.danger
        };
        let style = HighlightStyle {
            background_color: Some(rgba((tint << 8) | 0x55).into()),
            ..Default::default()
        };
        out.extend(
            words
                .iter()
                .filter(|r| r.start >= signs && text.get((*r).clone()).is_some())
                .map(|r| (r.clone(), style)),
        );
    }
    out
}

/// The message with its patch as HTML, for Find in Message to mark what it
/// finds in (the email view finds in HTML): its words as plain text is
/// shown, its diffs a line each on their colors. No line numbers, so a
/// number looked for is found in the text alone. Only escaped text and
/// fixed styles: nothing in the message becomes markup.
pub(super) fn to_html(body: &PatchBody) -> String {
    use super::tools::escape_html;
    let p = &body.patch;
    let mut out = String::with_capacity(body.text.len() * 2 + 512);
    out.push_str(
        "<div style=\"font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:14px;line-height:1.7\">",
    );
    for block in &p.blocks {
        let start = p.ranges[block.lines.start].start;
        let end = p.ranges[block.lines.end - 1].end;
        if !block.diff {
            out.push_str("<div style=\"white-space:pre-wrap\">");
            out.push_str(&escape_html(&body.text[start..end]));
            out.push_str("</div>");
            continue;
        }
        out.push_str(
            "<div style=\"margin:8px 0;border:1px solid #d0d7de;border-radius:6px;\
             font-family:ui-monospace,Menlo,Consolas,monospace;font-size:12px;line-height:18px;\
             white-space:pre-wrap;overflow-wrap:anywhere\">",
        );
        for i in block.lines.clone() {
            let style = match p.lines[i].kind {
                Kind::Added => "background:#e6ffec",
                Kind::Removed => "background:#ffebe9",
                Kind::Hunk => "background:#ddf4ff;color:#0969da",
                Kind::FileHeader => "font-weight:bold",
                Kind::Meta | Kind::NoNewline | Kind::StatSummary => "color:#59636e",
                _ => "",
            };
            out.push_str("<div style=\"padding:0 8px;min-height:18px;");
            out.push_str(style);
            out.push_str("\">");
            out.push_str(&escape_html(&body.shown[i]));
            out.push_str("</div>");
        }
        out.push_str("</div>");
    }
    out.push_str("</div>");
    out
}

/// A file's title: its path, and how many lines it adds and removes.
fn file_title(file: &patch::File, line: usize, quote: u8, d: &Drawing) -> AnyElement {
    let c = d.colors;
    div()
        .id(SharedString::from(format!("{}-file-{line}", d.id)))
        .debug_selector(|| "patch-file".into())
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_1()
        .mt_1()
        .bg(rgb(c.raised))
        .when(quote > 0, |r| {
            r.border_l(px(2. * f32::from(quote.min(4))))
                .border_color(rgb(c.border))
        })
        .child(icon_el("file-text", 13., c.muted))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(file.path.clone()),
        )
        .when(file.added > 0, |r| {
            r.child(
                div()
                    .flex_shrink_0()
                    .text_color(rgb(c.success))
                    .child(format!("+{}", file.added)),
            )
        })
        .when(file.removed > 0, |r| {
            r.child(
                div()
                    .flex_shrink_0()
                    .text_color(rgb(c.danger))
                    .child(format!("\u{2212}{}", file.removed)),
            )
        })
        .into_any_element()
}
